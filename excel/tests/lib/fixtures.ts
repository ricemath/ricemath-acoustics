import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

export function fields(path: string | URL): string[][] {
  return readFileSync(path, "utf8")
    .split("\n")
    .filter((line) => line !== "" && !line.startsWith("#"))
    .map((line) => line.split("\t"));
}

export function numbers(field = "-"): number[] {
  if (field === "-") return [];
  const view = new DataView(new ArrayBuffer(8));
  return field.split(",").map((hex) => {
    assert.match(hex, /^[0-9a-f]{16}$/);
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  });
}

export function bits(value: number): bigint {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getBigUint64(0);
}

export function results(): string[][] {
  const path = process.env.RICEMATH_ACOUSTICS_RESULTS;
  assert.ok(path, "RICEMATH_ACOUSTICS_RESULTS is not set");
  const rows = fields(path);
  const replay = rows.filter((row) => row[0] === "R");
  assert.equal(rows.at(-1)?.[0], `END ${String(replay.length)}`);
  return replay.filter((row) => row[1] === "f64");
}
