import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/acoustics.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fields, numbers, results } from "./lib/fixtures.ts";

type Argument = number | number[][];
const bound = functions as unknown as Record<string, (...args: Argument[]) => Argument>;
// Raw ABI prefixes precede slices; Excel uses the Rust argument order.
const slices: Record<string, number> = {
  db_sum: 0,
  db_mean: 0,
  schroeder_decay: 0,
  clarity: 2,
  definition: 2,
  centre_time: 1,
  decay_time: 2,
  decay_time_between: 3,
  equivalent_level: 1,
  exposure_level: 2,
  exceedance_level: 1,
  exponential_mean_squares: 2,
  max_time_weighted_level: 3,
  peak_level: 1,
  daily_exposure_level: 1,
  noise_dose: 4,
};
function argumentsFor(name: string, raw: number[]): Argument[] {
  const prefix = slices[name];
  if (prefix === undefined) return raw;
  const args = raw.slice(0, prefix);
  if (name === "daily_exposure_level" || name === "noise_dose") {
    const count = raw[prefix] ?? 0;
    return [
      raw.slice(prefix + 1, prefix + 1 + count).map((x) => [x]),
      raw.slice(prefix + 1 + count).map((x) => [x]),
      ...args,
    ];
  }
  return [raw.slice(prefix).map((x) => [x]), ...args];
}

await test("Given native results, bound Excel functions replay equal bits and mapped errors", async () => {
  const rows = results();
  const path = process.env.RICEMATH_ACOUSTICS_WASM;
  assert.ok(path, "RICEMATH_ACOUSTICS_WASM is not set");
  const wasm = await load(readFileSync(path));
  setEngine(wasm);
  assert.equal(Object.keys(functions).length, 34, "four existing and thirty new bindings");
  let replayed = 0;
  const unbound = new Map<string, number>();
  for (const [, , id, kase, input, output, status, detail, capacity] of rows) {
    const name = wasm.functionNames[Number(id)];
    assert.ok(name);
    const member = name.replace(/_([a-z])/g, (_, letter: string) => letter.toUpperCase());
    const fn = bound[member];
    if (fn === undefined) {
      unbound.set(name, (unbound.get(name) ?? 0) + 1);
      continue;
    }
    if (capacity) {
      const buffers = wasm.exports.rm_acoustics_wasm_buffers as (
        out: number,
        state: number,
      ) => void;
      const [out = 0, state = 0] = capacity.split(",").map(Number);
      buffers(out, state);
    }
    const args = argumentsFor(name, numbers(input));
    if (Number(status) === 0) {
      const got = fn(...args);
      assert.deepEqual(
        (typeof got === "number" ? [got] : got.flat()).map(bits),
        numbers(output).map(bits),
        `${name} ${kase}`,
      );
    } else {
      const kind = Number(status) & 255;
      const code = kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!";
      assert.throws(
        () => fn(...args),
        (error: unknown) =>
          error instanceof Error &&
          error.message.startsWith(code) &&
          (detail === "-" || error.message.includes(`${detail ?? ""}:`)),
        `${name} ${kase}`,
      );
    }
    replayed++;
  }
  assert.ok(replayed > 0);
  console.log(
    `Excel replay: ${String(replayed)} f64 rows with equal bits or mapped errors; ${String(rows.length - replayed)} unbound rows`,
    Object.fromEntries(unbound),
  );
});

await test("Given fixture tables, comments are skipped and absent bits remain absent", () => {
  assert.deepEqual(numbers("-"), []);
  assert.equal(bits(numbers("8000000000000000")[0] ?? 1), 0x8000000000000000n);
  for (const [path, count] of [
    ["fixtures/values.tsv", 1072],
    ["fixtures/values_f32.tsv", 1063],
    ["data/band_filters.tsv", 45],
    ["data/humid_air.tsv", 128],
  ] as const) {
    assert.equal(fields(new URL(`../../tests/${path}`, import.meta.url)).length - 1, count);
  }
});
