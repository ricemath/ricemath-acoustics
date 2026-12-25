import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync, type SpawnSyncReturns } from "node:child_process";
import { test } from "node:test";

const tool = join(import.meta.dirname, "../tools/addin.mjs");
const excel = join(import.meta.dirname, "..");

/** Runs the tool over a copy of excel/ in a temporary folder, after `edit` changed the copy. */
function run(
  args: string[],
  edit: (dir: string) => void = () => undefined,
): SpawnSyncReturns<string> {
  const dir = mkdtempSync(join(tmpdir(), "addin-"));
  cpSync(excel, join(dir, "excel"), { recursive: true });
  edit(dir);
  return spawnSync("node", [tool, ...args], {
    encoding: "utf8",
    env: { ...process.env, ADDIN_ROOT: dir },
  });
}

await test("functions-json --check passes on the committed file and it holds 100 functions", () => {
  const done = run(["functions-json", "--check"]);
  assert.equal(done.status, 0, done.stderr);
  const json = JSON.parse(readFileSync(join(excel, "generated/functions.json"), "utf8")) as {
    functions: unknown[];
  };
  assert.equal(json.functions.length, 100);
});

await test("one changed @param text fails --check and names the function", () => {
  const done = run(["functions-json", "--check"], (dir) => {
    const path = join(dir, "excel/src/functions.ts");
    const text = readFileSync(path, "utf8");
    writeFileSync(path, text.replace("Temperature in kelvin; finite", "Temperature in K; finite"));
  });
  assert.notEqual(done.status, 0);
  assert.match(done.stderr, /SPEED_OF_SOUND_AIR/);
});

await test("a @param without text fails and names the function", () => {
  const done = run(["functions-json"], (dir) => {
    const path = join(dir, "excel/src/functions.ts");
    const text = readFileSync(path, "utf8");
    writeFileSync(path, text.replace(/@param pressure [^\n]*\n/, "@param pressure\n"));
  });
  assert.notEqual(done.status, 0);
  assert.match(done.stderr, /AIR_DENSITY/);
});

await test("check-manifest passes on the manifest", () => {
  const done = run(["check-manifest"]);
  assert.equal(done.status, 0, done.stderr);
});

await test("check-manifest fails for a wrong namespace and for a missing resource", () => {
  const edit =
    (from: string, to: string) =>
    (dir: string): void => {
      const path = join(dir, "excel/manifest.xml");
      writeFileSync(path, readFileSync(path, "utf8").replace(from, to));
    };
  const namespace = run(
    ["check-manifest"],
    edit('DefaultValue="ACOUSTICS"', 'DefaultValue="OTHER"'),
  );
  assert.notEqual(namespace.status, 0);
  assert.match(namespace.stderr, /namespace/);
  const resource = run(["check-manifest"], edit("functions.json", "missing.json"));
  assert.notEqual(resource.status, 0);
  assert.match(resource.stderr, /missing\.json/);
});

await test("the map of register.ts holds every id of functions.json and no other", () => {
  const json = JSON.parse(readFileSync(join(excel, "generated/functions.json"), "utf8")) as {
    functions: { id: string }[];
  };
  const source = readFileSync(join(excel, "src/register.ts"), "utf8");
  const body = /FUNCTION_MAP = \{([\s\S]*?)\n\};/.exec(source)?.[1] ?? "";
  const ids = [...body.matchAll(/^\s+(\w+): functions\./gm)].map((m) => m[1]);
  assert.deepEqual([...ids].sort(), json.functions.map((f) => f.id).sort());
});
