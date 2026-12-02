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
/* A call with code 0 and a finite value in o. */
#define GOOD(call) do { o = 0; CHECK((call) == 0 && isfinite((double)o)); } while (0)
/* Names of the two types: rm_acoustics_<name><S>. */
#define FN(n, S) rm_acoustics_##n##S

static int32_t at(int32_t kind, int32_t position)
{
    return kind + 256 * (position + 1);
}

/* One macro writes the checks of both types: T is the C type, S the symbol suffix. */
#define TYPED(TN, S, T) \
static void run##TN(void) \
{ \
    T o = 0; \
    T ob = 0; \
    T imp[N]; \
    T scr[N]; \
    T lv[3] = {(T)20, (T)80, (T)40}; \
    T pr[3] = {(T)1, (T)2, (T)3}; \
    T ar[2] = {(T)10, (T)20}; \
    T co[2] = {(T)0.1, (T)0.2}; \
    T one[2] = {(T)1, (T)1}; \
    T four[1] = {(T)4}; \
    int32_t idx = 7; \
    int32_t code; \
    rm_acoustics_band##S band; \
    size_t i; \
    for (i = 0; i < N; i++) { \
        imp[i] = (T)exp(-0.1 * (double)i); \
        scr[i] = 0; \
    } \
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
    CHECK(band.lower < band.centre && band.centre < band.upper); \
    GOOD(FN(exact_centre_frequency, S)(3, 4, &o, NULL)); \
    o = 0; \
    CHECK(FN(exact_centre_frequency, S)(3, 0, &o, NULL) == 0 && o == (T)1000); \
    CHECK(FN(band_index, S)(3, (T)1000, &idx, NULL) == 0 && idx == 0); \
    o = 1; \
    CHECK(FN(frequency_weighting, S)(RM_ACOUSTICS_WEIGHTING_Z, (T)1000, &o, NULL) == 0 && o == 0); \
    o = 9; \
    CHECK(FN(clarity, S)(one, 2, (T)1, (T)1, &o, NULL) == 0 && o == 0); \
    o = 0; \
    CHECK(FN(definition, S)(one, 2, (T)1, (T)1, &o, NULL) == 0 && o == (T)0.5); \
    o = 0; \
    CHECK(FN(centre_time, S)(one, 2, (T)1, &o, NULL) == 0 && o == (T)0.5); \
    ob = 9; \
    CHECK(FN(schroeder_decay, S)(four, 1, &ob, 1, NULL) == 0 && ob == 0); \
    GOOD(FN(schroeder_decay, S)(imp, N, scr, N, NULL)); \
    o = 0; \
    CHECK(FN(exceedance_level, S)(lv, 3, (T)50, &o, NULL) == 0 && o == (T)40); \
    CHECK(lv[0] == (T)80 && lv[1] == (T)40 && lv[2] == (T)20); \
    o = (T)MARK; \
    code = FN(db_from_power_ratio, S)((T)-1, &o, NULL); \
    CHECK(code == 257 && code == at(1, 0) && o == (T)MARK); \
    code = FN(frequency_weighting, S)(3, (T)1000, &o, NULL); \
    CHECK(code == 257 && o == (T)MARK); \
    code = FN(decay_time_between, S)(imp, 3, (T)1000, (T)-5, (T)-15, scr, 2, &o, NULL); \
    CHECK(code == 1537 && code == at(1, 5) && o == (T)MARK); \
    code = FN(db_sum, S)(NULL, 3, &o, NULL); \
    CHECK(code == 259 && code == at(3, 0) && o == (T)MARK); \
    code = FN(db_sum, S)(lv, 3, NULL, NULL); \
    CHECK(code == 771 && code == at(3, 2)); \
    code = FN(db_difference, S)((T)90, (T)90, &o, NULL); \
    CHECK(code == 2 && o == (T)MARK); \
}

TYPED(_f64, , double)
TYPED(_f32, _f32, float)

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
    static const rm_acoustics_error_detail zero;
    rm_acoustics_error_detail d;
    double out = 0;
    double levels[1] = {1};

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
    CHECK(memcmp(&d, &zero, sizeof d) == 0);
    CHECK(rm_acoustics_db_sum(NULL, 1, &out, &d) == 259);
    CHECK(strcmp(d.field, "levels") == 0);
    CHECK(rm_acoustics_db_sum(levels, 1, &out, &d) == 0);
}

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
    run_f64();
    run_f32();
    details();
    kinds();
    printf("checks: %d, failed: %d\n", checks, failures);
    return failures != 0;
}
