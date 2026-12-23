#ifndef RICEMATH_ACOUSTICS_UNCERTAIN_H
#define RICEMATH_ACOUSTICS_UNCERTAIN_H
/* Measured numbers (a value with a standard deviation) for the C API.
 * This header includes the plain header, which is unchanged.
 *
 * FROZEN LAYOUTS. The four structs below are frozen: field order, field types, sizes and
 * offsets never change. Each has its own guard, so another header can define the same type
 * under the same guard and both headers can be included in either order, in C and C++.
 *   rm_measured          { double value, std_dev; }                 16 bytes, offsets 0, 8
 *   rm_measured_out      { double value, std_dev; int32_t note; }   offsets 0, 8, 16
 *   rm_measured_f32      { float value, std_dev; }                  8 bytes, offsets 0, 4
 *   rm_measured_out_f32  { float value, std_dev; int32_t note; }    12 bytes, offsets 0, 4, 8
 * std_dev has the unit of value; for a temperature it is a temperature difference.
 * std_dev must be finite and not negative; 0 means an exact input.
 *
 * NOTE ENCODING. note 0 means nothing to report. Otherwise
 *   note = kind + 256 * (input position + 1)
 * where the input position is the zero-based C parameter position of the input. A kind alone
 * (no 256 part) names a seam with no named input.
 *   kind 1 near_limit:  the result is complete; the two-standard-deviation interval of the named
 *                       input leaves its valid range, or the nominal point is near a seam.
 *   kind 2 unavailable: value and std_dev are NaN.
 * A call that returns a note returns status 0.
 *
 * ERROR KINDS (new, added to the plain kinds 0 to 5; full code = kind + 256 * (position + 1)):
 *   16 bad_std_dev: a std_dev is negative, infinite or NaN; the position names that std_dev input.
 *   17 bad_correlation: the correlation matrix is not valid.
 *   18 all_unavailable: every output is unavailable; no output memory is written.
 * An error leaves all output memory unchanged. Correlation matrices are row-major; NULL means
 * the identity. Plain error codes and statuses are unchanged.
 *
 * rm_acoustics_note_text returns static nul-terminated text for the kind of a note; do not free it.
 */
#include "ricemath_acoustics.h"
#ifdef __cplusplus
extern "C" {
#endif

#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif

#define RM_ACOUSTICS_NOTE_NEAR_LIMIT 1
#define RM_ACOUSTICS_NOTE_UNAVAILABLE 2
#define RM_ACOUSTICS_BAD_STD_DEV 16
#define RM_ACOUSTICS_BAD_CORRELATION 17
#define RM_ACOUSTICS_ALL_UNAVAILABLE 18

const char *rm_acoustics_note_text(int32_t note);

#ifdef __cplusplus
}
#endif
#endif
