#include <stdlib.h>
/* Fixture replay: Given native R rows, Then the loaded XLL preserves bits and errors. */
static const char *const replay_names[] = {
    "db_from_power_ratio", "db_from_amplitude_ratio", "power_ratio_from_db", "amplitude_ratio_from_db", "db_sum", "db_mean", "db_difference", "speed_of_sound_air", "air_density", "characteristic_impedance_air", "wavelength", "mass_law_normal", "mass_law_diffuse", "critical_frequency", "exact_centre_frequency", "band_edges", "band_index", "a_weighting", "c_weighting", "frequency_weighting", "equivalent_level", "exposure_level", "exposure_level_from_leq", "exceedance_level", "absorption_area", "mean_absorption_coefficient", "sabine_reverberation_time", "eyring_reverberation_time", "millington_reverberation_time", "schroeder_decay", "decay_time", "decay_time_between", "clarity", "definition", "centre_time", "molar_mass_humid_air", "heat_capacity_ratio_humid_air", "speed_of_sound_humid_air", "humid_air_density", "band_filter", "exponential_mean_squares", "max_time_weighted_level", "peak_level", "daily_exposure_level", "noise_dose", "allowed_duration", "dose_to_twa", "sabine_absorption_area", "eyring_mean_coefficient", "room_constant", "critical_distance", "direct_reverberant_level", "schroeder_frequency", "rectangular_mode_frequency", "mode_count", "modal_density", "mean_free_path", "fitzroy_reverberation_time", "weighting_filter", "sos_response_db", "sos_filter", "weighted_band_levels", "weighted_total_level",
 };
/* Exceptions: a C function that has no XLL export needs a reason here. The record function is listed with its reason. */
static const char *const not_offered[] = {
    /* level_sum_and_distance: It gives a record of several results; the single functions that it joins are in this language. */
    "level_sum_and_distance",
    /* The forms of this language come with its own task. */
    "speed_of_sound_air_ratio",
    "speed_of_sound_air_i64",
    "air_density_ratio",
    "air_density_i64",
    "molar_mass_humid_air_ratio",
    "molar_mass_humid_air_i64",
    "heat_capacity_ratio_humid_air_ratio",
    "heat_capacity_ratio_humid_air_i64",
    "speed_of_sound_humid_air_ratio",
    "speed_of_sound_humid_air_i64",
    "humid_air_density_ratio",
    "humid_air_density_i64",
    "characteristic_impedance_air_ratio",
    "characteristic_impedance_air_i64",
    "wavelength_ratio",
    "wavelength_i64",
    "band_index_ratio",
    "band_index_i64",
    "db_from_power_ratio_ratio",
    "db_from_power_ratio_i64",
    "db_from_amplitude_ratio_ratio",
    "db_from_amplitude_ratio_i64",
    "power_ratio_from_db_ratio",
    "power_ratio_from_db_i64",
    "amplitude_ratio_from_db_ratio",
    "amplitude_ratio_from_db_i64",
    "db_difference_ratio",
    "db_difference_i64",
    "exposure_level_from_leq_ratio",
    "exposure_level_from_leq_i64",
    "allowed_duration_ratio",
    "allowed_duration_i64",
    "dose_to_twa_ratio",
    "dose_to_twa_i64",
    "segment_length_ratio",
    "segment_length_i64",
    "loudness_from_power_ratio",
    "loudness_from_power_i64",
    "mass_law_normal_ratio",
    "mass_law_normal_i64",
    "mass_law_diffuse_ratio",
    "mass_law_diffuse_i64",
    "critical_frequency_ratio",
    "critical_frequency_i64",
    "highest_band_index_ratio",
    "highest_band_index_i64",
    "calibration_level_u_ratio",
    "calibration_level_u_i64",
    "sabine_reverberation_time_ratio",
    "sabine_reverberation_time_i64",
    "eyring_reverberation_time_ratio",
    "eyring_reverberation_time_i64",
    "sabine_absorption_area_ratio",
    "sabine_absorption_area_i64",
    "eyring_mean_coefficient_ratio",
    "eyring_mean_coefficient_i64",
    "room_constant_ratio",
    "room_constant_i64",
    "critical_distance_ratio",
    "critical_distance_i64",
    "direct_reverberant_level_ratio",
    "direct_reverberant_level_i64",
    "schroeder_frequency_ratio",
    "schroeder_frequency_i64",
    "mode_count_ratio",
    "mode_count_i64",
    "modal_density_ratio",
    "modal_density_i64",
    "mean_free_path_ratio",
    "mean_free_path_i64",
    "a_weighting_ratio",
    "a_weighting_i64",
    "c_weighting_ratio",
    "c_weighting_i64",
    "frequency_weighting_ratio",
    "frequency_weighting_i64"
};
static int in_list(const char *const *list, size_t count, const char *name) {
    for (size_t i = 0; i < count; ++i) { if (strcmp(name, list[i]) == 0) { return 1; } }
    return 0;
}
/* A header function is covered by a fixture name, an exception with a reason, or an XLL export. */
static int header_covered(HMODULE module, const char *name) {
    char export_name[160]; (void)snprintf(export_name, sizeof(export_name), "xll_%s", name);
    return in_list(replay_names, sizeof(replay_names) / sizeof(replay_names[0]), name) || in_list(not_offered, sizeof(not_offered) / sizeof(not_offered[0]), name) || GetProcAddress(module, export_name) != NULL;
}
static int replay_coverage(HMODULE module) {
    int missing = 0;
    for (size_t i = 0; i < sizeof(replay_names) / sizeof(replay_names[0]); ++i) {
        char name[128]; (void)snprintf(name, sizeof(name), "xll_%s", replay_names[i]);
        if (GetProcAddress(module, name) == NULL) { (void)fprintf(stderr, "missing C export UDF: rm_acoustics_%s\n", replay_names[i]); ++missing; }
    }
    FILE *header = fopen("capi/include/ricemath_acoustics.h", "r"); if (header == NULL) { return missing + 1; }
    char line[2048];
    while (fgets(line, sizeof(line), header) != NULL) {
        char name[128] = {0}; if (sscanf(line, "int32_t rm_acoustics_%127[^ (]", name) != 1 || strstr(name, "_f32") != NULL || strcmp(name, "error_kind") == 0) { continue; }
        const int found = header_covered(module, name);
        if (!found) { (void)fprintf(stderr, "missing C export row: rm_acoustics_%s\n", name); ++missing; }
    } (void)fclose(header);
    return missing;
}
#define S0_TYPES "QB$"
static XLOPER12 *call_S0(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn((a)[0].val.num); }
#define S1_TYPES "QQ$"
static XLOPER12 *call_S1(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(XLOPER12 *) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn(&(a)[0]); }
#define S2_TYPES "QBB$"
static XLOPER12 *call_S2(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double,double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num); }
#define S3_TYPES "QBBB$"
static XLOPER12 *call_S3(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double,double,double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num,(a)[2].val.num); }
#define S4_TYPES "QBBBB$"
static XLOPER12 *call_S4(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double,double,double,double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num,(a)[2].val.num,(a)[3].val.num); }
#define S5_TYPES "QBBBBB$"
static XLOPER12 *call_S5(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double,double,double,double,double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num,(a)[2].val.num,(a)[3].val.num,(a)[4].val.num); }
#define S6_TYPES "QBB$"
static XLOPER12 *call_S6(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double,double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num); }
#define S7_TYPES "QBB$"
static XLOPER12 *call_S7(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double,double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num); }
#define S8_TYPES "QBB$"
static XLOPER12 *call_S8(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double,double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num); }
#define S9_TYPES "QBB$"
static XLOPER12 *call_S9(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double,double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num); }
#define S10_TYPES "QQB$"
static XLOPER12 *call_S10(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(XLOPER12 *,double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn(&(a)[0],(a)[1].val.num); }
#define S11_TYPES "QQBB$"
static XLOPER12 *call_S11(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(XLOPER12 *,double,double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn(&(a)[0],(a)[1].val.num,(a)[2].val.num); }
#define S12_TYPES "QQQ$"
static XLOPER12 *call_S12(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(XLOPER12 *,XLOPER12 *) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn(&(a)[0],&(a)[1]); }
#define S13_TYPES "QBQQBB$"
static XLOPER12 *call_S13(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double,XLOPER12 *,XLOPER12 *,double,double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn((a)[0].val.num,&(a)[1],&(a)[2],(a)[3].val.num,(a)[4].val.num); }
#define S14_TYPES "QQQ$"
static XLOPER12 *call_S14(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(XLOPER12 *,XLOPER12 *) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn(&(a)[0],&(a)[1]); }
#define S15_TYPES "QQBBQ$"
static XLOPER12 *call_S15(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(XLOPER12 *,double,double,XLOPER12 *) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn(&(a)[0],(a)[1].val.num,(a)[2].val.num,&(a)[3]); }
#define S16_TYPES "QQBBBQ$"
static XLOPER12 *call_S16(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(XLOPER12 *,double,double,double,XLOPER12 *) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn(&(a)[0],(a)[1].val.num,(a)[2].val.num,(a)[3].val.num,&(a)[4]); }
#define S17_TYPES "QBBBBQ$"
static XLOPER12 *call_S17(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double,double,double,double,XLOPER12 *) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num,(a)[2].val.num,(a)[3].val.num,&(a)[4]); }
#define S18_TYPES "QQBBQ$"
static XLOPER12 *call_S18(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(XLOPER12 *,double,double,XLOPER12 *) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn(&(a)[0],(a)[1].val.num,(a)[2].val.num,&(a)[3]); }
#define S19_TYPES "QQBBB$"
static XLOPER12 *call_S19(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(XLOPER12 *,double,double,double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn(&(a)[0],(a)[1].val.num,(a)[2].val.num,(a)[3].val.num); }
#define S20_TYPES "QQQB$"
static XLOPER12 *call_S20(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(XLOPER12 *,XLOPER12 *,double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn(&(a)[0],&(a)[1],(a)[2].val.num); }
#define S21_TYPES "QQQBBBB$"
static XLOPER12 *call_S21(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(XLOPER12 *,XLOPER12 *,double,double,double,double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn(&(a)[0],&(a)[1],(a)[2].val.num,(a)[3].val.num,(a)[4].val.num,(a)[5].val.num); }
#define S22_TYPES "QQQB$"
static XLOPER12 *call_S22(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(XLOPER12 *,XLOPER12 *,double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn(&(a)[0],&(a)[1],(a)[2].val.num); }
#define S23_TYPES "QBQQB$"
static XLOPER12 *call_S23(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double,XLOPER12 *,XLOPER12 *,double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn((a)[0].val.num,&(a)[1],&(a)[2],(a)[3].val.num); }
#define S24_TYPES "QBBQ$"
static XLOPER12 *call_S24(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double,double,XLOPER12 *) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num,&(a)[2]); }
#define S25_TYPES "QQBB$"
static XLOPER12 *call_S25(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(XLOPER12 *,double,double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn(&(a)[0],(a)[1].val.num,(a)[2].val.num); }
#define S26_TYPES "QQQQQ$"
static XLOPER12 *call_S26(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(XLOPER12 *,XLOPER12 *,XLOPER12 *,XLOPER12 *) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn(&(a)[0],&(a)[1],&(a)[2],&(a)[3]); }
#define S27_TYPES "QBBBQQ$"
static XLOPER12 *call_S27(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double,double,double,XLOPER12 *,XLOPER12 *) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num,(a)[2].val.num,&(a)[3],&(a)[4]); }
#define S28_TYPES "QBBBQ$"
static XLOPER12 *call_S28(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double,double,double,XLOPER12 *) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num,(a)[2].val.num,&(a)[3]); }
#define U1_TYPES "QBB$"
static XLOPER12 *call_U1(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double,double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num); }
#define U2_TYPES "QBBBB$"
static XLOPER12 *call_U2(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double,double,double,double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num,(a)[2].val.num,(a)[3].val.num); }
#define U3_TYPES "QBBBBBB$"
static XLOPER12 *call_U3(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double,double,double,double,double,double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num,(a)[2].val.num,(a)[3].val.num,(a)[4].val.num,(a)[5].val.num); }
#define U4_TYPES "QBBBBBBBB$"
static XLOPER12 *call_U4(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double,double,double,double,double,double,double,double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num,(a)[2].val.num,(a)[3].val.num,(a)[4].val.num,(a)[5].val.num,(a)[6].val.num,(a)[7].val.num); }
#define U5_TYPES "QBBBBBBBBBB$"
static XLOPER12 *call_U5(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double,double,double,double,double,double,double,double,double,double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num,(a)[2].val.num,(a)[3].val.num,(a)[4].val.num,(a)[5].val.num,(a)[6].val.num,(a)[7].val.num,(a)[8].val.num,(a)[9].val.num); }
#define UW_TYPES "QBBB$"
static XLOPER12 *call_UW(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double,double,double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num,(a)[2].val.num); }
#define HA_TYPES "QBBBB$"
#define call_HA call_S4
#define HC_TYPES "QQBB$"
#define call_HC call_S25
#define HD_TYPES "QB$"
#define call_HD call_S0
#define HE_TYPES "QQ$"
#define call_HE call_S1
#define HF_TYPES "QQB$"
#define call_HF call_S10
#define HL_TYPES "QBB$"
#define call_HL call_S2
#define HB_TYPES "QBQQQBQ$"
static XLOPER12 *call_HB(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double,XLOPER12 *,XLOPER12 *,XLOPER12 *,double,XLOPER12 *) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn((a)[0].val.num,&(a)[1],&(a)[2],&(a)[3],(a)[4].val.num,&(a)[5]); }
#define HG_TYPES "QBQBB$"
static XLOPER12 *call_HG(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double,XLOPER12 *,double,double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn((a)[0].val.num,&(a)[1],(a)[2].val.num,(a)[3].val.num); }
#define HH_TYPES "QBQBBBB$"
static XLOPER12 *call_HH(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double,XLOPER12 *,double,double,double,double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn((a)[0].val.num,&(a)[1],(a)[2].val.num,(a)[3].val.num,(a)[4].val.num,(a)[5].val.num); }
#define HI_TYPES "QBQBBB$"
static XLOPER12 *call_HI(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double,XLOPER12 *,double,double,double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn((a)[0].val.num,&(a)[1],(a)[2].val.num,(a)[3].val.num,(a)[4].val.num); }
#define HJ_TYPES "QQBBQBQ$"
static XLOPER12 *call_HJ(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(XLOPER12 *,double,double,XLOPER12 *,double,XLOPER12 *) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn(&(a)[0],(a)[1].val.num,(a)[2].val.num,&(a)[3],(a)[4].val.num,&(a)[5]); }
#define HK_TYPES "QQQQBB$"
static XLOPER12 *call_HK(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(XLOPER12 *,XLOPER12 *,XLOPER12 *,double,double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn(&(a)[0],&(a)[1],&(a)[2],(a)[3].val.num,(a)[4].val.num); }
#define HM_TYPES "QBBBQBBB$"
static XLOPER12 *call_HM(FARPROC address, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double,double,double,XLOPER12 *,double,double,double) = NULL; memcpy((void *)&fn, (const void *)&address, sizeof(fn)); return fn((a)[0].val.num,(a)[1].val.num,(a)[2].val.num,&(a)[3],(a)[4].val.num,(a)[5].val.num,(a)[6].val.num); }
#define VT_TYPES "Q$"
static XLOPER12 *call_VT(FARPROC address, XLOPER12 *a) {
    XLOPER12 *(WINAPI *fn)(void) = NULL;
    (void)a;
    memcpy((void *)&fn, (const void *)&address, sizeof(fn));
    return fn();
}
static const struct { const char *name; XLOPER12 *(*call)(FARPROC, XLOPER12 *); } replay_calls[] = {
#define UDF(function, id, shape, help) {#function, call_##shape},
#include "udf_list.h"
#undef UDF
};
static XLOPER12 *invoke(HMODULE module, const char *name, XLOPER12 *a) {
    char export_name[128]; (void)snprintf(export_name, sizeof(export_name), "xll_%s", name);
    FARPROC address = GetProcAddress(module, export_name); if (address == NULL) { return NULL; }
    for (size_t i = 0; i < sizeof(replay_calls) / sizeof(replay_calls[0]); ++i) {
        if (strcmp(name, replay_calls[i].name) == 0) { return replay_calls[i].call(address, a); }
    } return NULL;
}
static uint64_t replay_bits(double x) { uint64_t b = 0; memcpy(&b, &x, sizeof(b)); return b; }
static size_t numbers(char *text, double *out) {
    size_t n = 0; if (strcmp(text, "-") == 0) { return 0; }
    char *next = NULL;
    for (const char *word = strtok_s(text, ",", &next); word != NULL; word = strtok_s(NULL, ",", &next)) {
        uint64_t b = strtoull(word, NULL, 16); memcpy(&out[n++], &b, sizeof(b));
    }
    return n;
}
static void scalar(XLOPER12 *a, size_t i, double x) { a[i].xltype = xltypeNum; a[i].val.num = x; }
static void range(XLOPER12 *a, size_t i, const double *x, size_t n) {
    a[i].xltype = xltypeMulti; a[i].val.array.rows = n == 4 ? 2 : 1; a[i].val.array.columns = n == 4 ? 2 : (int32_t)n;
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
    case 60: range(a, 0, x + 1, 6 * (size_t)x[0]); range(a, 1, NULL, 2 * state); for (size_t i = 0; i < 2 * state && i < 2 * (size_t)x[0]; ++i) { scalar(a[1].val.array.lparray, i, x[1 + 6 * (size_t)x[0] + i]); } range(a, 2, x + 1 + 8 * (size_t)x[0], n - 1 - 8 * (size_t)x[0]); range(a, 3, NULL, cap == SIZE_MAX ? n - 1 - 8 * (size_t)x[0] : cap); break;
    case 61: case 62: range(a, 3, x + 3, n - 3); if (id == 61) { range(a, 4, NULL, n - 3); } break;
    default: break;
    }
}
static int matches(const XLOPER12 *got, const double *want, size_t n, int status) {
    if (got == NULL) { return 0; }
    if (status != 0) { return got->xltype == xltypeErr && got->val.err == ((status & 255) == RM_ACOUSTICS_INVALID_INPUT || (status & 255) == RM_ACOUSTICS_NO_VALUE ? xlerrNum : xlerrValue); }
    if (got->xltype == xltypeNum) { return n == 1 && replay_bits(got->val.num) == replay_bits(want[0]); }
    if (got->xltype != xltypeMulti || got->val.array.rows != 1 || (size_t)got->val.array.columns != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (got->val.array.lparray[i].xltype != xltypeNum || replay_bits(got->val.array.lparray[i].val.num) != replay_bits(want[i])) { return 0; } }
    return 1;
}
static int valid_sos(HMODULE module) {
    const double sos[] = {1, 0, 0, 1, 0, 0}; const double input[] = {1, 2}; double state[2] = {0}; double out[2] = {0};
    if (rm_acoustics_sos_filter(sos, 1, state, 1, input, 2, out, 2, NULL) != 0) { return 0; }
    const double want[] = {out[0], out[1], state[0], state[1]}; XLOPER12 a[8] = {0};
    range(a, 0, sos, 6); range(a, 1, NULL, 2); range(a, 2, input, 2); range(a, 3, NULL, 2);
    int ok = matches(invoke(module, "sos_filter", a), want, 4, 0);
    for (size_t i = 0; i < 4; ++i) { free(a[i].val.array.lparray); } return ok;
}
/* Excel B arguments cannot preserve integer values beyond 2^53 exactly. */
static int oversized_integer(unsigned long id, const double *x, size_t n) {
    unsigned int mask = 0;
    switch (id) { case 14: case 15: mask = 3; break; case 16: case 19: case 58: mask = 1; break; case 30: mask = 2; break; case 39: case 61: case 62: mask = 7; break; case 53: mask = 112; break; default: break; }
    for (size_t i = 0; i < n && i < 8; ++i) { if ((mask & (1U << i)) != 0 && (x[i] > 9007199254740992.0 || x[i] < -9007199254740992.0)) { return 1; } } return 0;
}
static int replay_row(HMODULE module, char **fields, size_t nf, unsigned long id, double *x, double *want, unsigned int *valid, int previous) {
    int different = 0; char *cursor = NULL;
        size_t n = numbers(fields[4], x); size_t nw = numbers(fields[5], want); int status = (int)strtol(fields[6], NULL, 10);
        if (oversized_integer(id, x, n)) { return -1; }
        size_t cap = SIZE_MAX; size_t state = id == 60 ? (size_t)x[0] : 3; if (nf == 9 && fields[8][0] != '\n' && fields[8][0] != '\0') { cap = (size_t)strtoull(fields[8], &cursor, 10); if (*cursor == ',') { state = (size_t)strtoull(cursor + 1, NULL, 10); } }
        XLOPER12 a[8] = {0}; arguments((unsigned int)id, a, x, n, cap, state);
        const XLOPER12 *got = invoke(module, replay_names[id], a);
        if (!matches(got, want, nw, status)) { if (previous < 10) { (void)fprintf(stderr, "%s %s: status %d, result type %u\n", fields[3], replay_names[id], status, got == NULL ? 0U : got->xltype); } different = 1; }
        else if (status == 0) { valid[id] += 1; }
        for (size_t i = 0; i < 8; ++i) { if (a[i].xltype == xltypeMulti) { free(a[i].val.array.lparray); } }
    return different;
}
/* Given SOS sections and optional capacities, When replayed, Then output and state match C. */
static int sos_capacity_contract(HMODULE module) {
    int differences = 0;
    for (size_t trial = 0; trial < 6; ++trial) {
        const size_t sections = trial < 3 ? trial + 1 : 1;
        size_t state_rows = sections;
        if (trial == 3) { state_rows = 0; }
        if (trial == 4) { state_rows = 4; }
        const size_t output_count = trial == 5 ? 1 : 2;
        double sos[18] = {0}; double state[8] = {0}; double out[2] = {0};
        const double input[] = {1, 2}; double x[27] = {0}; double want[10] = {0};
        for (size_t i = 0; i < sections; ++i) { sos[6 * i] = 1; sos[6 * i + 3] = 1; state[2 * i] = (double)(i + 1); }
        x[0] = (double)sections;
        memcpy(x + 1, sos, 6 * sections * sizeof(double));
        memcpy(x + 1 + 6 * sections, state, 2 * sections * sizeof(double));
        memcpy(x + 1 + 8 * sections, input, sizeof(input));
        const int status = rm_acoustics_sos_filter(sos, sections, state, state_rows, input, 2, out, output_count, NULL);
        memcpy(want, out, sizeof(out)); memcpy(want + 2, state, 2 * state_rows * sizeof(double));
        char encoded_x[27 * 17 + 1] = {0}; char encoded_want[10 * 17 + 1] = {0};
        const size_t count = 3 + 8 * sections;
        for (size_t i = 0; i < count; ++i) { (void)snprintf(encoded_x + 17 * i, 18, "%016llx,", (unsigned long long)replay_bits(x[i])); }
        for (size_t i = 0; i < 2 + 2 * state_rows; ++i) { (void)snprintf(encoded_want + 17 * i, 18, "%016llx,", (unsigned long long)replay_bits(want[i])); }
        char encoded_status[16]; char capacities[32];
        (void)snprintf(encoded_status, sizeof(encoded_status), "%d", status);
        (void)snprintf(capacities, sizeof(capacities), "%llu,%llu", (unsigned long long)output_count, (unsigned long long)state_rows);
        char *fields[] = {"R", "f64", "60", "sos_capacity_contract", encoded_x, encoded_want, encoded_status, "-", capacities};
        unsigned int valid[63] = {0};
        differences += replay_row(module, fields, trial < 3 ? 8 : 9, 60, x, want, valid, differences);
    }
    return differences;
}
static size_t fields_of(char *line, char **fields) {
    size_t nf = 1; fields[0] = line;
    for (char *cursor = line; *cursor != '\0' && nf < 9; ++cursor) { if (*cursor == '\t') { *cursor = '\0'; fields[nf++] = cursor + 1; } } return nf;
}
/* Withdrawn functions (docs/withdrawn.txt): the result file holds no rows for them. */
static int withdrawn(const char *name) {
    static const char *const closed[] = {"decay_time"};
    for (size_t i = 0; i < sizeof(closed) / sizeof(closed[0]); ++i) { if (strcmp(name, closed[i]) == 0) { return 1; } }
    return 0;
}
static int replay(HMODULE module, const char *path) {
    FILE *file = fopen(path, "r"); if (file == NULL) { (void)fprintf(stderr, "missing results file: %s\n", path); return 1; }
    char *line = malloc(16777216); double *x = malloc(8388608); double *want = malloc(8388608);
    if (line == NULL || x == NULL || want == NULL) { exit(1); }
    size_t total = 0; size_t count = 0; size_t skipped = 0; size_t end = SIZE_MAX; int differences = 0; unsigned int valid[63] = {0};
    valid[60] = (unsigned int)valid_sos(module);
    while (fgets(line, 16777216, file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { end = (size_t)strtoull(line + 4, NULL, 10); continue; }
        if (strncmp(line, "R\t", 2) != 0) { continue; }
        ++total; char *fields[9] = {0}; size_t nf = fields_of(line, fields);
        if (nf < 8) { ++differences; continue; }
        if (strcmp(fields[1], "f64") != 0) { ++skipped; continue; }
        unsigned long id = strtoul(fields[2], NULL, 10); if (id >= 63) { ++skipped; continue; }
        int difference = replay_row(module, fields, nf, id, x, want, valid, differences);
        if (difference < 0) { ++skipped; continue; } differences += difference; ++count;
    }
    for (size_t i = 0; i < 63; ++i) { if (valid[i] == 0 && !withdrawn(replay_names[i])) { (void)fprintf(stderr, "no valid replay: %s\n", replay_names[i]); ++differences; } }
    differences += (end != total); differences += (ferror(file) != 0);
    (void)fclose(file); free(line); free(x); free(want);
    (void)printf("XLL replay: %llu rows, %llu skipped (f32/unregistered/integer >2^53), %d differences\n", (unsigned long long)count, (unsigned long long)skipped, differences); return differences;
}
