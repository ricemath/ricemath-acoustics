// Parts of recording levels and programme loudness through the module (node --test, under 1 minute).
// Replays the rows of tests/data/recording.tsv and tests/data/loudness.tsv that wasm/tests/recording.mjs does not
// replay (read in place), with the relative tolerance 1e-9 of the Rust tests, and gives one invalid input for each
// function. The coverage test reads capi/include/ricemath_acoustics.h: each C function must be a member of the module.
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
const f = m.f64;

test('recording parts replay tests/data/recording.tsv', () => {
  const seen = new Set();
  for (const [name, args, want] of rows('recording.tsv')) {
    const a = args.split(';').map(Number);
    let got;
    if (name === 'band_bank_design') {
      got = f.bandBankDesign(a[0], a[1], a[2], a[3], 1)[a[4] * 6 + a[5]];
    } else if (name === 'band_bank_accumulate') {
      const sos = f.bandBankDesign(a[0], a[1], a[2], a[3], 1);
      const r = f.bandBankAccumulate(a[2], sos, new Array(2 * a[2]).fill(0), a[4], [0], a.slice(6));
      got = r.at(-1);
    } else if (name === 'band_bank_levels') got = f.bandBankLevels(a[1], a[2], [a[0]])[0];
    else if (name === 'weighted_energy_accumulate') got = f.weightedEnergyAccumulate([], [], a[0], 0, a.slice(1))[0];
    else if (name === 'calibration_factor') got = f.calibrationFactor(a[0], a.slice(1));
    else if (name === 'calibration_level_u') got = f.calibrationLevelU(a[0], a[1]);
    else if (name === 'highest_band_index') got = f.highestBandIndex(a[0], a[1]);
    else continue;
    near(`${name} ${args.slice(0, 30)}`, got, Number(want));
    seen.add(name);
  }
  assert.equal(seen.size, 7);
});

test('loudness parts replay tests/data/loudness.tsv', () => {
  const seen = new Set();
  for (const [name, args, want] of rows('loudness.tsv')) {
    const a = args.split(';');
    const n = (i) => Number(a[i]);
    const tail = (i) => a.slice(i).map(Number);
    let got;
    if (name === 'channel_weights') got = f.channelWeights(n(0))[n(1)];
    else if (name === 'segment_length') got = f.segmentLength(n(0));
    else if (name === 'k_weighting_design') got = f.kWeightingDesign(n(0))[n(1) * 6 + n(2)];
    else if (name === 'segment_powers') {
      const [fs, layout, freq, amps, gains] = [n(0), n(1), n(2), list(a[3]), list(a[4])];
      const seg = f.segmentLength(fs), channels = [1, 2, 6][layout], frames = seg * gains.length, x = [];
      for (let c = 0; c < channels; c++) for (let i = 0; i < frames; i++)
        x.push(amps[c] * gains[Math.floor(i / seg)] * Math.sin(2 * Math.PI * (freq + 137 * c) * i / fs));
      const r = f.segmentPowers(frames, fs, f.channelWeights(layout), new Array(4 * channels).fill(0), x);
      assert.equal(r.length, gains.length + 4 * channels);
      got = r[n(5)];
    } else if (name === 'loudness_from_power') got = f.loudnessFromPower(n(0));
    else if (name === 'loudness_from_power_u') got = f.loudnessFromPowerU(n(0), n(1));
    else if (name === 'windowed_loudness') got = f.windowedLoudness(n(0), tail(2))[n(1)];
    else if (name === 'momentary_loudness_series') got = f.momentaryLoudnessSeries(tail(1))[n(0)];
    else if (name === 'short_term_loudness_series') got = f.shortTermLoudnessSeries(tail(1))[n(0)];
    else if (name === 'integrated_loudness') got = f.integratedLoudness(tail(0));
    else continue;
    near(`${name} ${args.slice(0, 30)}`, got, Number(want));
    seen.add(name);
  }
  assert.equal(seen.size, 10);
});

test('an invalid input throws AcousticsError that names the input', () => {
  const named = (fn, input) => assert.throws(fn, (e) => e instanceof AcousticsError && e.code === 'invalid_input' && e.input === input);
  named(() => f.highestBandIndex(0, 48000), 'fraction');
  named(() => f.calibrationFactor(0, [1, 2]), 'known_rms');
  named(() => f.calibrationLevelU(1, -1), 'calibration_u');
  named(() => f.bandBankDesign(1, 0, 5, 48000, 1), 'order');
  named(() => f.bandBankAccumulate(5, [], [], 1, [0], [1]), 'order');
  named(() => f.bandBankLevels(0, 1, [1]), 'count');
  named(() => f.weightedEnergyAccumulate([], [], 0, 0, [1]), 'calibration');
  named(() => f.channelWeights(7), 'layout');
  named(() => f.kWeightingDesign(0), 'sample_rate');
  named(() => f.segmentLength(-1), 'sample_rate');
  named(() => f.segmentPowers(4800, 0, [1], [0, 0, 0, 0], new Array(4800).fill(0)), 'sample_rate');
  named(() => f.loudnessFromPower(-1), 'power');
  named(() => f.loudnessFromPowerU(1, -1), 'power_u');
  named(() => f.windowedLoudness(0, [1]), 'window');
  named(() => f.momentaryLoudnessSeries([-1, 1, 1, 1]), 'segments');
  named(() => f.shortTermLoudnessSeries([-1]), 'segments');
  named(() => f.integratedLoudness([-1]), 'segments');
});

test('single precision members agree with the plain call', () => {
  const g = m.f32;
  assert.ok(Math.abs(g.loudnessFromPower(0.5) - f.loudnessFromPower(0.5)) < 1e-4);
  assert.equal(g.segmentLength(48000), 4800);
  assert.deepEqual(g.channelWeights(2).length, 6);
});

test('coverage: each C function of the header is a member of the module', () => {
  const header = readFileSync(join(root, 'capi', 'include', 'ricemath_acoustics.h'), 'utf8');
  const cNames = [...new Set([...header.matchAll(/rm_acoustics_(\w+?)(?:_f32)?\(/g)].map((x) => x[1]))];
  const camel = (s) => s.replace(/_(\w)/g, (_, c) => c.toUpperCase());
  const functions = [...header.matchAll(/^(?:int32_t|const char \*) ?rm_acoustics_(\w+?)\(/gm)].map((x) => x[1]).filter((s) => !s.endsWith('_f32'));
  assert.ok(functions.length > 90 && cNames.length > 90);
  // Reasons: the C library has a form with an uncertainty as a name of its own; the module has it as an uncertain call.
  const exceptions = new Map([['error_kind', 'C error table; the module reports `AcousticsError`'],
    ['error_kind_name', 'C error table; the module reports `AcousticsError`'],
    ['version', 'the module gives `version`']]);
  const missing = functions.filter((c) => !exceptions.has(c)).filter((c) => {
    const base = c.endsWith('_u') && !c.startsWith('calibration') && !c.startsWith('loudness') ? c.slice(0, -2) : c;
    return typeof f[camel(base)] !== 'function';
  });
  assert.deepEqual(missing, []);
});
