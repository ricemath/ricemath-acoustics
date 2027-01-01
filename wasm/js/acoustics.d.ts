import type { NumberForms } from './number-forms.js';
export type { Ratio, RatioInput } from './number-forms.js';
/** Numeric arrays are copied; callers retain ownership. */
export type NumericArray = ArrayLike<number>;
/** A measured number: a value and its standard deviation in the unit of the value. Records are independent. */
export interface MeasuredInput { readonly value: number; readonly stdDev: number; }
/** An argument of an uncertain call: a plain number (exact) or a { value, stdDev } record. */
export type Input = number | MeasuredInput;
/** Result of a call with a record: value, standard deviation, full gradient and notes. */
export interface Measured {
  readonly value: number;
  readonly stdDev: number;
  /** Partial derivatives of the value for every real input, in argument order. */
  readonly gradient: number[];
  /** For example `near_limit: temperature`; each one is also sent to console.warn. */
  readonly warnings: string[];
  /** Outputs with no standard deviation, with their reasons (empty for one-output functions). */
  readonly unavailable: Readonly<Record<string, string>>;
}
/** The record of levelSumAndDistance: levels in dB, loudest is an index from 0. */
export interface LevelAtDistance { readonly levelSum: number; readonly attenuation: number; readonly level: number; readonly loudest: number; readonly aboveLoudest: number; }
export interface Band { readonly lower: number; readonly centre: number; readonly upper: number; }
export const STATUS: Readonly<{ OK: 0; INVALID_INPUT: 1; NO_VALUE: 2; NULL_POINTER: 3;
  PANIC: 4; UNKNOWN_ERROR: 5; BAD_CALL: 100 }>;
export class AcousticsError extends Error {
  status: number;
  code: string;
  input: string;
  reason: string;
  constructor(status: number, code: string, input: string, reason: string);
}
/** Named arguments follow the wrapper table in docs/wasm.md. SOS arrays are flat. */
export interface Functions extends NumberForms {
  call(name: string, args: NumericArray): number[];
  dbFromPowerRatio(ratio: number): number;
  dbFromPowerRatio(ratio: Input): Measured;
  dbFromAmplitudeRatio(ratio: number): number;
  dbFromAmplitudeRatio(ratio: Input): Measured;
  powerRatioFromDb(level: number): number;
  powerRatioFromDb(level: Input): Measured;
  amplitudeRatioFromDb(level: number): number;
  amplitudeRatioFromDb(level: Input): Measured;
  dbSum(levels: NumericArray): number;
  dbMean(levels: NumericArray): number;
  dbDifference(total: number, background: number): number;
  dbDifference(total: Input, background: Input): Measured;
  speedOfSoundAir(temperature: number): number;
  speedOfSoundAir(temperature: Input): Measured;
  airDensity(temperature: number, pressure: number): number;
  airDensity(temperature: Input, pressure: Input): Measured;
  characteristicImpedanceAir(temperature: number, pressure: number): number;
  characteristicImpedanceAir(temperature: Input, pressure: Input): Measured;
  wavelength(speed: number, frequency: number): number;
  wavelength(speed: Input, frequency: Input): Measured;
  massLawNormal(surface_mass: number, frequency: number, impedance: number): number;
  massLawNormal(surface_mass: Input, frequency: Input, impedance: Input): Measured;
  massLawDiffuse(surface_mass: number, frequency: number, impedance: number, limit_angle: number): number;
  massLawDiffuse(surface_mass: Input, frequency: Input, impedance: Input, limit_angle: Input): Measured;
  criticalFrequency(speed: number, thickness: number, young_modulus: number, density: number, poisson_ratio: number): number;
  criticalFrequency(speed: Input, thickness: Input, young_modulus: Input, density: Input, poisson_ratio: Input): Measured;
  exactCentreFrequency(fraction: number, index: number): number;
  bandEdges(fraction: number, index: number): Band;
  bandIndex(fraction: number, frequency: number): number;
  aWeighting(frequency: number): number;
  aWeighting(frequency: Input): Measured;
  cWeighting(frequency: number): number;
  cWeighting(frequency: Input): Measured;
  frequencyWeighting(weighting: number, frequency: number): number;
  frequencyWeighting(weighting: number, frequency: Input): Measured;
  equivalentLevel(reference: number, pressures: NumericArray): number;
  exposureLevel(sample_rate: number, reference: number, pressures: NumericArray): number;
  exposureLevelFromLeq(leq: number, duration: number): number;
  exposureLevelFromLeq(leq: Input, duration: Input): Measured;
  exceedanceLevel(percent: number, levels: NumericArray): number;
  absorptionArea(areas: NumericArray, coefficients: NumericArray): number;
  meanAbsorptionCoefficient(areas: NumericArray, coefficients: NumericArray): number;
  sabineReverberationTime(volume: number, absorption_area: number, speed: number, attenuation: number): number;
  sabineReverberationTime(volume: Input, absorption_area: Input, speed: Input, attenuation: Input): Measured;
  eyringReverberationTime(volume: number, surface_area: number, mean_coefficient: number, speed: number, attenuation: number): number;
  eyringReverberationTime(volume: Input, surface_area: Input, mean_coefficient: Input, speed: Input, attenuation: Input): Measured;
  millingtonReverberationTime(volume: number, speed: number, attenuation: number, areas: NumericArray, coefficients: NumericArray): number;
  schroederDecay(impulse: NumericArray): number[];
  decayTime(sample_rate: number, range: number, impulse: NumericArray): number;
  decayTimeBetween(sample_rate: number, start_db: number, end_db: number, impulse: NumericArray): number;
  clarity(sample_rate: number, early_time: number, impulse: NumericArray): number;
  definition(sample_rate: number, early_time: number, impulse: NumericArray): number;
  centreTime(sample_rate: number, impulse: NumericArray): number;
  molarMassHumidAir(vapour_fraction: number): number;
  molarMassHumidAir(vapour_fraction: Input): Measured;
  heatCapacityRatioHumidAir(vapour_fraction: number): number;
  heatCapacityRatioHumidAir(vapour_fraction: Input): Measured;
  speedOfSoundHumidAir(temperature: number, vapour_fraction: number): number;
  speedOfSoundHumidAir(temperature: Input, vapour_fraction: Input): Measured;
  humidAirDensity(temperature: number, pressure: number, vapour_fraction: number): number;
  humidAirDensity(temperature: Input, pressure: Input, vapour_fraction: Input): Measured;
  bandFilter(fraction: number, index: number, order: number, sample_rate: number): number[];
  exponentialMeanSquares(sample_rate: number, time_constant: number, pressures: NumericArray): number[];
  maxTimeWeightedLevel(sample_rate: number, time_constant: number, reference: number, pressures: NumericArray): number;
  peakLevel(reference: number, pressures: NumericArray): number;
  dailyExposureLevel(reference_duration: number, levels: NumericArray, durations: NumericArray): number;
  noiseDose(criterion_level: number, criterion_duration: number, exchange_rate: number, threshold: number, levels: NumericArray, durations: NumericArray): number;
  allowedDuration(level: number, criterion_level: number, criterion_duration: number, exchange_rate: number): number;
  allowedDuration(level: Input, criterion_level: Input, criterion_duration: Input, exchange_rate: Input): Measured;
  doseToTwa(dose: number, criterion_level: number, exchange_rate: number): number;
  doseToTwa(dose: Input, criterion_level: Input, exchange_rate: Input): Measured;
  sabineAbsorptionArea(volume: number, reverberation_time: number, speed: number, attenuation: number): number;
  sabineAbsorptionArea(volume: Input, reverberation_time: Input, speed: Input, attenuation: Input): Measured;
  eyringMeanCoefficient(volume: number, surface_area: number, reverberation_time: number, speed: number, attenuation: number): number;
  eyringMeanCoefficient(volume: Input, surface_area: Input, reverberation_time: Input, speed: Input, attenuation: Input): Measured;
  roomConstant(absorption_area: number, mean_coefficient: number): number;
  roomConstant(absorption_area: Input, mean_coefficient: Input): Measured;
  criticalDistance(directivity: number, room_constant: number): number;
  criticalDistance(directivity: Input, room_constant: Input): Measured;
  directReverberantLevel(power_level: number, directivity: number, distance: number, room_constant: number): number;
  directReverberantLevel(power_level: Input, directivity: Input, distance: Input, room_constant: Input): Measured;
  schroederFrequency(reverberation_time: number, volume: number, speed: number): number;
  schroederFrequency(reverberation_time: Input, volume: Input, speed: Input): Measured;
  rectangularModeFrequency(speed: number, lengths: NumericArray, orders: NumericArray): number;
  modeCount(volume: number, area: number, edge_length: number, frequency: number, speed: number): number;
  modeCount(volume: Input, area: Input, edge_length: Input, frequency: Input, speed: Input): Measured;
  modalDensity(volume: number, area: number, edge_length: number, frequency: number, speed: number): number;
  modalDensity(volume: Input, area: Input, edge_length: Input, frequency: Input, speed: Input): Measured;
  meanFreePath(volume: number, area: number): number;
  meanFreePath(volume: Input, area: Input): Measured;
  fitzroyReverberationTime(volume: number, speed: number, areas: NumericArray, coefficients: NumericArray): number;
  weightingFilter(weighting: number, sample_rate: number): number[];
  sosResponseDb(frequency: number, sample_rate: number, sos: NumericArray): number;
  sosFilter(sos: NumericArray, state: NumericArray, input: NumericArray): number[];
  weightedBandLevels(weighting: number, fraction: number, first_index: number, band_levels: NumericArray): number[];
  weightedTotalLevel(weighting: number, fraction: number, first_index: number, band_levels: NumericArray): number;
  recordingBandLevels(fraction: number, first_index: number, order: number, sample_rate: number, calibration: number, reference: number, bands: number, samples: NumericArray): number[];
  recordingTotalLevel(weighting: number, sample_rate: number, calibration: number, reference: number, samples: NumericArray): number;
  recordingLevelSeries(weighting: number, sample_rate: number, calibration: number, reference: number, time_constant: number, samples: NumericArray): number[];
  programmeLoudness(layout: number, frames: number, sample_rate: number, samples: NumericArray): number;
  highestBandIndex(fraction: number, sample_rate: number): number;
  calibrationFactor(known_rms: number, samples: NumericArray): number;
  calibrationLevelU(calibration: number, calibration_u: number): number;
  bandBankDesign(fraction: number, first_index: number, order: number, sample_rate: number, bands: number): number[];
  bandBankAccumulate(order: number, sos: NumericArray, state: NumericArray, calibration: number, energy: NumericArray, samples: NumericArray): number[];
  bandBankLevels(count: number, reference: number, energy: NumericArray): number[];
  weightedEnergyAccumulate(sos: NumericArray, state: NumericArray, calibration: number, energy: number, samples: NumericArray): number[];
  channelWeights(layout: number): number[];
  kWeightingDesign(sample_rate: number): number[];
  segmentLength(sample_rate: number): number;
  segmentPowers(frames: number, sample_rate: number, weights: NumericArray, state: NumericArray, samples: NumericArray): number[];
  loudnessFromPower(power: number): number;
  loudnessFromPowerU(power: number, power_u: number): number;
  windowedLoudness(window: number, segments: NumericArray): number[];
  momentaryLoudnessSeries(segments: NumericArray): number[];
  shortTermLoudnessSeries(segments: NumericArray): number[];
  integratedLoudness(segments: NumericArray): number;
  levelSumAndDistance(reference_distance: number, distance: number, levels: NumericArray): LevelAtDistance;
}
export interface Acoustics {
  version: string;
  exports: WebAssembly.Exports;
  functionNames: readonly string[];
  f64: Functions;
  f32: Functions;
}
/** With no argument, loads acoustics.wasm packaged next to acoustics.js (Node: file system; browser: fetch). */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Acoustics>;
