import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const root = new URL("../../", import.meta.url);
const doc = readFileSync(new URL("docs/excel.md", root), "utf8");
const marker = "<!-- expected output of excel/examples/example.ts -->";

/** Returns the body of the first fenced block with `lang` after `from`. */
function block(text: string, lang: string, from: number): string {
  const open = text.indexOf("```" + lang + "\n", from);
  assert.ok(open >= 0, `no ${lang} block after offset ${String(from)}`);
  const start = open + lang.length + 4;
  return text.slice(start, text.indexOf("\n```", start));
}

await test("the example output equals the text block after the marker", (): void => {
  const wasm = process.env.RICEMATH_ACOUSTICS_WASM;
  assert.ok(wasm !== undefined && wasm !== "", "RICEMATH_ACOUSTICS_WASM is not set");
  const at = doc.indexOf(marker);
  assert.ok(at >= 0, "the marker line is missing from docs/excel.md");
  const expected = block(doc, "text", at).split("\n");
  const run = spawnSync(
    process.execPath,
    ["--experimental-strip-types", new URL("excel/examples/example.ts", root).pathname, wasm],
    { encoding: "utf8" },
  );
  assert.equal(run.status, 0, run.stderr);
  const actual = run.stdout.trimEnd().split("\n");
  for (let i = 0; i < Math.max(expected.length, actual.length); i += 1) {
    assert.equal(actual[i], expected[i], `docs/excel.md output line ${String(i + 1)} differs`);
  }
});

await test("the ts block equals excel/examples/example.ts", (): void => {
  const source = readFileSync(new URL("excel/examples/example.ts", root), "utf8");
  assert.equal(block(doc, "ts", doc.indexOf(marker)), source.trimEnd());
});

await test("the document names every id of functions.json and has no TODO", (): void => {
  const json = JSON.parse(
    readFileSync(new URL("excel/generated/functions.json", root), "utf8"),
  ) as { functions: { id: string }[] };
  assert.ok(json.functions.length > 0);
  for (const { id } of json.functions) {
    assert.ok(doc.includes(`ACOUSTICS.${id}\``), `docs/excel.md does not name ${id}`);
  }
  for (const heading of ["Status", "Functions", "Errors", "How it works", "Build and sideload"]) {
    assert.ok(doc.includes(`\n## ${heading}\n`), `missing section ${heading}`);
  }
  assert.ok(doc.includes("\n## Lint and tests\n") && doc.includes("\n## Example\n"));
  assert.ok(!doc.includes("TODO"));
  assert.match(doc, /owner steps/);
});
