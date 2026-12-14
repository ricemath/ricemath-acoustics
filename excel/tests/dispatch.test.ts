import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import type { Acoustics } from "../../wasm/js/acoustics.d.ts";
import { load } from "../../wasm/js/acoustics.js";
import { engine, setEngine } from "../src/engine.ts";
import {
  airDensity,
  heatCapacityRatioHumidAir,
  molarMassHumidAir,
  speedOfSoundAir,
} from "../src/functions.ts";

function bits(value: number): bigint {
  return new DataView(new Float64Array([value]).buffer).getBigUint64(0);
}

function same(actual: number, expected: number): void {
  assert.equal(bits(actual), bits(expected));
}

async function loadModule(): Promise<Acoustics> {
  const path = process.env["RICEMATH_ACOUSTICS_WASM"];
  assert.ok(path !== undefined && path !== "", "RICEMATH_ACOUSTICS_WASM is not set");
  return load(await readFile(path));
}

await test("engine() before setEngine throws", (): void => {
  assert.throws(() => engine(), /setEngine/);
});

const wasm = await loadModule();
setEngine(wasm);

await test("functions equal the wrapper f64 members bit for bit", (): void => {
  same(speedOfSoundAir(293.15), wasm.f64.speedOfSoundAir(293.15));
  same(airDensity(293.15, 101325), wasm.f64.airDensity(293.15, 101325));
  same(molarMassHumidAir(0.02), wasm.f64.molarMassHumidAir(0.02));
  same(heatCapacityRatioHumidAir(0.02), wasm.f64.heatCapacityRatioHumidAir(0.02));
});

await test("an invalid input throws #NUM! naming the input", (): void => {
  assert.throws(() => speedOfSoundAir(-1), /^Error: #NUM! temperature/);
  assert.throws(() => airDensity(293.15, 0), /#NUM! pressure/);
  assert.throws(() => molarMassHumidAir(2), /#NUM! vapour_fraction/);
  assert.throws(() => heatCapacityRatioHumidAir(Number.NaN), /#NUM! vapour_fraction/);
});
