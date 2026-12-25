// Given the reference files of tests/data, when each row is replayed through the Excel functions, then the
// value is within the bound of the Rust test; an invalid input gives the numeric error of the add-in.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/acoustics.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const path = process.env.RICEMATH_ACOUSTICS_WASM;
assert.ok(path, "RICEMATH_ACOUSTICS_WASM is not set");
setEngine(await load(readFileSync(path)));
const table = (name: string): string[][] =>
  readFileSync(new URL(`../../tests/data/${name}`, import.meta.url), "utf8")
    .split("\n")
    .filter((line) => line !== "" && !line.startsWith("#"))
    .map((line) => line.split("\t"))
    .slice(1);
const col = (values: number[]): number[][] => values.map((v) => [v]);
const at = (value: number[][], i: number): number => value[i]?.[0] ?? Number.NaN;
const near = (name: string, got: number, want: number, rel: number): void => {
  assert.ok(Math.abs(got - want) <= rel * Math.max(1, Math.abs(want)), `${name}: ${got} ${want}`);
};
const list = (text: string, sep: string): number[] => text.split(sep).map(Number);

await test("Given the recording reference file, each row is within its bound", () => {
  const rows = table("recording.tsv");
  assert.ok(rows.length >= 100);
  for (const [name = "", raw = "", o = ""] of rows) {
    const a = list(raw, ";");
    const n = (i: number): number => a[i] ?? 0;
    let got = Number.NaN;
    switch (name) {
      case "band_bank_design":
        got = at(f.bandBankDesign(n(0), n(1), n(2), n(3), 1), n(4) * 6 + n(5));
        break;
      case "band_bank_accumulate": {
        const sos = f.bandBankDesign(n(0), n(1), n(2), n(3), 1);
        const state = col(new Array<number>(2 * n(2)).fill(0));
        got = at(f.bandBankAccumulate(n(2), n(4), [sos.flat()], state, [[0]], col(a.slice(6))), 0);
        break;
      }
      case "recording_band_levels":
        got = at(f.recordingBandLevels(n(0), n(1), n(2), n(3), n(4), n(5), 1, col(a.slice(6))), 0);
        break;
      case "band_bank_levels":
        got = at(f.bandBankLevels(n(1), n(2), [[n(0)]]), 0);
        break;
      case "weighted_energy_accumulate":
        got = at(f.weightedEnergyAccumulate(n(0), 0, [], [], col(a.slice(1))), 0);
        break;
      case "recording_total_level":
        got = f.recordingTotalLevel(2, n(0), n(1), n(2), col(a.slice(3)));
        break;
      case "recording_level_series": {
        const series = f.recordingLevelSeries(2, n(0), n(1), n(3), n(2), col(a.slice(4)));
        got = at(series, series.length - 1);
        break;
      }
      case "calibration_factor":
        got = f.calibrationFactor(n(0), col(a.slice(1)));
        break;
      case "calibration_level_u":
        got = f.calibrationLevelU(n(0), n(1));
        break;
      case "highest_band_index":
        got = f.highestBandIndex(n(0), n(1));
        break;
      default:
        assert.fail(`unknown function ${name}`);
    }
    near(`${name} ${raw.slice(0, 30)}`, got, Number(o), name === "band_bank_design" ? 1e-12 : 1e-9);
  }
});

await test("Given the loudness reference file, each row is within its bound", () => {
  const rows = table("loudness.tsv");
  assert.ok(rows.length >= 90);
  for (const [name = "", raw = "", o = ""] of rows) {
    const s = raw.split(";");
    const a = s.map((v) => Number(v.split(":")[0]));
    const n = (i: number): number => a[i] ?? 0;
    const rest = (from: number): number[][] => col(s.slice(from).map(Number));
    let got = Number.NaN;
    switch (name) {
      case "channel_weights":
        got = at(f.channelWeights(n(0)), n(1));
        break;
      case "segment_length":
        got = f.segmentLength(n(0));
        break;
      case "k_weighting_design":
        got = at(f.kWeightingDesign(n(0)), n(1) * 6 + n(2));
        break;
      case "segment_powers":
      case "programme_loudness": {
        const seg = f.segmentLength(n(0));
        const amps = list(s[3] ?? "", ":");
        const gains = list(s[4] ?? "", ":");
        const channels = [1, 2, 6][n(1)] ?? 1;
        const x: number[] = [];
        for (let c = 0; c < channels; c++)
          for (let i = 0; i < seg * gains.length; i++)
            x.push(
              (amps[c] ?? 0) *
                (gains[Math.floor(i / seg)] ?? 0) *
                Math.sin((2 * Math.PI * (n(2) + 137 * c) * i) / n(0)),
            );
        got =
          name === "programme_loudness"
            ? f.programmeLoudness(n(1), n(0), col(x))
            : at(f.segmentPowers(n(1), n(0), col(new Array<number>(4 * channels).fill(0)), col(x)), n(5));
        break;
      }
      case "loudness_from_power":
        got = f.loudnessFromPower(n(0));
        break;
      case "loudness_from_power_u":
        got = f.loudnessFromPowerU(n(0), n(1));
        break;
      case "windowed_loudness":
        got = at(f.windowedLoudness(n(0), rest(2)), n(1));
        break;
      case "momentary_loudness_series":
        got = at(f.momentaryLoudnessSeries(rest(1)), n(0));
        break;
      case "short_term_loudness_series":
        got = at(f.shortTermLoudnessSeries(rest(1)), n(0));
        break;
      case "integrated_loudness":
        got = f.integratedLoudness(rest(0));
        break;
      default:
        assert.fail(`unknown function ${name}`);
    }
    near(`${name} ${raw.slice(0, 30)}`, got, Number(o), 1e-9);
  }
});

await test("Given an invalid input, the add-in returns the numeric error", () => {
  assert.throws(() => f.recordingBandLevels(1, 0, 5, 48000, 1, 1, 1, col([1, 0, -1])), /#NUM! order/);
  assert.throws(() => f.integratedLoudness(col([1, 1])), /#NUM!/);
});
