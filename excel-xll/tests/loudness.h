/* Given the C library, When the recording and loudness UDFs run, Then the bits are the same; an invalid input gives #NUM!. */
#include <math.h>
#define LN_FRAMES 192000U
#define LN_SEGMENTS 64U
#define LN_STEREO ((size_t)LN_FRAMES * 2U)
static double ln_samples[LN_FRAMES];
static double ln_stereo[LN_STEREO];
static double ln_segments[LN_SEGMENTS];
static double ln_written[LN_SEGMENTS];
static int ln_error(const XLOPER12 *r) { return r != NULL && r->xltype == xltypeErr && r->val.err == xlerrNum; }
static int ln_ok(int32_t status) { return status == RM_ACOUSTICS_OK; }
static int ln_same(const XLOPER12 *got, const double *want, size_t n, const char *name) {
    const int good = matches(got, want, n, 0);
    if (!good) { (void)fprintf(stderr, "XLL loudness: %s differs from the C library\n", name); }
    return good ? 0 : 1;
}
static int ln_bad(const XLOPER12 *got, const char *name) {
    if (ln_error(got)) { return 0; }
    (void)fprintf(stderr, "XLL loudness: %s gave no #NUM! for an invalid input\n", name); return 1;
}
static void ln_free(XLOPER12 *a, size_t n) { for (size_t i = 0; i < n; ++i) { if (a[i].xltype == xltypeMulti) { free(a[i].val.array.lparray); } } }
static int ln_scalars(HMODULE module) {
    int bad = 0; XLOPER12 a[8] = {0}; double want = 0; int32_t index = 0; size_t length = 0;
    scalar(a, 0, 1); scalar(a, 1, 48000); bad += !ln_ok(rm_acoustics_highest_band_index(1, 48000, &index, NULL)); want = (double)index;
    bad += ln_same(invoke(module, "highest_band_index", a), &want, 1, "highest_band_index");
    scalar(a, 1, -1); bad += ln_bad(invoke(module, "highest_band_index", a), "highest_band_index");
    scalar(a, 0, 48000); bad += !ln_ok(rm_acoustics_segment_length(48000, &length, NULL)); want = (double)length;
    bad += ln_same(invoke(module, "segment_length", a), &want, 1, "segment_length");
    scalar(a, 0, 0); bad += ln_bad(invoke(module, "segment_length", a), "segment_length");
    scalar(a, 0, 1e-3); bad += !ln_ok(rm_acoustics_loudness_from_power(1e-3, &want, NULL));
    bad += ln_same(invoke(module, "loudness_from_power", a), &want, 1, "loudness_from_power");
    scalar(a, 0, -1); bad += ln_bad(invoke(module, "loudness_from_power", a), "loudness_from_power");
    scalar(a, 0, 1); scalar(a, 1, 0.01); bad += !ln_ok(rm_acoustics_calibration_level_u(1, 0.01, &want, NULL));
    bad += ln_same(invoke(module, "calibration_level_u", a), &want, 1, "calibration_level_u");
    scalar(a, 0, 0); bad += ln_bad(invoke(module, "calibration_level_u", a), "calibration_level_u");
    const double pair[2] = {0, 0}; double row[2] = {0, 0};
    scalar(a, 0, 1e-3); scalar(a, 1, 1e-5);
    bad += !ln_ok(rm_acoustics_loudness_from_power(1e-3, &row[0], NULL)) || !ln_ok(rm_acoustics_loudness_from_power_u(1e-3, 1e-5, &row[1], NULL));
    const XLOPER12 *got = invoke(module, "loudness_from_power_u", a);
    const int shaped = got != NULL && got->xltype == xltypeMulti && got->val.array.columns == 3 && got->val.array.lparray[2].xltype == xltypeStr;
    bad += !shaped || replay_bits(got->val.array.lparray[0].val.num) != replay_bits(row[0]) || replay_bits(got->val.array.lparray[1].val.num) != replay_bits(row[1]);
    scalar(a, 0, -1); bad += ln_bad(invoke(module, "loudness_from_power_u", a), "loudness_from_power_u");
    (void)pair; return bad;
}
static int ln_design(HMODULE module) {
    int bad = 0; XLOPER12 a[8] = {0}; static double sos[24 * 6]; size_t bands = 0;
    scalar(a, 0, 1); scalar(a, 1, 0); scalar(a, 2, 3); scalar(a, 3, 48000);
    bad += !ln_ok(rm_acoustics_band_bank_design(1, 0, 3, 48000, sos, 15, &bands, NULL));
    bad += ln_same(invoke(module, "band_bank_design", a), sos, bands * 3 * 6, "band_bank_design");
    scalar(a, 2, 0); bad += ln_bad(invoke(module, "band_bank_design", a), "band_bank_design");
    double weights[6] = {0}; size_t count = 0; scalar(a, 0, 2);
    bad += !ln_ok(rm_acoustics_channel_weights(2, weights, 6, &count, NULL));
    bad += ln_same(invoke(module, "channel_weights", a), weights, count, "channel_weights");
    scalar(a, 0, 9); bad += ln_bad(invoke(module, "channel_weights", a), "channel_weights");
    double k[12] = {0}; scalar(a, 0, 48000); bad += !ln_ok(rm_acoustics_k_weighting_design(48000, k, 12, NULL));
    bad += ln_same(invoke(module, "k_weighting_design", a), k, 12, "k_weighting_design");
    scalar(a, 0, -1); bad += ln_bad(invoke(module, "k_weighting_design", a), "k_weighting_design");
    return bad;
}
/* Band bank in two parts: accumulate, then levels; the state goes out and comes back. */
static int ln_bank(HMODULE module) {
    int bad = 0; XLOPER12 a[8] = {0}; static double sos[24 * 6]; double state[24 * 2] = {0}; double energy[8] = {0}; const double stateful[24 * 2] = {0};
    size_t bands = 0; const size_t part = 4800;
    bad += !ln_ok(rm_acoustics_band_bank_design(1, 0, 2, 48000, sos, 10, &bands, NULL)); const size_t rows = bands * 2;
    bad += !ln_ok(rm_acoustics_band_bank_accumulate(2, sos, rows, state, rows, ln_samples, part, 1.0, energy, bands, NULL));
    double want[8 + 24 * 2] = {0}; memcpy(want, energy, bands * sizeof(double)); memcpy(want + bands, state, rows * 2 * sizeof(double));
    scalar(a, 0, 2); range(a, 1, sos, rows * 6); range(a, 2, stateful, rows * 2); range(a, 3, ln_samples, part); scalar(a, 4, 1.0); range(a, 5, NULL, bands);
    bad += ln_same(invoke(module, "band_bank_accumulate", a), want, bands + rows * 2, "band_bank_accumulate");
    ln_free(a, 6); scalar(a, 0, 0); range(a, 1, sos, rows * 6); range(a, 2, stateful, rows * 2); range(a, 3, ln_samples, part); scalar(a, 4, 1.0); range(a, 5, NULL, bands);
    bad += ln_bad(invoke(module, "band_bank_accumulate", a), "band_bank_accumulate"); ln_free(a, 6);
    double levels[8] = {0}; bad += !ln_ok(rm_acoustics_band_bank_levels(energy, bands, bands, 1.0, levels, bands, NULL));
    XLOPER12 b[8] = {0}; range(b, 0, energy, bands); scalar(b, 1, (double)bands); scalar(b, 2, 1.0);
    bad += ln_same(invoke(module, "band_bank_levels", b), levels, bands, "band_bank_levels");
    scalar(b, 2, -1.0); bad += ln_bad(invoke(module, "band_bank_levels", b), "band_bank_levels"); ln_free(b, 1);
    double totals[2 + 6 * 2] = {0}; double filter[6 * 8] = {0}; size_t used = 0; double e = 0; double fstate[16] = {0};
    bad += !ln_ok(rm_acoustics_weighting_filter(RM_ACOUSTICS_WEIGHTING_A, 48000, filter, 8, &used, NULL));
    bad += !ln_ok(rm_acoustics_weighted_energy_accumulate(filter, used, fstate, used, ln_samples, part, 1.0, &e, NULL));
    totals[0] = e; memcpy(totals + 1, fstate, used * 2 * sizeof(double));
    const double zero[16] = {0}; XLOPER12 c[8] = {0}; range(c, 0, filter, used * 6); range(c, 1, zero, used * 2); range(c, 2, ln_samples, part); scalar(c, 3, 1.0); scalar(c, 4, 0.0);
    bad += ln_same(invoke(module, "weighted_energy_accumulate", c), totals, 1 + used * 2, "weighted_energy_accumulate");
    scalar(c, 3, -1.0); bad += ln_bad(invoke(module, "weighted_energy_accumulate", c), "weighted_energy_accumulate"); ln_free(c, 3);
    return bad;
}
static int ln_recording(HMODULE module) {
    int bad = 0; XLOPER12 a[8] = {0}; double want = 0; static double series[LN_FRAMES]; static double sos[24 * 6]; double state[24 * 2] = {0}; double levels[8] = {0};
    range(a, 1, ln_samples, LN_FRAMES); scalar(a, 0, RM_ACOUSTICS_WEIGHTING_A); scalar(a, 2, 48000); scalar(a, 3, 1); scalar(a, 4, 2e-5);
    bad += !ln_ok(rm_acoustics_recording_total_level(RM_ACOUSTICS_WEIGHTING_A, ln_samples, LN_FRAMES, 48000, 1, 2e-5, sos, 8, state, 8, &want, NULL));
    bad += ln_same(invoke(module, "recording_total_level", a), &want, 1, "recording_total_level");
    scalar(a, 0, 7); bad += ln_bad(invoke(module, "recording_total_level", a), "recording_total_level");
    scalar(a, 0, RM_ACOUSTICS_WEIGHTING_C); scalar(a, 5, 0.125); memset(state, 0, sizeof(state));
    bad += !ln_ok(rm_acoustics_recording_level_series(RM_ACOUSTICS_WEIGHTING_C, ln_samples, LN_FRAMES, 48000, 1, 2e-5, 0.125, sos, 8, state, 8, series, LN_FRAMES, NULL));
    bad += ln_same(invoke(module, "recording_level_series", a), series, LN_FRAMES, "recording_level_series");
    scalar(a, 5, -1); bad += ln_bad(invoke(module, "recording_level_series", a), "recording_level_series"); ln_free(a, 2);
    XLOPER12 b[8] = {0}; static double bank[24 * 6]; double bstate[24 * 2] = {0}; size_t bands = 0;
    bad += !ln_ok(rm_acoustics_band_bank_design(1, 0, 3, 48000, bank, 15, &bands, NULL));
    bad += !ln_ok(rm_acoustics_recording_band_levels(1, 0, 3, ln_samples, LN_FRAMES, 48000, 1, 2e-5, bank, bands * 3, bstate, bands * 3, levels, bands, NULL));
    scalar(b, 0, 1); scalar(b, 1, 0); scalar(b, 2, 3); range(b, 3, ln_samples, LN_FRAMES); scalar(b, 4, 48000); scalar(b, 5, 1); scalar(b, 6, 2e-5);
    bad += ln_same(invoke(module, "recording_band_levels", b), levels, bands, "recording_band_levels");
    scalar(b, 2, 0); bad += ln_bad(invoke(module, "recording_band_levels", b), "recording_band_levels"); ln_free(b, 4);
    XLOPER12 c[8] = {0}; range(c, 0, ln_samples, LN_FRAMES); scalar(c, 1, 0.5);
    bad += !ln_ok(rm_acoustics_calibration_factor(ln_samples, LN_FRAMES, 0.5, &want, NULL));
    bad += ln_same(invoke(module, "calibration_factor", c), &want, 1, "calibration_factor");
    scalar(c, 1, -1); bad += ln_bad(invoke(module, "calibration_factor", c), "calibration_factor"); ln_free(c, 1);
    return bad;
}
static int ln_programme(HMODULE module) {
    int bad = 0; XLOPER12 a[8] = {0}; size_t written = 0; size_t step = 0; double want = 0;
    bad += !ln_ok(rm_acoustics_segment_length(48000, &step, NULL));
    const size_t capacity = LN_FRAMES / step + 2; double weights[6] = {0}; size_t channels = 0;
    bad += !ln_ok(rm_acoustics_channel_weights(RM_ACOUSTICS_LAYOUT_STEREO, weights, 6, &channels, NULL));
    double cstate[8] = {0};
    bad += !ln_ok(rm_acoustics_segment_powers(ln_stereo, LN_STEREO, LN_FRAMES, 2, weights, channels, 48000, cstate, 2, ln_written, capacity, &written, NULL));
    static double joined[LN_SEGMENTS + 8]; memcpy(joined, ln_written, written * sizeof(double)); memcpy(joined + written, cstate, sizeof(cstate));
    const double zero[8] = {0}; range(a, 0, ln_stereo, LN_STEREO); scalar(a, 1, LN_FRAMES); scalar(a, 2, 2); range(a, 3, weights, channels); scalar(a, 4, 48000); range(a, 5, zero, 8);
    bad += ln_same(invoke(module, "segment_powers", a), joined, written + 8, "segment_powers");
    scalar(a, 2, 3); bad += ln_bad(invoke(module, "segment_powers", a), "segment_powers"); ln_free(a, 6);
    memset(a, 0, sizeof(a)); scalar(a, 0, RM_ACOUSTICS_LAYOUT_STEREO); range(a, 1, ln_stereo, LN_STEREO); scalar(a, 2, LN_FRAMES); scalar(a, 3, 48000);
    bad += !ln_ok(rm_acoustics_programme_loudness(RM_ACOUSTICS_LAYOUT_STEREO, ln_stereo, LN_STEREO, LN_FRAMES, 48000, ln_segments, capacity, &want, NULL));
    bad += ln_same(invoke(module, "programme_loudness", a), &want, 1, "programme_loudness");
    scalar(a, 0, RM_ACOUSTICS_LAYOUT_MONO); bad += ln_bad(invoke(module, "programme_loudness", a), "programme_loudness"); ln_free(a, 2);
    /* Series over the segment powers of the first call. */
    double out[LN_SEGMENTS] = {0}; size_t n = 0; XLOPER12 b[8] = {0}; range(b, 0, ln_written, written);
    bad += !ln_ok(rm_acoustics_integrated_loudness(ln_written, written, &want, NULL));
    bad += ln_same(invoke(module, "integrated_loudness", b), &want, 1, "integrated_loudness");
    bad += !ln_ok(rm_acoustics_momentary_loudness_series(ln_written, written, out, written, &n, NULL));
    bad += ln_same(invoke(module, "momentary_loudness_series", b), out, n, "momentary_loudness_series");
    bad += !ln_ok(rm_acoustics_short_term_loudness_series(ln_written, written, out, written, &n, NULL));
    bad += ln_same(invoke(module, "short_term_loudness_series", b), out, n, "short_term_loudness_series");
    scalar(b, 1, 3); bad += !ln_ok(rm_acoustics_windowed_loudness(ln_written, written, 3, out, written, &n, NULL));
    bad += ln_same(invoke(module, "windowed_loudness", b), out, n, "windowed_loudness");
    scalar(b, 1, 0); bad += ln_bad(invoke(module, "windowed_loudness", b), "windowed_loudness"); ln_free(b, 1);
    XLOPER12 c[8] = {0}; const double negative[2] = {-1, 1}; range(c, 0, negative, 2);
    bad += ln_bad(invoke(module, "integrated_loudness", c), "integrated_loudness"); ln_free(c, 1);
    return bad;
}
static int loudness_check(HMODULE module) {
    for (size_t i = 0; i < LN_FRAMES; ++i) {
        ln_samples[i] = 0.25 * sin(6.283185307179586 * 1000.0 * (double)i / 48000.0);
        ln_stereo[i] = ln_samples[i]; ln_stereo[LN_FRAMES + i] = 0.5 * ln_samples[i];
    }
    return ln_scalars(module) + ln_design(module) + ln_bank(module) + ln_recording(module) + ln_programme(module);
}
