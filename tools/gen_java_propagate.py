"""Generate the Java measured overloads and shared propagate methods of Acoustics.java.

Reads the f64 measured calls of capi/include/ricemath_acoustics_uncertain.h and rewrites the block
between the BEGIN and END markers in java/src/main/java/com/ricemath/acoustics/Acoustics.java.
Usage: python3 -I tools/gen_java_propagate.py [--check]
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_acoustics_uncertain.h"
TARGET = ROOT / "java/src/main/java/com/ricemath/acoustics/Acoustics.java"
BEGIN = "    // BEGIN GENERATED MEASURED OVERLOADS: python3 -I tools/gen_java_propagate.py"
END = "    // END GENERATED MEASURED OVERLOADS"
CALL = re.compile(
    r"^int32_t rm_acoustics_(\w+?)_u\((.*), rm_measured_out \*out, "
    r"rm_acoustics_error_detail \*detail\);$"
)

LOOKUP = """
    private static Entry entry(String function, boolean weighting) {
        Entry e = PROPAGATE.get(function);
        if (e == null || e.weighting() != weighting) {
            throw new AcousticsException(AcousticsException.Kind.INVALID_INPUT, "function",
                    "no measured call named " + function);
        }
        return e;
    }

    /** Propagate measured inputs through a plain function, selected by its Java name.
     * @param function the Java method name, for example airDensity
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the name is unknown or the C library rejects the call
     */
    public static MeasuredResult propagate(String function, double[] values, double[] stdDevs,
            double[][] correlation) {
        Entry e = entry(function, false);
        return Native.propagate(e.function(), function, null, e.inputs(), values, stdDevs,
                correlation);
    }

    /** Propagate measured inputs through a plain function that has a leading selector.
     * @param function the Java method name, for example frequencyWeighting
     * @param weighting the selector, as in the plain call
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the name is unknown or the C library rejects the call
     */
    public static MeasuredResult propagate(String function, int weighting, double[] values,
            double[] stdDevs, double[][] correlation) {
        Entry e = entry(function, true);
        return Native.propagate(e.function(), function, weighting, e.inputs(), values, stdDevs,
                correlation);
    }
"""


def camel(snake: str) -> str:
    """Convert a snake_case name to camelCase."""
    head, *rest = snake.split("_")
    return head + "".join(w.capitalize() for w in rest)


def parse() -> list:
    """Read the f64 measured calls from the C header."""
    calls = []
    for line in HEADER.read_text(encoding="utf-8").splitlines():
        m = CALL.match(line)
        if not m or m.group(1).endswith("_f32"):
            continue
        weighting = False
        inputs = []
        for part in m.group(2).split(", "):
            kind, name = part.rsplit(" ", 1)
            if kind == "int32_t":
                weighting = True
            elif kind == "rm_measured":
                inputs.append(camel(name))
            else:
                raise SystemExit("unknown parameter type: " + part)
        calls.append((m.group(1), weighting, inputs))
    return calls


def method(snake: str, inputs: list, *, weighting: bool) -> str:
    """Return the Java source of one measured overload."""
    name = camel(snake)
    lead_doc = (
        "     * @param weighting the weighting selector, as in the plain call\n"
        if weighting
        else ""
    )
    lead_sig = "int weighting, " if weighting else ""
    lead_arg = "weighting, " if weighting else ""
    doc_in = "".join(f"     * @param {i} measured {i}\n" for i in inputs)
    sig = ", ".join("Measured " + i for i in inputs)
    vals = ", ".join(i + ".value()" for i in inputs)
    sds = ", ".join(i + ".stdDev()" for i in inputs)
    return (
        "\n    /** " + name + " with measured inputs and no correlation (the identity matrix).\n"
        + lead_doc + doc_in
        + "     * @return the value, standard deviation, gradient and warnings\n"
        + "     * @throws AcousticsException if the C library rejects the call\n     */\n"
        + "    public static MeasuredResult " + name + "(" + lead_sig + sig + ") {\n"
        + '        return propagate("' + name + '", ' + lead_arg + "new double[] {" + vals
        + "}, new double[] {" + sds + "}, null);\n    }\n"
    )


def table(calls: list) -> str:
    """Return the Java lookup table of the measured calls."""
    rows = []
    for snake, weighting, inputs in calls:
        names = ", ".join('"' + i + '"' for i in inputs)
        flag = "true" if weighting else "false"
        rows.append(
            f'        Map.entry("{camel(snake)}", '
            f'new Entry("{snake}", {flag}, new String[] {{{names}}}))'
        )
    return (
        "\n    private record Entry(String function, boolean weighting, String[] inputs) {}\n\n"
        "    private static final Map<String, Entry> PROPAGATE = Map.ofEntries(\n"
        + ",\n".join(rows) + ");\n"
    )


def main() -> None:
    """Rewrite or check the generated block."""
    calls = parse()
    methods = "".join(method(c[0], c[2], weighting=c[1]) for c in calls)
    block = BEGIN + "\n" + table(calls) + LOOKUP + methods + END + "\n"
    text = TARGET.read_text(encoding="utf-8")
    if BEGIN in text:
        a = text.index(BEGIN)
        b = text.index(END) + len(END) + 1
        new = text[:a] + block + text[b:]
    else:
        i = text.rstrip().rfind("}")
        new = text[:i] + "\n" + block + text[i:]
    if "import java.util.Map;" not in new:
        pkg = "package com.ricemath.acoustics;\n"
        new = new.replace(pkg, pkg + "\nimport java.util.Map;\n", 1)
    if "--check" in sys.argv:
        if new != text:
            print("not current: " + str(TARGET.relative_to(ROOT)))
            sys.exit(1)
        return
    TARGET.write_text(new, encoding="utf-8")
    print(len(calls), "functions")


main()
