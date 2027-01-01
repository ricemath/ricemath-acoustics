// Number forms: table coverage, shared examples, exact inputs, and boundary errors.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { AcousticsError, load } from '../js/acoustics.js';
import { NUMBER_FORMS } from '../js/number-forms.js';
import { EXAMPLES } from './number-examples.mjs';

const m = await load(readFileSync(process.env.RICEMATH_ACOUSTICS_WASM ??
  new URL('../../target/wasm32-unknown-unknown/release/ricemath_acoustics_wasm.wasm', import.meta.url)));
const page = readFileSync(new URL('../js/README.md', import.meta.url), 'utf8');
const index = readFileSync(new URL('../../docs/number-forms.tsv', import.meta.url), 'utf8');
const camel = (s) => s.replace(/_(\w)/g, (_, c) => c.toUpperCase());
const rows = index.trimEnd().split('\n').slice(1).map((line) => line.split('\t'));

test('Given the shared index, every form exists or the page explains its absence', () => {
  for (const [, name, , f32, , ratio] of rows) {
    const member = camel(name);
    if (typeof m.f64[member] !== 'function') {
      if (f32 !== '-' || ratio !== '-') assert.ok(page.includes(`\`${name}\``), name);
      continue;
    }
    for (const [suffix, available] of [['F32', f32], ['Ratio', ratio]]) {
      if (available === '-') assert.equal(m.f64[member + suffix], undefined, member + suffix);
      else if (typeof m.f64[member + suffix] !== 'function')
        assert.ok(page.includes(`\`${member + suffix}\``), member + suffix);
    }
  }
});

// Convert example decimal text to an exact pair without truncating its fractional part.
function fraction(x) {
  if (Number.isInteger(x)) return BigInt(x);
  const [digits, exponent = '0'] = String(x).split('e');
  const places = (digits.split('.')[1] ?? '').length - Number(exponent);
  let num = BigInt(digits.replace('.', '')), den = 1n;
  if (places > 0) den = 10n ** BigInt(places);
  else num *= 10n ** BigInt(-places);
  return { num, den };
}

for (const [member, name, real, single, ratio] of NUMBER_FORMS) {
  if (name === 'decay_time') continue; // Withdrawn: no value tests may call this function.
  const args = EXAMPLES[member];
  test(`Given the shared example, ${member} forms agree with the plain binding`, () => {
    assert.ok(args, `missing example: ${member}`);
    if (single) {
      const rounded = args.map((x, i) => Array.isArray(x) ? x.map(Math.fround) : real[i] ? Math.fround(x) : x);
      const expected = m.f32[member](...rounded);
      assert.deepEqual(m.f64[member + 'F32'](...args), expected);
      assert.deepEqual(m.f32[member + 'F32'](...args), expected);
    }
    if (ratio !== '-') {
      const exactArgs = args.map((x, i) => real[i] ? fraction(x) : x);
      const got = m.f64[member + 'Ratio'](...exactArgs);
      const expected = m.f64[member](...args);
      if (ratio === 'exact') {
        assert.equal(typeof got.num, 'bigint');
        assert.equal(typeof got.den, 'bigint');
        assert.ok(Math.abs(Number(got.num) / Number(got.den) - expected) <= 1e-14 * Math.abs(expected));
      } else assert.equal(got, expected);
      assert.deepEqual(m.f32[member + 'Ratio'](...exactArgs), got);
    }
  });
}

test('Given 2^53 + 1, rounded forms reject it and exact forms preserve it', () => {
  for (const [member, , real, , ratio] of NUMBER_FORMS) {
    if (ratio === '-' || ratio === 'exact') continue;
    const args = EXAMPLES[member].map((x, i) => real[i] ? fraction(x) : x);
    args[real.indexOf(true)] = 2n ** 53n + 1n;
    assert.throws(() => m.f64[member + 'Ratio'](...args), AcousticsError, member);
  }
  assert.deepEqual(m.f64.wavelengthRatio(2n ** 53n + 1n, 1n), { num: 2n ** 53n + 1n, den: 1n });
});

test('Given invalid ratio input, zero denominators and out-of-range parts fail', () => {
  for (const value of [2n ** 63n, -(2n ** 63n) - 1n, { num: 1n, den: 0n },
    { num: 1n, den: 2n ** 63n }, { num: 1, den: 2n }, 1, null])
    assert.throws(() => m.f64.wavelengthRatio(value, 1n), AcousticsError);
  assert.deepEqual(m.f64.wavelengthRatio({ num: -340n, den: -1n }, 1000n), { num: 17n, den: 50n });
  assert.deepEqual(m.f64.wavelengthRatio((1n << 63n) - 1n, 1n), { num: (1n << 63n) - 1n, den: 1n });
  assert.throws(() => m.f64.wavelengthRatio(1n), AcousticsError);
  assert.throws(() => m.f64.bandIndexRatio(-1, 1000n), AcousticsError);
  assert.throws(() => m.f64.bandIndexRatio(2 ** 32, 1000n), AcousticsError);
  assert.deepEqual(m.f64.roomConstantRatio(40n, { num: 1n, den: 2n }), { num: 80n, den: 1n });
  assert.deepEqual(m.f64.meanFreePathRatio(100n, 80n), { num: 5n, den: 1n });
});

test('Given a value above f32 range, the F32 form reports the rounded input error', () => {
  assert.throws(() => m.f64.speedOfSoundAirF32(Number.MAX_VALUE), AcousticsError);
  assert.throws(() => m.f64.speedOfSoundAirF32({ value: 293, stdDev: 1 }), AcousticsError);
});
