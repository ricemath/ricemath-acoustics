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
const flatten = (xs: Arg[]): Native[] => xs.map((x) => (typeof x === "number" ? x : x.flat()));
function check(name: string, args: Arg[], native = flatten(args)): void {
  const before = structuredClone(args);
  const member = members[name];
  const fn = bound[name];
  assert.ok(member && fn, `missing wrapper or custom function: ${name}`);
  assert.deepEqual([fn(...args)].flat(2).map(bits), [member(...native)].flat().map(bits), name);
  assert.deepEqual(args, before, `${name} preserves caller ranges`);
}
await test("Given two valid inputs per part 3 function, Excel equals its wrapper member bit for bit", () => {
  for (const v of [1, 2]) {
    const areas = [[10 * v, 20], [30]],
      coefficients = [[0.1, 0.2], [0.3]];
    const a = areas.flat(),
      c = coefficients.flat();
    check("allowedDuration", [85 + v, 85, 8, 3]);
    check("doseToTwa", [100 * v, 85, 3]);
    check("massLawNormal", [10 * v, 500, 400]);
    check("massLawDiffuse", [10 * v, 500, 400, 1]);
    check("criticalFrequency", [343, 0.01 * v, 2e11, 7800, 0.3]);
    check("absorptionArea", [areas, coefficients]);
    check("meanAbsorptionCoefficient", [areas, coefficients]);
    check("sabineReverberationTime", [100 * v, 20, 343, 0.001]);
    check("eyringReverberationTime", [100 * v, 100, 0.2, 343, 0.001]);
    check("sabineAbsorptionArea", [100 * v, 1, 343, 0.001]);
    check("eyringMeanCoefficient", [100 * v, 100, 1, 343, 0.001]);
    check(
      "millingtonReverberationTime",
      [100 * v, areas, coefficients, 343, 0.001],
      [100 * v, 343, 0.001, a, c],
    );
    check("roomConstant", [20 * v, 0.2]);
    check("criticalDistance", [v, 30]);
    check("directReverberantLevel", [90, v, 2, 30]);
    check("schroederFrequency", [v, 100, 343]);
    check("rectangularModeFrequency", [[[4, 5, 6]], [[v, 1, 0]], 343], [343, [4, 5, 6], [v, 1, 0]]);
    check("modeCount", [100, 120, 48, 100 * v, 343]);
    check("modalDensity", [100, 120, 48, 100 * v, 343]);
    check("meanFreePath", [100 * v, 120]);
    check("fitzroyReverberationTime", [100 * v, areas, coefficients, 343], [100 * v, 343, a, c]);
    check("aWeighting", [100 * v]);
    check("cWeighting", [100 * v]);
    check("frequencyWeighting", [v - 1, 100 * v]);
    check("weightingFilter", [v - 1, 48000]);
    const sos = [
      [1, 0, 0],
      [1, -0.5, 0.1],
    ];
    check("sosResponseDb", [sos, 100 * v, 48000], [100 * v, 48000, sos.flat()]);
    check("sosFilter", [sos, [[0.2, -0.1]], [[v, 0], [-1]]]);
    check("weightedBandLevels", [v - 1, 3, -2, [[60, 70], [80]]]);
    check("weightedTotalLevel", [v - 1, 3, -2, [[60, 70], [80]]]);
    const samples = [[1], [0], [-1], [0], [v], [0], [-1], [0]];
    check("recordingBandLevels", [1, 0, 4, 8000, 1, 1, 1, samples]);
    check("recordingTotalLevel", [v - 1, 8000, 1, 1, samples]);
    check("recordingLevelSeries", [v - 1, 8000, 1, 1, 0.125, samples]);
    check(
      "programmeLoudness",
      [0, 100, [[1], [0], [-1], [0], ...Array.from({ length: 36 }, () => [v])]],
      [0, 40, 100, [1, 0, -1, 0, ...Array.from({ length: 36 }, () => v)]],
    );
  }
});
await test("Given an invalid input per module, Excel returns the numeric error", () => {
  const invalid: [string, Arg[]][] = [
    ["allowedDuration", [85, 85, 0, 3]],
    ["massLawNormal", [-1, 500, 400]],
    ["meanFreePath", [100, 0]],
    ["aWeighting", [0]],
    ["recordingBandLevels", [1, 0, 4, 8000, 0, 1, 1, [[1], [0]]]],
    ["recordingTotalLevel", [0, 8000, 1, 0, [[1], [0]]]],
    ["recordingLevelSeries", [0, 8000, 1, 1, 0, [[1], [0]]]],
    ["programmeLoudness", [0, 0, [[1], [0]]]],
  ];
  for (const [name, args] of invalid) {
    assert.throws(() => bound[name]?.(...args), /#NUM!/, name);
  }
});
