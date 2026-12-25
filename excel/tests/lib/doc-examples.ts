import assert from "node:assert/strict";
import * as functions from "../../src/functions.ts";

type Value = number | (number | string)[][];
type WorksheetCall = (...args: Value[]) => Value;

/** Split worksheet arguments while preserving array constants. */
function argumentsOf(text: string): Value[] {
  const parts = text.split(/,(?![^{}]*})/);
  return parts.map((part) => {
    const value = part.trim();
    if (value.startsWith("{")) {
      return value
        .slice(1, -1)
        .split(";")
        .map((row) => row.split(",").map(Number));
    }
    const number = Number(value);
    assert.ok(Number.isFinite(number), `invalid example argument ${value}`);
    return number;
  });
}

/** Run the documented worksheet call through the real Office.js function adapter. */
export function calculate(formula: string): Value {
  const match = /^=ACOUSTICS\.([A-Z_]+)\((.*)\)$/.exec(formula);
  assert.ok(match, `unsupported example ${formula}`);
  const entry = Object.entries(functions).find(
    ([name]) => name.toUpperCase() === match[1]?.replaceAll("_", ""),
  );
  assert.ok(entry, `unknown worksheet function ${match[1] ?? ""}`);
  const fn = entry[1] as WorksheetCall;
  return fn(...argumentsOf(match[2] ?? ""));
}

/** Render cells using the six decimal places specified on the user page. */
export function display(value: Value): string {
  return typeof value === "number"
    ? value.toFixed(6)
    : value
        .map((row) =>
          row
            .map((cell) =>
              typeof cell === "number" ? cell.toFixed(6) : cell === "" ? "(empty)" : cell,
            )
            .join("\t"),
        )
        .join("\n");
}
