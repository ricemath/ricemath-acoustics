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
const members = wasm.f64 as unknown as Record<
  string,
  (...args: (number | number[])[]) => number | number[]
>;
function check(
  name: string,
  args: Arg[],
  native = args.map((x) => (typeof x === "number" ? x : x.flat())),
): void {
  const before = structuredClone(args);
  const member = members[name],
    fn = bound[name];
  assert.ok(member, `missing wrapper member: ${name}`);
  assert.ok(fn, `missing custom function: ${name}`);
  const expected = member(...native);
  const got = fn(...args);
  assert.deepEqual([got].flat(2).map(bits), [expected].flat().map(bits), name);
  if (Array.isArray(got))
    assert.ok(
      got.every((row) => row.length === 1),
      name,
    );
  assert.deepEqual(args, before, `${name} preserves caller ranges`);
}
await test("Given two valid inputs per part 3 function, Excel equals its wrapper member bit for bit", () => {
  for (const v of [1, 2]) {
    const areas = [[10 * v, 20], [30]],
      coefficients = [[0.1, 0.2], [0.3]];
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
      [100 * v, 343, 0.001, areas.flat(), coefficients.flat()],
    );
    check("roomConstant", [20 * v, 0.2]);
    check("criticalDistance", [v, 30]);
    check("directReverberantLevel", [90, v, 2, 30]);
    check("schroederFrequency", [v, 100, 343]);
    check(
      "rectangularModeFrequency",
      [[[4, 5], [6]], [[v, 1], [0]], 343],
      [343, [4, 5, 6], [v, 1, 0]],
    );
    check("modeCount", [100, 120, 48, 100 * v, 343]);
    check("modalDensity", [100, 120, 48, 100 * v, 343]);
    check("meanFreePath", [100 * v, 120]);
    check(
      "fitzroyReverberationTime",
      [100 * v, areas, coefficients, 343],
      [100 * v, 343, areas.flat(), coefficients.flat()],
    );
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
  }
});
await test("Given an invalid input per module, Excel returns the numeric error", () => {
  for (const [name, args] of [
    ["allowedDuration", [85, 85, 0, 3]],
    ["massLawNormal", [-1, 500, 400]],
    ["meanFreePath", [100, 0]],
    ["aWeighting", [0]],
  ] as const) {
    const fn = bound[name];
    assert.ok(fn, name);
    assert.throws(() => fn(...args), /#NUM!/);
  }
});
