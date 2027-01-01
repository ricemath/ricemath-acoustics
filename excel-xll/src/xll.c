/* Native Excel registration and scalar adapters over the C ABI. */
#include "xll_abi.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include "ricemath_acoustics.h"
#include "ricemath_acoustics_uncertain.h"
#include <string.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

static xll_callback callback;
static _Thread_local XLOPER12 result;
static XLOPER12 *finish(int32_t status, double value) {
    const int32_t kind = rm_acoustics_error_kind(status);
    result.xltype = status == RM_ACOUSTICS_OK ? xltypeNum : xltypeErr;
    if (status == RM_ACOUSTICS_OK) { result.val.num = value; }
    else { result.val.err = (kind == RM_ACOUSTICS_INVALID_INPUT || kind == RM_ACOUSTICS_NO_VALUE) ? xlerrNum : xlerrValue; }
    return &result;
}
/* Caller ranges are coerced and copied, preserving caller-owned cells. */
static int whole(double x, double low, double high) { return x >= low && x <= high && x == (double)(int64_t)x; }
static int slice(XLOPER12 *input, double **values, size_t *length) {
    XLOPER12 converted = {0}; XLOPER12 type = {.val.integer = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &type};
    if (input == NULL || callback == NULL || callback(xlCoerce, 2, args, &converted) != xlretSuccess) { return 0; }
    int ok = 0;
    if ((converted.xltype & 0x0FFFU) == xltypeMulti && converted.val.array.rows >= 0 && converted.val.array.columns >= 0) {
        *length = (size_t)converted.val.array.rows * (size_t)converted.val.array.columns;
        if (*length <= 16777216 && (converted.val.array.lparray != NULL || *length == 0)) {
            *values = malloc((*length + 1) * sizeof(**values));
            if (*values != NULL) { ok = 1; for (size_t i = 0; i < *length; ++i) {
                if ((converted.val.array.lparray[i].xltype & 0x0FFFU) != xltypeNum) { ok = 0; break; }
                (*values)[i] = converted.val.array.lparray[i].val.num;
            } } } }
    XLOPER12 *release[] = {&converted}; (void)callback(xlFree, 1, release, NULL); return ok;
}
static _Thread_local XLOPER12 *cells;
static _Thread_local size_t cell_capacity;
static void array_result(const double *values, size_t length) {
    if (length > cell_capacity) {
        XLOPER12 *grown = realloc(cells, length * sizeof(*cells));
        if (grown == NULL) { (void)finish(RM_ACOUSTICS_UNKNOWN_ERROR, 0); return; }
        cells = grown; cell_capacity = length; }
    for (size_t i = 0; i < length; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = 1; result.val.array.columns = (int32_t)length;
}
static void append_result(const double *values, size_t length) {
    if (result.xltype != xltypeMulti) { return; }
    const size_t old = (size_t)result.val.array.columns;
    double *joined = malloc((old + length) * sizeof(*joined));
    if (joined == NULL) { (void)finish(RM_ACOUSTICS_UNKNOWN_ERROR, 0); return; }
    for (size_t i = 0; i < old; ++i) { joined[i] = cells[i].val.num; }
    memcpy(joined + old, values, length * sizeof(*values)); array_result(joined, old + length); free(joined);
}
/* Version text uses the same thread-local lifetime as numeric results. */
#define VT_TYPES "Q$"
#define VT(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(void); \
XLOPER12 *WINAPI xll_##name(void) { \
    static _Thread_local XCHAR text[128]; \
    const char *value = rm_acoustics_##name(); \
    const size_t length = strlen(value); \
    if (length >= sizeof(text) / sizeof(text[0])) { return finish(RM_ACOUSTICS_UNKNOWN_ERROR, 0); } \
    text[0] = (XCHAR)length; \
    for (size_t i = 0; i < length; ++i) { text[i + 1] = (XCHAR)(unsigned char)value[i]; } \
    result.xltype = xltypeStr; result.val.str = text; return &result; }
#define S0(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0); XLOPER12 *WINAPI xll_##name(double a0) { double value = 0; int32_t status = RM_ACOUSTICS_OK;  status = rm_acoustics_##name(a0, &value, NULL);  if (status == 0) { (void)finish(0, (double)value); }  if (status != 0) { return finish(status, 0); } return &result; }
#define S0_TYPES "QB$"
#define S1(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a0); XLOPER12 *WINAPI xll_##name(XLOPER12 *a0) { double value = 0; int32_t status = RM_ACOUSTICS_OK; double *v0 = NULL; size_t n0 = 0; if (!slice(a0, &v0, &n0)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } status = rm_acoustics_##name(v0, n0, &value, NULL);  if (status == 0) { (void)finish(0, (double)value); } done: free(v0); if (status != 0) { return finish(status, 0); } return &result; }
#define S1_TYPES "QQ$"
#define S2(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, double a1); XLOPER12 *WINAPI xll_##name(double a0, double a1) { double value = 0; int32_t status = RM_ACOUSTICS_OK;  status = rm_acoustics_##name(a0, a1, &value, NULL);  if (status == 0) { (void)finish(0, (double)value); }  if (status != 0) { return finish(status, 0); } return &result; }
#define S2_TYPES "QBB$"
#define S3(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2); XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2) { double value = 0; int32_t status = RM_ACOUSTICS_OK;  status = rm_acoustics_##name(a0, a1, a2, &value, NULL);  if (status == 0) { (void)finish(0, (double)value); }  if (status != 0) { return finish(status, 0); } return &result; }
#define S3_TYPES "QBBB$"
#define S4(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2, double a3); XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2, double a3) { double value = 0; int32_t status = RM_ACOUSTICS_OK;  status = rm_acoustics_##name(a0, a1, a2, a3, &value, NULL);  if (status == 0) { (void)finish(0, (double)value); }  if (status != 0) { return finish(status, 0); } return &result; }
#define S4_TYPES "QBBBB$"
#define S5(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2, double a3, double a4); XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2, double a3, double a4) { double value = 0; int32_t status = RM_ACOUSTICS_OK;  status = rm_acoustics_##name(a0, a1, a2, a3, a4, &value, NULL);  if (status == 0) { (void)finish(0, (double)value); }  if (status != 0) { return finish(status, 0); } return &result; }
#define S5_TYPES "QBBBBB$"
#define S6(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, double a1); XLOPER12 *WINAPI xll_##name(double a0, double a1) { double value = 0; int32_t status = RM_ACOUSTICS_OK; if (!whole(a0, 0, UINT32_MAX)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (!whole(a1, INT32_MIN, INT32_MAX)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } status = rm_acoustics_##name((uint32_t)a0, (int32_t)a1, &value, NULL);  if (status == 0) { (void)finish(0, (double)value); } done:  if (status != 0) { return finish(status, 0); } return &result; }
#define S6_TYPES "QBB$"
#define S7(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, double a1); XLOPER12 *WINAPI xll_##name(double a0, double a1) { rm_acoustics_band value = {0}; int32_t status = RM_ACOUSTICS_OK; if (!whole(a0, 0, UINT32_MAX)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (!whole(a1, INT32_MIN, INT32_MAX)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } status = rm_acoustics_##name((uint32_t)a0, (int32_t)a1, &value, NULL);  if (status == 0) { const double band[] = {value.lower, value.centre, value.upper}; array_result(band, 3); } done:  if (status != 0) { return finish(status, 0); } return &result; }
#define S7_TYPES "QBB$"
#define S8(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, double a1); XLOPER12 *WINAPI xll_##name(double a0, double a1) { int32_t value = 0; int32_t status = RM_ACOUSTICS_OK; if (!whole(a0, 0, UINT32_MAX)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } status = rm_acoustics_##name((uint32_t)a0, a1, &value, NULL);  if (status == 0) { (void)finish(0, (double)value); } done:  if (status != 0) { return finish(status, 0); } return &result; }
#define S8_TYPES "QBB$"
#define S9(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, double a1); XLOPER12 *WINAPI xll_##name(double a0, double a1) { double value = 0; int32_t status = RM_ACOUSTICS_OK; if (!whole(a0, INT32_MIN, INT32_MAX)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } status = rm_acoustics_##name((int32_t)a0, a1, &value, NULL);  if (status == 0) { (void)finish(0, (double)value); } done:  if (status != 0) { return finish(status, 0); } return &result; }
#define S9_TYPES "QBB$"
#define S10(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a0, double a1); XLOPER12 *WINAPI xll_##name(XLOPER12 *a0, double a1) { double value = 0; int32_t status = RM_ACOUSTICS_OK; double *v0 = NULL; size_t n0 = 0; if (!slice(a0, &v0, &n0)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } status = rm_acoustics_##name(v0, n0, a1, &value, NULL);  if (status == 0) { (void)finish(0, (double)value); } done: free(v0); if (status != 0) { return finish(status, 0); } return &result; }
#define S10_TYPES "QQB$"
#define S11(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a0, double a1, double a2); XLOPER12 *WINAPI xll_##name(XLOPER12 *a0, double a1, double a2) { double value = 0; int32_t status = RM_ACOUSTICS_OK; double *v0 = NULL; size_t n0 = 0; if (!slice(a0, &v0, &n0)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } status = rm_acoustics_##name(v0, n0, a1, a2, &value, NULL);  if (status == 0) { (void)finish(0, (double)value); } done: free(v0); if (status != 0) { return finish(status, 0); } return &result; }
#define S11_TYPES "QQBB$"
#define S12(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a0, XLOPER12 *a1); XLOPER12 *WINAPI xll_##name(XLOPER12 *a0, XLOPER12 *a1) { double value = 0; int32_t status = RM_ACOUSTICS_OK; double *v0 = NULL; size_t n0 = 0; double *v1 = NULL; size_t n1 = 0; if (!slice(a0, &v0, &n0)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (!slice(a1, &v1, &n1)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } status = rm_acoustics_##name(v0, n0, v1, n1, &value, NULL);  if (status == 0) { (void)finish(0, (double)value); } done: free(v0); free(v1); if (status != 0) { return finish(status, 0); } return &result; }
#define S12_TYPES "QQQ$"
#define S13(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, XLOPER12 *a1, XLOPER12 *a2, double a3, double a4); XLOPER12 *WINAPI xll_##name(double a0, XLOPER12 *a1, XLOPER12 *a2, double a3, double a4) { double value = 0; int32_t status = RM_ACOUSTICS_OK; double *v0 = NULL; size_t n0 = 0; double *v1 = NULL; size_t n1 = 0; if (!slice(a1, &v0, &n0)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (!slice(a2, &v1, &n1)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } status = rm_acoustics_##name(a0, v0, n0, v1, n1, a3, a4, &value, NULL);  if (status == 0) { (void)finish(0, (double)value); } done: free(v0); free(v1); if (status != 0) { return finish(status, 0); } return &result; }
#define S13_TYPES "QBQQBB$"
#define S14(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a0, XLOPER12 *a1); XLOPER12 *WINAPI xll_##name(XLOPER12 *a0, XLOPER12 *a1) { int32_t status = RM_ACOUSTICS_OK; double *v0 = NULL; size_t n0 = 0; double *v1 = NULL; size_t n1 = 0; if (!slice(a0, &v0, &n0)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (!slice(a1, &v1, &n1)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } status = rm_acoustics_##name(v0, n0, v1, n1, NULL);  if (status == 0) { array_result(v1, n0); } done: free(v0); free(v1); if (status != 0) { return finish(status, 0); } return &result; }
#define S14_TYPES "QQQ$"
#define S15(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a0, double a1, double a2, XLOPER12 *a3); XLOPER12 *WINAPI xll_##name(XLOPER12 *a0, double a1, double a2, XLOPER12 *a3) { double value = 0; int32_t status = RM_ACOUSTICS_OK; double *v0 = NULL; size_t n0 = 0; double *v1 = NULL; size_t n1 = 0; if (!slice(a0, &v0, &n0)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (!whole(a2, INT32_MIN, INT32_MAX)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (!slice(a3, &v1, &n1)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } status = rm_acoustics_##name(v0, n0, a1, (int32_t)a2, v1, n1, &value, NULL);  if (status == 0) { (void)finish(0, (double)value); } done: free(v0); free(v1); if (status != 0) { return finish(status, 0); } return &result; }
#define S15_TYPES "QQBBQ$"
#define S16(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a0, double a1, double a2, double a3, XLOPER12 *a4); XLOPER12 *WINAPI xll_##name(XLOPER12 *a0, double a1, double a2, double a3, XLOPER12 *a4) { double value = 0; int32_t status = RM_ACOUSTICS_OK; double *v0 = NULL; size_t n0 = 0; double *v1 = NULL; size_t n1 = 0; if (!slice(a0, &v0, &n0)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (!slice(a4, &v1, &n1)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } status = rm_acoustics_##name(v0, n0, a1, a2, a3, v1, n1, &value, NULL);  if (status == 0) { (void)finish(0, (double)value); } done: free(v0); free(v1); if (status != 0) { return finish(status, 0); } return &result; }
#define S16_TYPES "QQBBBQ$"
#define S17(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2, double a3, XLOPER12 *a4); XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2, double a3, XLOPER12 *a4) { size_t value = 0; int32_t status = RM_ACOUSTICS_OK; double *v0 = NULL; size_t n0 = 0; if (!whole(a0, 0, UINT32_MAX)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (!whole(a1, INT32_MIN, INT32_MAX)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (!whole(a2, 0, UINT32_MAX)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (!slice(a4, &v0, &n0)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (n0 % 6 != 0) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } status = rm_acoustics_##name((uint32_t)a0, (int32_t)a1, (uint32_t)a2, a3, v0, n0 / 6, &value, NULL);  if (status == 0) { array_result(v0, value * 6); } done: free(v0); if (status != 0) { return finish(status, 0); } return &result; }
#define S17_TYPES "QBBBBQ$"
#define S18(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a0, double a1, double a2, XLOPER12 *a3); XLOPER12 *WINAPI xll_##name(XLOPER12 *a0, double a1, double a2, XLOPER12 *a3) { int32_t status = RM_ACOUSTICS_OK; double *v0 = NULL; size_t n0 = 0; double *v1 = NULL; size_t n1 = 0; if (!slice(a0, &v0, &n0)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (!slice(a3, &v1, &n1)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } status = rm_acoustics_##name(v0, n0, a1, a2, v1, n1, NULL);  if (status == 0) { array_result(v1, n0); } done: free(v0); free(v1); if (status != 0) { return finish(status, 0); } return &result; }
#define S18_TYPES "QQBBQ$"
#define S19(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a0, double a1, double a2, double a3); XLOPER12 *WINAPI xll_##name(XLOPER12 *a0, double a1, double a2, double a3) { double value = 0; int32_t status = RM_ACOUSTICS_OK; double *v0 = NULL; size_t n0 = 0; if (!slice(a0, &v0, &n0)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } status = rm_acoustics_##name(v0, n0, a1, a2, a3, &value, NULL);  if (status == 0) { (void)finish(0, (double)value); } done: free(v0); if (status != 0) { return finish(status, 0); } return &result; }
#define S19_TYPES "QQBBB$"
#define S20(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a0, XLOPER12 *a1, double a2); XLOPER12 *WINAPI xll_##name(XLOPER12 *a0, XLOPER12 *a1, double a2) { double value = 0; int32_t status = RM_ACOUSTICS_OK; double *v0 = NULL; size_t n0 = 0; double *v1 = NULL; size_t n1 = 0; if (!slice(a0, &v0, &n0)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (!slice(a1, &v1, &n1)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } status = rm_acoustics_##name(v0, n0, v1, n1, a2, &value, NULL);  if (status == 0) { (void)finish(0, (double)value); } done: free(v0); free(v1); if (status != 0) { return finish(status, 0); } return &result; }
#define S20_TYPES "QQQB$"
#define S21(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a0, XLOPER12 *a1, double a2, double a3, double a4, double a5); XLOPER12 *WINAPI xll_##name(XLOPER12 *a0, XLOPER12 *a1, double a2, double a3, double a4, double a5) { double value = 0; int32_t status = RM_ACOUSTICS_OK; double *v0 = NULL; size_t n0 = 0; double *v1 = NULL; size_t n1 = 0; if (!slice(a0, &v0, &n0)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (!slice(a1, &v1, &n1)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } status = rm_acoustics_##name(v0, n0, v1, n1, a2, a3, a4, a5, &value, NULL);  if (status == 0) { (void)finish(0, (double)value); } done: free(v0); free(v1); if (status != 0) { return finish(status, 0); } return &result; }
#define S21_TYPES "QQQBBBB$"
#define S22(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a0, XLOPER12 *a1, double a2); XLOPER12 *WINAPI xll_##name(XLOPER12 *a0, XLOPER12 *a1, double a2) { double value = 0; int32_t status = RM_ACOUSTICS_OK; double *v0 = NULL; size_t n0 = 0; double *v1 = NULL; size_t n1 = 0; if (!slice(a0, &v0, &n0)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (!slice(a1, &v1, &n1)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } uint32_t *orders = malloc((n1 + 1) * sizeof(*orders)); if (orders == NULL) { status = RM_ACOUSTICS_UNKNOWN_ERROR; goto done; } for (size_t i = 0; i < n1; ++i) { if (!whole(v1[i], 0, UINT32_MAX)) { free(orders); status = RM_ACOUSTICS_INVALID_INPUT; goto done; } orders[i] = (uint32_t)v1[i]; } status = rm_acoustics_##name(v0, n0, orders, n1, a2, &value, NULL); free(orders); if (status == 0) { (void)finish(0, (double)value); } done: free(v0); free(v1); if (status != 0) { return finish(status, 0); } return &result; }
#define S22_TYPES "QQQB$"
#define S23(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, XLOPER12 *a1, XLOPER12 *a2, double a3); XLOPER12 *WINAPI xll_##name(double a0, XLOPER12 *a1, XLOPER12 *a2, double a3) { double value = 0; int32_t status = RM_ACOUSTICS_OK; double *v0 = NULL; size_t n0 = 0; double *v1 = NULL; size_t n1 = 0; if (!slice(a1, &v0, &n0)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (!slice(a2, &v1, &n1)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } status = rm_acoustics_##name(a0, v0, n0, v1, n1, a3, &value, NULL);  if (status == 0) { (void)finish(0, (double)value); } done: free(v0); free(v1); if (status != 0) { return finish(status, 0); } return &result; }
#define S23_TYPES "QBQQB$"
#define S24(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, double a1, XLOPER12 *a2); XLOPER12 *WINAPI xll_##name(double a0, double a1, XLOPER12 *a2) { size_t value = 0; int32_t status = RM_ACOUSTICS_OK; double *v0 = NULL; size_t n0 = 0; if (!whole(a0, INT32_MIN, INT32_MAX)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (!slice(a2, &v0, &n0)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (n0 % 6 != 0) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } status = rm_acoustics_##name((int32_t)a0, a1, v0, n0 / 6, &value, NULL);  if (status == 0) { array_result(v0, value * 6); } done: free(v0); if (status != 0) { return finish(status, 0); } return &result; }
#define S24_TYPES "QBBQ$"
#define S25(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a0, double a1, double a2); XLOPER12 *WINAPI xll_##name(XLOPER12 *a0, double a1, double a2) { double value = 0; int32_t status = RM_ACOUSTICS_OK; double *v0 = NULL; size_t n0 = 0; if (!slice(a0, &v0, &n0)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (n0 % 6 != 0) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } status = rm_acoustics_##name(v0, n0 / 6, a1, a2, &value, NULL);  if (status == 0) { (void)finish(0, (double)value); } done: free(v0); if (status != 0) { return finish(status, 0); } return &result; }
#define S25_TYPES "QQBB$"
#define S26(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a0, XLOPER12 *a1, XLOPER12 *a2, XLOPER12 *a3); XLOPER12 *WINAPI xll_##name(XLOPER12 *a0, XLOPER12 *a1, XLOPER12 *a2, XLOPER12 *a3) { int32_t status = RM_ACOUSTICS_OK; double *v0 = NULL; size_t n0 = 0; double *v1 = NULL; size_t n1 = 0; double *v2 = NULL; size_t n2 = 0; double *v3 = NULL; size_t n3 = 0; if (!slice(a0, &v0, &n0)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (n0 % 6 != 0) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (!slice(a1, &v1, &n1)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (n1 % 2 != 0) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (!slice(a2, &v2, &n2)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (!slice(a3, &v3, &n3)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } status = rm_acoustics_##name(v0, n0 / 6, v1, n1 / 2, v2, n2, v3, n3, NULL);  if (status == 0) { array_result(v3, n2); append_result(v1, n1); } done: free(v0); free(v1); free(v2); free(v3); if (status != 0) { return finish(status, 0); } return &result; }
#define S26_TYPES "QQQQQ$"
#define S27(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2, XLOPER12 *a3, XLOPER12 *a4); XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2, XLOPER12 *a3, XLOPER12 *a4) { int32_t status = RM_ACOUSTICS_OK; double *v0 = NULL; size_t n0 = 0; double *v1 = NULL; size_t n1 = 0; if (!whole(a0, INT32_MIN, INT32_MAX)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (!whole(a1, 0, UINT32_MAX)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (!whole(a2, INT32_MIN, INT32_MAX)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (!slice(a3, &v0, &n0)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (!slice(a4, &v1, &n1)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } status = rm_acoustics_##name((int32_t)a0, (uint32_t)a1, (int32_t)a2, v0, n0, v1, n1, NULL);  if (status == 0) { array_result(v1, n0); } done: free(v0); free(v1); if (status != 0) { return finish(status, 0); } return &result; }
#define S27_TYPES "QBBBQQ$"
#define S28(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2, XLOPER12 *a3); XLOPER12 *WINAPI xll_##name(double a0, double a1, double a2, XLOPER12 *a3) { double value = 0; int32_t status = RM_ACOUSTICS_OK; double *v0 = NULL; size_t n0 = 0; if (!whole(a0, INT32_MIN, INT32_MAX)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (!whole(a1, 0, UINT32_MAX)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (!whole(a2, INT32_MIN, INT32_MAX)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } if (!slice(a3, &v0, &n0)) { status = RM_ACOUSTICS_INVALID_INPUT; goto done; } status = rm_acoustics_##name((int32_t)a0, (uint32_t)a1, (int32_t)a2, v0, n0, &value, NULL);  if (status == 0) { (void)finish(0, (double)value); } done: free(v0); if (status != 0) { return finish(status, 0); } return &result; }
#define S28_TYPES "QBBBQ$"
/* Uncertain forms: one row of value, std_dev and a note; the note names the input of a warning. */
static _Thread_local XCHAR note_cells[160];
static void note_text(XLOPER12 *cell, const char *kind, const char *help, int32_t position) {
    size_t length = strlen(kind);
    if (length > 40) { length = 40; }
    for (size_t at = 0; at < length; ++at) { note_cells[at + 1] = (XCHAR)(unsigned char)kind[at]; }
    const char *name = strstr(help, "Inputs: ");
    if (name != NULL && position > 0) {
        name += 8;
        for (int32_t skipped = 1; skipped < position && name != NULL; ++skipped) { name = strchr(name, ','); if (name != NULL) { ++name; } }
        if (name != NULL) {
            note_cells[++length] = (XCHAR)':'; note_cells[++length] = (XCHAR)' ';
            for (; *name != '\0' && *name != ',' && *name != '.' && length < 100; ++name) { note_cells[++length] = (XCHAR)(unsigned char)*name; }
        }
    }
    note_cells[0] = (XCHAR)length; cell->xltype = xltypeStr; cell->val.str = note_cells;
}
static XLOPER12 *measured_row(int32_t status, const double *out, int32_t note, const char *help) {
    static _Thread_local XLOPER12 row[3];
    if (status != RM_ACOUSTICS_OK) { result.xltype = xltypeErr; result.val.err = xlerrNum;
        const int32_t kind = rm_acoustics_error_kind(status);
        if (kind != RM_ACOUSTICS_INVALID_INPUT && kind != RM_ACOUSTICS_NO_VALUE && (kind & 255) < 16) { result.val.err = xlerrValue; }
        return &result; }
    const int32_t kind = note & 255;
    row[0].xltype = xltypeNum; row[0].val.num = out[0]; row[1].xltype = xltypeNum; row[1].val.num = out[1];
    row[2].xltype = xltypeStr; note_cells[0] = 0; row[2].val.str = note_cells;
    if (kind == RM_ACOUSTICS_NOTE_NEAR_LIMIT) { note_text(&row[2], "near_limit", help, note >> 8); }
    if (kind == RM_ACOUSTICS_NOTE_UNAVAILABLE) {
        row[0].xltype = xltypeErr; row[0].val.err = xlerrNA; row[1].xltype = xltypeErr; row[1].val.err = xlerrNA;
        note_text(&row[2], "unavailable", help, note >> 8); }
    result.xltype = xltypeMulti; result.val.array.lparray = row; result.val.array.rows = 1; result.val.array.columns = 3;
    return &result;
}
#define UQ(name, help, args, call) __declspec(dllexport) XLOPER12 *WINAPI xll_##name args; XLOPER12 *WINAPI xll_##name args { rm_measured_out out = {0}; \
    const int32_t status = rm_acoustics_##name call; const double pair[2] = {out.value, out.std_dev}; return measured_row(status, pair, out.note, help); }
#define M(v, s) ((rm_measured){(v), (s)})
#define U1(name, help) UQ(name, help, (double a0, double s0), (M(a0, s0), &out, NULL))
#define U1_TYPES "QBB$"
#define U2(name, help) UQ(name, help, (double a0, double a1, double s0, double s1), (M(a0, s0), M(a1, s1), &out, NULL))
#define U2_TYPES "QBBBB$"
#define U3(name, help) UQ(name, help, (double a0, double a1, double a2, double s0, double s1, double s2), (M(a0, s0), M(a1, s1), M(a2, s2), &out, NULL))
#define U3_TYPES "QBBBBBB$"
#define U4(name, help) UQ(name, help, (double a0, double a1, double a2, double a3, double s0, double s1, double s2, double s3), (M(a0, s0), M(a1, s1), M(a2, s2), M(a3, s3), &out, NULL))
#define U4_TYPES "QBBBBBBBB$"
#define U5(name, help) UQ(name, help, (double a0, double a1, double a2, double a3, double a4, double s0, double s1, double s2, double s3, double s4), (M(a0, s0), M(a1, s1), M(a2, s2), M(a3, s3), M(a4, s4), &out, NULL))
#define U5_TYPES "QBBBBBBBBBB$"
/* The weighting code is a whole number and has no standard deviation. */
#define UW(name, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, double a1, double s1); XLOPER12 *WINAPI xll_##name(double a0, double a1, double s1) { rm_measured_out out = {0}; \
    if (!whole(a0, INT32_MIN, INT32_MAX)) { return finish(RM_ACOUSTICS_INVALID_INPUT, 0); } \
    const int32_t status = rm_acoustics_##name((int32_t)a0, M(a1, s1), &out, NULL); const double pair[2] = {out.value, out.std_dev}; return measured_row(status, pair, out.note, help); }
#define UW_TYPES "QBBB$"
#include "loudness_udf.h"
#define UDF(name, id, shape, help) shape(name, help)
#include "udf_list.h"
#undef UDF
static const struct { const char *procedure; const char *name; const char *types; const char *help; } rows[] = {
#define UDF(name, id, shape, help) {"xll_" #name, "ACOUSTICS." #id, shape##_TYPES, help},
#include "udf_list.h"
#undef UDF
};
static XLOPER12 registration_ids[sizeof(rows) / sizeof(rows[0])];
static size_t registered;
static int string(XLOPER12 *operand, XCHAR *buffer, size_t capacity, const char *text) {
    size_t length = 0;
    while (length + 1 < capacity && text[length] != '\0') {
        buffer[length + 1] = (XCHAR)(unsigned char)text[length]; ++length;
    }
    if (length + 1 >= capacity) { return 0; }
    buffer[0] = (XCHAR)length; operand->xltype = xltypeStr; operand->val.str = buffer; return 1;
}
static int register_row(size_t index, XLOPER12 *module) {
    XLOPER12 values[10] = {0}; XLOPER12 *args[10]; XCHAR texts[10][256];
    const char *const strings[10] = {"", rows[index].procedure, rows[index].types, rows[index].name,
        "",
        "", "ricemath acoustics", "", "", rows[index].help};
    for (size_t i = 0; i < 10; ++i) {
        if (!string(&values[i], texts[i], 256, strings[i])) { return 0; }
        args[i] = &values[i];
    }
    XLOPER12 macro_type = {.val.num = 1, .xltype = xltypeNum};
    args[0] = module; args[5] = &macro_type;
    return callback(xlfRegister, 10, args, &registration_ids[index]) == xlretSuccess && registration_ids[index].xltype == xltypeNum;
}
int WINAPI xlAutoClose(void) {
    while (callback != NULL && registered > 0) {
        --registered; XLOPER12 *args[] = {&registration_ids[registered]}; XLOPER12 ignored = {0};
        (void)callback(xlfUnregister, 1, args, &ignored);
    }
    return 1;
}
int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    if (address == NULL) { return 0; }
    memcpy((void *)&callback, (const void *)&address, sizeof(callback));
    (void)xlAutoClose();
    XLOPER12 module = {0};
    if (callback(xlGetName, 0, NULL, &module) != xlretSuccess) { return 0; }
    for (size_t i = 0; i < sizeof(rows) / sizeof(rows[0]); ++i) {
        if (!register_row(i, &module)) { break; }
        ++registered;
    }
    XLOPER12 *args[] = {&module}; (void)callback(xlFree, 1, args, NULL);
    if (registered != sizeof(rows) / sizeof(rows[0])) { (void)xlAutoClose(); return 0; }
    return 1;
}
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static XCHAR name[] = {18, 'r', 'i', 'c', 'e', 'm', 'a', 't', 'h', ' ', 'a', 'c', 'o', 'u', 's', 't', 'i', 'c', 's'};
    result.xltype = xltypeErr; result.val.err = xlerrValue;
    if (action != NULL && action->xltype == xltypeNum && action->val.num == 1.0) {
        result.xltype = xltypeStr; result.val.str = name;
    }
    return &result;
}
