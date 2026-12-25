"""Writes the README sections of the 17 part functions of wasm/js/README.md and the rows of docs/wasm.md.

Runs the examples on target/wasm/acoustics.wasm, so every printed result is real. Run it from the repository root.
"""
import subprocess, sys, pathlib, json

ROOT = pathlib.Path(__file__).resolve().parents[2]
PRE = "const x = Array.from({ length: 4800 }, (_, i) => 0.5 * Math.sin(2 * Math.PI * 1000 * i / 48000));\n"
ERR = "The call throws `AcousticsError` with code `invalid_input` when an input is not finite or is out of its limits, or when an array has the wrong length. `e.input` names the input: correct it. Code `no_value` means that the result has no value."
N = "number"; A = "array of numbers"
F = [
 ("highestBandIndex", "Gives the highest octave-fraction band that a sample rate can show.", "fraction, sample_rate",
  [("fraction","number","none","Bands in each octave: 1 is octave, 3 is third octave.","A whole number, 1 or more."),("sample_rate","number","Hz","Samples in each second.","Finite, above 0.")],
  "Number, a whole band index.", "console.log(m.f64.highestBandIndex(1, 8000));", "It finds the last band whose upper edge is below the Nyquist frequency (half the sample rate)."),
 ("calibrationFactor", "Gives the factor from sample values to pascal, from a recording of a calibrator.", "known_rms, samples",
  [("known_rms","number","Pa","The known RMS (root mean square) pressure of the calibrator.","Finite, above 0."),("samples","array of numbers","sample unit","The recording of the calibrator.","At least one value. Each value is finite. Not all zero.")],
  "Number, Pa per sample unit.", "console.log(m.f64.calibrationFactor(1, [1, -1, 1, -1]));", "It divides the known RMS by the RMS of the samples."),
 ("calibrationLevelU", "Gives the uncertainty in dB of a calibration factor that has an uncertainty.", "calibration, calibration_u",
  [("calibration","number","Pa per sample unit","The calibration factor.","Finite, above 0."),("calibration_u","number","Pa per sample unit","The standard uncertainty of the factor.","Finite, 0 or more.")],
  "Number, dB.", "console.log(m.f64.calibrationLevelU(1, 0.01));", "First order: 20 log10(e) times `calibration_u` over `calibration`. This is the C function `calibration_level_u`. The uncertain call form (a record with `value` and `stdDev`) is not offered for it."),
 ("bandBankDesign", "Gives the filter sections of a bank of adjacent bands.", "fraction, first_index, order, sample_rate, bands",
  [("fraction","number","none","Bands in each octave.","A whole number, 1 or more."),("first_index","number","none","Band index of the first band.","A whole number."),("order","number","none","Filter order.","1 to 4."),("sample_rate","number","Hz","Samples in each second.","Finite, above 0."),("bands","number","none","Count of bands.","A whole number, 1 or more.")],
  "Array of numbers: `bands` times `order` rows of six numbers (b0, b1, b2, a0, a1, a2).", "console.log(m.f64.bandBankDesign(1, 0, 2, 48000, 1).length);", "It designs a Butterworth band-pass filter for each band, one band after the other."),
 ("bandBankAccumulate", "Adds the energy of a part of a recording to the energy of each band.", "order, sos, state, calibration, energy, samples",
  [("order","number","none","Filter order.","1 to 4."),("sos","array of numbers","none","Rows of six numbers from `bandBankDesign`.","A multiple of 6 times `order`."),("state","array of numbers","none","Two numbers for each row. Use zeros for the first part.","Length is two thirds of the length of `sos`... see Result."),("calibration","number","Pa per sample unit","Calibration factor.","Finite, above 0."),("energy","array of numbers","Pa squared","One energy for each band. Use zeros for the first part.","Finite."),("samples","array of numbers","sample unit","The part of the recording.","Each value is finite.")],
  "Array of numbers: the new `state`, then the new `energy`. Give both back for the next part.", PRE + "const sos = m.f64.bandBankDesign(1, 0, 2, 48000, 1);\nconst r = m.f64.bandBankAccumulate(2, sos, [0, 0, 0, 0], 1, [0], x);\nconsole.log(r[4]);", "It runs each band filter over the samples and adds the squares. Any split into parts gives the same result as one call."),
 ("bandBankLevels", "Gives the band levels in dB from the summed energies.", "count, reference, energy",
  [("count","number","none","Count of samples that made the energies.","A whole number, 1 or more."),("reference","number","Pa","Reference pressure.","Finite, above 0."),("energy","array of numbers","Pa squared","Summed energies from `bandBankAccumulate`.","Finite, 0 or more.")],
  "Array of numbers, dB: one level for each band.", "console.log(m.f64.bandBankLevels(4, 1, [4]));", "For each band it gives 10 log10 of the mean square (energy over count) over the square of the reference."),
 ("weightedEnergyAccumulate", "Adds the weighted energy of a part of a recording.", "sos, state, calibration, energy, samples",
  [("sos","array of numbers","none","Rows of six numbers of the weighting filter. An empty array means Z weighting.","A multiple of 6."),("state","array of numbers","none","Two numbers for each row. Use zeros for the first part.","Two numbers for each row of `sos`."),("calibration","number","Pa per sample unit","Calibration factor.","Finite, above 0."),("energy","number","Pa squared","Energy so far. Use 0 for the first part.","Finite."),("samples","array of numbers","sample unit","The part of the recording.","Each value is finite.")],
  "Array of numbers: the new `state`, then the new `energy` as the last number.", "console.log(m.f64.weightedEnergyAccumulate([], [], 1, 0, [1, 2]));", "It filters each sample, calibrates it and adds the square."),
 ("channelWeights", "Gives the weight of each channel of a layout for loudness.", "layout",
  [("layout","number","none","Channel layout: mono is 0, stereo is 1, 5.1 is 2.","One of 0, 1, 2.")],
  "Array of numbers: one weight for each channel.", "console.log(m.f64.channelWeights(2));", "The weights are 1 for the front channels, about 1.41 for the surround channels and 0 for the low frequency channel."),
 ("kWeightingDesign", "Gives the two filter sections of the K-weighting for loudness.", "sample_rate",
  [("sample_rate","number","Hz","Samples in each second.","Finite, above 0.")],
  "Array of numbers: 12 numbers, two rows of six.", "console.log(m.f64.kWeightingDesign(48000).length);", "It scales the filter of the Recommendation to the sample rate."),
 ("segmentLength", "Gives the count of samples in one segment of 100 ms.", "sample_rate",
  [("sample_rate","number","Hz","Samples in each second.","Finite, above 0.")],
  "Number, a count of samples.", "console.log(m.f64.segmentLength(48000));", "It rounds the sample rate over 10."),
 ("segmentPowers", "Gives the weighted power of each segment of 100 ms of a programme.", "frames, sample_rate, weights, state, samples",
  [("frames","number","none","Samples in each channel.","A whole number, 1 or more."),("sample_rate","number","Hz","Samples in each second.","Finite, above 0."),("weights","array of numbers","none","One weight for each channel from `channelWeights`.","At least one value."),("state","array of numbers","none","Four numbers for each channel. Use zeros for the first part.","Four numbers for each channel."),("samples","array of numbers","full scale 1","The channels one after the other.","Length is frames times the channels.")],
  "Array of numbers: the segment powers, then the new `state` (four numbers for each channel).", PRE + "const r = m.f64.segmentPowers(4800, 48000, [1], [0, 0, 0, 0], x);\nconsole.log(r.length, r[0]);", "It applies the K-weighting filter to each channel, then gives the weighted mean square of each segment."),
 ("loudnessFromPower", "Gives the loudness in LUFS of a weighted power.", "power",
  [("power","number","none","Weighted mean square.","Finite, above 0.")],
  "Number, LUFS.", "console.log(m.f64.loudnessFromPower(0.5));", "It gives -0.691 plus 10 log10 of the power."),
 ("loudnessFromPowerU", "Gives the uncertainty in LU of a loudness from a power and its uncertainty.", "power, power_u",
  [("power","number","none","Weighted mean square.","Finite, above 0."),("power_u","number","none","Standard uncertainty of the power.","Finite, 0 or more.")],
  "Number, LU.", "console.log(m.f64.loudnessFromPowerU(1, 0.1));", "First order: 10 log10(e) times `power_u` over `power`. This is the C function `loudness_from_power_u`. The record form is not offered for it."),
 ("windowedLoudness", "Gives the loudness of each sliding window of segments.", "window, segments",
  [("window","number","none","Segments in each window. 4 is 400 ms.","A whole number, 1 or more."),("segments","array of numbers","none","Segment powers from `segmentPowers`.","Each value is finite, 0 or more. At least `window` values.")],
  "Array of numbers, LUFS: one value for each window. A window with no power gives -Infinity.", "console.log(m.f64.windowedLoudness(2, [0.02, 0.03, 0.04]));", "It averages the powers of each window, then gives the loudness."),
 ("momentaryLoudnessSeries", "Gives the momentary loudness (400 ms) at each segment from the fourth.", "segments",
  [("segments","array of numbers","none","Segment powers from `segmentPowers`.","Each value is finite, 0 or more. At least 4 values.")],
  "Array of numbers, LUFS.", "console.log(m.f64.momentaryLoudnessSeries([0.02, 0.03, 0.04, 0.03, 0.02]));", "It is `windowedLoudness` with a window of 4 segments."),
 ("shortTermLoudnessSeries", "Gives the short-term loudness (3 s) at each segment from the 30th.", "segments",
  [("segments","array of numbers","none","Segment powers from `segmentPowers`.","Each value is finite, 0 or more. At least 30 values.")],
  "Array of numbers, LUFS.", "console.log(m.f64.shortTermLoudnessSeries(new Array(31).fill(0.02)));", "It is `windowedLoudness` with a window of 30 segments."),
 ("integratedLoudness", "Gives the gated loudness of a programme from its segment powers.", "segments",
  [("segments","array of numbers","none","Segment powers from `segmentPowers`.","Each value is finite, 0 or more. At least 4 values.")],
  "Number, LUFS.", "console.log(m.f64.integratedLoudness(new Array(8).fill(0.02)));", "It applies the absolute gate (-70) and the relative gate (10 below the mean) to blocks of 400 ms. A programme with no block above the gate throws `no_value`."),
]
wasm = ROOT / "target/wasm/acoustics.wasm"
def run(code):
    js = "import { load } from %s;\nconst m = await load(new Uint8Array(await (await import('node:fs/promises')).readFile(%s)));\n%s" % (json.dumps(str(ROOT / "wasm/js/acoustics.js")), json.dumps(str(wasm)), code)
    return subprocess.run(["node", "--input-type=module", "-e", js], capture_output=True, text=True, check=True).stdout.rstrip("\n")
index, body, table = [], [], []
for name, words, sig, inputs, result, code, method in F:
    lower = name.lower()
    index.append("| [`%s`](#%s) | %s |" % (name, lower, words))
    table.append("| `%s` | `%s` |" % (name, ", ".join(s if s not in ("sos","state","energy","samples","weights","segments") else s + "[]" for s in [x.strip() for x in sig.split(",")]) if not (name == "weightedEnergyAccumulate") else "sos[], state[], calibration, energy, samples[]"))
    out = run(code)
    rows = "\n".join("  | `%s` | %s | %s | %s | %s |" % r for r in inputs)
    body.append("""### `%s`

- **In plain words:** %s
- **Call:** `m.f64.%s(%s)`. The same call exists on `m.f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
%s

- **Result:** %s
- **Errors:** %s
- **Example:**

  ```js
%s
  ```

  Printed result:

  ```text
%s
  ```

- **Method:** %s
""" % (name, words, name, sig, rows, result, ERR, "\n".join("  " + l for l in code.split("\n")), "\n".join("  " + l for l in out.split("\n")), method))
r = ROOT / "wasm/js/README.md"
t = r.read_text()
t = t.replace("Length is two thirds of the length of `sos`... see Result.", "Two numbers for each row of `sos`.")
body = [b.replace("Length is two thirds of the length of `sos`... see Result.", "Two numbers for each row of `sos`.") for b in body]
key = "| [`programmeLoudness`](#programmeloudness) | Gives the loudness of a programme in LUFS. |\n"
assert key in t and "bandBankDesign" not in t
t = t.replace(key, key + "\n".join(index) + "\n")
end = "\n\n## Errors\n"
assert t.count(end) == 1
t = t.replace(end, "\n\n" + "\n".join(body).rstrip("\n") + "\n" + end)
r.write_text(t)
w = ROOT / "docs/wasm.md"
wt = w.read_text()
k = "| `programmeLoudness` | `layout, frames, sample_rate, samples[]` |\n"
assert k in wt
wt = wt.replace(k, k + "\n".join(table) + "\n")
w.write_text(wt)
