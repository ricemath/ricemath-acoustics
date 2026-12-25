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
        T sos[12] = {0.5, 0.5, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0};          \
        T state[16 * 2] = {0}, out[8], value = 0;           \
        size_t n = 2;                                                    \
        int code = 0;                                                    \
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
        return code;                                                     \
    }

REFERENCE(double, , )
REFERENCE(float, _f32, _f32)

int main(void) { return reference() | reference_f32(); }
