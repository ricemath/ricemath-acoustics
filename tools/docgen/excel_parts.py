"""Adds the 17 part functions to excel/src/functions.ts, excel/src/register.ts and docs/excel.md.

Run once from the repository root, then run `node excel/tools/addin.mjs functions-json`. The examples run on
target/wasm/acoustics.wasm through excel/tests/lib/doc-examples.ts; the printed cells come from that run.
"""
import json, pathlib, re, subprocess

ROOT = pathlib.Path(__file__).resolve().parents[2]
ONES = lambda n, v="1": ";".join([v] * n)
# id, ts name, wasm member, [(param, kind, unit, meaning, limits)], result kind, result text, plain, example, method
S = [
 ("HIGHEST_BAND_INDEX", "highestBandIndex", "highestBandIndex", [("fraction","n","1","Bands in each octave","Integer in [1, 4294967295]"),("sampleRate","n","Hz","Sample rate","Finite and positive")], "s", "Band index, a whole number.",
  "Tells you the highest octave-fraction band that a sample rate can show.", "=ACOUSTICS.HIGHEST_BAND_INDEX(1,8000)", "It finds the last band whose upper edge is below half of the sample rate."),
 ("CALIBRATION_FACTOR", "calibrationFactor", "calibrationFactor", [("knownRms","n","Pa","Known RMS pressure of the calibrator","Finite and positive"),("samples","r","sample unit","Recording of the calibrator","Nonempty finite range, not all zero")], "s", "Pascal per sample unit.",
  "Gives the factor from sample values to pascal, from a recording of a calibrator.", "=ACOUSTICS.CALIBRATION_FACTOR(1,{1;-1;1;-1})", "It divides the known RMS by the RMS of the samples."),
 ("CALIBRATION_LEVEL_UNCERTAINTY", "calibrationLevelUncertainty", "calibrationLevelU", [("calibration","n","Pa per sample unit","Calibration factor","Finite and positive"),("calibrationU","n","Pa per sample unit","Standard uncertainty of the factor","Finite, not negative")], "s", "Uncertainty in dB.",
  "Gives the uncertainty in dB of a calibration factor that has an uncertainty.", "=ACOUSTICS.CALIBRATION_LEVEL_UNCERTAINTY(1,0.01)", "First order: 20 log10(e) times the uncertainty over the factor. This is the C function `calibration_level_u`. The name has no `_U` ending, because the `_U` functions of this page return a row of value, std_dev and note."),
 ("BAND_BANK_DESIGN", "bandBankDesign", "bandBankDesign", [("fraction","n","1","Bands in each octave","Integer in [1, 4294967295]"),("firstIndex","n","1","Index of the first band","Integer in [-2147483648, 2147483647]"),("order","n","1","Order of the band filters","Integer in [1, 4]"),("sampleRate","n","Hz","Sample rate","Finite and positive"),("bands","n","1","Number of bands","Integer, at least 1")], "c", "Column of numbers: b0,b1,b2,a0,a1,a2 for each section, `order` sections for each band.",
  "Gives the filter sections of a bank of adjacent bands.", "=ACOUSTICS.BAND_BANK_DESIGN(1,0,1,48000,1)", "It designs a Butterworth band-pass filter for each band."),
 ("BAND_BANK_ACCUMULATE", "bandBankAccumulate", "bandBankAccumulate", [("order","n","1","Order of the band filters","Integer in [1, 4]"),("sos","r","1","Sections from BAND_BANK_DESIGN","Six values for each section; a multiple of the order"),("state","r","signal unit","Filter state; zeros for the first part","Two values for each section"),("calibration","n","Pa per sample unit","Factor from sample values to pascal","Finite and positive"),("energy","r","Pa squared","Energy of each band so far; zeros for the first part","One finite value for each band"),("samples","r","sample unit","The part of the recording","Finite range")], "c", "Column of numbers: the new state, then the new energy of each band.",
  "Adds the energy of a part of a recording to the energy of each band.", "=ACOUSTICS.BAND_BANK_ACCUMULATE(1,{1;0;0;1;0;0},{0;0},1,{0},{1;2;2})", "It runs each band filter over the samples and adds the squares. Any split into parts gives the same result as one call."),
 ("BAND_BANK_LEVELS", "bandBankLevels", "bandBankLevels", [("count","n","1","Count of samples that made the energies","Integer, at least 1"),("reference","n","Pa","Reference pressure","Finite and positive"),("energy","r","Pa squared","Summed energy of each band","Finite range, not negative")], "c", "Column of numbers. Levels in dB.",
  "Gives the band levels in dB from the summed energies.", "=ACOUSTICS.BAND_BANK_LEVELS(4,1,{4;8})", "For each band it gives 10 log10 of the mean square (energy over count) over the square of the reference."),
 ("WEIGHTED_ENERGY_ACCUMULATE", "weightedEnergyAccumulate", "weightedEnergyAccumulate", [("sos","r","1","Sections of the weighting filter","Six values for each section"),("state","r","signal unit","Filter state; zeros for the first part","Two values for each section"),("calibration","n","Pa per sample unit","Factor from sample values to pascal","Finite and positive"),("energy","n","Pa squared","Energy so far; 0 for the first part","Finite"),("samples","r","sample unit","The part of the recording","Finite range")], "c", "Column of numbers: the new state, then the new energy as the last cell.",
  "Adds the weighted energy of a part of a recording.", "=ACOUSTICS.WEIGHTED_ENERGY_ACCUMULATE({1;0;0;1;0;0},{0;0},1,0,{1;2})", "It filters each sample, calibrates it and adds the square."),
 ("CHANNEL_WEIGHTS", "channelWeights", "channelWeights", [("layout","n","1","Layout enum: 0 mono, 1 stereo, 2 5.1","One of 0, 1, 2")], "c", "Column of numbers: one weight for each channel.",
  "Gives the weight of each channel of a layout for loudness.", "=ACOUSTICS.CHANNEL_WEIGHTS(2)", "The weights are 1 for the front channels, about 1.41 for the surround channels and 0 for the low frequency channel."),
 ("K_WEIGHTING_DESIGN", "kWeightingDesign", "kWeightingDesign", [("sampleRate","n","Hz","Sample rate","Finite and positive")], "c", "Column of 12 numbers: two sections of b0,b1,b2,a0,a1,a2.",
  "Gives the two filter sections of the K-weighting for loudness.", "=ACOUSTICS.K_WEIGHTING_DESIGN(48000)", "It scales the filter of the Recommendation to the sample rate."),
 ("SEGMENT_LENGTH", "segmentLength", "segmentLength", [("sampleRate","n","Hz","Sample rate","Finite and positive")], "s", "Count of samples.",
  "Gives the count of samples in one segment of 100 ms.", "=ACOUSTICS.SEGMENT_LENGTH(48000)", "It rounds the sample rate over 10."),
 ("SEGMENT_POWERS", "segmentPowers", None, [("sampleRate","n","Hz","Sample rate","Finite and positive"),("weights","r","1","Weight of each channel from CHANNEL_WEIGHTS","One finite value for each channel"),("state","r","signal unit","Filter state; zeros for the first part","Four values for each channel"),("samples","r","full scale 1","One row for each frame and one column for each channel","Finite range")], "c", "Column of numbers: the power of each segment, then the new state (four cells for each channel).",
  "Gives the weighted power of each segment of 100 ms of a programme.", "=ACOUSTICS.SEGMENT_POWERS(100,{1},{0;0;0;0},{" + ONES(20) + "})", "It applies the K-weighting filter to each channel, then gives the weighted mean square of each segment."),
 ("LOUDNESS_FROM_POWER", "loudnessFromPower", "loudnessFromPower", [("power","n","1","Weighted mean square","Finite and positive")], "s", "Loudness in LUFS.",
  "Gives the loudness in LUFS of a weighted power.", "=ACOUSTICS.LOUDNESS_FROM_POWER(0.5)", "It gives -0.691 plus 10 log10 of the power."),
 ("LOUDNESS_FROM_POWER_UNCERTAINTY", "loudnessFromPowerUncertainty", "loudnessFromPowerU", [("power","n","1","Weighted mean square","Finite and positive"),("powerU","n","1","Standard uncertainty of the power","Finite, not negative")], "s", "Uncertainty in LU.",
  "Gives the uncertainty in LU of a loudness from a power and its uncertainty.", "=ACOUSTICS.LOUDNESS_FROM_POWER_UNCERTAINTY(1,0.1)", "First order: 10 log10(e) times the uncertainty over the power. This is the C function `loudness_from_power_u`. The name has no `_U` ending, because the `_U` functions of this page return a row of value, std_dev and note."),
 ("WINDOWED_LOUDNESS", "windowedLoudness", "windowedLoudness", [("window","n","1","Segments in each window","Integer, at least 1"),("segments","r","1","Segment powers from SEGMENT_POWERS","Finite range, not negative, at least `window` values")], "c", "Column of numbers. Loudness in LUFS for each window.",
  "Gives the loudness of each sliding window of segments.", "=ACOUSTICS.WINDOWED_LOUDNESS(2,{0.02;0.03;0.04})", "It averages the powers of each window, then gives the loudness."),
 ("MOMENTARY_LOUDNESS_SERIES", "momentaryLoudnessSeries", "momentaryLoudnessSeries", [("segments","r","1","Segment powers from SEGMENT_POWERS","Finite range, not negative, at least 4 values")], "c", "Column of numbers. Loudness in LUFS.",
  "Gives the momentary loudness (400 ms) at each segment from the fourth.", "=ACOUSTICS.MOMENTARY_LOUDNESS_SERIES({0.02;0.03;0.04;0.03;0.02})", "It is WINDOWED_LOUDNESS with a window of 4 segments."),
 ("SHORT_TERM_LOUDNESS_SERIES", "shortTermLoudnessSeries", "shortTermLoudnessSeries", [("segments","r","1","Segment powers from SEGMENT_POWERS","Finite range, not negative, at least 30 values")], "c", "Column of numbers. Loudness in LUFS.",
  "Gives the short-term loudness (3 s) at each segment from the 30th.", "=ACOUSTICS.SHORT_TERM_LOUDNESS_SERIES({" + ONES(31, "0.02") + "})", "It is WINDOWED_LOUDNESS with a window of 30 segments."),
 ("INTEGRATED_LOUDNESS", "integratedLoudness", "integratedLoudness", [("segments","r","1","Segment powers from SEGMENT_POWERS","Finite range, not negative, at least 4 values")], "s", "Loudness in LUFS.",
  "Gives the gated loudness of a programme from its segment powers.", "=ACOUSTICS.INTEGRATED_LOUDNESS({" + ONES(8, "0.02") + "})", "It applies the absolute gate (-70) and the relative gate (10 below the mean) to blocks of 400 ms. A programme with no block above the gate gives `#NUM!`."),
]
DESC = {"n": "Number or numeric cell", "r": "Numeric range"}
CAP = lambda s: s[0].upper() + s[1:]
def ts(spec):
    id_, name, member, params, kind, rtext, plain, ex, method = spec
    doc = ["/** " + plain, " * @customfunction " + id_]
    for p in params:
        doc.append(" * @param %s %s; %s." % (p[0], p[3], p[4][0].lower() + p[4][1:]))
    doc.append(" * @returns %s */" % rtext)
    sig = ", ".join("%s: %s" % (p[0], "number" if p[1] == "n" else "Range") for p in params)
    ret = "number" if kind == "s" else "Range"
    if member is None:
        body = """  const frames = samples.length;
  const width = samples[0]?.length ?? 0;
  const planar = Array.from({ length: width }, (_, c) =>
    samples.map((row) => row[c] ?? Number.NaN),
  ).flat();
  return call(() =>
    engine().f64.segmentPowers(frames, sampleRate, weights.flat(), state.flat(), planar),
  ).map(column);"""
    else:
        args = ", ".join(p[0] + (".flat()" if p[1] == "r" else "") for p in params)
        body = "  return call(() => engine().f64.%s(%s))%s;" % (member, args, ".map(column)" if kind == "c" else "")
    return "\n".join(doc) + "\nexport function %s(%s): %s {\n%s\n}\n" % (name, sig, ret, body)
f = ROOT / "excel/src/functions.ts"
t = f.read_text()
mark = "\n// Uncertain forms: the plain inputs in order"
assert t.count(mark) == 1 and "highestBandIndex" not in t
t = t.replace(mark, "".join(ts(s) for s in S) + mark)
f.write_text(t)
r = ROOT / "excel/src/register.ts"
t = r.read_text()
k = "  PROGRAMME_LOUDNESS: functions.programmeLoudness,\n"
assert k in t
t = t.replace(k, k + "".join("  %s: functions.%s,\n" % (s[0], s[1]) for s in S))
r.write_text(t)
subprocess.run(["node", "excel/tools/addin.mjs", "functions-json"], cwd=ROOT, check=True)
# docs/excel.md
def cell(f):
    js = """import { load } from %s; import { setEngine } from %s; import { calculate, display } from %s;
import { readFileSync } from 'node:fs';
setEngine(await load(readFileSync(%s)));
console.log(display(calculate(%s)));""" % tuple(json.dumps(x) for x in ["file://%s/wasm/js/acoustics.js" % ROOT, "file://%s/excel/src/engine.ts" % ROOT, "file://%s/excel/tests/lib/doc-examples.ts" % ROOT, str(ROOT / "target/wasm/acoustics.wasm"), f])
    return subprocess.run(["node", "--experimental-strip-types", "--input-type=module", "-e", js], capture_output=True, text=True, check=True, cwd=ROOT).stdout.rstrip("\n")
ERRS = "`#NUM!` if an input violates a limit above; the message names the input. Correct that input. Text or other nonnumeric cell values can produce `#VALUE!`; use numeric cells."
idx, secs = [], []
for id_, name, member, params, kind, rtext, plain, ex, method in S:
    idx.append("| [%s](#%s) | %s |" % (id_, id_.lower(), plain))
    rows = "\n".join("| `%s` | %s | %s | %s | %s |" % (p[0], DESC[p[1]], p[2], p[3], p[4]) for p in params)
    out = cell(ex)
    secs.append("""### `%s`

**In plain words:** %s

**Call:** `=ACOUSTICS.%s(%s)`.
Use numeric cells or array constants for each range.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
%s

**Result:** %s

**Errors:** %s

**Example:** Enter this formula in an empty cell.

```excel
%s
```

```text
%s
```

**Method:** %s

""" % (id_, plain, id_, ", ".join(p[0] for p in params), rows, rtext, ERRS, ex, out, method))
d = ROOT / "docs/excel.md"
t = d.read_text()
k = "| [PROGRAMME_LOUDNESS](#programme_loudness) | Integrated loudness of a programme in LUFS. |\n"
assert k in t
t = t.replace(k, k + "\n".join(idx) + "\n")
m = re.search(r"### `PROGRAMME_LOUDNESS`\n[\s\S]*?(?=^### |^## )", t, re.M)
t = t[:m.end()] + "".join(secs) + t[m.end():]
d.write_text(t)
