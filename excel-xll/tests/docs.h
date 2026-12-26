/* Given the guide, When exported UDFs run, Then names and example output agree. */
static int docs_example(HMODULE module, char lines[4][256]) {
    static const struct { const char *function; const char *formula; double first; double second; } examples[] = {
        {"db_from_power_ratio", "ACOUSTICS.DB_FROM_POWER_RATIO(2)", 2, 0},
        {"speed_of_sound_air", "ACOUSTICS.SPEED_OF_SOUND_AIR(293.15)", 293.15, 0},
        {"power_ratio_from_db", "ACOUSTICS.POWER_RATIO_FROM_DB(10)", 10, 0},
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
    (void)fprintf(stderr, "XLL document example line %llu: expected [%s], found [%s]\n", (unsigned long long)number, expected, actual);
    return 1;
}
static int docs_names(const char *document) {
    static const char *const names[] = {
#define UDF(name, id, shape, help) "| `ACOUSTICS." #id "` |",
#include "udf_list.h"
#undef UDF
    };
    int errors = 0;
    for (size_t i = 0; i < sizeof(names) / sizeof(names[0]); ++i) {
        const char *row = strstr(document, names[i]);
        if (row == NULL || strstr(row + strlen(names[i]), names[i]) != NULL) {
            (void)fprintf(stderr, "XLL document: expected one function row %s\n", names[i]); ++errors;
        }
    }
    return errors;
}
static int docs_requirements(const char *document) {
    static const char *const required[] = {"not signed", "Unblock", "SmartScreen", "owner steps", "public reference", "no Microsoft SDK", "CC BY 4.0", "size checks"};
    int errors = 0;
    for (size_t i = 0; i < sizeof(required) / sizeof(required[0]); ++i) {
        if (strstr(document, required[i]) == NULL) {
            (void)fprintf(stderr, "XLL document: missing %s\n", required[i]); ++errors;
        }
    }
    if (strstr(document, "TODO") != NULL) { (void)fprintf(stderr, "XLL document: unfinished text\n"); ++errors; }
    return errors;
}
static int docs_output(const char *document, char expected[4][256]) {
    const char marker[] = "<!-- expected output of the XLL harness example -->\n```text\n";
    const char *cursor = strstr(document, marker);
    if (cursor == NULL) { (void)fprintf(stderr, "XLL document: missing example marker and text fence\n"); return 1; }
    cursor += strlen(marker);
    for (size_t i = 0; i < 5; ++i) {
        const char *end = strchr(cursor, '\n');
        if (end == NULL || (size_t)(end - cursor) >= 4096) {
            (void)fprintf(stderr, "XLL document example line %llu: missing or too long\n", (unsigned long long)(i + 1)); return 1;
        }
        char actual[4096];
        const size_t length = (size_t)(end - cursor);
        memcpy(actual, cursor, length); actual[length] = '\0';
        if (docs_output_line(actual, i < 4 ? expected[i] : "```", i + 1) != 0) { return 1; }
        cursor = end + 1;
    }
    return 0;
}
static int docs_check(HMODULE module) {
    char expected[4][256] = {{0}};
    if (docs_example(module, expected) != 0) { return 1; }
    FILE *document = fopen("docs/excel-xll.md", "r");
    if (document == NULL) { (void)fprintf(stderr, "XLL document: cannot open docs/excel-xll.md\n"); return 1; }
    char *text = calloc(65536, 1);
    if (text == NULL) { (void)fclose(document); return 1; }
    const size_t length = fread(text, 1, 65535, document);
    int errors = 0;
    if (length == 65535 || ferror(document)) { ++errors; }
    if (fclose(document) != 0) { ++errors; }
    errors += docs_names(text) + docs_requirements(text) + docs_output(text, expected);
    free(text);
    return errors;
}
