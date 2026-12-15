/* Given the guide, When exported UDFs run, Then names and example output agree. */
static int docs_example(HMODULE module, char lines[4][256]) {
    static const struct { const char *function; const char *formula; double first; double second; } examples[] = {
        {"db_from_power_ratio", "ACOUSTICS.DB_FROM_POWER_RATIO(2)", 2, 0},
        {"speed_of_sound_air", "ACOUSTICS.SPEED_OF_SOUND_AIR(293.15)", 293.15, 0},
        {"wavelength", "ACOUSTICS.WAVELENGTH(343;1000)", 343, 1000},
        {"db_from_power_ratio", "ACOUSTICS.DB_FROM_POWER_RATIO(-1)", -1, 0}
    };
    for (size_t i = 0; i < 4; ++i) {
        XLOPER12 args[8] = {0};
        scalar(args, 0, examples[i].first); scalar(args, 1, examples[i].second);
        const XLOPER12 *value = invoke(module, examples[i].function, args);
        if (value == NULL) { (void)fprintf(stderr, "XLL example: missing %s\n", examples[i].function); return 1; }
        int written = 0;
        if (i < 3 && value->xltype == xltypeNum) {
            written = snprintf(lines[i], 256, "%s = %.12g", examples[i].formula, value->val.num);
        } else if (i == 3 && value->xltype == xltypeErr && value->val.err == xlerrNum) {
            written = snprintf(lines[i], 256, "%s = #NUM!", examples[i].formula);
        } else { (void)fprintf(stderr, "XLL example: unexpected result for %s\n", examples[i].formula); return 1; }
        if (written < 0 || written >= 256) { return 1; }
        (void)puts(lines[i]);
    }
    return 0;
}
/* Given an edited output line, When checked, Then report the first differing line. */
static int docs_output_line(const char *actual, const char *expected, size_t number) {
    if (strcmp(actual, expected) == 0) { return 0; }
    (void)fprintf(stderr, "XLL document example line %zu: expected [%s], found [%s]\n", number, expected, actual);
    return 1;
}
static int docs_check(HMODULE module) {
    char expected[4][256] = {{0}};
    if (docs_example(module, expected) != 0) { return 1; }
    FILE *document = fopen("docs/excel-xll.md", "r");
    if (document == NULL) { (void)fprintf(stderr, "XLL document: cannot open docs/excel-xll.md\n"); return 1; }
    static const char *const names[] = {
#define UDF(name, id, shape, help) "| `ACOUSTICS." #id "` |",
#include "udf_list.h"
#undef UDF
    };
    static const char *const required[] = {"not signed", "Unblock", "SmartScreen", "owner steps", "public reference", "no Microsoft SDK", "CC BY 4.0", "size checks"};
    unsigned int found[sizeof(names) / sizeof(names[0])] = {0};
    unsigned int present[sizeof(required) / sizeof(required[0])] = {0};
    char line[4096];
    size_t output_line = 0;
    int state = 0; int errors = 0; int differing = 0;
    while (fgets(line, sizeof(line), document) != NULL) {
        line[strcspn(line, "\r\n")] = '\0';
        for (size_t i = 0; i < sizeof(names) / sizeof(names[0]); ++i) {
            if (strstr(line, names[i]) == line) { ++found[i]; }
        }
        for (size_t i = 0; i < sizeof(required) / sizeof(required[0]); ++i) {
            if (strstr(line, required[i]) != NULL) { present[i] = 1; }
        }
        if (strstr(line, "TODO") != NULL) { (void)fprintf(stderr, "XLL document: unfinished line: %s\n", line); ++errors; }
        if (state == 0 && strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) { state = 1; }
        else if (state == 1) {
            if (strcmp(line, "```text") != 0) { (void)fprintf(stderr, "XLL document: expected text fence, found [%s]\n", line); ++errors; }
            state = 2;
        } else if (state == 2) {
            if (strcmp(line, "```") == 0) { state = 3; }
            else {
                if (!differing) { differing = docs_output_line(line, output_line < 4 ? expected[output_line] : "<end of example>", output_line + 1); }
                ++output_line;
            }
        }
    }
    if (ferror(document)) { ++errors; }
    if (fclose(document) != 0) { ++errors; }
    if (state != 3 || output_line != 4) { (void)fprintf(stderr, "XLL document: incomplete example (%zu lines, state %d)\n", output_line, state); ++errors; }
    for (size_t i = 0; i < sizeof(names) / sizeof(names[0]); ++i) {
        if (found[i] != 1) { (void)fprintf(stderr, "XLL document: expected one function row %s, found %u\n", names[i], found[i]); ++errors; }
    }
    for (size_t i = 0; i < sizeof(required) / sizeof(required[0]); ++i) {
        if (present[i] == 0) { (void)fprintf(stderr, "XLL document: missing %s\n", required[i]); ++errors; }
    }
    return errors + differing;
}
