import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { load } from "../../wasm/js/acoustics.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits } from "./lib/fixtures.ts";

type Cell = number | string;
type Fn = (...args: unknown[]) => unknown;
const bound = functions as unknown as Record<string, Fn | undefined>;
/** The worksheet function of a name; fails when it is missing. */
function named(name: string): Fn {
  const fn = bound[name];
  assert.ok(fn, `missing function ${name}`);
  return fn;
}
/** The first row of a result. */
function rowOf(result: unknown): Cell[] {
  const row = (result as Cell[][])[0];
  assert.ok(row);
  return row;
}
const number = (cell: Cell | undefined): number => {
  assert.equal(typeof cell, "number");
  return cell as number;
};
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
    const first = Number(gradient.split(",")[0]);
    const sd = args.map((v, i) => (i === 0 ? 1e-6 * Math.abs(v) : 0));
    const plain = named(camel(name))(...args) as number;
    const result = named(`${camel(name)}U`)(...args, ...sd) as Cell[][];
    assert.equal(result.length, 1, name);
    const row = rowOf(result);
    assert.equal(row.length, 3, name);
    assert.equal(bits(number(row[0])), bits(plain), `${name} value bits`);
    assert.ok(near(number(row[1]), Math.abs(first) * (sd[0] ?? 0)), `${name} std_dev`);
    assert.equal(row[2], "", `${name} note`);
  }
});

await test("Given empty or zero deviations, when a _U function runs, then std_dev is 0", () => {
  for (const empty of [0, "", null]) {
    assert.deepEqual(rowOf(named("speedOfSoundAirU")(293.15, empty)).slice(1), [0, ""]);
  }
});

await test("Given a deviation near a range limit, when a _U function runs, then the note names the input", () => {
  const row = rowOf(named("speedOfSoundAirU")(1, 0.6));
  assert.match(String(row[2]), /near_limit: temperature/);
  assert.ok(number(row[1]) > 0);
});

await test("Given a bad deviation or a bad value, when a _U function runs, then it throws and names the input", () => {
  const speedU = named("speedOfSoundAirU");
  for (const bad of [-1, Number.NaN, Number.POSITIVE_INFINITY]) {
    assert.throws(() => speedU(293.15, bad), /temperature/);
  }
  assert.throws(() => speedU(-5, 0), /temperature/);
});
console.warn = warn;
