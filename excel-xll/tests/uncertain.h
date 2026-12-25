/* Given the reference table, When the _U functions run, Then value and std_dev agree with it. */
#include <math.h>
static int cell_is_number(const XLOPER12 *row, size_t i) { return row[i].xltype == xltypeNum; }
static int note_is(const XLOPER12 *cell, const char *text) { return text_is(cell, text); }
static int uncertain_row(HMODULE module, const char *name, const double *x, size_t n, double want) {
    if (n == 0) { return 1; }
    char under[96]; (void)snprintf(under, sizeof(under), "%s_u", name);
    XLOPER12 a[12] = {0}; XLOPER12 b[12] = {0};
    for (size_t i = 0; i < n; ++i) { scalar(a, i, x[i]); scalar(a, n + i, i == 0 ? 1e-6 * fabs(x[0]) : 0.0); scalar(b, i, x[i]); }
    const XLOPER12 *plain = invoke(module, name, b);
    const int plain_ok = plain != NULL && plain->xltype == xltypeNum;
    const double value = plain_ok ? plain->val.num : 0.0;
    const XLOPER12 *got = invoke(module, under, a);
    if (!plain_ok || got == NULL) { (void)fprintf(stderr, "XLL uncertain: no result for %s\n", name); return 1; }
    if (got->xltype != xltypeMulti || got->val.array.rows != 1 || got->val.array.columns != 3) { (void)fprintf(stderr, "XLL uncertain: shape of %s\n", under); return 1; }
    const XLOPER12 *row = got->val.array.lparray;
    int bad = !cell_is_number(row, 0) || !cell_is_number(row, 1) || replay_bits(row[0].val.num) != replay_bits(value) || !note_is(&row[2], "");
    const double expected = fabs(want) * 1e-6 * fabs(x[0]);
    bad = bad || !(fabs(row[1].val.num - expected) <= 1e-9 * (expected > 1.0 ? expected : 1.0));
    if (bad) { (void)fprintf(stderr, "XLL uncertain: %s differs from the reference\n", under); }
    return bad;
}
static int uncertain_edges(HMODULE module) {
    int bad = 0; XLOPER12 a[4] = {0};
    scalar(a, 0, 1.0); scalar(a, 1, 0.6);
    const XLOPER12 *closeby = invoke(module, "speed_of_sound_air_u", a);
    bad += closeby == NULL || closeby->xltype != xltypeMulti || !note_is(&closeby->val.array.lparray[2], "near_limit: temperature");
    scalar(a, 0, 293.15); scalar(a, 1, 0.0);
    const XLOPER12 *exact = invoke(module, "speed_of_sound_air_u", a);
    bad += exact == NULL || exact->xltype != xltypeMulti || exact->val.array.lparray[1].val.num != 0.0 || !note_is(&exact->val.array.lparray[2], "");
    scalar(a, 1, -1.0);
    const XLOPER12 *negative = invoke(module, "speed_of_sound_air_u", a);
    bad += negative == NULL || negative->xltype != xltypeErr || negative->val.err != xlerrNum;
    scalar(a, 0, -5.0); scalar(a, 1, 0.0);
    const XLOPER12 *outside = invoke(module, "speed_of_sound_air_u", a);
    bad += outside == NULL || outside->xltype != xltypeErr || outside->val.err != xlerrNum;
    if (bad != 0) { (void)fprintf(stderr, "XLL uncertain: edge cases failed\n"); }
    return bad;
}
static int uncertain_check(HMODULE module) {
    FILE *file = fopen("tests/data/uncertain_reference.tsv", "r");
    if (file == NULL) { (void)fprintf(stderr, "XLL uncertain: cannot open the reference table\n"); return 1; }
    char line[4096]; int errors = 0; size_t rows = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        if (line[0] == '#' || line[0] == '\n') { continue; }
        char *fields[3] = {0}; char *cursor = line; size_t nf = 0;
        while (nf < 3) { fields[nf++] = cursor; char *tab = strchr(cursor, '\t'); if (tab == NULL) { break; } *tab = '\0'; cursor = tab + 1; }
        if (nf < 3) { ++errors; continue; }
        double x[8] = {0}; size_t n = 0;
        for (char *end = fields[1]; n < 8 && *end != '\0'; ) { x[n++] = strtod(end, &end); if (*end == ',') { ++end; } }
        errors += uncertain_row(module, fields[0], x, n, strtod(fields[2], NULL)); ++rows;
    }
    (void)fclose(file);
    errors += (rows < 30); errors += uncertain_edges(module);
    return errors;
}
