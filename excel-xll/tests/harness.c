/* Given the XLL, verify registration and C-result bits through the Windows loader. */
#include "xll_abi.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include "ricemath_acoustics.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>
#include <wchar.h>
#include <stringapiset.h>
#include <winnls.h>
#include <errhandlingapi.h>

#include "replay.h"
static int failures;
#define ROW_COUNT (sizeof(expected_rows) / sizeof(expected_rows[0]))
static int reject_registration;
static int frees;
static int unregistrations;
static const struct { const char *name; const char *procedure; const char *types; } expected_rows[] = {
#define UDF(name, id, shape, help) {#id, "xll_" #name, shape##_TYPES},
#include "udf_list.h"
#undef UDF
};
static unsigned int registrations[ROW_COUNT];
static void check(int condition) { if (!condition) { ++failures; } }
static int text_is(const XLOPER12 *value, const char *text) {
    if (value->xltype != xltypeStr || value->val.str == NULL) { return 0; }
    const size_t length = strlen(text);
    if (value->val.str[0] != length) { return 0; }
    for (size_t i = 0; i < length; ++i) {
        if (value->val.str[i + 1] != (XCHAR)(unsigned char)text[i]) { return 0; }
    }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result);
int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR filename[] = {8, 't', 'e', 's', 't', '.', 'x', 'l', 'l'};
    if (function == xlGetName) { check(count == 0); result->xltype = xltypeStr; result->val.str = filename; return xlretSuccess; }
    if (function == xlFree) { check(count == 1); ++frees; return xlretSuccess; }
    if (function == xlCoerce && count >= 1) { *result = *args[0]; result->xltype |= 0x1000U; return xlretSuccess; }
    if (function == xlfUnregister) { check(count == 1); ++unregistrations; return xlretSuccess; }
    if (function != xlfRegister || count < 10) { ++failures; return 1; }
    for (size_t i = 0; i < ROW_COUNT; ++i) {
        if (!text_is(args[1], expected_rows[i].procedure)) { continue; }
        char name[80] = "ACOUSTICS.";
        check(snprintf(name, sizeof(name), "ACOUSTICS.%s", expected_rows[i].name) > 0);
        check(text_is(args[0], "test.xll"));
        check(text_is(args[2], expected_rows[i].types));
        check(text_is(args[3], name));
        check(text_is(args[6], "ricemath acoustics"));
        check(args[5]->xltype == xltypeNum && args[5]->val.num > 0.0);
        check(args[9]->xltype == xltypeStr && args[9]->val.str[0] > 0);
        ++registrations[i]; result->xltype = xltypeNum; result->val.num = (double)i + 1.0;
        return reject_registration != 0 && i == 1 ? 1 : xlretSuccess;
    }
    ++failures; return 1;
}
static FARPROC symbol(HMODULE module, const char *name) {
    FARPROC address = GetProcAddress(module, name);
    check(address != NULL); return address;
}
static uint64_t bits(double value) {
    uint64_t representation = 0; memcpy(&representation, &value, sizeof(value)); return representation;
}
static void unary(HMODULE module, const char *name, double valid, int32_t (*core)(double, double *, rm_acoustics_error_detail *)) {
    XLOPER12 *(WINAPI *function)(double) = NULL;
    FARPROC address = symbol(module, name); memcpy((void *)&function, (const void *)&address, sizeof(function));
    if (function == NULL) { return; }
    double expected = 0; check(core(valid, &expected, NULL) == RM_ACOUSTICS_OK);
    const XLOPER12 *result = function(valid);
    check(result != NULL);
    if (result == NULL) { return; }
    check(result->xltype == xltypeNum && bits(expected) == bits(result->val.num));
    result = function(-1); check(result->xltype == xltypeErr && result->val.err == xlerrNum);
}
/* Given the loaded XLL, its version text equals the linked C library version. */
static void version_text(HMODULE module) {
    XLOPER12 *(WINAPI *function)(void) = NULL;
    FARPROC address = symbol(module, "xll_version");
    memcpy((void *)&function, (const void *)&address, sizeof(function));
    if (function == NULL) { return; }
    check(text_is(function(), rm_acoustics_version()));
    check(text_is(function(), rm_acoustics_version()));
}
static void density(HMODULE module) {
    XLOPER12 *(WINAPI *function)(double, double) = NULL;
    FARPROC address = symbol(module, "xll_air_density"); memcpy((void *)&function, (const void *)&address, sizeof(function));
    if (function == NULL) { return; }
    double expected = 0; check(rm_acoustics_air_density(293.15, 101325, &expected, NULL) == RM_ACOUSTICS_OK);
    const XLOPER12 *result = function(293.15, 101325);
    check(result->xltype == xltypeNum && bits(expected) == bits(result->val.num));
    result = function(0, 101325); check(result->xltype == xltypeErr && result->val.err == xlerrNum);
    result = function(293.15, -1); check(result->xltype == xltypeErr && result->val.err == xlerrNum);
    result = function(1e-300, 1e300); check(result->xltype == xltypeErr && result->val.err == xlerrNum);
}
static void integer_limits(HMODULE module) {
    XLOPER12 a[8] = {0}; scalar(a, 0, 3); scalar(a, 1, 9007199254740994.0);
    const double large[] = {3, 9007199254740994.0}; const double edge[] = {3, 9007199254740992.0};
    check(oversized_integer(14, large, 2)); check(!oversized_integer(14, edge, 2)); check(!oversized_integer(6, large, 2));
    const XLOPER12 *r = invoke(module, "exact_centre_frequency", a); check(r != NULL && r->xltype == xltypeErr && r->val.err == xlerrNum);
}
/* Given a two-row range, When slice UDFs run, Then C bits match and cells stay intact. */
static void range_contracts(HMODULE module) {
    const double levels[] = {40, 70, 50, 60};
    XLOPER12 a[8] = {0}; range(a, 0, levels, 4); scalar(a, 1, 25);
    double expected = 0; double sorted[4]; memcpy(sorted, levels, sizeof(sorted));
    check(rm_acoustics_db_sum(levels, 4, &expected, NULL) == RM_ACOUSTICS_OK);
    check(matches(invoke(module, "db_sum", a), &expected, 1, 0));
    check(rm_acoustics_exceedance_level(sorted, 4, 25, &expected, NULL) == RM_ACOUSTICS_OK);
    check(matches(invoke(module, "exceedance_level", a), &expected, 1, 0));
    for (size_t i = 0; i < 4; ++i) {
        check(a[0].val.array.lparray[i].xltype == xltypeNum);
        check(bits(a[0].val.array.lparray[i].val.num) == bits(levels[i]));
    }
    a[0].val.array.lparray[1].xltype = xltypeErr;
    const XLOPER12 *r = invoke(module, "db_sum", a);
    check(r != NULL && r->xltype == xltypeErr && r->val.err == xlerrNum);
    free(a[0].val.array.lparray);
}
/* Given fractional or out-of-range integers, When converted, Then Excel gets #NUM!. */
static void checked_integers(HMODULE module) {
    const char *const names[] = {"exact_centre_frequency", "band_edges", "band_index", "frequency_weighting"};
    const double invalid[] = {-1, 0.5, 4294967296.0, 9007199254740994.0};
    XLOPER12 a[8] = {0}; scalar(a, 1, 1000);
    for (size_t i = 0; i < sizeof(names) / sizeof(names[0]); ++i) {
        for (size_t j = 0; j < sizeof(invalid) / sizeof(invalid[0]); ++j) {
            scalar(a, 0, invalid[j]);
            const XLOPER12 *r = invoke(module, names[i], a);
            check(r != NULL && r->xltype == xltypeErr && r->val.err == xlerrNum);
        }
    }
}
/* Given C status kinds, When replay compares errors, Then only input/no-value map to #NUM!. */
static void error_mapping(void) {
    XLOPER12 error = {.val.err = xlerrNum, .xltype = xltypeErr};
    check(matches(&error, NULL, 0, RM_ACOUSTICS_INVALID_INPUT));
    check(matches(&error, NULL, 0, RM_ACOUSTICS_NO_VALUE + 256));
    error.val.err = xlerrValue;
    const int statuses[] = {RM_ACOUSTICS_NULL_POINTER, RM_ACOUSTICS_PANIC, RM_ACOUSTICS_UNKNOWN_ERROR, 256, 511};
    for (size_t i = 0; i < sizeof(statuses) / sizeof(statuses[0]); ++i) {
        check(matches(&error, NULL, 0, statuses[i]));
    }
}
#include "docs.h"
#include "uncertain.h"
#include "loudness.h"
int main(int argc, char **argv) {
    if (argc < 3) { return 1; }
    wchar_t path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; }
    HMODULE module = LoadLibraryW(path);
    if (module == NULL) { (void)fprintf(stderr, "XLL load failed: %lu\n", GetLastError()); return 1; }
    int (WINAPI *open_addin)(void) = NULL;
    int (WINAPI *close_addin)(void) = NULL;
    FARPROC address = symbol(module, "xlAutoOpen"); memcpy((void *)&open_addin, (const void *)&address, sizeof(open_addin));
    address = symbol(module, "xlAutoClose"); memcpy((void *)&close_addin, (const void *)&address, sizeof(close_addin));
    if (open_addin == NULL || close_addin == NULL) { return 1; }
    XLOPER12 *(WINAPI *manager)(const XLOPER12 *) = NULL;
    address = symbol(module, "xlAddInManagerInfo12"); memcpy((void *)&manager, (const void *)&address, sizeof(manager));
    if (manager == NULL) { return 1; }
    const XLOPER12 action = {.val.num = 1, .xltype = xltypeNum};
    check(text_is(manager(&action), "ricemath acoustics"));
    check(manager(NULL)->xltype == xltypeErr);
    check(open_addin() == 1);
    failures += replay_coverage(module);
    failures += docs_check(module);
    failures += uncertain_check(module);
    failures += loudness_check(module);
    for (size_t i = 0; i < ROW_COUNT; ++i) { check(registrations[i] == 1); }
    unary(module, "xll_speed_of_sound_air", 293.15, rm_acoustics_speed_of_sound_air);
    density(module);
    version_text(module);
    unary(module, "xll_molar_mass_humid_air", 0.01, rm_acoustics_molar_mass_humid_air);
    unary(module, "xll_heat_capacity_ratio_humid_air", 0.01, rm_acoustics_heat_capacity_ratio_humid_air);
    failures += sos_capacity_contract(module);
    error_mapping(); integer_limits(module); checked_integers(module); range_contracts(module); failures += replay(module, argv[2]);
    check(close_addin() == 1); reject_registration = 1; check(open_addin() == 0);
     check(unregistrations == (int)ROW_COUNT + 1); check(close_addin() == 1); check(FreeLibrary(module) != 0);
    (void)printf("XLL: %llu registrations, numeric bits, invalid inputs, registration failure: %d failures\n", (unsigned long long)ROW_COUNT, failures);
    return failures == 0 ? 0 : 1;
}
