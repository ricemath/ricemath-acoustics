/* Own interoperability declarations for 64-bit Windows Excel; no SDK header. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <stddef.h>
#include <stdint.h>
#include <windows.h> // IWYU pragma: export
#ifndef _WIN64
#error This XLL requires 64-bit Windows
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t integer;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char reserved[24];
    } val;
    uint32_t xltype;
};
/* The largest reference member has a 2-byte count followed by a 16-byte
 * rectangle aligned to 4, and rounds to 24 with union alignment 8. The type
 * follows at 24; trailing alignment rounds 28 to 32 bytes. */
_Static_assert(sizeof(XCHAR) == 2, "Excel UTF-16 code unit");
_Static_assert(sizeof(XLOPER12) == 32, "Excel 64-bit operand size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Excel operand type offset");
enum { xltypeNum = 0x0001, xltypeStr = 0x0002, xltypeBool = 0x0004,
       xltypeErr = 0x0010, xltypeMulti = 0x0040, xltypeMissing = 0x0080,
       xltypeNil = 0x0100, xltypeInt = 0x0800, xlbitDLLFree = 0x4000,
       xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0, xlSpecial = 0x4000,
       xlFree = xlSpecial, xlCoerce = xlSpecial | 2, xlGetName = xlSpecial | 9,
       xlfRegister = 149, xlfUnregister = 201 };
/* MdCallBack12 orders its arguments differently from the public Excel12v. */
typedef int (WINAPI *xll_callback)(int, int, XLOPER12 **, XLOPER12 *);
__declspec(dllexport) int WINAPI xlAutoOpen(void);
__declspec(dllexport) int WINAPI xlAutoClose(void);
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
#endif
