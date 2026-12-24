import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { load } from "../../wasm/js/acoustics.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits } from "./lib/fixtures.ts";

type Fn = (...args: unknown[]) => unknown;
const bound = functions as unknown as Record<string, Fn>;
const path = process.env.RICEMATH_ACOUSTICS_WASM;
assert.ok(path);
setEngine(await load(readFileSync(path)));
const camel = (s: string): string => s.replace(/_(\w)/g, (_, c: string) => c.toUpperCase());
const reference = readFileSync(
  join(import.meta.dirname, "../../tests/data/uncertain_reference.tsv"),
  "utf8",
)
  .split("\n")
  .filter((l) => l !== "" && !l.startsWith("#"))
  .map((l) => l.split("\t") as [string, string, string]);
const near = (a: number, b: number): boolean => Math.abs(a - b) <= 1e-9 * Math.max(1, Math.abs(b));
const warn = console.warn;
console.warn = (): void => undefined;

await test("Given the reference table, when the _U functions run, then value and std_dev agree with it", () => {
  for (const [name, inputs, gradient] of reference) {
    const args = inputs.split(",").map(Number);
    const want = gradient.split(",").map(Number);
    const sd = args.map((v, i) => (i === 0 ? 1e-6 * Math.abs(v) : 0));
    const plain = bound[camel(name)]!(...args) as number;
    const row = bound[`${camel(name)}U`]!(...args, ...sd) as (number | string)[][];
    assert.equal(row.length, 1, name);
    assert.equal(row[0]!.length, 3, name);
    assert.equal(bits(row[0]![0] as number), bits(plain), `${name} value bits`);
    assert.ok(near(row[0]![1] as number, Math.abs(want[0]!) * sd[0]!), `${name} std_dev`);
    assert.equal(row[0]![2], "", `${name} note`);
  }
});

await test("Given empty or zero deviations, when a _U function runs, then std_dev is 0", () => {
  const speedU = bound["speedOfSoundAirU"]!;
  for (const empty of [0, "", null]) {
    assert.deepEqual((speedU(293.15, empty) as unknown[][])[0]!.slice(1), [0, ""]);
  }
});

await test("Given a deviation near a range limit, when a _U function runs, then the note names the input", () => {
  const row = (bound["speedOfSoundAirU"]!(1, 0.6) as (number | string)[][])[0]!;
  assert.match(row[2] as string, /near_limit: temperature/);
  assert.ok((row[1] as number) > 0);
});

await test("Given a bad deviation or a bad value, when a _U function runs, then it throws and names the input", () => {
  const speedU = bound["speedOfSoundAirU"]!;
  for (const bad of [-1, Number.NaN, Number.POSITIVE_INFINITY]) {
    assert.throws(() => speedU(293.15, bad), /temperature/);
  }
  assert.throws(() => speedU(-5, 0), /temperature/);
});
console.warn = warn;
