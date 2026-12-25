// Recording levels and programme loudness of the JavaScript binding (node --test, well under 1 minute).
// Needs acoustics.wasm at RICEMATH_ACOUSTICS_WASM (default target/wasm/acoustics.wasm, made by the gate).
// Given the reference files tests/data/recording.tsv and loudness.tsv, when each row is replayed through the
// binding, then the value is within the bound of the Rust test; an invalid input gives an AcousticsError.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { AcousticsError, load } from '../js/acoustics.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const wasm = process.env.RICEMATH_ACOUSTICS_WASM ?? join(root, 'target', 'wasm', 'acoustics.wasm');
const { f64: api } = await load(readFileSync(wasm));
const table = (name) => readFileSync(join(root, 'tests', 'data', name), 'utf8').split('\n')
  .filter((l) => l && !l.startsWith('#')).map((l) => l.split('\t')).slice(1);
const near = (name, got, want, rel) =>
  assert.ok(Math.abs(got - want) <= rel * Math.max(1, Math.abs(want)), `${name}: got ${got}, want ${want}`);
const list = (s, sep) => s.split(sep).map(Number);

test('Given the recording reference file, when replayed, then each row is within its bound', () => {
  const rows = table('recording.tsv');
  assert.ok(rows.length >= 100);
  for (const [name, raw, o] of rows) {
    const a = list(raw, ';');
    let got;
    switch (name) {
      case 'band_bank_design': got = api.bandBankDesign(a[0], a[1], a[2], a[3], 1)[a[4] * 6 + a[5]]; break;
      case 'band_bank_accumulate': {
        const sos = api.bandBankDesign(a[0], a[1], a[2], a[3], 1);
        got = api.bandBankAccumulate(a[2], a[4], sos, new Array(2 * a[2]).fill(0), [0], a.slice(6))[0];
        break;
      }
      case 'recording_band_levels': got = api.recordingBandLevels(a[0], a[1], a[2], a[3], a[4], a[5], 1, a.slice(6))[0]; break;
      case 'band_bank_levels': got = api.bandBankLevels(a[1], a[2], [a[0]])[0]; break;
      case 'weighted_energy_accumulate': got = api.weightedEnergyAccumulate(a[0], 0, [], [], a.slice(1))[0]; break;
      case 'recording_total_level': got = api.recordingTotalLevel(2, a[0], a[1], a[2], a.slice(3)); break;
      case 'recording_level_series': got = api.recordingLevelSeries(2, a[0], a[1], a[3], a[2], a.slice(4)).at(-1); break;
      case 'calibration_factor': got = api.calibrationFactor(a[0], a.slice(1)); break;
      case 'calibration_level_u': got = api.calibrationLevelU(a[0], a[1]); break;
      case 'highest_band_index': got = api.highestBandIndex(a[0], a[1]); break;
      default: assert.fail(`unknown function ${name}`);
    }
    near(`${name} ${raw.slice(0, 30)}`, got, Number(o), name === 'band_bank_design' ? 1e-12 : 1e-9);
  }
});

const channels = (fs, layout, f, amps, gains) => {
  const seg = api.segmentLength(fs), n = [1, 2, 6][layout], x = [];
  for (let c = 0; c < n; c++) {
    for (let i = 0; i < seg * gains.length; i++) {
      x.push(amps[c] * gains[Math.floor(i / seg)] * Math.sin(2 * Math.PI * (f + 137 * c) * i / fs));
    }
  }
  return x;
};

test('Given the loudness reference file, when replayed, then each row is within its bound', () => {
  const rows = table('loudness.tsv');
  assert.ok(rows.length >= 90);
  for (const [name, raw, o] of rows) {
    const s = raw.split(';');
    const nums = (from) => s.slice(from).map(Number);
    const a = s.map((v) => Number(v.split(':')[0]));
    let got;
    switch (name) {
      case 'channel_weights': got = api.channelWeights(a[0])[a[1]]; break;
      case 'segment_length': got = api.segmentLength(a[0]); break;
      case 'k_weighting_design': got = api.kWeightingDesign(a[0])[a[1] * 6 + a[2]]; break;
      case 'segment_powers':
      case 'programme_loudness': {
        const x = channels(a[0], a[1], a[2], list(s[3], ':'), list(s[4], ':'));
        got = name === 'programme_loudness' ? api.programmeLoudness(a[1], a[0], x)
          : api.segmentPowers(a[1], a[0], new Array(4 * [1, 2, 6][a[1]]).fill(0), x)[a[5]];
        break;
      }
      case 'loudness_from_power': got = api.loudnessFromPower(a[0]); break;
      case 'loudness_from_power_u': got = api.loudnessFromPowerU(a[0], a[1]); break;
      case 'windowed_loudness': got = api.windowedLoudness(a[0], nums(2))[a[1]]; break;
      case 'momentary_loudness_series': got = api.momentaryLoudnessSeries(nums(1))[a[0]]; break;
      case 'short_term_loudness_series': got = api.shortTermLoudnessSeries(nums(1))[a[0]]; break;
      case 'integrated_loudness': got = api.integratedLoudness(nums(0)); break;
      default: assert.fail(`unknown function ${name}`);
    }
    near(`${name} ${raw.slice(0, 30)}`, got, Number(o), 1e-9);
  }
});

test('Given an invalid input, when called, then the error names the input and no exception crosses the C call', () => {
  const tone = Array.from({ length: 4800 }, (_, i) => Math.sin(2 * Math.PI * 1000 * i / 48000));
  assert.throws(() => api.recordingBandLevels(1, 0, 5, 48000, 1, 1, 1, tone),
    (e) => e instanceof AcousticsError && e.input === 'order');
  assert.throws(() => api.integratedLoudness([1, 1]), (e) => e instanceof AcousticsError && e.code === 'no_value');
  assert.throws(() => api.programmeLoudness(7, 48000, tone), (e) => e instanceof AcousticsError && e.input === 'layout');
  const level = api.recordingTotalLevel(2, 48000, 1, 1, [2, 2, 2, 2, 2, 2, 2, 2]);
  near('example level', level, 6.0206, 1e-5);
  near('example loudness', api.loudnessFromPower(1), -0.691, 1e-9);
});
