// Test of levelSumAndDistance through the module (node --test, under 1 minute): the rows of
// tests/data/whole_task.tsv, a plain record with the field names of the package, and the errors.
// Needs acoustics.wasm: RICEMATH_ACOUSTICS_WASM, default target/wasm/acoustics.wasm (made by the gate).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const { load, AcousticsError } = await import(join(root, 'wasm', 'js', 'acoustics.js'));
const m = await load(readFileSync(process.env.RICEMATH_ACOUSTICS_WASM ?? join(root, 'target', 'wasm', 'acoustics.wasm')));
const rows = readFileSync(join(root, 'tests', 'data', 'whole_task.tsv'), 'utf8').split('\n')
  .filter((l) => l && !l.startsWith('#')).slice(1).map((l) => l.split('\t'));
const near = (row, got, want) => assert.ok(Math.abs(got - want) <= 1e-9 * Math.max(1, Math.abs(want)), `${row}: got ${got}, want ${want}`);

test('the reference rows agree and the result is a plain record', () => {
  assert.equal(rows.length, 5);
  for (const r of rows) {
    const got = m.f64.levelSumAndDistance(Number(r[2]), Number(r[3]), r[1].split(';').map(Number));
    assert.deepEqual(Object.keys(got), ['levelSum', 'attenuation', 'level', 'loudest', 'aboveLoudest']);
    near(r[1], got.levelSum, Number(r[4]));
    near(r[1], got.attenuation, Number(r[5]));
    near(r[1], got.level, Number(r[6]));
    assert.equal(got.loudest, Number(r[7]));
    near(r[1], got.aboveLoudest, Number(r[8]));
  }
});

test('an invalid input throws AcousticsError that names the input', () => {
  const named = (fn, input) => assert.throws(fn, (e) => e instanceof AcousticsError && e.code === 'invalid_input' && e.input === input);
  named(() => m.f64.levelSumAndDistance(1, 10, []), 'levels');
  named(() => m.f64.levelSumAndDistance(0, 10, [80]), 'reference_distance');
  named(() => m.f64.levelSumAndDistance(1, NaN, [80]), 'distance');
  named(() => m.f64.levelSumAndDistance(1, Infinity, [80]), 'distance');
  const single = m.f32.levelSumAndDistance(1, 10, [85, 88, 80]);
  assert.ok(Math.abs(single.level - 70.2002345853) < 1e-4);
});
