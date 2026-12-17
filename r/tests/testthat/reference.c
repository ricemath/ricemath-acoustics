/* Results of the C library for the functions that the R tests cannot replay
 * from a table. test-reference.R builds this program and compares. */
#include <stdio.h>
#include "ricemath_acoustics.h"

#define SHOW(name, values, count)                                        \
    do {                                                                 \
        printf("%s", name);                                              \
        for (size_t i = 0; i < (count); i++) printf(" %.17g", (double)(values)[i]); \
        printf("\n");                                                    \
    } while (0)

#define REFERENCE(T, S, F)                                               \
    static int reference##S(void) {                                      \
        const T p[8] = {0, 1, 0.5, -1, -0.5, 0.25, 0.75, -0.25};         \
        const T levels[4] = {60, 65, 70, 55};                            \
        T sos[16 * 6], state[16 * 2] = {0}, out[8], value = 0;           \
        size_t n = 0;                                                    \
        int code = 0;                                                    \
        code |= rm_acoustics_band_filter##F(3, 0, 2, 48000, sos, 16, &n, 0); \
        SHOW("band_filter" #S, sos, n * 6);                              \
        code |= rm_acoustics_weighting_filter##F(0, 48000, sos, 16, &n, 0); \
        SHOW("weighting_filter" #S, sos, n * 6);                         \
        code |= rm_acoustics_sos_response_db##F(sos, n, 1000, 48000, &value, 0); \
        SHOW("sos_response_db" #S, &value, 1);                           \
        code |= rm_acoustics_sos_filter##F(sos, n, state, n, p, 8, out, 8, 0); \
        SHOW("sos_filter_out" #S, out, 8);                               \
        SHOW("sos_filter_state" #S, state, n * 2);                       \
        code |= rm_acoustics_exponential_mean_squares##F(p, 8, 8000,     \
                                                         (T)0.125, out, 8, 0); \
        SHOW("exponential_mean_squares" #S, out, 8);                     \
        code |= rm_acoustics_max_time_weighted_level##F(p, 8, 8000,      \
                                              (T)0.125, (T)2e-5, &value, 0); \
        SHOW("max_time_weighted_level" #S, &value, 1);                   \
        code |= rm_acoustics_peak_level##F(p, 8, (T)2e-5, &value, 0);    \
        SHOW("peak_level" #S, &value, 1);                                \
        code |= rm_acoustics_weighted_band_levels##F(0, 1, -2, levels, 4, out, 4, 0); \
        SHOW("weighted_band_levels" #S, out, 4);                         \
        code |= rm_acoustics_weighted_total_level##F(1, 1, -2, levels, 4, &value, 0); \
        SHOW("weighted_total_level" #S, &value, 1);                      \
        return code;                                                     \
    }

REFERENCE(double, , )
REFERENCE(float, _f32, _f32)

int main(void) { return reference() | reference_f32(); }
