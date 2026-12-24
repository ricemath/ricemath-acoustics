#!/usr/bin/env python3
"""Generate the Java measured overloads and Propagate methods of Acoustics.java.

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
CALL = re.compile(r"^int32_t rm_acoustics_(\w+?)_u\((.*), rm_measured_out \*out, rm_acoustics_error_detail \*detail\);$")


def camel(snake):
    head, *rest = snake.split("_")
    return head + "".join(w.capitalize() for w in rest)


def parse():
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
                raise SystemExit(f"unknown parameter type: {part}")
        calls.append((m.group(1), weighting, inputs))
    return calls


def method(snake, weighting, inputs):
    name = camel(snake)
    lead_doc = "     * @param weighting the weighting selector, as in the plain call\n" if weighting else ""
    lead_sig = "int weighting, " if weighting else ""
    lead_arg = "weighting" if weighting else "null"
    doc_in = "".join(f"     * @param {i} measured {i}\n" for i in inputs)
    sig = ", ".join(f"Measured {i}" for i in inputs)
    names = ", ".join(f'"{i}"' for i in inputs)
    vals = ", ".join(f"{i}.value()" for i in inputs)
    sds = ", ".join(f"{i}.stdDev()" for i in inputs)
    args = ", ".join(inputs)
    summary = f"{name} with measured inputs; the value is the plain result."
    out = f'''
    /** {summary}
{lead_doc}{doc_in}     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult {name}({lead_sig}{sig}) {{
        return {name}({"weighting, " if weighting else ""}{args}, (double[][])null);
    }}

    /** {summary}
{lead_doc}{doc_in}     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult {name}({lead_sig}{sig}, double[][] correlation) {{
        return {name}Propagate({"weighting, " if weighting else ""}new double[]{{{vals}}}, new double[]{{{sds}}}, correlation);
    }}

    /** {summary}
{lead_doc}     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult {name}Propagate({lead_sig}double[] values, double[] stdDevs, double[][] correlation) {{
        return Native.propagate("{snake}", "{name}", {lead_arg}, new String[]{{{names}}}, values, stdDevs, correlation);
    }}
'''
    return out


def main():
    calls = parse()
    block = BEGIN + "\n" + "".join(method(*c) for c in calls) + END + "\n"
    text = TARGET.read_text(encoding="utf-8")
    if BEGIN in text:
        a = text.index(BEGIN)
        b = text.index(END) + len(END) + 1
        new = text[:a] + block + text[b:]
    else:
        i = text.rstrip().rfind("}")
        new = text[:i] + "\n" + block + text[i:]
    if "--check" in sys.argv:
        if new != text:
            print("not current: " + str(TARGET.relative_to(ROOT)))
            sys.exit(1)
        return
    TARGET.write_text(new, encoding="utf-8")
    print(f"{len(calls)} functions")


main()
