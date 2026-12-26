// Uncertain calls of the JavaScript binding (node --test, well under 1 minute).
// Needs acoustics.wasm at RICEMATH_ACOUSTICS_WASM (default target/wasm/acoustics.wasm, made by the gate).
// Given/When/Then groups: plain compatibility, reference results, gradient propagation, input errors,
// input limit, seams, and the declaration order.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { AcousticsError, load } from '../js/acoustics.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const wasm = process.env.RICEMATH_ACOUSTICS_WASM ?? join(root, 'target', 'wasm', 'acoustics.wasm');
const api = await load(readFileSync(wasm));
const camel = (s) => s.replace(/_(\w)/g, (_, c) => c.toUpperCase());
const bits = (x) => { const b = new DataView(new ArrayBuffer(8)); b.setFloat64(0, x); return b.getBigUint64(0); };
const rows = readFileSync(join(root, 'tests', 'data', 'uncertain_reference.tsv'), 'utf8').split('\n')
  .filter((l) => l && !l.startsWith('#')).map((l) => l.split('\t'));
const near = (a, b, tol = 1e-9) => Math.abs(a - b) <= tol * Math.max(1, Math.abs(b));
const warned = [];
const original = console.warn;
console.warn = (...a) => { warned.push(a.join(' ')); };

test('Plain JavaScript compatibility: numbers give a number with the same bits', () => {
  for (const [name, inputs] of rows) {
    const member = camel(name), args = inputs.split(',').map(Number);
    if (!(member in api.f64)) continue;
    const plain = api.f64[member](...args);
    assert.equal(typeof plain, 'number');
    const exact = api.f64[member](...args.map((value) => ({ value, stdDev: 0 })));
    assert.equal(bits(exact.value), bits(plain), name);
    assert.equal(exact.stdDev, 0, name);
  }
});

test('JavaScript reference results: gradient agrees, zero deviations add nothing', () => {
  let checked = 0;
  for (const [name, inputs, gradient] of rows) {
    const member = camel(name), args = inputs.split(',').map(Number), want = gradient.split(',').map(Number);
    if (!(member in api.f64)) continue;
    const r = api.f64[member](...args.map((value, i) => ({ value, stdDev: i === 0 ? 1e-6 * Math.abs(value) : 0 })));
    assert.equal(r.gradient.length, args.length, name);
    r.gradient.forEach((g, i) => assert.ok(near(g, want[i], 1e-9), `${name} gradient ${i}: ${g} vs ${want[i]}`));
    assert.ok(near(r.stdDev, Math.abs(want[0]) * 1e-6 * Math.abs(args[0]), 1e-9), `${name} stdDev`);
    // The f32 path takes the same records.
    assert.ok(Number.isFinite(api.f32[member](...args.map((value) => ({ value, stdDev: 0 }))).value));
    checked += 1;
  }
  assert.ok(checked >= 10, `only ${checked} rows checked`);
});

test('JavaScript gradient propagation: variance is the sum of squared weighted deviations', () => {
  const r = api.f64.airDensity({ value: 293.15, stdDev: 0.5 }, { value: 101325, stdDev: 100 });
  const variance = (r.gradient[0] * 0.5) ** 2 + (r.gradient[1] * 100) ** 2;
  assert.ok(near(r.stdDev ** 2, variance, 1e-12));
  // The gradient supports a correlated variance: 2 g0 g1 u0 u1 rho is added by the caller.
  const rho = 0.5, correlated = variance + 2 * r.gradient[0] * r.gradient[1] * 0.5 * 100 * rho;
  assert.ok(Number.isFinite(correlated));
  const mixed = api.f64.airDensity(293.15, { value: 101325, stdDev: 100 });
  assert.ok(near(mixed.stdDev, Math.abs(mixed.gradient[1]) * 100, 1e-12));
  assert.equal(api.f64.frequencyWeighting(0, { value: 1000, stdDev: 1 }).gradient.length, 1);
});

test('JavaScript input errors: reasons, invalid deviations and Uncertain objects', () => {
  const fails = (f, check) => assert.throws(f, (e) => e instanceof AcousticsError && (check(e), true));
  for (const stdDev of [-1, Infinity, NaN]) {
    fails(() => api.f64.airDensity(293, { value: 101325, stdDev }), (e) => {
      assert.equal(e.code, 'bad_std_dev'); assert.equal(e.input, 'pressure'); assert.equal(e.status & 255, 16);
    });
  }
  fails(() => api.f64.airDensity({ value: 293, stdDev: 1 }, { value: -1, stdDev: 1 }), (e) => {
    assert.equal(e.code, 'invalid_input'); assert.equal(e.input, 'pressure');
  });
  class Uncertain { constructor() { this.value = 293; this.stdDev = 1; } }
  fails(() => api.f64.airDensity(new Uncertain(), 101325), (e) => {
    assert.equal(e.input, 'temperature'); assert.match(e.reason, /correlations/);
  });
  fails(() => api.f64.airDensity({ value: 293, stdDev: 1, gradient: [1] }, 101325), (e) => assert.equal(e.code, 'bad_call'));
  fails(() => api.f64.dbSum([{ value: 1, stdDev: 1 }]), () => {});
  fails(() => api.f64.airDensity({ value: 293, stdDev: 1 }, 'x'), (e) => assert.equal(e.code, 'bad_call'));
  fails(() => api.f64.frequencyWeighting(7, { value: 1000, stdDev: 1 }), (e) => assert.equal(e.input, 'weighting'));
});

test('JavaScript input limit: near_limit names the input and console.warn emits it', () => {
  warned.length = 0;
  const r = api.f64.molarMassHumidAir({ value: 0.01, stdDev: 0.01 });
  assert.deepEqual(r.warnings, ['near_limit: vapour_fraction']);
  assert.equal(warned.length, 1);
  assert.match(warned[0], /near_limit: vapour_fraction/);
  warned.length = 0;
  assert.deepEqual(api.f64.molarMassHumidAir({ value: 0.5, stdDev: 0.01 }).warnings, []);
  assert.equal(warned.length, 0);
});

test('JavaScript corners and jumps: seams keep a finite result or raise an error', () => {
  // Weighting has no seam; mass law diffuse is smooth inside the range. A call that loses every
  // output raises an error with its reason, never a partial object.
  const r = api.f64.massLawNormal({ value: 10, stdDev: 0 }, { value: 1000, stdDev: 0 }, { value: 413, stdDev: 0 });
  assert.equal(r.stdDev, 0);
  assert.ok(Number.isFinite(r.value));
  assert.deepEqual(r.unavailable, {});
  // A nearby jump that loses the only output raises an error that gives the reason.
  assert.throws(() => api.f64.massLawDiffuse({ value: 0.01, stdDev: 0.01 }, 10, 413, 1.2),
    (e) => e instanceof AcousticsError && e.code === 'all_unavailable' && e.reason.length > 0);
});

test('JavaScript release checks: the plain overload comes first in the declarations', () => {
  const dts = readFileSync(join(root, 'wasm', 'js', 'acoustics.d.ts'), 'utf8');
  for (const name of ['airDensity', 'speedOfSoundAir', 'frequencyWeighting']) {
    const lines = dts.split('\n').filter((l) => l.startsWith(`  ${name}(`));
    assert.equal(lines.length, 2, name);
    assert.ok(lines[0].endsWith(': number;') && lines[1].endsWith(': Measured;'), name);
  }
  console.warn = original;
});
