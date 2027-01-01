import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/acoustics.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fields, numbers, results } from "./lib/fixtures.ts";
type Argument = number | number[][];
interface Buffers {
  rm_acoustics_wasm_buffers: (out: number, state: number) => void;
}
const bound = functions as unknown as Record<string, (...args: Argument[]) => Argument>;
function requireBinding(table: typeof bound, member: string): void {
  assert.equal(typeof table[member], "function", `missing custom function: ${member}`);
}
const slices = [
  "db_sum db_mean schroeder_decay absorption_area mean_absorption_coefficient",
  "centre_time equivalent_level exceedance_level peak_level daily_exposure_level",
  "clarity definition decay_time exposure_level exponential_mean_squares",
  "decay_time_between max_time_weighted_level millington_reverberation_time weighted_band_levels weighted_total_level",
  "noise_dose",
];
function argumentsFor(name: string, raw: number[]): Argument[] {
  const range = (values: number[]): number[][] => [values.slice(0, 2), values.slice(2)];
  if (name === "rectangular_mode_frequency")
    return [range(raw.slice(1, 4)), range(raw.slice(4)), raw[0] ?? 0];
  if (name === "fitzroy_reverberation_time")
    return [raw[0] ?? 0, range(raw.slice(2, 5)), range(raw.slice(5)), raw[1] ?? 0];
  if (name === "sos_response_db") return [range(raw.slice(2)), ...raw.slice(0, 2)];
  if (name === "sos_filter") {
    const rows = raw[0] ?? 0;
    return [
      range(raw.slice(1, 1 + 6 * rows)),
      range(raw.slice(1 + 6 * rows, 1 + 8 * rows)),
      range(raw.slice(1 + 8 * rows)),
    ];
  }
  if (name.startsWith("weighted_")) return [...raw.slice(0, 3), range(raw.slice(3))];
  const prefix = slices.findIndex((group) => group.split(" ").includes(name));
  if (prefix < 0) return raw;
  const args = raw.slice(0, prefix);
  const pairs =
    "daily_exposure_level noise_dose absorption_area " +
    "mean_absorption_coefficient millington_reverberation_time";
  if (pairs.split(" ").includes(name)) {
    const count = raw[prefix] ?? 0;
    const end = prefix + 1 + count;
    const pair = [range(raw.slice(prefix + 1, end)), range(raw.slice(end))];
    return name === "millington_reverberation_time"
      ? [raw[0] ?? 0, ...pair, ...raw.slice(1, 3)]
      : [...pair, ...args];
  }
  return [[raw.slice(prefix, prefix + 2), raw.slice(prefix + 2)], ...args];
}
await test("Given native results, bound Excel functions replay equal bits and mapped errors", async () => {
  const rows = results();
  const path = process.env.RICEMATH_ACOUSTICS_WASM;
  assert.ok(path, "RICEMATH_ACOUSTICS_WASM is not set");
  const wasm = await load(readFileSync(path));
  setEngine(wasm);
  const source = readFileSync(new URL("../src/functions.ts", import.meta.url), "utf8");
  for (const member of Object.keys(wasm.f64).filter((name) => name !== "call")) {
    // Number forms need their own worksheet task; the page records this reason.
    if (/(F32|Ratio)$/.test(member) && member.replace(/(F32|Ratio)$/, "") in bound) {
      const page = readFileSync(new URL("../../docs/excel.md", import.meta.url), "utf8");
      assert.ok(page.includes("The forms of this language come with its own task."));
      continue;
    }
    requireBinding(bound, member);
    const id = member.replace(/[A-Z]/g, (letter) => `_${letter}`).toUpperCase();
    assert.equal(source.split(`@customfunction ${id}\n`).length - 1, 1, member);
  }
  const missing = { ...bound };
  delete missing.massLawNormal;
  assert.throws(() => {
    requireBinding(missing, "massLawNormal");
  }, /massLawNormal/);
  let replayed = 0;
  for (const [, , id, kase, input, output, status, detail, capacity] of rows) {
    const name = wasm.functionNames[Number(id)];
    assert.ok(name);
    const member = name.replace(/_([a-z])/g, (_, letter: string) => letter.toUpperCase());
    const fn = bound[member];
    assert.ok(fn, `missing custom function: ${member}`);
    if (capacity) {
      const buffers = (wasm.exports as unknown as Buffers).rm_acoustics_wasm_buffers;
      const [out = 0, state = 0] = capacity.split(",").map(Number);
      buffers(out, state);
    }
    const args = argumentsFor(name, numbers(input));
    if (Number(status) === 0) {
      const got = fn(...args);
      assert.deepEqual([got].flat(2).map(bits), numbers(output).map(bits), kase);
      if (Array.isArray(got))
        assert.ok(got.every((row) => row.length === (name === "band_edges" ? 3 : 1)));
    } else {
      const code = [1, 2].includes(Number(status) & 255) ? "#NUM!" : "#VALUE!";
      const field = detail === "-" ? "" : ` ${detail ?? ""}:`;
      assert.throws(() => fn(...args), new RegExp(`^Error: ${code}${field}`), kase);
    }
    replayed++;
  }
  assert.equal(replayed, rows.length);
  console.log("Excel replay:", replayed, "f64 rows");
});
await test("Given a fixture table, comments and absent results are handled", () => {
  assert.deepEqual(numbers("-"), []);
  assert.ok(fields(new URL("../../tests/fixtures/values.tsv", import.meta.url)).length > 1);
});
