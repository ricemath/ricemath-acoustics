// README test (node --test, under 1 minute): the first code block of "## Quick start" in wasm/js/README.md
// runs on the built package and prints the output that its comments give; each function example (a js block
// followed by a text block) runs and prints the text block; the section order, the links and the old
// repository name are checked.
// The test copies acoustics.js and acoustics.wasm to a temporary folder, as the installed package has them.
// Needs: acoustics.wasm in wasm/js/ (wasm/build-npm.sh) or at RICEMATH_ACOUSTICS_WASM
// (default target/wasm/acoustics.wasm, made by the gate).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, '..', '..');
const pkgDir = join(root, 'wasm', 'js');
const readme = readFileSync(join(pkgDir, 'README.md'), 'utf8');

const SECTIONS = ['# @ricemath/acoustics, for JavaScript and TypeScript', '## Install', '## Quick start', '## Functions',
  '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes'];
const OLD_NAME = 'ricemath-acoustics-rust';

// Returns the problems of a README text, each with its line number.
export function problems(text) {
  const out = [];
  const lines = text.split('\n');
  lines.forEach((line, i) => {
    if (line.includes(OLD_NAME)) out.push(`line ${i + 1} names ${OLD_NAME}: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)|<(\w+:[^>]*)>|\b(?:https?|ftp):\/\/\S+/g)) {
      const url = m[1] ?? m[2] ?? m[0];
      if (!url.startsWith('https://') && !url.startsWith('#')) out.push(`line ${i + 1} has a link that is not absolute https:// or a # link: ${url}`);
    }
  });
  return out;
}

export function sectionOrder(text) {
  const headings = [];
  let fenced = false;
  for (const line of text.split('\n')) {
    if (line.startsWith('```')) fenced = !fenced;
    else if (!fenced && /^#{1,2} /.test(line)) headings.push(line.trimEnd());
  }
  return headings;
}

test('sections are in the order of the row', () => {
  assert.deepEqual(sectionOrder(readme), SECTIONS);
});

test('every link starts with https:// and no line names ricemath-acoustics-rust', () => {
  assert.deepEqual(problems(readme), []);
  assert.ok(readme.includes('https://github.com/ricemath/ricemath-acoustics/blob/main/docs/wasm.md'));
});

test('the checker names a line with the old repository name or a link without https://', () => {
  const bad = problems('# a\n\nsee https://github.com/ricemath/ricemath-acoustics-rust\n[x](docs/wasm.md)\n');
  assert.equal(bad.length, 2);
  assert.match(bad[0], /^line 3 names ricemath-acoustics-rust/);
  assert.match(bad[1], /^line 4 /);
});

test('the first Quick start example runs on the built package and prints the output of its comments', () => {
  const start = readme.indexOf('## Quick start');
  assert.ok(start >= 0, 'README has the Quick start section');
  const block = readme.slice(start).match(/```js\n([\s\S]*?)```/);
  assert.ok(block, 'the Quick start section has a js code block');
  const code = block[1];
  const expected = [...code.matchAll(/console\.log\(.*\);\s*\/\/ (.+)$/gm)].map((m) => m[1].trim());
  assert.ok(expected.length >= 2, 'the example has at least two output comments');

  const wasm = [process.env.RICEMATH_ACOUSTICS_WASM, join(pkgDir, 'acoustics.wasm'), join(root, 'target', 'wasm', 'acoustics.wasm')]
    .find((p) => p && existsSync(p));
  assert.ok(wasm, 'acoustics.wasm exists (run wasm/build-npm.sh or the gate wasm step)');

  const tmp = mkdtempSync(join(tmpdir(), 'ricemath-readme-'));
  try {
    copyFileSync(join(pkgDir, 'acoustics.js'), join(tmp, 'acoustics.js'));
    copyFileSync(wasm, join(tmp, 'acoustics.wasm'));
    writeFileSync(join(tmp, 'package.json'), '{"type":"module"}\n');
    writeFileSync(join(tmp, 'example.mjs'), code.replaceAll("'@ricemath/acoustics'", "'./acoustics.js'"));
    const out = execFileSync(process.execPath, [join(tmp, 'example.mjs')], { cwd: tmp, encoding: 'utf8' });
    assert.deepEqual(out.split('\n').filter((l) => l !== ''), expected);
  } finally {
    rmSync(tmp, { recursive: true });
  }
});

test('each function example runs on the built package and prints the text block after it', () => {
  const pairs = [...readme.matchAll(/```js\n((?:(?!```)[\s\S])*?)```\n\n```text\n([\s\S]*?)```/g)];
  const names = [...readme.matchAll(/^### `(\w+)`$/gm)].length;
  assert.ok(names >= 60 && pairs.length >= names, `${pairs.length} examples for ${names} functions`);
  const wasm = [process.env.RICEMATH_ACOUSTICS_WASM, join(pkgDir, 'acoustics.wasm'), join(root, 'target', 'wasm', 'acoustics.wasm')]
    .find((p) => p && existsSync(p));
  assert.ok(wasm, 'acoustics.wasm exists (run wasm/build-npm.sh or the gate wasm step)');
  const tmp = mkdtempSync(join(tmpdir(), 'ricemath-readme-fn-'));
  try {
    copyFileSync(join(pkgDir, 'acoustics.js'), join(tmp, 'acoustics.js'));
    copyFileSync(wasm, join(tmp, 'acoustics.wasm'));
    writeFileSync(join(tmp, 'package.json'), '{"type":"module"}\n');
    const prelude = "import { load } from './acoustics.js';\nconst { f64 } = await load();\n";
    for (const [, code, expected] of pairs) {
      writeFileSync(join(tmp, 'example.mjs'), prelude + code);
      const out = execFileSync(process.execPath, [join(tmp, 'example.mjs')], { cwd: tmp, encoding: 'utf8' });
      assert.equal(out, expected, `example\n${code}`);
    }
  } finally {
    rmSync(tmp, { recursive: true });
  }
});
