/* Native Excel registration and scalar adapters over the C ABI. */
#include "xll_abi.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include "ricemath_acoustics.h"
#include <string.h>
#include <stddef.h>
#include <stdint.h>

static xll_callback callback;
static _Thread_local XLOPER12 result;
static XLOPER12 *finish(int32_t status, double value) {
    const int32_t kind = rm_acoustics_error_kind(status);
    result.xltype = status == RM_ACOUSTICS_OK ? xltypeNum : xltypeErr;
    if (status == RM_ACOUSTICS_OK) { result.val.num = value; }
    else { result.val.err = (kind == RM_ACOUSTICS_INVALID_INPUT || kind == RM_ACOUSTICS_NO_VALUE) ? xlerrNum : xlerrValue; }
    return &result;
}
#define ONE(name) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a); \
    XLOPER12 *WINAPI xll_##name(double a) { \
        double value = 0; const int32_t status = rm_acoustics_##name(a, &value, NULL); return finish(status, value); }
#define TWO(name) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a, double b); \
    XLOPER12 *WINAPI xll_##name(double a, double b) { \
        double value = 0; const int32_t status = rm_acoustics_##name(a, b, &value, NULL); return finish(status, value); }
#define UDF(name, id, shape, help) shape(name)
#include "udf_list.h"
#undef UDF
#define ONE_TYPES "QB$"
#define TWO_TYPES "QBB$"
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
    const char *const argument_names[] = {"temperature", "temperature,pressure", "vapourFraction", "vapourFraction"};
    XLOPER12 values[10] = {0}; XLOPER12 *args[10]; XCHAR texts[10][256];
    const char *const strings[10] = {"", rows[index].procedure, rows[index].types, rows[index].name,
        argument_names[index],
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
