/* Compile-only check: the measured calls keep the plain parameter order, the non-real
 * parameters and the trailing error detail. */
#include "ricemath_acoustics_uncertain.h"

int measured_calls_compile(void);

int measured_calls_compile(void) {
    rm_acoustics_error_detail detail;
    rm_measured_out out;
    rm_measured_out_f32 out32;
    rm_measured t = {293.15, 0.5};
    rm_measured p = {101325.0, 100.0};
    rm_measured_f32 f = {1000.0f, 1.0f};
    const double values[2] = {293.15, 101325.0};
    const double std_devs[2] = {0.5, 100.0};
    const double corr[4] = {1.0, 0.0, 0.0, 1.0};
    double grad[2];
    const float v32[1] = {1000.0f};
    const float s32[1] = {1.0f};
    float g32[1];
    int32_t rc = 0;
    rc |= rm_acoustics_air_density_u(t, p, &out, &detail);
    rc |= rm_acoustics_air_density_propagate(values, std_devs, corr, &out, grad, &detail);
    rc |= rm_acoustics_air_density_propagate(values, std_devs, NULL, &out, NULL, NULL);
    rc |= rm_acoustics_frequency_weighting_f32_u(0, f, &out32, &detail);
    rc |= rm_acoustics_frequency_weighting_f32_propagate(1, v32, s32, NULL, &out32, g32, &detail);
    return rc + (rm_acoustics_note_text(0) == NULL);
}
