/* MATLAB/Octave gateway: the nine recording and loudness calls. Copyright (c) 2026 Kevin J. Rice. */
/* Included from mex_core.c after invalid, error_detail, matrix_out and scalar_of. The gateway makes each
   state and work buffer. A matrix has the shape that the public call says; a wrong shape is invalid_input. */
typedef mxArray *(*RecHandler)(const mxArray *const *in, mxArray **err, mxArray **state);
typedef struct { const char *name; size_t count; RecHandler call; } RecBinding;
typedef struct { double *d; float *f; size_t n; size_t rows; size_t cols; } RecBuf;
#define REC_MAX_ROWS 16777216U
static size_t rec_mul(size_t a, size_t b) {
    if (b != 0 && a > SIZE_MAX / b) { invalid("a buffer size product overflows"); }
    return a * b;
}
static size_t rec_rows(size_t a, size_t b) {
    const size_t rows = rec_mul(a, b);
    if (rows > REC_MAX_ROWS) { invalid("too many filter sections"); }
    return rows;
}
static RecBuf rec_zeros(size_t rows, size_t cols) {
    const size_t count = rec_mul(rows, cols);
    if (count >= SIZE_MAX / sizeof(double) - 1) { invalid("a buffer size product overflows"); }
    RecBuf buf = {mxCalloc(count + 1, sizeof(double)), mxCalloc(count + 1, sizeof(float)), count, rows, cols};
    return buf;
}
static double rec_at(const mxArray *arg, size_t at) {
    if (mxIsSingle(arg)) { return (double)((const float *)mxGetData(arg))[at]; }
    return ((const double *)mxGetData(arg))[at];
}
static RecBuf rec_in(const mxArray *arg, size_t width, bool *single) {
    if ((!mxIsDouble(arg) && !mxIsSingle(arg)) || mxIsComplex(arg) || mxIsSparse(arg)
        || mxGetNumberOfDimensions(arg) != 2) {
        invalid("inputs must be full real double or single matrices");
    }
    *single = *single || mxIsSingle(arg);
    const size_t rows = mxGetM(arg);
    const size_t cols = mxGetN(arg);
    if (width > 0 && rows * cols != 0 && cols != width) { invalid("matrix argument has the wrong column count"); }
    RecBuf buf = rec_zeros(rows, cols);
    for (size_t k = 0; k < buf.n; ++k) {
        const size_t at = width > 0 ? (k % width) * rows + k / width : k;
        buf.d[k] = rec_at(arg, at);
        buf.f[k] = (float)buf.d[k];
    }
    return buf;
}
static RecBuf rec_vec(const mxArray *arg, bool *single) {
    const RecBuf buf = rec_in(arg, 0, single);
    if (buf.n != 0 && buf.rows != 1 && buf.cols != 1) { invalid("argument must be a vector"); }
    return buf;
}
static RecBuf rec_state(const mxArray *arg, size_t rows, size_t width, bool *single) {
    const RecBuf given = rec_in(arg, width, single);
    if (given.n == 0) { return rec_zeros(rows, width); }
    if (given.rows != rows) { invalid("state needs one row for each filter section"); }
    return given;
}
static double rec_num(const mxArray *arg, bool *single) {
    *single = *single || mxIsSingle(arg);
    return scalar_of(arg, "argument must be a real scalar number");
}
static size_t rec_uint(const mxArray *arg, bool *single) {
    const double value = rec_num(arg, single);
    validate(value, 'u');
    return (size_t)value;
}
static int32_t rec_int(const mxArray *arg, bool *single) {
    const double value = rec_num(arg, single);
    validate(value, 'i');
    return (int32_t)value;
}
static void rec_settle(RecBuf *buf, bool single) {
    if (!single) { return; }
    for (size_t k = 0; k < buf->n; ++k) { buf->d[k] = (double)buf->f[k]; }
}
static mxArray *rec_error(int32_t status, const rm_acoustics_error_detail *detail, mxArray **err) {
    *err = error_detail(status, detail);
    return mxCreateDoubleMatrix(0, 0, mxREAL);
}
static size_t rec_written(size_t written, size_t capacity) {
    if (written > capacity) { invalid("the call wrote more than the buffer holds"); }
    return written;
}
static mxArray *rec_band_bank_design(const mxArray *const *in, mxArray **err, mxArray **state) {
    (void)state;
    bool single = false;
    const uint32_t fraction = (uint32_t)rec_uint(in[0], &single);
    const int32_t first = rec_int(in[1], &single);
    const uint32_t order = (uint32_t)rec_uint(in[2], &single);
    const double rate = rec_num(in[3], &single);
    const size_t bands = rec_uint(in[4], &single);
    const size_t rows = rec_rows(bands, order);
    RecBuf sos = rec_zeros(rows, 6);
    size_t written = 0;
    rm_acoustics_error_detail detail = {0};
    const int32_t status = single
        ? rm_acoustics_band_bank_design_f32(fraction, first, order, (float)rate, sos.f, rows, &written, &detail)
        : rm_acoustics_band_bank_design(fraction, first, order, rate, sos.d, rows, &written, &detail);
    if (status != 0) { return rec_error(status, &detail, err); }
    rec_settle(&sos, single);
    /* The call counts bands; each band owns order rows. */
    return matrix_out(sos.d, rec_mul(rec_written(written, bands), order), 6);
}
static mxArray *rec_band_bank_accumulate(const mxArray *const *in, mxArray **err, mxArray **state) {
    bool single = false;
    const uint32_t order = (uint32_t)rec_uint(in[0], &single);
    RecBuf sos = rec_in(in[1], 6, &single);
    if (order == 0 || sos.n == 0 || sos.rows % order != 0) { invalid("sos needs order rows for each band"); }
    const size_t bands = sos.rows / order;
    RecBuf st = rec_state(in[2], sos.rows, 2, &single);
    const RecBuf samples = rec_vec(in[3], &single);
    const double calibration = rec_num(in[4], &single);
    RecBuf energy = rec_vec(in[5], &single);
    if (energy.n != bands) { invalid("energy needs one value for each band"); }
    rm_acoustics_error_detail detail = {0};
    const int32_t status = single
        ? rm_acoustics_band_bank_accumulate_f32(order, sos.f, sos.rows, st.f, st.rows, samples.f, samples.n,
                                                (float)calibration, energy.f, bands, &detail)
        : rm_acoustics_band_bank_accumulate(order, sos.d, sos.rows, st.d, st.rows, samples.d, samples.n,
                                            calibration, energy.d, bands, &detail);
    if (status != 0) { return rec_error(status, &detail, err); }
    rec_settle(&st, single);
    rec_settle(&energy, single);
    *state = matrix_out(st.d, st.rows, 2);
    return matrix_out(energy.d, bands, 1);
}
static mxArray *rec_recording_band_levels(const mxArray *const *in, mxArray **err, mxArray **state) {
    (void)state;
    bool single = false;
    const uint32_t fraction = (uint32_t)rec_uint(in[0], &single);
    const int32_t first = rec_int(in[1], &single);
    const uint32_t order = (uint32_t)rec_uint(in[2], &single);
    const RecBuf samples = rec_vec(in[3], &single);
    const double rate = rec_num(in[4], &single);
    const double calibration = rec_num(in[5], &single);
    const double reference = rec_num(in[6], &single);
    const size_t bands = rec_uint(in[7], &single);
    const size_t rows = rec_rows(bands, order);
    RecBuf sos = rec_zeros(rows, 6);
    RecBuf st = rec_zeros(rows, 2);
    RecBuf out = rec_zeros(bands, 1);
    rm_acoustics_error_detail detail = {0};
    const int32_t status = single
        ? rm_acoustics_recording_band_levels_f32(fraction, first, order, samples.f, samples.n, (float)rate,
              (float)calibration, (float)reference, sos.f, rows, st.f, rows, out.f, bands, &detail)
        : rm_acoustics_recording_band_levels(fraction, first, order, samples.d, samples.n, rate, calibration,
              reference, sos.d, rows, st.d, rows, out.d, bands, &detail);
    if (status != 0) { return rec_error(status, &detail, err); }
    rec_settle(&out, single);
    return matrix_out(out.d, bands, 1);
}
static mxArray *rec_weighted_energy_accumulate(const mxArray *const *in, mxArray **err, mxArray **state) {
    bool single = false;
    RecBuf sos = rec_in(in[0], 6, &single);
    RecBuf st = rec_state(in[1], sos.rows, 2, &single);
    const RecBuf samples = rec_vec(in[2], &single);
    const double calibration = rec_num(in[3], &single);
    RecBuf energy = rec_zeros(1, 1);
    energy.d[0] = rec_num(in[4], &single);
    energy.f[0] = (float)energy.d[0];
    rm_acoustics_error_detail detail = {0};
    const int32_t status = single
        ? rm_acoustics_weighted_energy_accumulate_f32(sos.f, sos.rows, st.f, st.rows, samples.f, samples.n,
                                                      (float)calibration, energy.f, &detail)
        : rm_acoustics_weighted_energy_accumulate(sos.d, sos.rows, st.d, st.rows, samples.d, samples.n,
                                                  calibration, energy.d, &detail);
    if (status != 0) { return rec_error(status, &detail, err); }
    rec_settle(&st, single);
    rec_settle(&energy, single);
    *state = matrix_out(st.d, st.rows, 2);
    return mxCreateDoubleScalar(energy.d[0]);
}
static mxArray *rec_recording_total_level(const mxArray *const *in, mxArray **err, mxArray **state) {
    (void)state;
    bool single = false;
    const int32_t weighting = rec_int(in[0], &single);
    const RecBuf samples = rec_vec(in[1], &single);
    const double rate = rec_num(in[2], &single);
    const double calibration = rec_num(in[3], &single);
    const double reference = rec_num(in[4], &single);
    RecBuf sos = rec_zeros(3, 6);
    RecBuf st = rec_zeros(3, 2);
    RecBuf out = rec_zeros(1, 1);
    rm_acoustics_error_detail detail = {0};
    const int32_t status = single
        ? rm_acoustics_recording_total_level_f32(weighting, samples.f, samples.n, (float)rate, (float)calibration,
                                                 (float)reference, sos.f, 3, st.f, 3, out.f, &detail)
        : rm_acoustics_recording_total_level(weighting, samples.d, samples.n, rate, calibration, reference,
                                             sos.d, 3, st.d, 3, out.d, &detail);
    if (status != 0) { return rec_error(status, &detail, err); }
    rec_settle(&out, single);
    return mxCreateDoubleScalar(out.d[0]);
}
static mxArray *rec_recording_level_series(const mxArray *const *in, mxArray **err, mxArray **state) {
    (void)state;
    bool single = false;
    const int32_t weighting = rec_int(in[0], &single);
    const RecBuf samples = rec_vec(in[1], &single);
    const double rate = rec_num(in[2], &single);
    const double calibration = rec_num(in[3], &single);
    const double reference = rec_num(in[4], &single);
    const double constant = rec_num(in[5], &single);
    RecBuf sos = rec_zeros(3, 6);
    RecBuf st = rec_zeros(3, 2);
    RecBuf out = rec_zeros(samples.n, 1);
    rm_acoustics_error_detail detail = {0};
    const int32_t status = single
        ? rm_acoustics_recording_level_series_f32(weighting, samples.f, samples.n, (float)rate, (float)calibration,
              (float)reference, (float)constant, sos.f, 3, st.f, 3, out.f, samples.n, &detail)
        : rm_acoustics_recording_level_series(weighting, samples.d, samples.n, rate, calibration, reference,
              constant, sos.d, 3, st.d, 3, out.d, samples.n, &detail);
    if (status != 0) { return rec_error(status, &detail, err); }
    rec_settle(&out, single);
    return matrix_out(out.d, samples.n, 1);
}
static mxArray *rec_channel_weights(const mxArray *const *in, mxArray **err, mxArray **state) {
    (void)state;
    bool single = false;
    const int32_t layout = rec_int(in[0], &single);
    RecBuf weights = rec_zeros(6, 1);
    size_t written = 0;
    rm_acoustics_error_detail detail = {0};
    const int32_t status = single
        ? rm_acoustics_channel_weights_f32(layout, weights.f, 6, &written, &detail)
        : rm_acoustics_channel_weights(layout, weights.d, 6, &written, &detail);
    if (status != 0) { return rec_error(status, &detail, err); }
    rec_settle(&weights, single);
    return matrix_out(weights.d, rec_written(written, 6), 1);
}
static int32_t rec_segment_length(double rate, bool single, size_t *length, rm_acoustics_error_detail *detail) {
    const int32_t status = single ? rm_acoustics_segment_length_f32((float)rate, length, detail)
                                  : rm_acoustics_segment_length(rate, length, detail);
    if (status == 0 && *length == 0) { invalid("the sample rate gives an empty segment"); }
    return status;
}
static mxArray *rec_segment_powers(const mxArray *const *in, mxArray **err, mxArray **state) {
    bool single = false;
    const RecBuf samples = rec_in(in[0], 0, &single);
    const RecBuf weights = rec_vec(in[1], &single);
    const double rate = rec_num(in[2], &single);
    if (weights.n != samples.cols) { invalid("samples need one column for each channel weight"); }
    RecBuf st = rec_state(in[3], samples.cols, 4, &single);
    rm_acoustics_error_detail detail = {0};
    size_t length = 0;
    int32_t status = rec_segment_length(rate, single, &length, &detail);
    if (status != 0) { return rec_error(status, &detail, err); }
    const size_t slots = samples.rows / length + 1;
    RecBuf out = rec_zeros(slots, 1);
    size_t written = 0;
    status = single
        ? rm_acoustics_segment_powers_f32(samples.f, samples.n, samples.rows, samples.cols, weights.f, weights.n,
              (float)rate, st.f, st.rows, out.f, slots, &written, &detail)
        : rm_acoustics_segment_powers(samples.d, samples.n, samples.rows, samples.cols, weights.d, weights.n,
              rate, st.d, st.rows, out.d, slots, &written, &detail);
    if (status != 0) { return rec_error(status, &detail, err); }
    rec_settle(&out, single);
    rec_settle(&st, single);
    *state = matrix_out(st.d, st.rows, 4);
    return matrix_out(out.d, rec_written(written, slots), 1);
}
static mxArray *rec_programme_loudness(const mxArray *const *in, mxArray **err, mxArray **state) {
    (void)state;
    bool single = false;
    const int32_t layout = rec_int(in[0], &single);
    const RecBuf samples = rec_in(in[1], 0, &single);
    const double rate = rec_num(in[2], &single);
    RecBuf weights = rec_zeros(6, 1);
    size_t channels = 0;
    rm_acoustics_error_detail detail = {0};
    int32_t status = single ? rm_acoustics_channel_weights_f32(layout, weights.f, 6, &channels, &detail)
                            : rm_acoustics_channel_weights(layout, weights.d, 6, &channels, &detail);
    if (status != 0) { return rec_error(status, &detail, err); }
    if (channels != samples.cols) { invalid("samples need one column for each channel of the layout"); }
    size_t length = 0;
    status = rec_segment_length(rate, single, &length, &detail);
    if (status != 0) { return rec_error(status, &detail, err); }
    const size_t slots = samples.rows / length + 1;
    RecBuf segments = rec_zeros(slots, 1);
    RecBuf out = rec_zeros(1, 1);
    status = single
        ? rm_acoustics_programme_loudness_f32(layout, samples.f, samples.n, samples.rows, (float)rate,
              segments.f, slots, out.f, &detail)
        : rm_acoustics_programme_loudness(layout, samples.d, samples.n, samples.rows, rate,
              segments.d, slots, out.d, &detail);
    if (status != 0) { return rec_error(status, &detail, err); }
    rec_settle(&out, single);
    return mxCreateDoubleScalar(out.d[0]);
}
static const RecBinding rec_bindings[] = {
    {"band_bank_design", 5, rec_band_bank_design},
    {"band_bank_accumulate", 6, rec_band_bank_accumulate},
    {"recording_band_levels", 8, rec_recording_band_levels},
    {"weighted_energy_accumulate", 5, rec_weighted_energy_accumulate},
    {"recording_total_level", 5, rec_recording_total_level},
    {"recording_level_series", 6, rec_recording_level_series},
    {"channel_weights", 1, rec_channel_weights},
    {"segment_powers", 4, rec_segment_powers},
    {"programme_loudness", 3, rec_programme_loudness},
};
static const RecBinding *rec_lookup(const char *name) {
    for (size_t i = 0; i < sizeof(rec_bindings) / sizeof(rec_bindings[0]); ++i) {
        if (strcmp(name, rec_bindings[i].name) == 0) { return &rec_bindings[i]; }
    }
    return NULL;
}
static mxArray *run_recording(const RecBinding *binding, int nrhs, const mxArray *prhs[], mxArray **err,
                              mxArray **state_slot) {
    if ((size_t)(nrhs - 1) != binding->count) { invalid("wrong number of arguments"); }
    mxArray *state = NULL;
    mxArray *result = binding->call(&prhs[1], err, &state);
    if (state != NULL) { mxDestroyArray(*state_slot); *state_slot = state; }
    return result;
}
