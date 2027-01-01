import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import * as functions from "../src/functions.ts";

const page = readFileSync(new URL("../../docs/excel.md", import.meta.url), "utf8");
const reason = "The forms of this language come with its own task.";

function missingFunctions(header: string, bindings: object, doc: string): string[] {
  const c = [...header.matchAll(/^int32_t rm_acoustics_(\w+?)\(/gm)].map((m) => m[1] ?? "");
  const declared = new Set(c);
  const camel = (s: string): string => s.replace(/_(\w)/g, (_, k: string) => k.toUpperCase());
  const renamed = new Map([
    ["calibration_level_u", "calibrationLevelU"],
    ["loudness_from_power_u", "loudnessFromPowerU"],
  ]);
  // Reasons: the error table and version are C-only; `_u` maps to its worksheet function.
  const exceptions = new Set(["error_kind", "error_kind_name", "version"]);
  return c
    .filter((n) => {
      if (n.endsWith("_f32") || exceptions.has(n)) return false;
      const form = /^(.*)_(ratio|i64)$/.exec(n);
      // Defer only a form whose plain declaration exists and whose reason is on the page.
      return !(form && declared.has(form[1] ?? "") && doc.includes(reason));
    })
    .filter((n) => {
      const base = renamed.get(n) ?? camel(n.endsWith("_u") ? n.slice(0, -2) : n);
      return !(base in bindings);
    });
}

await test("Given the C header, each function is a custom function or has a reason on this page", () => {
  const header = readFileSync(
    new URL("../../capi/include/ricemath_acoustics.h", import.meta.url),
    "utf8",
  );
  assert.deepEqual(missingFunctions(header, functions, page), []);
});

await test("Given deferred number forms, coverage still detects missing plain calls and orphan forms", () => {
  const header = ["wavelength", "wavelength_ratio", "wavelength_i64"]
    .map((n) => `int32_t rm_acoustics_${n}(void);`)
    .join("\n");
  assert.deepEqual(missingFunctions(header, { wavelength: true }, page), []);
  assert.deepEqual(missingFunctions(header, {}, page), ["wavelength"]);
  assert.deepEqual(missingFunctions(header, { wavelength: true }, ""), [
    "wavelength_ratio",
    "wavelength_i64",
  ]);
  for (const suffix of ["ratio", "i64"]) {
    const orphan = `unknown_${suffix}`;
    assert.deepEqual(missingFunctions(`int32_t rm_acoustics_${orphan}(void);`, {}, page), [orphan]);
  }
});
