#include "ricemath_acoustics_uncertain.h"
#include <inttypes.h>
#include <stdio.h>

int main(void) {
    /* temperature (K) and pressure (Pa), with their standard deviations */
    const double values[2] = {293.15, 101325.0};
    const double std_devs[2] = {0.5, 100.0};
    /* row-major 2 by 2 correlation matrix; NULL would mean no correlation */
    const double correlation[4] = {1.0, 0.5, 0.5, 1.0};
    double gradient[2] = {0, 0}; /* row-major: one row per output, one column per input */
    rm_measured_out out = {0, 0, 0};
    int32_t status = rm_acoustics_air_density_propagate(values, std_devs, correlation, &out,
                                                        gradient, NULL);
    if (status != 0) { return 1; }
    printf("air_density: value=%.6f std_dev=%.6f note=%" PRId32 "\n", out.value, out.std_dev,
           out.note);
    printf("gradient: %.6f %.6f\n", gradient[0], gradient[1]);
    return out.note == 0 ? 0 : 1;
}
