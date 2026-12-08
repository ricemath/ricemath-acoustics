/** Numeric arrays are copied; callers retain ownership. */
export type NumericArray = ArrayLike<number>;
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
export interface Functions {
  call(name: string, args: NumericArray): number[];
  dbFromPowerRatio(ratio: number): number;
  dbFromAmplitudeRatio(ratio: number): number;
  powerRatioFromDb(level: number): number;
  amplitudeRatioFromDb(level: number): number;
  dbSum(levels: NumericArray): number;
  dbMean(levels: NumericArray): number;
  dbDifference(total: number, background: number): number;
  speedOfSoundAir(temperature: number): number;
  airDensity(temperature: number, pressure: number): number;
  characteristicImpedanceAir(temperature: number, pressure: number): number;
  wavelength(speed: number, frequency: number): number;
  massLawNormal(surface_mass: number, frequency: number, impedance: number): number;
  massLawDiffuse(surface_mass: number, frequency: number, impedance: number, limit_angle: number): number;
  criticalFrequency(speed: number, thickness: number, young_modulus: number, density: number, poisson_ratio: number): number;
  exactCentreFrequency(fraction: number, index: number): number;
  bandEdges(fraction: number, index: number): Band;
  bandIndex(fraction: number, frequency: number): number;
  aWeighting(frequency: number): number;
  cWeighting(frequency: number): number;
  frequencyWeighting(weighting: number, frequency: number): number;
  equivalentLevel(reference: number, pressures: NumericArray): number;
  exposureLevel(sample_rate: number, reference: number, pressures: NumericArray): number;
  exposureLevelFromLeq(leq: number, duration: number): number;
  exceedanceLevel(percent: number, levels: NumericArray): number;
  absorptionArea(areas: NumericArray, coefficients: NumericArray): number;
  meanAbsorptionCoefficient(areas: NumericArray, coefficients: NumericArray): number;
  sabineReverberationTime(volume: number, absorption_area: number, speed: number, attenuation: number): number;
  eyringReverberationTime(volume: number, surface_area: number, mean_coefficient: number, speed: number, attenuation: number): number;
  millingtonReverberationTime(volume: number, speed: number, attenuation: number, areas: NumericArray, coefficients: NumericArray): number;
  schroederDecay(impulse: NumericArray): number[];
  decayTime(sample_rate: number, range: number, impulse: NumericArray): number;
  decayTimeBetween(sample_rate: number, start_db: number, end_db: number, impulse: NumericArray): number;
  clarity(sample_rate: number, early_time: number, impulse: NumericArray): number;
  definition(sample_rate: number, early_time: number, impulse: NumericArray): number;
  centreTime(sample_rate: number, impulse: NumericArray): number;
  molarMassHumidAir(vapour_fraction: number): number;
  heatCapacityRatioHumidAir(vapour_fraction: number): number;
  speedOfSoundHumidAir(temperature: number, vapour_fraction: number): number;
  humidAirDensity(temperature: number, pressure: number, vapour_fraction: number): number;
  bandFilter(fraction: number, index: number, order: number, sample_rate: number): number[];
  exponentialMeanSquares(sample_rate: number, time_constant: number, pressures: NumericArray): number[];
  maxTimeWeightedLevel(sample_rate: number, time_constant: number, reference: number, pressures: NumericArray): number;
  peakLevel(reference: number, pressures: NumericArray): number;
  dailyExposureLevel(reference_duration: number, levels: NumericArray, durations: NumericArray): number;
  noiseDose(criterion_level: number, criterion_duration: number, exchange_rate: number, threshold: number, levels: NumericArray, durations: NumericArray): number;
  allowedDuration(level: number, criterion_level: number, criterion_duration: number, exchange_rate: number): number;
  doseToTwa(dose: number, criterion_level: number, exchange_rate: number): number;
  sabineAbsorptionArea(volume: number, reverberation_time: number, speed: number, attenuation: number): number;
  eyringMeanCoefficient(volume: number, surface_area: number, reverberation_time: number, speed: number, attenuation: number): number;
  roomConstant(absorption_area: number, mean_coefficient: number): number;
  criticalDistance(directivity: number, room_constant: number): number;
  directReverberantLevel(power_level: number, directivity: number, distance: number, room_constant: number): number;
  schroederFrequency(reverberation_time: number, volume: number, speed: number): number;
  rectangularModeFrequency(speed: number, lengths: NumericArray, orders: NumericArray): number;
  modeCount(volume: number, area: number, edge_length: number, frequency: number, speed: number): number;
  modalDensity(volume: number, area: number, edge_length: number, frequency: number, speed: number): number;
  meanFreePath(volume: number, area: number): number;
  fitzroyReverberationTime(volume: number, speed: number, areas: NumericArray, coefficients: NumericArray): number;
  weightingFilter(weighting: number, sample_rate: number): number[];
  sosResponseDb(frequency: number, sample_rate: number, sos: NumericArray): number;
  sosFilter(sos: NumericArray, state: NumericArray, input: NumericArray): number[];
  weightedBandLevels(weighting: number, fraction: number, first_index: number, band_levels: NumericArray): number[];
  weightedTotalLevel(weighting: number, fraction: number, first_index: number, band_levels: NumericArray): number;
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
