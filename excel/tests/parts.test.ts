import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/acoustics.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits } from "./lib/fixtures.ts";

type Arg = number | number[][];
const bound = functions as unknown as Record<string, (...args: Arg[]) => Arg>;
const path = process.env.RICEMATH_ACOUSTICS_WASM;
assert.ok(path);
const wasm = await load(readFileSync(path));
setEngine(wasm);
type Native = number | number[];
const members = wasm.f64 as unknown as Record<string, (...args: Native[]) => Native>;
const col = (...v: number[]): number[][] => v.map((x) => [x]);
const flat = (xs: Arg[]): Native[] => xs.map((x) => (typeof x === "number" ? x : x.flat()));
function check(name: string, member: string, args: Arg[], native = flat(args)): void {
  const fn = bound[name];
  const run = members[member];
  assert.ok(fn && run, `missing function: ${name} or ${member}`);
  assert.deepEqual([fn(...args)].flat(2).map(bits), [run(...native)].flat().map(bits), name);
}
const x = col(...Array.from({ length: 240 }, (_, i) => Math.sin((2 * Math.PI * 7 * i) / 100)));
const power = col(0.02, 0.03, 0.04, 0.03, 0.02, 0.01);

await test("Given valid inputs, each part function equals its wasm member bit for bit", () => {
  check("highestBandIndex", "highestBandIndex", [1, 8000]);
  check("calibrationFactor", "calibrationFactor", [1, col(1, -1, 1, -1)]);
  check("calibrationLevelUncertainty", "calibrationLevelU", [1, 0.01]);
  check("bandBankDesign", "bandBankDesign", [1, 0, 2, 48000, 1]);
  const sos = col(1, 0, 0, 1, 0, 0);
  check("bandBankAccumulate", "bandBankAccumulate", [1, sos, col(0, 0), 1, col(0), x]);
  check("bandBankLevels", "bandBankLevels", [4, 1, col(4, 8)]);
  check("weightedEnergyAccumulate", "weightedEnergyAccumulate", [sos, col(0, 0), 1, 0, x]);
  check("channelWeights", "channelWeights", [2]);
  check("kWeightingDesign", "kWeightingDesign", [48000]);
  check("segmentLength", "segmentLength", [48000]);
  check(
    "segmentPowers",
    "segmentPowers",
    [100, col(1), col(0, 0, 0, 0), x],
    [240, 100, [1], [0, 0, 0, 0], x.flat()],
  );
  check("loudnessFromPower", "loudnessFromPower", [0.5]);
  check("loudnessFromPowerUncertainty", "loudnessFromPowerU", [1, 0.1]);
  check("windowedLoudness", "windowedLoudness", [2, power]);
  check("momentaryLoudnessSeries", "momentaryLoudnessSeries", [power]);
  check("shortTermLoudnessSeries", "shortTermLoudnessSeries", [col(...Array(31).fill(0.02))]);
  check("integratedLoudness", "integratedLoudness", [power]);
});

await test("Given an invalid input, each part function throws an Excel error that names the input", () => {
  const named = (fn: () => unknown, input: string): void =>
    assert.throws(fn, (e: Error) => e.message.startsWith("#NUM!") && e.message.includes(input));
  named(() => functions.highestBandIndex(0, 48000), "fraction");
  named(() => functions.calibrationFactor(0, col(1)), "known_rms");
  named(() => functions.calibrationLevelUncertainty(1, -1), "calibration_u");
  named(() => functions.bandBankDesign(1, 0, 5, 48000, 1), "order");
  named(() => functions.bandBankLevels(0, 1, col(1)), "count");
  named(() => functions.weightedEnergyAccumulate(col(), col(), 0, 0, col(1)), "calibration");
  named(() => functions.channelWeights(7), "layout");
  named(() => functions.kWeightingDesign(0), "sample_rate");
  named(() => functions.segmentLength(-1), "sample_rate");
  named(() => functions.loudnessFromPower(-1), "power");
  named(() => functions.loudnessFromPowerUncertainty(1, -1), "power_u");
  named(() => functions.windowedLoudness(0, col(1)), "window");
  named(() => functions.integratedLoudness(col(-1)), "segments");
});

await test("Given the C header, each function is a custom function or has a reason on this page", () => {
  const header = readFileSync(new URL("../../capi/include/ricemath_acoustics.h", import.meta.url), "utf8");
  const c = [...header.matchAll(/^int32_t rm_acoustics_(\w+?)\(/gm)].map((m) => m[1] ?? "");
  const camel = (s: string): string => s.replace(/_(\w)/g, (_, k: string) => k.toUpperCase());
  const renamed = new Map([
    ["calibration_level_u", "calibrationLevelUncertainty"],
    ["loudness_from_power_u", "loudnessFromPowerUncertainty"],
  ]);
  // Reasons: the error table and the version are C-only; every `_u` form is the `_U` function of its base name.
  const exceptions = new Set(["error_kind", "error_kind_name", "version"]);
  const missing = c
    .filter((n) => !n.endsWith("_f32") && !exceptions.has(n))
    .filter((n) => {
      const base = renamed.get(n) ?? camel(n.endsWith("_u") ? n.slice(0, -2) : n);
      return !(base in functions);
    });
  assert.deepEqual(missing, []);
});
