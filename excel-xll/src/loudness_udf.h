/* Hand-written adapters for the recording-level and programme-loudness functions.
 * The adapter makes the work memory (filter rows, filter state, output) itself.
 * A function with filter state returns its result followed by the new state values. */
#define H_ROWS_MAX 16384U
#define H_SCRATCH_ROWS 8
static int count_of(double x, size_t *out) {
    if (!whole(x, 0, 16777216)) { return 0; }
    *out = (size_t)x; return 1;
}
/* The number of segments that a recording of this length can give. */
static int segment_capacity(double sample_rate, size_t frames, size_t *capacity) {
    size_t step = 0;
    if (rm_acoustics_segment_length(sample_rate, &step, NULL) != RM_ACOUSTICS_OK || step == 0) { return 0; }
    *capacity = frames / step + 2; return 1;
}
/* The bank has one band for each index from first_index to the highest index of the rate; sos holds order rows for each band. */
static int32_t design_bank(double fraction, double first, double order, double sample_rate, double *sos, size_t *bands) {
    int32_t highest = 0; size_t sections = 0;
    if (!whole(fraction, 0, UINT32_MAX) || !whole(first, INT32_MIN, INT32_MAX) || !whole(order, 1, 4)) { return RM_ACOUSTICS_INVALID_INPUT; }
    const int32_t status = rm_acoustics_highest_band_index((uint32_t)fraction, sample_rate, &highest, NULL);
    if (status != RM_ACOUSTICS_OK) { return status; }
    const int64_t count = (int64_t)highest - (int64_t)first + 1;
    if (count < 1 || count > 2048) { return RM_ACOUSTICS_INVALID_INPUT; }
    sections = (size_t)count * (size_t)order;
    const int32_t made = rm_acoustics_band_bank_design((uint32_t)fraction, (int32_t)first, (uint32_t)order, sample_rate, sos, sections, bands, NULL);
    return made;
}
#define HA(name, help)
#define HA_TYPES "QBBBB$"
__declspec(dllexport) XLOPER12 *WINAPI xll_band_bank_design(double a0, double a1, double a2, double a3);
XLOPER12 *WINAPI xll_band_bank_design(double a0, double a1, double a2, double a3) {
    double *sos = calloc((size_t)H_ROWS_MAX * 6U, sizeof(*sos)); size_t bands = 0;
    if (sos == NULL) { return finish(RM_ACOUSTICS_UNKNOWN_ERROR, 0); }
    const int32_t status = design_bank(a0, a1, a2, a3, sos, &bands);
    if (status == RM_ACOUSTICS_OK) { array_result(sos, bands * (size_t)a2 * 6U); }
    free(sos); return status == RM_ACOUSTICS_OK ? &result : finish(status, 0);
}
#define HB(name, help)
#define HB_TYPES "QBQQQBQ$"
__declspec(dllexport) XLOPER12 *WINAPI xll_band_bank_accumulate(double a0, XLOPER12 *a1, XLOPER12 *a2, XLOPER12 *a3, double a4, XLOPER12 *a5);
XLOPER12 *WINAPI xll_band_bank_accumulate(double a0, XLOPER12 *a1, XLOPER12 *a2, XLOPER12 *a3, double a4, XLOPER12 *a5) {
    int32_t status = RM_ACOUSTICS_INVALID_INPUT; double *v1 = NULL; double *v2 = NULL; double *v3 = NULL; double *v5 = NULL; size_t n1 = 0; size_t n2 = 0; size_t n3 = 0; size_t n5 = 0;
    if (!whole(a0, 0, UINT32_MAX) || !slice(a1, &v1, &n1) || !slice(a2, &v2, &n2) || !slice(a3, &v3, &n3) || !slice(a5, &v5, &n5) || n1 % 6 != 0 || n2 % 2 != 0) { goto done; }
    status = rm_acoustics_band_bank_accumulate((uint32_t)a0, v1, n1 / 6, v2, n2 / 2, v3, n3, a4, v5, n5, NULL);
    if (status == RM_ACOUSTICS_OK) { array_result(v5, n5); append_result(v2, n2); }
done: free(v1); free(v2); free(v3); free(v5); return status == RM_ACOUSTICS_OK ? &result : finish(status, 0);
}
#define HC(name, help)
#define HC_TYPES "QQBB$"
__declspec(dllexport) XLOPER12 *WINAPI xll_band_bank_levels(XLOPER12 *a0, double a1, double a2);
XLOPER12 *WINAPI xll_band_bank_levels(XLOPER12 *a0, double a1, double a2) {
    int32_t status = RM_ACOUSTICS_INVALID_INPUT; double *v0 = NULL; double *out = NULL; size_t n0 = 0; size_t count = 0;
    if (!slice(a0, &v0, &n0) || !count_of(a1, &count)) { goto done; }
    out = calloc(count + 1, sizeof(*out)); if (out == NULL) { status = RM_ACOUSTICS_UNKNOWN_ERROR; goto done; }
    status = rm_acoustics_band_bank_levels(v0, n0, count, a2, out, count, NULL);
    if (status == RM_ACOUSTICS_OK) { array_result(out, count); }
done: free(v0); free(out); return status == RM_ACOUSTICS_OK ? &result : finish(status, 0);
}
#define HD(name, help)
#define HD_TYPES "QB$"
__declspec(dllexport) XLOPER12 *WINAPI xll_channel_weights(double a0);
XLOPER12 *WINAPI xll_channel_weights(double a0) {
    double weights[6] = {0}; size_t written = 0;
    if (!whole(a0, INT32_MIN, INT32_MAX)) { return finish(RM_ACOUSTICS_INVALID_INPUT, 0); }
    const int32_t status = rm_acoustics_channel_weights((int32_t)a0, weights, 6, &written, NULL);
    if (status != RM_ACOUSTICS_OK) { return finish(status, 0); }
    array_result(weights, written); return &result;
}
__declspec(dllexport) XLOPER12 *WINAPI xll_k_weighting_design(double a0);
XLOPER12 *WINAPI xll_k_weighting_design(double a0) {
    double design[12] = {0};
    const int32_t status = rm_acoustics_k_weighting_design(a0, design, 12, NULL);
    if (status != RM_ACOUSTICS_OK) { return finish(status, 0); }
    array_result(design, 12); return &result;
}
__declspec(dllexport) XLOPER12 *WINAPI xll_segment_length(double a0);
XLOPER12 *WINAPI xll_segment_length(double a0) {
    size_t value = 0; const int32_t status = rm_acoustics_segment_length(a0, &value, NULL);
    return status == RM_ACOUSTICS_OK ? finish(status, (double)value) : finish(status, 0);
}
#define HE(name, help)
#define HE_TYPES "QQ$"
#define SERIES_UDF(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a0); \
XLOPER12 *WINAPI xll_##name(XLOPER12 *a0) { \
    int32_t status = RM_ACOUSTICS_INVALID_INPUT; double *v0 = NULL; double *out = NULL; size_t n0 = 0; size_t written = 0; \
    if (!slice(a0, &v0, &n0)) { goto done; } \
    out = calloc(n0 + 1, sizeof(*out)); if (out == NULL) { status = RM_ACOUSTICS_UNKNOWN_ERROR; goto done; } \
    status = rm_acoustics_##name(v0, n0, out, n0, &written, NULL); \
    if (status == RM_ACOUSTICS_OK) { array_result(out, written); } \
done: free(v0); free(out); return status == RM_ACOUSTICS_OK ? &result : finish(status, 0); }
SERIES_UDF(momentary_loudness_series)
SERIES_UDF(short_term_loudness_series)
#define HF(name, help)
#define HF_TYPES "QQB$"
__declspec(dllexport) XLOPER12 *WINAPI xll_windowed_loudness(XLOPER12 *a0, double a1);
XLOPER12 *WINAPI xll_windowed_loudness(XLOPER12 *a0, double a1) {
    int32_t status = RM_ACOUSTICS_INVALID_INPUT; double *v0 = NULL; double *out = NULL; size_t n0 = 0; size_t window = 0; size_t written = 0;
    if (!slice(a0, &v0, &n0) || !count_of(a1, &window)) { goto done; }
    out = calloc(n0 + 1, sizeof(*out)); if (out == NULL) { status = RM_ACOUSTICS_UNKNOWN_ERROR; goto done; }
    status = rm_acoustics_windowed_loudness(v0, n0, window, out, n0, &written, NULL);
    if (status == RM_ACOUSTICS_OK) { array_result(out, written); }
done: free(v0); free(out); return status == RM_ACOUSTICS_OK ? &result : finish(status, 0);
}
#define HG(name, help)
#define HG_TYPES "QBQBB$"
__declspec(dllexport) XLOPER12 *WINAPI xll_programme_loudness(double a0, XLOPER12 *a1, double a2, double a3);
XLOPER12 *WINAPI xll_programme_loudness(double a0, XLOPER12 *a1, double a2, double a3) {
    int32_t status = RM_ACOUSTICS_INVALID_INPUT; double *v1 = NULL; double *segments = NULL; size_t n1 = 0; size_t frames = 0; size_t capacity = 0; double value = 0;
    if (!whole(a0, INT32_MIN, INT32_MAX) || !slice(a1, &v1, &n1) || !count_of(a2, &frames) || !segment_capacity(a3, frames, &capacity)) { goto done; }
    segments = calloc(capacity + 1, sizeof(*segments)); if (segments == NULL) { status = RM_ACOUSTICS_UNKNOWN_ERROR; goto done; }
    status = rm_acoustics_programme_loudness((int32_t)a0, v1, n1, frames, a3, segments, capacity, &value, NULL);
done: free(v1); free(segments); return status == RM_ACOUSTICS_OK ? finish(status, value) : finish(status, 0);
}
#define HH(name, help)
#define HH_TYPES "QBQBBBB$"
#define HI_TYPES "QBQBBB$"
/* One scratch bank for the weighting filter; the caller does not give state, so the filter starts at rest. */
static XLOPER12 *recording_level(int32_t weighting, XLOPER12 *samples, const double *setup, const double *time_constant) {
    int32_t status = RM_ACOUSTICS_INVALID_INPUT; double *v1 = NULL; double *out = NULL; size_t n1 = 0; double value = 0;
    double sos[H_SCRATCH_ROWS * 6] = {0}; double state[H_SCRATCH_ROWS * 2] = {0};
    if (!slice(samples, &v1, &n1)) { goto done; }
    out = calloc(n1 + 1, sizeof(*out)); if (out == NULL) { status = RM_ACOUSTICS_UNKNOWN_ERROR; goto done; }
    if (time_constant == NULL) {
        status = rm_acoustics_recording_total_level(weighting, v1, n1, setup[0], setup[1], setup[2], sos, H_SCRATCH_ROWS, state, H_SCRATCH_ROWS, &value, NULL);
    } else {
        status = rm_acoustics_recording_level_series(weighting, v1, n1, setup[0], setup[1], setup[2], *time_constant, sos, H_SCRATCH_ROWS, state, H_SCRATCH_ROWS, out, n1, NULL);
        if (status == RM_ACOUSTICS_OK) { array_result(out, n1); }
    }
done: free(v1); free(out);
    if (status != RM_ACOUSTICS_OK) { return finish(status, 0); }
    return time_constant == NULL ? finish(status, value) : &result;
}
__declspec(dllexport) XLOPER12 *WINAPI xll_recording_total_level(double a0, XLOPER12 *a1, double a2, double a3, double a4);
XLOPER12 *WINAPI xll_recording_total_level(double a0, XLOPER12 *a1, double a2, double a3, double a4) {
    const double setup[3] = {a2, a3, a4};
    if (!whole(a0, INT32_MIN, INT32_MAX)) { return finish(RM_ACOUSTICS_INVALID_INPUT, 0); }
    return recording_level((int32_t)a0, a1, setup, NULL);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_recording_level_series(double a0, XLOPER12 *a1, double a2, double a3, double a4, double a5);
XLOPER12 *WINAPI xll_recording_level_series(double a0, XLOPER12 *a1, double a2, double a3, double a4, double a5) {
    const double setup[3] = {a2, a3, a4};
    if (!whole(a0, INT32_MIN, INT32_MAX)) { return finish(RM_ACOUSTICS_INVALID_INPUT, 0); }
    return recording_level((int32_t)a0, a1, setup, &a5);
}
#define HJ(name, help)
#define HJ_TYPES "QQBBQBQ$"
__declspec(dllexport) XLOPER12 *WINAPI xll_segment_powers(XLOPER12 *a0, double a1, double a2, XLOPER12 *a3, double a4, XLOPER12 *a5);
XLOPER12 *WINAPI xll_segment_powers(XLOPER12 *a0, double a1, double a2, XLOPER12 *a3, double a4, XLOPER12 *a5) {
    int32_t status = RM_ACOUSTICS_INVALID_INPUT; double *v0 = NULL; double *v3 = NULL; double *v5 = NULL; double *out = NULL;
    size_t n0 = 0; size_t n3 = 0; size_t n5 = 0; size_t frames = 0; size_t channels = 0; size_t capacity = 0; size_t written = 0;
    if (!slice(a0, &v0, &n0) || !count_of(a1, &frames) || !count_of(a2, &channels) || !slice(a3, &v3, &n3) || !slice(a5, &v5, &n5) || n5 % 4 != 0 || !segment_capacity(a4, frames, &capacity)) { goto done; }
    out = calloc(capacity + 1, sizeof(*out)); if (out == NULL) { status = RM_ACOUSTICS_UNKNOWN_ERROR; goto done; }
    status = rm_acoustics_segment_powers(v0, n0, frames, channels, v3, n3, a4, v5, n5 / 4, out, capacity, &written, NULL);
    if (status == RM_ACOUSTICS_OK) { array_result(out, written); append_result(v5, n5); }
done: free(v0); free(v3); free(v5); free(out); return status == RM_ACOUSTICS_OK ? &result : finish(status, 0);
}
#define HK(name, help)
#define HK_TYPES "QQQQBB$"
__declspec(dllexport) XLOPER12 *WINAPI xll_weighted_energy_accumulate(XLOPER12 *a0, XLOPER12 *a1, XLOPER12 *a2, double a3, double a4);
XLOPER12 *WINAPI xll_weighted_energy_accumulate(XLOPER12 *a0, XLOPER12 *a1, XLOPER12 *a2, double a3, double a4) {
    int32_t status = RM_ACOUSTICS_INVALID_INPUT; double *v0 = NULL; double *v1 = NULL; double *v2 = NULL; size_t n0 = 0; size_t n1 = 0; size_t n2 = 0; double energy = a4;
    if (!slice(a0, &v0, &n0) || !slice(a1, &v1, &n1) || !slice(a2, &v2, &n2) || n0 % 6 != 0 || n1 % 2 != 0) { goto done; }
    status = rm_acoustics_weighted_energy_accumulate(v0, n0 / 6, v1, n1 / 2, v2, n2, a3, &energy, NULL);
    if (status == RM_ACOUSTICS_OK) { array_result(&energy, 1); append_result(v1, n1); }
done: free(v0); free(v1); free(v2); return status == RM_ACOUSTICS_OK ? &result : finish(status, 0);
}
/* Uncertain form: row of value, std_dev and an empty note, for one input and its std_dev. */
#define HL(name, help)
#define HL_TYPES "QBB$"
__declspec(dllexport) XLOPER12 *WINAPI xll_loudness_from_power_u(double a0, double s0);
XLOPER12 *WINAPI xll_loudness_from_power_u(double a0, double s0) {
    double pair[2] = {0, 0}; int32_t status = rm_acoustics_loudness_from_power(a0, &pair[0], NULL);
    if (status == RM_ACOUSTICS_OK) { status = rm_acoustics_loudness_from_power_u(a0, s0, &pair[1], NULL); }
    return measured_row(status, pair, 0, "");
}
#define HI(name, help)
#define HM(name, help)
#define HM_TYPES "QBBBQBBB$"
/* The band count comes from the design call, so the caller gives no work memory. */
__declspec(dllexport) XLOPER12 *WINAPI xll_recording_band_levels(double a0, double a1, double a2, XLOPER12 *a3, double a4, double a5, double a6);
XLOPER12 *WINAPI xll_recording_band_levels(double a0, double a1, double a2, XLOPER12 *a3, double a4, double a5, double a6) {
    int32_t status = RM_ACOUSTICS_INVALID_INPUT; double *v3 = NULL; double *sos = NULL; double *state = NULL; double *out = NULL; size_t n3 = 0; size_t bands = 0; size_t sections = 0;
    if (!slice(a3, &v3, &n3)) { goto done; }
    sos = calloc((size_t)H_ROWS_MAX * 6U, sizeof(*sos)); if (sos == NULL) { status = RM_ACOUSTICS_UNKNOWN_ERROR; goto done; }
    status = design_bank(a0, a1, a2, a4, sos, &bands);
    if (status != RM_ACOUSTICS_OK) { goto done; }
    sections = bands * (size_t)a2; state = calloc(sections * 2 + 2, sizeof(*state)); out = calloc(bands + 1, sizeof(*out));
    if (state == NULL || out == NULL) { status = RM_ACOUSTICS_UNKNOWN_ERROR; goto done; }
    status = rm_acoustics_recording_band_levels((uint32_t)a0, (int32_t)a1, (uint32_t)a2, v3, n3, a4, a5, a6, sos, sections, state, sections, out, bands, NULL);
    if (status == RM_ACOUSTICS_OK) { array_result(out, bands); }
done: free(v3); free(sos); free(state); free(out); return status == RM_ACOUSTICS_OK ? &result : finish(status, 0);
}
