import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/acoustics.js";
import { setEngine } from "../src/engine.ts";
import { calculate, display } from "./lib/doc-examples.ts";

const root = new URL("../../", import.meta.url);
const doc = readFileSync(new URL("docs/excel.md", root), "utf8");
const metadata = JSON.parse(
  readFileSync(new URL("excel/generated/functions.json", root), "utf8"),
) as { functions: { id: string; parameters: { name: string }[] }[] };
const sections = new Map(
  [...doc.matchAll(/^### `([A-Z_]+)`\n([\s\S]*?)(?=^## |^### |$(?![\s\S]))/gm)].map((match) => [
    match[1],
    match[2] ?? "",
  ]),
);

await test("Given the Excel page, its user sections and footer appear in order", (): void => {
  assert.match(doc, /^# Excel[^\n]*\n\n\*\*Languages:\*\*/);
  let previous = 0;
  for (const heading of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    const at = doc.indexOf(`\n## ${heading}\n`);
    assert.ok(at > previous, `${heading} missing or out of order`);
    previous = at;
  }
  assert.match(
    doc,
    /\[Excel\]\(https:\/\/github.com\/ricemath\/ricemath-acoustics\/blob\/main\/docs\/excel.md\)/,
  );
  assert.match(doc, /\*\*\[justanyone.com\]\(https:\/\/justanyone.com\)/);
  assert.ok(doc.trimEnd().endsWith("<!-- user-page -->"));
  assert.match(doc, /Copyright \(c\) 2026 Kevin J. Rice/);
  assert.match(doc, /MIT licence/);
  assert.match(doc, /Apache Licence 2.0/);
  for (const term of [
    "## Status",
    "## Why this route",
    "## Lint and tests",
    "PLAN.md",
    "dev-0",
    "mutants",
    "fixture",
    "route O",
    "route X",
    "route O/X",
    "names no overlap",
  ])
    assert.ok(!doc.includes(term), `internal text: ${term}`);
});

await test("Given every public function, each has seven fields and an input table", (): void => {
  assert.equal(sections.size, metadata.functions.length);
  const reference = readFileSync(new URL("docs/pages/functions.md", root), "utf8");
  for (const { id, parameters } of metadata.functions) {
    const section = sections.get(id);
    assert.ok(section, `missing section ${id}`);
    assert.ok(doc.includes(`](#${id.toLowerCase()})`), `missing index link ${id}`);
    // A withdrawn function gives an error and no value, so its section states that
    // instead of showing an example (docs/WITHDRAWN.md).
    const withdrawnNote =
      "Withdrawn: this function gives an error and no value. See docs/WITHDRAWN.md.";
    const withdrawn = section.includes(withdrawnNote);
    for (const field of [
      "In plain words",
      "Call",
      "Inputs",
      "Result",
      "Errors",
      "Example",
      "Method",
    ]) {
      if (withdrawn && field === "Example") continue;
      assert.ok(section.includes(`**${field}:**`), `${id}: missing ${field}`);
    }
    assert.match(section, /\| Name \| Type \| Unit \| Meaning \| Limits \|/);
    for (const { name } of parameters) assert.ok(section.includes(`\`${name}\``));
    const plain = new RegExp(
      `^### ${id.toLowerCase()}\\n[\\s\\S]*?\\*\\*In plain words:\\*\\* ([^\\n]+)`,
      "m",
    ).exec(reference);
    if (plain) assert.ok(section.includes(`**In plain words:** ${plain[1] ?? ""}`));
    assert.match(section, /\*\*Errors:\*\* [\s\S]*?#NUM!/);
  }
});

await test("Given worksheet examples, the real adapter returns every displayed cell", async (): Promise<void> => {
  const wasm = process.env.RICEMATH_ACOUSTICS_WASM;
  assert.ok(wasm, "RICEMATH_ACOUSTICS_WASM is not set");
  setEngine(await load(await readFile(wasm)));
  // docs/withdrawn.txt names the functions whose examples are no longer run.
  const withdrawn = new Set(
    (await readFile(new URL("../../docs/withdrawn.txt", import.meta.url), "utf8"))
      .split("\n")
      .map((line) => line.split("\t")[0]?.toUpperCase() ?? "")
      .filter((name) => name !== ""),
  );
  for (const { id } of metadata.functions) {
    if (withdrawn.has(id) || withdrawn.has(id.replace(/_U$/, ""))) continue;
    const section = sections.get(id) ?? "";
    const example =
      /\*\*Example:\*\*[\s\S]*?```excel\n([^\n]+)\n```[\s\S]*?```text\n([\s\S]*?)\n```/.exec(
        section,
      );
    assert.ok(example, `missing executable example ${id}`);
    assert.ok(example[1]?.startsWith(`=ACOUSTICS.${id}(`));
    assert.equal(display(calculate(example[1] ?? "")), example[2], `${id} cells differ`);
  }
  assert.equal(display(calculate("=ACOUSTICS.SPEED_OF_SOUND_AIR(293.15)")), "343.236166");
  assert.throws(() => calculate("=ACOUSTICS.SPEED_OF_SOUND_AIR(-5)"), /#NUM! temperature:/);
  assert.throws(() => calculate("=ACOUSTICS.DB_FROM_POWER_RATIO(0)"), /#NUM!/);
  assert.throws(
    () => calculate("=ACOUSTICS.RECTANGULAR_MODE_FREQUENCY({5,4},{1,0,0},343)"),
    /#VALUE! expected three elements/,
  );
  assert.throws(() => calculate("=ACOUSTICS.ABSORPTION_AREA({80;60},{0.1})"), /#NUM!/);
  assert.deepEqual(calculate("=ACOUSTICS.WEIGHTING_FILTER(2,48000)"), []);
  assert.match(doc, /=IFERROR\(ACOUSTICS\.SPEED_OF_SOUND_AIR\(-5\),"Check temperature"\)/);
});
