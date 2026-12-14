#include <stdlib.h>
#include <inttypes.h>
/* Fixture replay: Given native R rows, Then the loaded XLL preserves bits and errors. */
static const char *const replay_names[] = {
    "db_from_power_ratio", "db_from_amplitude_ratio", "power_ratio_from_db", "amplitude_ratio_from_db", "db_sum", "db_mean", "db_difference", "speed_of_sound_air", "air_density", "characteristic_impedance_air", "wavelength", "mass_law_normal", "mass_law_diffuse", "critical_frequency", "exact_centre_frequency", "band_edges", "band_index", "a_weighting", "c_weighting", "frequency_weighting", "equivalent_level", "exposure_level", "exposure_level_from_leq", "exceedance_level", "absorption_area", "mean_absorption_coefficient", "sabine_reverberation_time", "eyring_reverberation_time", "millington_reverberation_time", "schroeder_decay", "decay_time", "decay_time_between", "clarity", "definition", "centre_time", "molar_mass_humid_air", "heat_capacity_ratio_humid_air", "speed_of_sound_humid_air", "humid_air_density", "band_filter", "exponential_mean_squares", "max_time_weighted_level", "peak_level", "daily_exposure_level", "noise_dose", "allowed_duration", "dose_to_twa", "sabine_absorption_area", "eyring_mean_coefficient", "room_constant", "critical_distance", "direct_reverberant_level", "schroeder_frequency", "rectangular_mode_frequency", "mode_count", "modal_density", "mean_free_path", "fitzroy_reverberation_time", "weighting_filter", "sos_response_db", "sos_filter", "weighted_band_levels", "weighted_total_level",
 };
static int replay_coverage(HMODULE module) {
    int missing = 0;
    for (size_t i = 0; i < sizeof(replay_names) / sizeof(replay_names[0]); ++i) {
        char name[128]; (void)snprintf(name, sizeof(name), "xll_%s", replay_names[i]);
        if (GetProcAddress(module, name) == NULL) { (void)fprintf(stderr, "missing C export UDF: rm_acoustics_%s\n", replay_names[i]); ++missing; }
    }
    return missing;
}
#define S0_TYPES "QB$"
#define S0(address, a) do { XLOPER12 *(WINAPI *fn)(double) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn((a)[0].val.num); } while (0)
#define S1_TYPES "QQ$"
#define S1(address, a) do { XLOPER12 *(WINAPI *fn)(XLOPER12 *) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn(&(a)[0]); } while (0)
#define S2_TYPES "QBB$"
#define S2(address, a) do { XLOPER12 *(WINAPI *fn)(double,double) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num); } while (0)
#define S3_TYPES "QBBB$"
#define S3(address, a) do { XLOPER12 *(WINAPI *fn)(double,double,double) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num,(a)[2].val.num); } while (0)
#define S4_TYPES "QBBBB$"
#define S4(address, a) do { XLOPER12 *(WINAPI *fn)(double,double,double,double) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num,(a)[2].val.num,(a)[3].val.num); } while (0)
#define S5_TYPES "QBBBBB$"
#define S5(address, a) do { XLOPER12 *(WINAPI *fn)(double,double,double,double,double) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num,(a)[2].val.num,(a)[3].val.num,(a)[4].val.num); } while (0)
#define S6_TYPES "QBB$"
#define S6(address, a) do { XLOPER12 *(WINAPI *fn)(double,double) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num); } while (0)
#define S7_TYPES "QBB$"
#define S7(address, a) do { XLOPER12 *(WINAPI *fn)(double,double) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num); } while (0)
#define S8_TYPES "QBB$"
#define S8(address, a) do { XLOPER12 *(WINAPI *fn)(double,double) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num); } while (0)
#define S9_TYPES "QBB$"
#define S9(address, a) do { XLOPER12 *(WINAPI *fn)(double,double) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num); } while (0)
#define S10_TYPES "QQB$"
#define S10(address, a) do { XLOPER12 *(WINAPI *fn)(XLOPER12 *,double) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn(&(a)[0],(a)[1].val.num); } while (0)
#define S11_TYPES "QQBB$"
#define S11(address, a) do { XLOPER12 *(WINAPI *fn)(XLOPER12 *,double,double) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn(&(a)[0],(a)[1].val.num,(a)[2].val.num); } while (0)
#define S12_TYPES "QQQ$"
#define S12(address, a) do { XLOPER12 *(WINAPI *fn)(XLOPER12 *,XLOPER12 *) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn(&(a)[0],&(a)[1]); } while (0)
#define S13_TYPES "QBQQBB$"
#define S13(address, a) do { XLOPER12 *(WINAPI *fn)(double,XLOPER12 *,XLOPER12 *,double,double) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn((a)[0].val.num,&(a)[1],&(a)[2],(a)[3].val.num,(a)[4].val.num); } while (0)
#define S14_TYPES "QQQ$"
#define S14(address, a) do { XLOPER12 *(WINAPI *fn)(XLOPER12 *,XLOPER12 *) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn(&(a)[0],&(a)[1]); } while (0)
#define S15_TYPES "QQBBQ$"
#define S15(address, a) do { XLOPER12 *(WINAPI *fn)(XLOPER12 *,double,double,XLOPER12 *) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn(&(a)[0],(a)[1].val.num,(a)[2].val.num,&(a)[3]); } while (0)
#define S16_TYPES "QQBBBQ$"
#define S16(address, a) do { XLOPER12 *(WINAPI *fn)(XLOPER12 *,double,double,double,XLOPER12 *) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn(&(a)[0],(a)[1].val.num,(a)[2].val.num,(a)[3].val.num,&(a)[4]); } while (0)
#define S17_TYPES "QBBBBQ$"
#define S17(address, a) do { XLOPER12 *(WINAPI *fn)(double,double,double,double,XLOPER12 *) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num,(a)[2].val.num,(a)[3].val.num,&(a)[4]); } while (0)
#define S18_TYPES "QQBBQ$"
#define S18(address, a) do { XLOPER12 *(WINAPI *fn)(XLOPER12 *,double,double,XLOPER12 *) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn(&(a)[0],(a)[1].val.num,(a)[2].val.num,&(a)[3]); } while (0)
#define S19_TYPES "QQBBB$"
#define S19(address, a) do { XLOPER12 *(WINAPI *fn)(XLOPER12 *,double,double,double) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn(&(a)[0],(a)[1].val.num,(a)[2].val.num,(a)[3].val.num); } while (0)
#define S20_TYPES "QQQB$"
#define S20(address, a) do { XLOPER12 *(WINAPI *fn)(XLOPER12 *,XLOPER12 *,double) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn(&(a)[0],&(a)[1],(a)[2].val.num); } while (0)
#define S21_TYPES "QQQBBBB$"
#define S21(address, a) do { XLOPER12 *(WINAPI *fn)(XLOPER12 *,XLOPER12 *,double,double,double,double) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn(&(a)[0],&(a)[1],(a)[2].val.num,(a)[3].val.num,(a)[4].val.num,(a)[5].val.num); } while (0)
#define S22_TYPES "QQQB$"
#define S22(address, a) do { XLOPER12 *(WINAPI *fn)(XLOPER12 *,XLOPER12 *,double) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn(&(a)[0],&(a)[1],(a)[2].val.num); } while (0)
#define S23_TYPES "QBQQB$"
#define S23(address, a) do { XLOPER12 *(WINAPI *fn)(double,XLOPER12 *,XLOPER12 *,double) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn((a)[0].val.num,&(a)[1],&(a)[2],(a)[3].val.num); } while (0)
#define S24_TYPES "QBBQ$"
#define S24(address, a) do { XLOPER12 *(WINAPI *fn)(double,double,XLOPER12 *) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num,&(a)[2]); } while (0)
#define S25_TYPES "QQBB$"
#define S25(address, a) do { XLOPER12 *(WINAPI *fn)(XLOPER12 *,double,double) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn(&(a)[0],(a)[1].val.num,(a)[2].val.num); } while (0)
#define S26_TYPES "QQQQQ$"
#define S26(address, a) do { XLOPER12 *(WINAPI *fn)(XLOPER12 *,XLOPER12 *,XLOPER12 *,XLOPER12 *) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn(&(a)[0],&(a)[1],&(a)[2],&(a)[3]); } while (0)
#define S27_TYPES "QBBBQQ$"
#define S27(address, a) do { XLOPER12 *(WINAPI *fn)(double,double,double,XLOPER12 *,XLOPER12 *) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num,(a)[2].val.num,&(a)[3],&(a)[4]); } while (0)
#define S28_TYPES "QBBBQ$"
#define S28(address, a) do { XLOPER12 *(WINAPI *fn)(double,double,double,XLOPER12 *) = NULL; memcpy(&fn, &(address), sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num,(a)[2].val.num,&(a)[3]); } while (0)
static XLOPER12 *invoke(HMODULE module, const char *name, XLOPER12 *a) {
    char export_name[128]; (void)snprintf(export_name, sizeof(export_name), "xll_%s", name);
    FARPROC address = GetProcAddress(module, export_name); if (address == NULL) { return NULL; }
#define UDF(function, id, shape, help) if (strcmp(name, #function) == 0) { shape(address, a); }
#include "udf_list.h"
#undef UDF
    return NULL;
}
static uint64_t replay_bits(double x) { uint64_t b = 0; memcpy(&b, &x, sizeof(b)); return b; }
static size_t numbers(char *text, double *out) {
    size_t n = 0; if (strcmp(text, "-") == 0) { return 0; }
    char *next = NULL;
    for (char *word = strtok_s(text, ",", &next); word != NULL; word = strtok_s(NULL, ",", &next)) {
        uint64_t b = strtoull(word, NULL, 16); memcpy(&out[n++], &b, sizeof(b));
    }
    return n;
}
static void scalar(XLOPER12 *a, size_t i, double x) { a[i].xltype = xltypeNum; a[i].val.num = x; }
static void range(XLOPER12 *a, size_t i, const double *x, size_t n) {
    a[i].xltype = xltypeMulti; a[i].val.array.rows = 1; a[i].val.array.columns = (int32_t)n;
    a[i].val.array.lparray = calloc(n + 1, sizeof(XLOPER12));
    if (a[i].val.array.lparray == NULL) { exit(1); }
    for (size_t j = 0; j < n; ++j) { scalar(a[i].val.array.lparray, j, x == NULL ? 0 : x[j]); }
}
static void arguments(unsigned int id, XLOPER12 *a, const double *x, size_t n, size_t cap, size_t state) {
    for (size_t i = 0; i < n && i < 8; ++i) { scalar(a, i, x[i]); }
    switch (id) {
    case 4: case 5: range(a, 0, x, n); break;
    case 20: case 23: case 34: case 42: range(a, 0, x + 1, n - 1); scalar(a, 1, x[0]); break;
    case 21: case 32: case 33: range(a, 0, x + 2, n - 2); scalar(a, 1, x[0]); scalar(a, 2, x[1]); break;
    case 24: case 25: range(a, 0, x + 1, (size_t)x[0]); range(a, 1, x + 1 + (size_t)x[0], n - 1 - (size_t)x[0]); break;
    case 28: range(a, 1, x + 4, (size_t)x[3]); range(a, 2, x + 4 + (size_t)x[3], n - 4 - (size_t)x[3]); scalar(a, 3, x[1]); scalar(a, 4, x[2]); break;
    case 29: range(a, 0, x, n); range(a, 1, NULL, cap == SIZE_MAX ? n : cap); break;
    case 30: range(a, 0, x + 2, n - 2); scalar(a, 1, x[0]); scalar(a, 2, x[1]); range(a, 3, NULL, n - 2); break;
    case 31: range(a, 0, x + 3, n - 3); scalar(a, 1, x[0]); scalar(a, 2, x[1]); scalar(a, 3, x[2]); range(a, 4, NULL, n - 3); break;
    case 39: range(a, 4, NULL, 6 * (cap == SIZE_MAX ? 4 : cap)); break;
    case 40: range(a, 0, x + 2, n - 2); scalar(a, 1, x[0]); scalar(a, 2, x[1]); range(a, 3, NULL, cap == SIZE_MAX ? n - 2 : cap); break;
    case 41: range(a, 0, x + 3, n - 3); scalar(a, 1, x[0]); scalar(a, 2, x[1]); scalar(a, 3, x[2]); break;
    case 43: range(a, 0, x + 2, (size_t)x[1]); range(a, 1, x + 2 + (size_t)x[1], n - 2 - (size_t)x[1]); scalar(a, 2, x[0]); break;
    case 44: range(a, 0, x + 5, (size_t)x[4]); range(a, 1, x + 5 + (size_t)x[4], n - 5 - (size_t)x[4]); for (size_t i = 0; i < 4; ++i) { scalar(a, i + 2, x[i]); } break;
    case 53: range(a, 0, x + 1, 3); range(a, 1, x + 4, 3); scalar(a, 2, x[0]); break;
    case 57: range(a, 1, x + 2, 3); range(a, 2, x + 5, 3); scalar(a, 3, x[1]); break;
    case 58: range(a, 2, NULL, 6 * (cap == SIZE_MAX ? 3 : cap)); break;
    case 59: range(a, 0, x + 2, n - 2); scalar(a, 1, x[0]); scalar(a, 2, x[1]); break;
    case 60: range(a, 0, x + 1, 6 * (size_t)x[0]); range(a, 1, x + 1 + 6 * (size_t)x[0], 2 * state); range(a, 2, x + 1 + 8 * (size_t)x[0], n - 1 - 8 * (size_t)x[0]); range(a, 3, NULL, cap == SIZE_MAX ? n - 1 - 8 * (size_t)x[0] : cap); break;
    case 61: case 62: range(a, 3, x + 3, n - 3); if (id == 61) { range(a, 4, NULL, n - 3); } break;
    default: break;
    }
}
static int matches(const XLOPER12 *got, const double *want, size_t n, int status) {
    if (got == NULL) { return 0; }
    if (status != 0) { return got->xltype == xltypeErr && got->val.err == ((status & 255) <= 2 ? xlerrNum : xlerrValue); }
    if (got->xltype == xltypeNum) { return n == 1 && replay_bits(got->val.num) == replay_bits(want[0]); }
    if (got->xltype != xltypeMulti || got->val.array.rows != 1 || (size_t)got->val.array.columns != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (got->val.array.lparray[i].xltype != xltypeNum || replay_bits(got->val.array.lparray[i].val.num) != replay_bits(want[i])) { return 0; } }
    return 1;
}
static int valid_sos(HMODULE module) {
    const double sos[] = {1, 0, 0, 1, 0, 0}, input[] = {1, 2}; double state[2] = {0}, out[2] = {0};
    if (rm_acoustics_sos_filter(sos, 1, state, 1, input, 2, out, 2, NULL) != 0) { return 0; }
    double want[] = {out[0], out[1], state[0], state[1]}; XLOPER12 a[8] = {0};
    range(a, 0, sos, 6); range(a, 1, NULL, 2); range(a, 2, input, 2); range(a, 3, NULL, 2);
    int ok = matches(invoke(module, "sos_filter", a), want, 4, 0);
    for (size_t i = 0; i < 4; ++i) { free(a[i].val.array.lparray); } return ok;
}
static int replay(HMODULE module, const char *path) {
    FILE *file = fopen(path, "r"); if (file == NULL) { (void)fprintf(stderr, "missing results file: %s\n", path); return 1; }
    char *line = malloc(16777216); double *x = malloc(8388608); double *want = malloc(8388608);
    if (line == NULL || x == NULL || want == NULL) { exit(1); }
    size_t total = 0, count = 0, skipped = 0, end = SIZE_MAX; int differences = 0; unsigned int valid[63] = {0};
    valid[60] = (unsigned int)valid_sos(module);
    while (fgets(line, 16777216, file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { end = (size_t)strtoull(line + 4, NULL, 10); continue; }
        if (strncmp(line, "R\t", 2) != 0) { continue; }
        ++total; char *fields[9] = {0}; size_t nf = 0; char *cursor = line; fields[nf++] = cursor;
        while (*cursor != '\0' && nf < 9) { if (*cursor == '\t') { *cursor = '\0'; fields[nf++] = cursor + 1; } ++cursor; }
        if (nf < 8) { ++differences; continue; }
        if (strcmp(fields[1], "f64") != 0) { ++skipped; continue; }
        unsigned long id = strtoul(fields[2], NULL, 10); if (id >= 63) { ++skipped; continue; }
        size_t n = numbers(fields[4], x), nw = numbers(fields[5], want); int status = atoi(fields[6]);
        size_t cap = SIZE_MAX, state = 3; if (nf == 9 && fields[8][0] != '\n' && fields[8][0] != '\0') { cap = (size_t)strtoull(fields[8], &cursor, 10); if (*cursor == ',') { state = (size_t)strtoull(cursor + 1, NULL, 10); } }
        XLOPER12 a[8] = {0}; arguments((unsigned int)id, a, x, n, cap, state);
        XLOPER12 *got = invoke(module, replay_names[id], a); ++count;
        if (!matches(got, want, nw, status)) { if (differences < 10) { (void)fprintf(stderr, "%s %s: status %d, result type %u\n", fields[3], replay_names[id], status, got == NULL ? 0 : got->xltype); } ++differences; }
        else if (status == 0) { ++valid[id]; }
        for (size_t i = 0; i < 8; ++i) { if (a[i].xltype == xltypeMulti) { free(a[i].val.array.lparray); } }
    }
    for (size_t i = 0; i < 63; ++i) { if (valid[i] == 0) { (void)fprintf(stderr, "no valid replay: %s\n", replay_names[i]); ++differences; } }
    if (end != total || ferror(file) != 0) { ++differences; }
    (void)fclose(file); free(line); free(x); free(want);
    (void)printf("XLL replay: %llu rows, %llu skipped (f32/unregistered), %d differences\n", (unsigned long long)count, (unsigned long long)skipped, differences); return differences;
}
