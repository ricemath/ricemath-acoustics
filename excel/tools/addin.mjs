// Add-in tool: functions.json from the JSDoc, manifest check, and the build.
// Standard library only. Commands: functions-json [--check], check-manifest [path], build <out>.
import { spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = process.env.ADDIN_ROOT ?? resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const SOURCE = join(root, "excel/src/functions.ts");
const GENERATED = join(root, "excel/generated/functions.json");
const MANIFEST = join(root, "excel/manifest.xml");
const URL_PREFIX = "https://localhost:3000/";
// Files the build writes, relative to the output folder.
const BUILT = [
  "functions.html",
  "functions.json",
  "manifest.xml",
  "acoustics.wasm",
  "excel/src/register.js",
];

const fail = (message) => {
  console.error(`addin: ${message}`);
  process.exit(1);
};

/** Parses the @customfunction blocks of the source text into the metadata object. */
export function parseFunctions(text) {
  const pattern =
    /\/\*\*([\s\S]*?)\*\/\s*export (?:function (\w+)\(([\s\S]*?)\)\s*:\s*([\w[\]]+)\s*\{|const (\w+) = scalar\()/g;
  const functions = [];
  for (const match of text.matchAll(pattern)) {
    const lines = match[1].split("\n").map((line) => line.replace(/^\s*\*?\s?/, "").trim());
    const id = lines.find((line) => line.startsWith("@customfunction "))?.split(/\s+/)[1];
    if (id === undefined) continue;
    const description = lines
      .slice(
        0,
        lines.findIndex((line) => line.startsWith("@")),
      )
      .join(" ")
      .trim();
    if (description === "") fail(`${id} has no description`);
    const kinds = new Map();
    const docs = new Map();
    for (const line of lines.filter((l) => l.startsWith("@param "))) {
      const [, name, ...rest] = line.split(/\s+/);
      docs.set(name, rest.join(" "));
    }
    // A scalar(...) constant takes only numbers: the names come from the @param lines.
    if (match[5] !== undefined) for (const name of docs.keys()) kinds.set(name, "number");
    else {
      for (const part of match[3].split(",")) {
        const [name, type] = part.split(":").map((s) => s.trim());
        if (name) kinds.set(name, type);
      }
    }
    const parameters = [...kinds].map(([name, type]) => {
      const text = docs.get(name) ?? "";
      if (text === "") fail(`${id}: parameter ${name} has no @param text`);
      return { name, description: text, type: "number", dimensionality: dim(type) };
    });
    const returns = lines.find((line) => line.startsWith("@returns "));
    const result = { type: "number", dimensionality: dim(match[4] ?? "number") };
    functions.push({
      id,
      name: id,
      description: returns === undefined ? description : `${description} ${returns.slice(9)}`,
      parameters,
      result,
    });
  }
  return { allowCustomDataForDataTypeAny: false, functions };
}

const dim = (type) => (type === "number" ? "scalar" : "matrix");
const render = (data) => `${JSON.stringify(data, null, 2)}\n`;

function functionsJson(check) {
  const text = render(parseFunctions(readFileSync(SOURCE, "utf8")));
  if (!check) {
    mkdirSync(dirname(GENERATED), { recursive: true });
    writeFileSync(GENERATED, text);
    return;
  }
  const old = existsSync(GENERATED) ? readFileSync(GENERATED, "utf8").split("\n") : [];
  const next = text.split("\n");
  for (let i = 0; i < Math.max(old.length, next.length); i += 1) {
    if (old[i] !== next[i]) {
      const near = next.slice(0, i + 1).findLast((line) => line.includes('"id"')) ?? "";
      fail(`functions.json differs at line ${i + 1} (${near.trim()}): ${old[i]} != ${next[i]}`);
    }
  }
}

function checkManifest(path) {
  const xml = readFileSync(path, "utf8").replace(/<!--[\s\S]*?-->/g, "");
  const stack = [];
  for (const m of xml.matchAll(/<(\/?)([\w:.-]+)[^>]*?(\/?)>/g)) {
    if (m[3] === "/" || m[2] === "xml") continue;
    if (m[1] === "") stack.push(m[2]);
    else if (stack.pop() !== m[2]) fail(`manifest is not well formed at </${m[2]}>`);
  }
  if (stack.length > 0) fail(`manifest is not well formed: <${stack.pop()}> is not closed`);
  const id = /<Id>([^<]*)<\/Id>/.exec(xml)?.[1] ?? "";
  if (!/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(id)) {
    fail(`manifest Id is not a GUID: ${id}`);
  }
  if (!/id="Functions.Namespace"\s+DefaultValue="ACOUSTICS"/.test(xml))
    fail("manifest namespace is not ACOUSTICS");
  const version = /<Version>([^<]*)<\/Version>/.exec(xml)?.[1];
  const pkg = JSON.parse(readFileSync(join(root, "excel/package.json"), "utf8"));
  if (version !== `${pkg.version}.0`) fail(`manifest Version ${version} is not ${pkg.version}.0`);
  for (const m of xml.matchAll(/(?:DefaultValue|DefaultValue)="(https?:[^"]*)"/g)) {
    const file = m[1].startsWith(URL_PREFIX) ? m[1].slice(URL_PREFIX.length) : "";
    if (!BUILT.includes(file)) fail(`manifest URL ${m[1]} is not a file the build writes`);
  }
}

function run(command, args) {
  const done = spawnSync(command, args, { stdio: "inherit", cwd: root });
  if (done.status !== 0) fail(`${command} failed`);
}

function build(out) {
  if (!existsSync(MANIFEST)) fail("excel/manifest.xml is missing");
  const target = resolve(out);
  run("tsc", [
    "-p",
    "excel/tsconfig.json",
    "--noEmit",
    "false",
    "--outDir",
    target,
    "--rootDir",
    ".",
  ]);
  const copies = [
    ["wasm/js/acoustics.js", "wasm/js/acoustics.js"],
    ["excel/src/functions.html", "functions.html"],
    ["excel/generated/functions.json", "functions.json"],
    ["excel/manifest.xml", "manifest.xml"],
  ];
  for (const [from, to] of copies) {
    if (!existsSync(join(root, from))) fail(`${from} is missing`);
    mkdirSync(dirname(join(target, to)), { recursive: true });
    copyFileSync(join(root, from), join(target, to));
  }
  const wasm = join(root, "target/wasm/acoustics.wasm");
  if (existsSync(wasm)) copyFileSync(wasm, join(target, "acoustics.wasm"));
  else console.log("SKIPPED acoustics.wasm: target/wasm/acoustics.wasm is not built");
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [command, arg] = process.argv.slice(2);
  if (command === "functions-json") functionsJson(arg === "--check");
  else if (command === "check-manifest") checkManifest(arg ?? MANIFEST);
  else if (command === "build" && arg) build(arg);
  else fail("usage: addin.mjs functions-json [--check] | check-manifest [path] | build <out>");
}
