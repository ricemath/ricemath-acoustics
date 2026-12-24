/* Checks the frozen layouts of the measured types with C99 sizeof and offsetof. */
#include <stddef.h>
#include "ricemath_acoustics_uncertain.h"
#define CHECK(name, cond) typedef char check_##name[(cond) ? 1 : -1]
CHECK(m_size, sizeof(rm_measured) == 2 * sizeof(double));
CHECK(m_v, offsetof(rm_measured, value) == 0);
CHECK(m_s, offsetof(rm_measured, std_dev) == sizeof(double));
CHECK(o_s, offsetof(rm_measured_out, std_dev) == sizeof(double));
CHECK(o_n, offsetof(rm_measured_out, note) == 2 * sizeof(double));
CHECK(o_t, sizeof(((rm_measured_out *)0)->note) == 4);
CHECK(f_size, sizeof(rm_measured_f32) == 2 * sizeof(float));
CHECK(f_s, offsetof(rm_measured_f32, std_dev) == sizeof(float));
CHECK(fo_n, offsetof(rm_measured_out_f32, note) == 2 * sizeof(float));
CHECK(fo_size, sizeof(rm_measured_out_f32) == 3 * sizeof(float));
int main(void) { rm_measured_out o = {1.0, 2.0, 0}; return (int)o.note; }
