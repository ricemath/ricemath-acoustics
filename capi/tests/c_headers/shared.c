/* A second header defines the same guarded types; both include orders must compile.
 * The same file is also compiled as C++ (-x c++). */
#ifdef OTHER_FIRST
#include "other_types.h"
#include "ricemath_acoustics_uncertain.h"
#else
#include "ricemath_acoustics_uncertain.h"
#include "other_types.h"
#endif
static double take(rm_measured m) { return m.value + m.std_dev; }
static float take32(rm_measured_out_f32 m) { return m.value + (float)m.note; }
int main(void) {
  rm_measured a = {1.0, 0.5};
  rm_measured_out_f32 b = {1.0f, 0.5f, 0};
  return take(a) > 0.0 && take32(b) > 0.0f ? 0 : 1;
}
