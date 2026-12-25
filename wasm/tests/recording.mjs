// Recording levels and programme loudness through the module (node --test, under 1 minute).
// Replays the rows of tests/data/recording.tsv and tests/data/loudness.tsv (read in place) with the
// relative tolerance 1e-9 of the Rust test, and tests one invalid input for each function.
// Needs acoustics.wasm: RICEMATH_ACOUSTICS_WASM, default target/wasm/acoustics.wasm (made by the gate).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, '..', '..');
const { load, AcousticsError } = await import(join(root, 'wasm', 'js', 'acoustics.js'));
const m = await load(readFileSync(process.env.RICEMATH_ACOUSTICS_WASM ?? join(root, 'target', 'wasm', 'acoustics.wasm')));
const rows = (name) => readFileSync(join(root, 'tests', 'data', name), 'utf8').split('\n')
  .filter((l) => l && !l.startsWith('#')).slice(1).map((l) => l.split('\t'));
const near = (row, got, want) => assert.ok(Math.abs(got - want) <= 1e-9 * Math.max(1, Math.abs(want)), `${row}: got ${got}, want ${want}`);
const list = (s) => s.split(':').map(Number);

test('recording levels replay tests/data/recording.tsv', () => {
  let count = 0;
  for (const [name, args, want] of rows('recording.tsv')) {
    const a = args.split(';').map(Number);
    let got;
    if (name === 'recording_band_levels') got = m.f64.recordingBandLevels(a[0], a[1], a[2], a[3], a[4], a[5], 1, a.slice(6))[0];
    else if (name === 'recording_total_level') got = m.f64.recordingTotalLevel(2, a[0], a[1], a[2], a.slice(3));
    else if (name === 'recording_level_series') got = m.f64.recordingLevelSeries(2, a[0], a[1], a[3], a[2], a.slice(4)).at(-1);
    else continue;
    near(`${name} ${args.slice(0, 30)}`, got, Number(want));
    count++;
  }
  assert.ok(count >= 20, `only ${count} rows`);
});

test('programme loudness replays tests/data/loudness.tsv', () => {
  let count = 0;
  for (const [name, args, want] of rows('loudness.tsv')) {
    if (name !== 'programme_loudness') continue;
    const a = args.split(';');
    const [fs, layout, f] = [Number(a[0]), Number(a[1]), Number(a[2])];
    const [amps, gains] = [list(a[3]), list(a[4])];
    const seg = Math.round(fs / 10), channels = [1, 2, 6][layout], frames = seg * gains.length, x = [];
    for (let c = 0; c < channels; c++) for (let i = 0; i < frames; i++)
      x.push(amps[c] * gains[Math.floor(i / seg)] * Math.sin(2 * Math.PI * (f + 137 * c) * i / fs));
    near(`${name} ${args.slice(0, 30)}`, m.f64.programmeLoudness(layout, frames, fs, x), Number(want));
    count++;
  }
  assert.equal(count, 4);
});

test('an invalid input throws AcousticsError that names the input', () => {
  const x = Array.from({ length: 4800 }, (_, i) => Math.sin(2 * Math.PI * 1000 * i / 48000));
  const named = (fn, input) => assert.throws(fn, (e) => e instanceof AcousticsError && e.code === 'invalid_input' && e.input === input);
  named(() => m.f64.recordingBandLevels(1, 0, 3, 48000, 0, 1, 1, x), 'calibration');
  named(() => m.f64.recordingTotalLevel(0, 48000, 1, 0, x), 'reference');
  named(() => m.f32.recordingLevelSeries(1, 48000, 1, 1, 0, x), 'time_constant');
  named(() => m.f64.programmeLoudness(1, 2400, 0, new Array(4800).fill(0.5)), 'sample_rate');
});

test('the single-precision members and the plain call agree on a unit sine', () => {
  const x = Array.from({ length: 48000 }, (_, i) => Math.sin(2 * Math.PI * 1000 * i / 48000));
  const level = m.f64.recordingBandLevels(1, 0, 4, 48000, 1, 1, 1, x)[0];
  assert.ok(Math.abs(level + 3.0103) < 0.02);
  assert.ok(Math.abs(m.f32.recordingBandLevels(1, 0, 4, 48000, 1, 1, 1, x)[0] - level) < 1e-2);
  assert.deepEqual(m.f64.call('recording_total_level', [2, 48000, 1, 1, ...x]), [m.f64.recordingTotalLevel(2, 48000, 1, 1, x)]);
});
