/* C99 smoke test of the static library: layouts, values and full error codes. */
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "ricemath_acoustics.h"

#define N 128
#define MARK 12345

static int failures;
static int checks;

static void check(int ok, const char *name, int line)
{
    checks++;
    if (!ok) {
        failures++;
        printf("FAILED line %d: %s\n", line, name);
    }
}

#define CHECK(c) check((c) != 0, #c, __LINE__)
static void good(int32_t code, double value, const char *name, int line)
{
    check(code == 0, name, line);
    check(isfinite(value) != 0, name, line);
}

/* A call with code 0 and a finite value in o. */
#define GOOD(call) (void)(o = 0, code = (call), good(code, (double)o, #call, __LINE__))
/* Names of the two types: rm_acoustics_<name><S>. */
#define FN(n, S) rm_acoustics_##n##S

static int32_t at(int32_t kind, int32_t position)
{
    return kind + 256 * (position + 1);
}

/* A decaying impulse of N samples. */
#define FILL(T) \
    for (i = 0; i < N; i++) { \
        imp[i] = (T)exp(-0.1 * (double)i); \
        scr[i] = 0; \
    }

/* The macros write the checks of both types: T is the C type, S the symbol suffix. */
#define CALLS(TN, S, T) \
static void calls##TN(void) \
{ \
    T o = 0; \
    T imp[N]; \
    T scr[N]; \
    const T lv[3] = {(T)20, (T)80, (T)40}; \
    const T pr[3] = {(T)1, (T)2, (T)3}; \
    const T ar[2] = {(T)10, (T)20}; \
    const T co[2] = {(T)0.1, (T)0.2}; \
    int32_t code; \
    rm_acoustics_band##S band; \
    size_t i; \
    size_t sections = 0; \
    T sos[18]; \
    T state[6] = {0}; \
    const uint32_t orders[3] = {1, 0, 0}; \
    const T lengths[3] = {(T)5, (T)4, (T)3}; \
    const T axis_co[3] = {(T)0.2, (T)0.3, (T)0.4}; \
    FILL(T) \
    GOOD(FN(sabine_absorption_area, S)((T)100, (T)1, (T)343, (T)0, &o, NULL)); \
    GOOD(FN(eyring_mean_coefficient, S)((T)100, (T)200, (T)1, (T)343, (T)0, &o, NULL)); \
    GOOD(FN(room_constant, S)((T)20, (T)0.2, &o, NULL)); \
    GOOD(FN(critical_distance, S)((T)2, (T)40, &o, NULL)); \
    GOOD(FN(direct_reverberant_level, S)((T)80, (T)2, (T)3, (T)40, &o, NULL)); \
    GOOD(FN(schroeder_frequency, S)((T)1, (T)100, (T)343, &o, NULL)); \
    GOOD(FN(rectangular_mode_frequency, S)(lengths, 3, orders, 3, (T)343, &o, NULL)); \
    GOOD(FN(mode_count, S)((T)100, (T)200, (T)40, (T)1000, (T)343, &o, NULL)); \
    GOOD(FN(modal_density, S)((T)100, (T)200, (T)40, (T)1000, (T)343, &o, NULL)); \
    GOOD(FN(mean_free_path, S)((T)100, (T)200, &o, NULL)); \
    GOOD(FN(fitzroy_reverberation_time, S)((T)100, lengths, 3, axis_co, 3, (T)343, &o, NULL)); \
    GOOD(FN(weighting_filter, S)(RM_ACOUSTICS_WEIGHTING_A, (T)48000, sos, 3, &sections, NULL)); \
    GOOD(FN(sos_response_db, S)(sos, sections, (T)1000, (T)48000, &o, NULL)); \
    GOOD(FN(sos_filter, S)(sos, sections, state, 3, pr, 3, scr, N, NULL)); \
    GOOD(FN(weighted_band_levels, S)(RM_ACOUSTICS_WEIGHTING_A, 3, 0, lv, 3, scr, N, NULL)); \
    GOOD(FN(weighted_total_level, S)(RM_ACOUSTICS_WEIGHTING_A, 3, 0, lv, 3, &o, NULL)); \
    GOOD(FN(molar_mass_humid_air, S)((T)0.01, &o, NULL)); \
    GOOD(FN(heat_capacity_ratio_humid_air, S)((T)0.01, &o, NULL)); \
    GOOD(FN(speed_of_sound_humid_air, S)((T)293, (T)0.01, &o, NULL)); \
    GOOD(FN(humid_air_density, S)((T)293, (T)101325, (T)0.01, &o, NULL)); \
    GOOD(FN(band_filter, S)(3, 0, 2, (T)48000, sos, 2, &sections, NULL)); \
    GOOD(FN(exponential_mean_squares, S)(pr, 3, (T)1000, (T)0.125, scr, N, NULL)); \
    GOOD(FN(max_time_weighted_level, S)(pr, 3, (T)1000, (T)0.125, (T)1, &o, NULL)); \
    GOOD(FN(peak_level, S)(pr, 3, (T)1, &o, NULL)); \
    GOOD(FN(daily_exposure_level, S)(lv, 3, pr, 3, (T)8, &o, NULL)); \
    GOOD(FN(noise_dose, S)(lv, 3, pr, 3, (T)85, (T)8, (T)3, (T)0, &o, NULL)); \
    GOOD(FN(allowed_duration, S)((T)88, (T)85, (T)8, (T)3, &o, NULL)); \
    GOOD(FN(dose_to_twa, S)((T)100, (T)85, (T)3, &o, NULL)); \
    GOOD(FN(db_from_power_ratio, S)((T)100, &o, NULL)); \
    GOOD(FN(db_from_amplitude_ratio, S)((T)100, &o, NULL)); \
    GOOD(FN(power_ratio_from_db, S)((T)20, &o, NULL)); \
    GOOD(FN(amplitude_ratio_from_db, S)((T)20, &o, NULL)); \
    GOOD(FN(db_sum, S)(lv, 3, &o, NULL)); \
    GOOD(FN(db_mean, S)(lv, 3, &o, NULL)); \
    GOOD(FN(db_difference, S)((T)70, (T)60, &o, NULL)); \
    GOOD(FN(speed_of_sound_air, S)((T)293.15, &o, NULL)); \
    GOOD(FN(air_density, S)((T)293.15, (T)101325, &o, NULL)); \
    GOOD(FN(characteristic_impedance_air, S)((T)293.15, (T)101325, &o, NULL)); \
    GOOD(FN(wavelength, S)((T)343, (T)1000, &o, NULL)); \
    GOOD(FN(mass_law_normal, S)((T)10, (T)1000, (T)413, &o, NULL)); \
    GOOD(FN(mass_law_diffuse, S)((T)10, (T)1000, (T)413, (T)1.3, &o, NULL)); \
    GOOD(FN(critical_frequency, S)((T)343, (T)0.01, (T)7e10, (T)2700, (T)0.3, &o, NULL)); \
    GOOD(FN(a_weighting, S)((T)100, &o, NULL)); \
    GOOD(FN(c_weighting, S)((T)100, &o, NULL)); \
    GOOD(FN(frequency_weighting, S)(RM_ACOUSTICS_WEIGHTING_A, (T)100, &o, NULL)); \
    GOOD(FN(equivalent_level, S)(pr, 3, (T)2e-5, &o, NULL)); \
    GOOD(FN(exposure_level, S)(pr, 3, (T)1000, (T)2e-5, &o, NULL)); \
    GOOD(FN(exposure_level_from_leq, S)((T)60, (T)10, &o, NULL)); \
    GOOD(FN(absorption_area, S)(ar, 2, co, 2, &o, NULL)); \
    GOOD(FN(mean_absorption_coefficient, S)(ar, 2, co, 2, &o, NULL)); \
    GOOD(FN(sabine_reverberation_time, S)((T)100, (T)20, (T)343, (T)0, &o, NULL)); \
    GOOD(FN(eyring_reverberation_time, S)((T)100, (T)120, (T)0.2, (T)343, (T)0, &o, NULL)); \
    GOOD(FN(millington_reverberation_time, S)((T)100, ar, 2, co, 2, (T)343, (T)0, &o, NULL)); \
    GOOD(FN(decay_time, S)(imp, N, (T)1000, RM_ACOUSTICS_DECAY_RANGE_T20, scr, N, &o, NULL)); \
    GOOD(FN(decay_time, S)(imp, N, (T)1000, RM_ACOUSTICS_DECAY_RANGE_T30, scr, N, &o, NULL)); \
    GOOD(FN(decay_time, S)(imp, N, (T)1000, RM_ACOUSTICS_DECAY_RANGE_EARLY_DECAY, scr, N, &o, NULL)); \
    GOOD(FN(decay_time_between, S)(imp, N, (T)1000, (T)-5, (T)-15, scr, N, &o, NULL)); \
    GOOD(FN(band_edges, S)(3, 0, &band, NULL)); \
    GOOD(FN(exact_centre_frequency, S)(3, 4, &o, NULL)); \
    GOOD(FN(schroeder_decay, S)(imp, N, scr, N, NULL)); \
    check(band.lower < band.centre, "band order", __LINE__); \
    check(band.centre < band.upper, "band order", __LINE__); \
}

#define VALUES(TN, S, T) \
static void values##TN(void) \
{ \
    T o = 1; \
    T lv[3] = {(T)20, (T)80, (T)40}; \
    const T one[2] = {(T)1, (T)1}; \
    const T four[1] = {(T)4}; \
    T identity[6] = {(T)1, 0, 0, (T)1, 0, 0}; \
    T state[2] = {0, 0}; \
    const T areas[3] = {(T)1, (T)1, (T)1}; \
    size_t written = 9; \
    CHECK(FN(modal_density, S)((T)1, (T)1, (T)8, 0, (T)1, &o, NULL) == 0); \
    CHECK(o == (T)1); \
    CHECK(FN(modal_density, S)(0, (T)1, (T)8, 0, (T)1, &o, NULL) == 257); \
    CHECK(FN(mean_free_path, S)((T)1, (T)1, &o, NULL) == 0); \
    CHECK(o == (T)4); \
    CHECK(FN(mean_free_path, S)(0, (T)1, &o, NULL) == 257); \
    CHECK(FN(fitzroy_reverberation_time, S)((T)1, areas, 3, areas, 3, (T)343, &o, NULL) == 0); \
    CHECK(o == 0); \
    CHECK(FN(fitzroy_reverberation_time, S)((T)1, areas, 2, areas, 3, (T)343, &o, NULL) == 513); \
    CHECK(FN(weighting_filter, S)(RM_ACOUSTICS_WEIGHTING_Z, (T)48000, identity, 1, &written, NULL) == 0); \
    CHECK(written == 0 && identity[0] == (T)1); \
    CHECK(FN(weighting_filter, S)(3, (T)48000, identity, 1, &written, NULL) == 257); \
    CHECK(FN(sos_response_db, S)(identity, 1, (T)1000, (T)48000, &o, NULL) == 0); \
    CHECK(o == 0); \
    CHECK(FN(sos_response_db, S)(identity, 1, 0, (T)48000, &o, NULL) == 769); \
    CHECK(FN(sos_filter, S)(identity, 1, state, 1, four, 1, &o, 1, NULL) == 0); \
    CHECK(o == (T)4); \
    CHECK(FN(sos_filter, S)(identity, 1, state, 0, four, 1, &o, 1, NULL) == 769); \
    CHECK(FN(weighted_band_levels, S)(RM_ACOUSTICS_WEIGHTING_Z, 1, 0, four, 1, &o, 1, NULL) == 0); \
    CHECK(o == (T)4); \
    CHECK(FN(weighted_band_levels, S)(RM_ACOUSTICS_WEIGHTING_Z, 0, 0, four, 1, &o, 1, NULL) == 513); \
    CHECK(FN(weighted_total_level, S)(RM_ACOUSTICS_WEIGHTING_Z, 1, 0, four, 1, &o, NULL) == 0); \
    CHECK(o == (T)4); \
    CHECK(FN(weighted_total_level, S)(RM_ACOUSTICS_WEIGHTING_Z, 0, 0, four, 1, &o, NULL) == 513); \
    int32_t idx = 7; \
    CHECK(FN(exact_centre_frequency, S)(3, 0, &o, NULL) == 0); \
    CHECK(o == (T)1000); \
    CHECK(FN(band_index, S)(3, (T)1000, &idx, NULL) == 0); \
    CHECK(idx == 0); \
    CHECK(FN(frequency_weighting, S)(RM_ACOUSTICS_WEIGHTING_Z, (T)1000, &o, NULL) == 0); \
    CHECK(o == 0); \
    o = 9; \
    CHECK(FN(clarity, S)(one, 2, (T)1, (T)1, &o, NULL) == 0); \
    CHECK(o == 0); \
    CHECK(FN(definition, S)(one, 2, (T)1, (T)1, &o, NULL) == 0); \
    CHECK(o == (T)0.5); \
    CHECK(FN(centre_time, S)(one, 2, (T)1, &o, NULL) == 0); \
    CHECK(o == (T)0.5); \
    o = 9; \
    CHECK(FN(schroeder_decay, S)(four, 1, &o, 1, NULL) == 0); \
    CHECK(o == 0); \
    CHECK(FN(exceedance_level, S)(lv, 3, (T)50, &o, NULL) == 0); \
    CHECK(o == (T)40); \
    CHECK(lv[0] == (T)80); \
    CHECK(lv[1] == (T)40); \
    CHECK(lv[2] == (T)20); \
}

#define ERRORS(TN, S, T) \
static void errors##TN(void) \
{ \
    T o = (T)MARK; \
    T imp[N]; \
    T scr[N]; \
    const T lv[3] = {(T)20, (T)80, (T)40}; \
    size_t i; \
    FILL(T) \
    CHECK(FN(db_from_power_ratio, S)((T)-1, &o, NULL) == at(1, 0)); \
    CHECK(FN(db_from_power_ratio, S)((T)-1, &o, NULL) == 257); \
    CHECK(FN(frequency_weighting, S)(3, (T)1000, &o, NULL) == 257); \
    CHECK(FN(decay_time_between, S)(imp, 3, (T)1000, (T)-5, (T)-15, scr, 2, &o, NULL) == 1537); \
    CHECK(FN(db_sum, S)(NULL, 3, &o, NULL) == 259); \
    CHECK(FN(db_sum, S)(NULL, 3, &o, NULL) == at(3, 0)); \
    CHECK(FN(db_sum, S)(lv, 3, NULL, NULL) == 771); \
    CHECK(FN(db_sum, S)(lv, 3, NULL, NULL) == at(3, 2)); \
    CHECK(FN(db_difference, S)((T)90, (T)90, &o, NULL) == 2); \
    CHECK(o == (T)MARK); \
}

CALLS(_f64, , double)
CALLS(_f32, _f32, float)
VALUES(_f64, , double)
VALUES(_f32, _f32, float)
ERRORS(_f64, , double)
ERRORS(_f32, _f32, float)

static void layouts(void)
{
    CHECK(sizeof(rm_acoustics_band) == 24);
    CHECK(offsetof(rm_acoustics_band, lower) == 0);
    CHECK(offsetof(rm_acoustics_band, centre) == 8);
    CHECK(offsetof(rm_acoustics_band, upper) == 16);
    CHECK(sizeof(rm_acoustics_band_f32) == 12);
    CHECK(offsetof(rm_acoustics_band_f32, lower) == 0);
    CHECK(offsetof(rm_acoustics_band_f32, centre) == 4);
    CHECK(offsetof(rm_acoustics_band_f32, upper) == 8);
}

static void details(void)
{
    rm_acoustics_error_detail d;
    const unsigned char *bytes = (const unsigned char *)&d;
    size_t n;
    int zero = 1;
    double out = 0;
    const double levels[1] = {1};

    CHECK(sizeof(rm_acoustics_error_detail) == 208);
    CHECK(offsetof(rm_acoustics_error_detail, code) == 0);
    CHECK(offsetof(rm_acoustics_error_detail, set) == 4);
    CHECK(offsetof(rm_acoustics_error_detail, expected) == 8);
    CHECK(offsetof(rm_acoustics_error_detail, found) == 16);
    CHECK(offsetof(rm_acoustics_error_detail, index) == 24);
    CHECK(offsetof(rm_acoustics_error_detail, expected_value) == 32);
    CHECK(offsetof(rm_acoustics_error_detail, found_value) == 40);
    CHECK(offsetof(rm_acoustics_error_detail, field) == 48);
    CHECK(offsetof(rm_acoustics_error_detail, reason) == 80);
    CHECK(RM_ACOUSTICS_DETAIL_INDEX == 4);
    memset(&d, 0x5a, sizeof d);
    CHECK(rm_acoustics_db_from_power_ratio(-1, &out, &d) == 257);
    CHECK(d.code == 257 && d.set == 0);
    CHECK(strcmp(d.field, "ratio") == 0);
    CHECK(strcmp(d.reason, "must be finite and at least 0") == 0);
    CHECK(rm_acoustics_db_from_power_ratio(1000, &out, &d) == 0);
    for (n = 0; n < sizeof d; n++) {
        zero &= bytes[n] == 0;
    }
    CHECK(zero == 1);
    CHECK(rm_acoustics_db_sum(NULL, 1, &out, &d) == 259);
    CHECK(strcmp(d.field, "levels") == 0);
    CHECK(rm_acoustics_db_sum(levels, 1, &out, &d) == 0);
}

/* Each new export: an exact structural/scalar value and a full error code. */
#define NEW_CALLS(TN, S, T) \
static void new_calls##TN(void) \
{ \
    T o = 0; \
    T expected = 0; \
    const T p[8] = {1, 1, 1, 1, 1, 1, 1, 1}; \
    const T l[1] = {0}; \
    const T d[1] = {8}; \
    T sos[18] = {0}; \
    T y[9] = {0}; \
    size_t written = 99; \
    const T lengths[3] = {7, 5, 3}; \
    const uint32_t orders[3] = {1, 0, 0}; \
    CHECK(FN(allowed_duration, S)((T)85, (T)85, (T)1, (T)3, &o, NULL) == 0 && o == (T)1); \
    CHECK(FN(allowed_duration, S)((T)85, (T)85, (T)0, (T)3, &o, NULL) == 769); \
    CHECK(FN(dose_to_twa, S)((T)100, (T)85, (T)3, &o, NULL) == 0 && o == (T)85); \
    CHECK(FN(dose_to_twa, S)((T)100, (T)85, (T)0, &o, NULL) == 769); \
    CHECK(FN(sabine_reverberation_time, S)((T)1, (T)1, (T)1, (T)0, &expected, NULL) == 0); \
    CHECK(FN(sabine_absorption_area, S)((T)1, (T)1, expected, (T)0, &o, NULL) == 0 && o == (T)1); \
    CHECK(FN(sabine_absorption_area, S)((T)0, (T)1, expected, (T)0, &o, NULL) == 257); \
    CHECK(FN(eyring_mean_coefficient, S)((T)1, (T)0.001, (T)1, (T)1, (T)0, &o, NULL) == 0 && o == (T)1); \
    CHECK(FN(eyring_mean_coefficient, S)((T)1, (T)0, (T)1, (T)1, (T)0, &o, NULL) == 513); \
    CHECK(FN(room_constant, S)((T)40, (T)0.5, &o, NULL) == 0 && o == (T)80); \
    CHECK(FN(room_constant, S)((T)40, (T)1, &o, NULL) == 513); \
    CHECK(FN(critical_distance, S)((T)16 * (T)acos(-1), (T)1, &o, NULL) == 0 && o == (T)1); \
    CHECK(FN(critical_distance, S)((T)0, (T)1, &o, NULL) == 257); \
    CHECK(FN(direct_reverberant_level, S)((T)90, (T)1, (T)1e20, (T)4, &o, NULL) == 0 && o == (T)90); \
    CHECK(FN(direct_reverberant_level, S)((T)90, (T)1, (T)0, (T)4, &o, NULL) == 769); \
    CHECK(FN(schroeder_frequency, S)((T)4 * (T)log(10), (T)1, (T)1, &o, NULL) == 0 && o == (T)1); \
    CHECK(FN(schroeder_frequency, S)((T)1, (T)0, (T)1, &o, NULL) == 513); \
    CHECK(FN(rectangular_mode_frequency, S)(lengths, 3, orders, 3, (T)14, &o, NULL) == 0 && o == (T)1); \
    CHECK(FN(rectangular_mode_frequency, S)(lengths, 3, orders, 3, (T)0, &o, NULL) == 1281); \
    CHECK(FN(mode_count, S)((T)105, (T)142, (T)60, (T)0, (T)343, &o, NULL) == 0 && o == (T)0); \
    CHECK(FN(mode_count, S)((T)105, (T)142, (T)60, (T)-1, (T)343, &o, NULL) == 1025); \
    CHECK(FN(molar_mass_humid_air, S)((T)0, &o, NULL) == 0 && o == (T)0.0289645); \
    CHECK(FN(molar_mass_humid_air, S)((T)-1, &o, NULL) == 257); \
    CHECK(FN(heat_capacity_ratio_humid_air, S)((T)0, &o, NULL) == 0 && o == (T)1.4); \
    CHECK(FN(heat_capacity_ratio_humid_air, S)((T)-1, &o, NULL) == 257); \
    CHECK(FN(speed_of_sound_air, S)((T)293.15, &expected, NULL) == 0); \
    CHECK(FN(speed_of_sound_humid_air, S)((T)293.15, (T)0, &o, NULL) == 0 && fabs((double)o - (double)expected) < 0.0001); \
    CHECK(FN(speed_of_sound_humid_air, S)((T)0, (T)0, &o, NULL) == 257); \
    CHECK(FN(air_density, S)((T)293.15, (T)101325, &expected, NULL) == 0); \
    CHECK(FN(humid_air_density, S)((T)293.15, (T)101325, (T)0, &o, NULL) == 0 && o == expected); \
    CHECK(FN(humid_air_density, S)((T)0, (T)101325, (T)0, &o, NULL) == 257); \
    CHECK(FN(band_filter, S)(3, 0, 2, (T)48000, sos, 3, &written, NULL) == 0 && written == 2 && sos[3] == (T)1); \
    CHECK(FN(band_filter, S)(0, 0, 2, (T)48000, sos, 3, &written, NULL) == 257); \
    CHECK(FN(exponential_mean_squares, S)(p, 8, (T)0.001, (T)0.001, y, 9, NULL) == 0 && y[0] == (T)1 && y[7] == (T)1 && y[8] == (T)0); \
    CHECK(FN(exponential_mean_squares, S)(p, 8, (T)0, (T)1, y, 9, NULL) == 769); \
    CHECK(FN(max_time_weighted_level, S)(p, 8, (T)0.001, (T)0.001, (T)1, &o, NULL) == 0 && o == (T)0); \
    CHECK(FN(max_time_weighted_level, S)(p, 8, (T)0, (T)1, (T)1, &o, NULL) == 769); \
    CHECK(FN(peak_level, S)(p, 8, (T)1, &o, NULL) == 0 && o == (T)0); \
    CHECK(FN(peak_level, S)(p, 8, (T)0, &o, NULL) == 769); \
    CHECK(FN(daily_exposure_level, S)(l, 1, d, 1, (T)8, &o, NULL) == 0 && o == (T)0); \
    CHECK(FN(daily_exposure_level, S)(l, 1, d, 1, (T)0, &o, NULL) == 1281); \
    CHECK(FN(noise_dose, S)(l, 1, d, 1, (T)0, (T)8, (T)3, (T)0, &o, NULL) == 0 && o == (T)100); \
    CHECK(FN(noise_dose, S)(l, 1, d, 1, (T)0, (T)0, (T)3, (T)0, &o, NULL) == 1537); \
}
NEW_CALLS(_f64, , double)
NEW_CALLS(_f32, _f32, float)

static void kinds(void)
{
    int32_t k;

    CHECK(rm_acoustics_error_kind(0) == 0);
    CHECK(strcmp(rm_acoustics_error_kind_name(0), "ok") == 0);
    for (k = 1; k <= 5; k++) {
        CHECK(rm_acoustics_error_kind(k) == k);
        CHECK(rm_acoustics_error_kind(at(k, 3)) == k);
    }
    CHECK(strcmp(rm_acoustics_error_kind_name(1), "invalid_input") == 0);
    CHECK(strcmp(rm_acoustics_error_kind_name(2), "no_value") == 0);
    CHECK(strcmp(rm_acoustics_error_kind_name(3), "null_pointer") == 0);
    CHECK(strcmp(rm_acoustics_error_kind_name(4), "panic") == 0);
    CHECK(strcmp(rm_acoustics_error_kind_name(5), "unknown_error") == 0);
    CHECK(strcmp(rm_acoustics_error_kind_name(at(1, 0)), "invalid_input") == 0);
    CHECK(strcmp(rm_acoustics_error_kind_name(99), "unknown") == 0);
    CHECK(rm_acoustics_version() != NULL && rm_acoustics_version()[0] != '\0');
}

int main(void)
{
    layouts();
    calls_f64();
    calls_f32();
    values_f64();
    values_f32();
    errors_f64();
    errors_f32();
    details();
    new_calls_f64();
    new_calls_f32();
    kinds();
    printf("checks: %d, failed: %d\n", checks, failures);
    return failures != 0;
}
