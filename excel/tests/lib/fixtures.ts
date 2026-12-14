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
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  });
}
export function bits(value: number): bigint {
  return new DataView(new Float64Array([value]).buffer).getBigUint64(0, true);
}
export function results(): string[][] {
  const path = process.env.RICEMATH_ACOUSTICS_RESULTS;
  assert.ok(path, "RICEMATH_ACOUSTICS_RESULTS is not set");
  return fields(path).filter((row) => row[0] === "R" && row[1] === "f64");
}
