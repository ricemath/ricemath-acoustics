import type { Functions, Measured } from "../../wasm/js/acoustics.d.ts";
import { call, engine } from "./engine.ts";

type Range = number[][];
type Row = (number | string)[][];
const column = (value: number): number[] => [value];

type Deviation = number | string | null | undefined;
/** An empty standard deviation cell counts as 0. */
const deviation = (value: Deviation): number =>
  value === null || value === undefined || value === "" ? 0 : Number(value);
/** Runs an uncertain call and gives the row: value, std_dev, note. */
function measuredRow(run: (api: Functions) => Measured): Row {
  const m = call(() => run(engine().f64));
  return [[m.value, m.stdDev, m.warnings.join("; ")]];
}

/** Speed of sound in dry air at a temperature.
 * @customfunction SPEED_OF_SOUND_AIR
 * @param temperature Temperature in kelvin; finite and above zero.
 * @returns Speed of sound in m/s. */
export function speedOfSoundAir(temperature: number): number {
  return call(() => engine().f64.speedOfSoundAir(temperature));
}

/** Density of dry air at a temperature and a pressure.
 * @customfunction AIR_DENSITY
 * @param temperature Temperature in kelvin; finite and above zero.
 * @param pressure Absolute pressure in pascal; finite and above zero.
 * @returns Density in kg/m^3. */
export function airDensity(temperature: number, pressure: number): number {
  return call(() => engine().f64.airDensity(temperature, pressure));
}

/** Molar mass of humid air for a water vapour mole fraction.
 * @customfunction MOLAR_MASS_HUMID_AIR
 * @param vapourFraction Water vapour mole fraction in [0, 1].
 * @returns Molar mass in kg/mol. */
export function molarMassHumidAir(vapourFraction: number): number {
  return call(() => engine().f64.molarMassHumidAir(vapourFraction));
}

/** Heat capacity ratio of the ideal humid air mixture.
 * @customfunction HEAT_CAPACITY_RATIO_HUMID_AIR
 * @param vapourFraction Water vapour mole fraction in [0, 1].
 * @returns Heat capacity ratio, dimensionless. */
export function heatCapacityRatioHumidAir(vapourFraction: number): number {
  return call(() => engine().f64.heatCapacityRatioHumidAir(vapourFraction));
}

/** Speed of sound in ideal humid air.
 * @customfunction SPEED_OF_SOUND_HUMID_AIR
 * @param temperature Temperature in K; finite and positive.
 * @param vapourFraction Vapour mole fraction; finite in [0, 1].
 * @returns Speed in m/s. */
export function speedOfSoundHumidAir(temperature: number, vapourFraction: number): number {
  return call(() => engine().f64.speedOfSoundHumidAir(temperature, vapourFraction));
}
/** Density of ideal humid air.
 * @customfunction HUMID_AIR_DENSITY
 * @param temperature Temperature in K; finite and positive.
 * @param pressure Absolute pressure in Pa; finite and positive.
 * @param vapourFraction Vapour mole fraction; finite in [0, 1].
 * @returns Density in kg/m^3. */
export function humidAirDensity(
  temperature: number,
  pressure: number,
  vapourFraction: number,
): number {
  return call(() => engine().f64.humidAirDensity(temperature, pressure, vapourFraction));
}
/** Characteristic impedance of dry air.
 * @customfunction CHARACTERISTIC_IMPEDANCE_AIR
 * @param temperature Temperature in K; finite and positive.
 * @param pressure Absolute pressure in Pa; finite and positive.
 * @returns Impedance in rayl. */
export function characteristicImpedanceAir(temperature: number, pressure: number): number {
  return call(() => engine().f64.characteristicImpedanceAir(temperature, pressure));
}
/** Wavelength from speed and frequency.
 * @customfunction WAVELENGTH
 * @param speed Sound speed in m/s; finite and positive.
 * @param frequency Frequency in Hz; finite and positive.
 * @returns Wavelength in m. */
export function wavelength(speed: number, frequency: number): number {
  return call(() => engine().f64.wavelength(speed, frequency));
}
/** Exact fractional octave centre frequency.
 * @customfunction EXACT_CENTRE_FREQUENCY
 * @param fraction Octave denominator; integer in [1, 4294967295].
 * @param index Band index; integer in [-2147483648, 2147483647].
 * @returns Centre frequency in Hz. */
export function exactCentreFrequency(fraction: number, index: number): number {
  return call(() => engine().f64.exactCentreFrequency(fraction, index));
}
/** Exact fractional octave band edges.
 * @customfunction BAND_EDGES
 * @param fraction Octave denominator; integer in [1, 4294967295].
 * @param index Band index; integer in [-2147483648, 2147483647].
 * @returns One row: lower, centre, upper in Hz. */
export function bandEdges(fraction: number, index: number): Range {
  return call(() => {
    const band = engine().f64.bandEdges(fraction, index);
    return [[band.lower, band.centre, band.upper]];
  });
}
/** Index of the band containing a frequency.
 * @customfunction BAND_INDEX
 * @param fraction Octave denominator; integer in [1, 4294967295].
 * @param frequency Frequency in Hz; finite and positive.
 * @returns Dimensionless integer band index. */
export function bandIndex(fraction: number, frequency: number): number {
  return call(() => engine().f64.bandIndex(fraction, frequency));
}
/** Butterworth band-pass second order sections.
 * @customfunction BAND_FILTER
 * @param fraction Octave denominator; integer in [1, 4294967295].
 * @param index Band index; integer in [-2147483648, 2147483647].
 * @param order Filter order; integer in [1, 4].
 * @param sampleRate Sample rate in Hz; finite and above twice the upper band edge.
 * @returns Dimensionless coefficients as a column; b0,b1,b2,a0,a1,a2 per section. */
export function bandFilter(
  fraction: number,
  index: number,
  order: number,
  sampleRate: number,
): Range {
  return call(() => engine().f64.bandFilter(fraction, index, order, sampleRate)).map(column);
}
/** Early to late impulse energy ratio.
 * @customfunction CLARITY
 * @param impulse Impulse range from direct sound; nonempty, finite samples.
 * @param sampleRate Sample rate in Hz; finite and positive.
 * @param earlyTime Early interval in s; finite and positive.
 * @returns Clarity in dB. */
export function clarity(impulse: Range, sampleRate: number, earlyTime: number): number {
  return call(() => engine().f64.clarity(sampleRate, earlyTime, impulse.flat()));
}
/** Early fraction of impulse energy.
 * @customfunction DEFINITION
 * @param impulse Impulse range from direct sound; nonempty, finite samples.
 * @param sampleRate Sample rate in Hz; finite and positive.
 * @param earlyTime Early interval in s; finite and positive.
 * @returns Dimensionless fraction in [0, 1]. */
export function definition(impulse: Range, sampleRate: number, earlyTime: number): number {
  return call(() => engine().f64.definition(sampleRate, earlyTime, impulse.flat()));
}
/** Energy centre time of an impulse response.
 * @customfunction CENTRE_TIME
 * @param impulse Impulse range from direct sound; nonempty, finite samples.
 * @param sampleRate Sample rate in Hz; finite and positive.
 * @returns Centre time in s. */
export function centreTime(impulse: Range, sampleRate: number): number {
  return call(() => engine().f64.centreTime(sampleRate, impulse.flat()));
}
/** Decibel level of a power ratio.
 * @customfunction DB_FROM_POWER_RATIO
 * @param ratio Dimensionless ratio; finite and nonnegative.
 * @returns Level in dB. */
export function dbFromPowerRatio(ratio: number): number {
  return call(() => engine().f64.dbFromPowerRatio(ratio));
}
/** Decibel level of an amplitude ratio.
 * @customfunction DB_FROM_AMPLITUDE_RATIO
 * @param ratio Dimensionless ratio; finite and nonnegative.
 * @returns Level in dB. */
export function dbFromAmplitudeRatio(ratio: number): number {
  return call(() => engine().f64.dbFromAmplitudeRatio(ratio));
}
/** Power ratio from a decibel level.
 * @customfunction POWER_RATIO_FROM_DB
 * @param level Level in dB; finite.
 * @returns Dimensionless power ratio. */
export function powerRatioFromDb(level: number): number {
  return call(() => engine().f64.powerRatioFromDb(level));
}
/** Amplitude ratio from a decibel level.
 * @customfunction AMPLITUDE_RATIO_FROM_DB
 * @param level Level in dB; finite.
 * @returns Dimensionless amplitude ratio. */
export function amplitudeRatioFromDb(level: number): number {
  return call(() => engine().f64.amplitudeRatioFromDb(level));
}
/** Energy sum of levels.
 * @customfunction DB_SUM
 * @param levels Level range in dB; nonempty and finite.
 * @returns Level in dB. */
export function dbSum(levels: Range): number {
  return call(() => engine().f64.dbSum(levels.flat()));
}
/** Energy mean of levels.
 * @customfunction DB_MEAN
 * @param levels Level range in dB; nonempty and finite.
 * @returns Level in dB. */
export function dbMean(levels: Range): number {
  return call(() => engine().f64.dbMean(levels.flat()));
}
/** Remove background energy from a total level.
 * @customfunction DB_DIFFERENCE
 * @param total Total level in dB; finite and above background.
 * @param background Background level in dB; finite.
 * @returns Level in dB. */
export function dbDifference(total: number, background: number): number {
  return call(() => engine().f64.dbDifference(total, background));
}
/** Backward integrated impulse energy decay.
 * @customfunction SCHROEDER_DECAY
 * @param impulse Impulse range from direct sound; nonempty, finite samples.
 * @returns Decay in dB as a column; zero tails give negative infinity. */
export function schroederDecay(impulse: Range): Range {
  return call(() => engine().f64.schroederDecay(impulse.flat())).map(column);
}
/** Reverberation time over a standard decay range.
 * @customfunction DECAY_TIME
 * @param impulse Impulse range from direct sound; nonempty, finite samples.
 * @param sampleRate Sample rate in Hz; finite and positive.
 * @param range Decay enum: 0 EarlyDecay, 1 T20, 2 T30.
 * @returns Reverberation time in s. */
export function decayTime(impulse: Range, sampleRate: number, range: number): number {
  return call(() => engine().f64.decayTime(sampleRate, range, impulse.flat()));
}
/** Reverberation time between two decay levels.
 * @customfunction DECAY_TIME_BETWEEN
 * @param impulse Impulse range from direct sound; nonempty, finite samples.
 * @param sampleRate Sample rate in Hz; finite and positive.
 * @param startDb Start level in dB; finite and at most zero.
 * @param endDb End level in dB; finite and below startDb.
 * @returns Reverberation time in s. */
export function decayTimeBetween(
  impulse: Range,
  sampleRate: number,
  startDb: number,
  endDb: number,
): number {
  return call(() => engine().f64.decayTimeBetween(sampleRate, startDb, endDb, impulse.flat()));
}
/** Equivalent continuous pressure level.
 * @customfunction EQUIVALENT_LEVEL
 * @param pressures Pressure range in Pa; nonempty and finite.
 * @param reference Reference pressure in Pa; finite and positive.
 * @returns Level in dB. */
export function equivalentLevel(pressures: Range, reference: number): number {
  return call(() => engine().f64.equivalentLevel(reference, pressures.flat()));
}
/** Sound exposure level relative to one second.
 * @customfunction EXPOSURE_LEVEL
 * @param pressures Pressure range in Pa; nonempty and finite.
 * @param sampleRate Sample rate in Hz; finite and positive.
 * @param reference Reference pressure in Pa; finite and positive.
 * @returns Exposure level in dB. */
export function exposureLevel(pressures: Range, sampleRate: number, reference: number): number {
  return call(() => engine().f64.exposureLevel(sampleRate, reference, pressures.flat()));
}
/** Sound exposure level from Leq and duration.
 * @customfunction EXPOSURE_LEVEL_FROM_LEQ
 * @param leq Equivalent level in dB; finite.
 * @param duration Duration in s; finite and positive.
 * @returns Exposure level in dB. */
export function exposureLevelFromLeq(leq: number, duration: number): number {
  return call(() => engine().f64.exposureLevelFromLeq(leq, duration));
}
/** Nearest rank exceedance level.
 * @customfunction EXCEEDANCE_LEVEL
 * @param levels Level range in dB; nonempty and finite.
 * @param percent Exceedance percentage; finite in [0, 100].
 * @returns Level in dB. */
export function exceedanceLevel(levels: Range, percent: number): number {
  return call(() => engine().f64.exceedanceLevel(percent, levels.flat()));
}
/** Exponential pressure mean square from zero initial state.
 * @customfunction EXPONENTIAL_MEAN_SQUARES
 * @param pressures Pressure range in Pa; nonempty and finite.
 * @param sampleRate Sample rate in Hz; finite and positive.
 * @param timeConstant Averaging time in s; finite and positive.
 * @returns Mean squares in Pa^2 as a column. */
export function exponentialMeanSquares(
  pressures: Range,
  sampleRate: number,
  timeConstant: number,
): Range {
  return call(() =>
    engine().f64.exponentialMeanSquares(sampleRate, timeConstant, pressures.flat()),
  ).map(column);
}
/** Maximum exponentially time weighted pressure level.
 * @customfunction MAX_TIME_WEIGHTED_LEVEL
 * @param pressures Pressure range in Pa; nonempty and finite.
 * @param sampleRate Sample rate in Hz; finite and positive.
 * @param timeConstant Averaging time in s; finite and positive.
 * @param reference Reference pressure in Pa; finite and positive.
 * @returns Maximum level in dB. */
export function maxTimeWeightedLevel(
  pressures: Range,
  sampleRate: number,
  timeConstant: number,
  reference: number,
): number {
  return call(() =>
    engine().f64.maxTimeWeightedLevel(sampleRate, timeConstant, reference, pressures.flat()),
  );
}
/** Peak instantaneous pressure level.
 * @customfunction PEAK_LEVEL
 * @param pressures Pressure range in Pa; nonempty and finite.
 * @param reference Reference pressure in Pa; finite and positive.
 * @returns Peak level in dB. */
export function peakLevel(pressures: Range, reference: number): number {
  return call(() => engine().f64.peakLevel(reference, pressures.flat()));
}
/** Exposure normalized to a reference duration.
 * @customfunction DAILY_EXPOSURE_LEVEL
 * @param levels Level range in dB; nonempty and finite.
 * @param durations Duration range in s; finite, nonnegative, same count as levels.
 * @param referenceDuration Reference duration in s; finite and positive.
 * @returns Exposure level in dB. */
export function dailyExposureLevel(
  levels: Range,
  durations: Range,
  referenceDuration: number,
): number {
  return call(() =>
    engine().f64.dailyExposureLevel(referenceDuration, levels.flat(), durations.flat()),
  );
}
/** Noise dose above a threshold.
 * @customfunction NOISE_DOSE
 * @param levels Level range in dB; nonempty and finite.
 * @param durations Duration range in s; finite, nonnegative, same count as levels.
 * @param criterionLevel Criterion level in dB; finite.
 * @param criterionDuration Criterion duration in s; finite and positive.
 * @param exchangeRate Exchange rate in dB; finite and positive.
 * @param threshold Threshold level in dB; finite.
 * @returns Dose in percent. */
export function noiseDose(
  levels: Range,
  durations: Range,
  criterionLevel: number,
  criterionDuration: number,
  exchangeRate: number,
  threshold: number,
): number {
  return call(() =>
    engine().f64.noiseDose(
      criterionLevel,
      criterionDuration,
      exchangeRate,
      threshold,
      levels.flat(),
      durations.flat(),
    ),
  );
}
// Select at call time so engine initialization and replacement retain their semantics.
function scalar<Args extends number[]>(
  select: (api: Functions) => (...args: Args) => number,
): (...args: Args) => number {
  return (...args) => call(() => select(engine().f64)(...args));
}
/** Allowed duration for a noise criterion.
 * @customfunction ALLOWED_DURATION
 * @param level Level in dB; finite.
 * @param criterionLevel Criterion level in dB; finite.
 * @param criterionDuration Criterion duration in the desired time unit; finite and positive.
 * @param exchangeRate Exchange rate in dB; finite and positive.
 * @returns Duration in the criterion duration unit. */
export const allowedDuration = scalar((api) => api.allowedDuration.bind(api));
/** Time weighted average from noise dose.
 * @customfunction DOSE_TO_TWA
 * @param dose Dose in percent; finite and nonnegative.
 * @param criterionLevel Criterion level in dB; finite.
 * @param exchangeRate Exchange rate in dB; finite and positive.
 * @returns Level in dB. */
export const doseToTwa = scalar((api) => api.doseToTwa.bind(api));
/** Normal incidence mass law transmission loss.
 * @customfunction MASS_LAW_NORMAL
 * @param surfaceMass Surface mass in kg/m^2; finite and positive.
 * @param frequency Frequency in Hz; finite and positive.
 * @param impedance Fluid impedance in rayl; finite and positive.
 * @returns Loss in dB. */
export const massLawNormal = scalar((api) => api.massLawNormal.bind(api));
/** Diffuse field mass law transmission loss.
 * @customfunction MASS_LAW_DIFFUSE
 * @param surfaceMass Surface mass in kg/m^2; finite and positive.
 * @param frequency Frequency in Hz; finite and positive.
 * @param impedance Fluid impedance in rayl; finite and positive.
 * @param limitAngle Limit angle in radians; finite in (0, pi/2].
 * @returns Loss in dB. */
export const massLawDiffuse = scalar((api) => api.massLawDiffuse.bind(api));
/** Plate coincidence frequency.
 * @customfunction CRITICAL_FREQUENCY
 * @param speed Sound speed in m/s; finite and positive.
 * @param thickness Plate thickness in m; finite and positive.
 * @param youngModulus Young modulus in Pa; finite and positive.
 * @param density Density in kg/m^3; finite and positive.
 * @param poissonRatio Poisson ratio, dimensionless; finite in [0, 1).
 * @returns Frequency in Hz. */
export const criticalFrequency = scalar((api) => api.criticalFrequency.bind(api));
/** Sum of surface absorption areas.
 * @customfunction ABSORPTION_AREA
 * @param areas Area range in m^2; nonempty, finite and nonnegative.
 * @param coefficients Coefficient range, dimensionless; finite in [0, 1], matching areas.
 * @returns Absorption area in m^2. */
export function absorptionArea(areas: Range, coefficients: Range): number {
  return call(() => engine().f64.absorptionArea(areas.flat(), coefficients.flat()));
}
/** Area weighted mean absorption coefficient; total area must be positive.
 * @customfunction MEAN_ABSORPTION_COEFFICIENT
 * @param areas Area range in m^2; nonempty, finite and nonnegative.
 * @param coefficients Coefficient range, dimensionless; finite in [0, 1], matching areas.
 * @returns Dimensionless mean coefficient. */
export function meanAbsorptionCoefficient(areas: Range, coefficients: Range): number {
  return call(() => engine().f64.meanAbsorptionCoefficient(areas.flat(), coefficients.flat()));
}
/** Sabine reverberation time.
 * @customfunction SABINE_REVERBERATION_TIME
 * @param volume Volume in m^3; finite and positive.
 * @param absorptionArea Absorption area in m^2; finite and nonnegative.
 * @param speed Sound speed in m/s; finite and positive.
 * @param attenuation Air power attenuation in 1/m; finite and nonnegative.
 * @returns Time in s. */
export const sabineReverberationTime = scalar((api) => api.sabineReverberationTime.bind(api));
/** Eyring reverberation time.
 * @customfunction EYRING_REVERBERATION_TIME
 * @param volume Volume in m^3; finite and positive.
 * @param surfaceArea Surface area in m^2; finite and positive.
 * @param meanCoefficient Mean coefficient, dimensionless; finite in [0, 1].
 * @param speed Sound speed in m/s; finite and positive.
 * @param attenuation Air power attenuation in 1/m; finite and nonnegative.
 * @returns Time in s. */
export const eyringReverberationTime = scalar((api) => api.eyringReverberationTime.bind(api));
/** Absorption area for a target Sabine time.
 * @customfunction SABINE_ABSORPTION_AREA
 * @param volume Volume in m^3; finite and positive.
 * @param reverberationTime Reverberation time in s; finite and positive.
 * @param speed Sound speed in m/s; finite and positive.
 * @param attenuation Air power attenuation in 1/m; finite and nonnegative.
 * @returns Absorption area in m^2. */
export const sabineAbsorptionArea = scalar((api) => api.sabineAbsorptionArea.bind(api));
/** Mean coefficient for a target Eyring time.
 * @customfunction EYRING_MEAN_COEFFICIENT
 * @param volume Volume in m^3; finite and positive.
 * @param surfaceArea Surface area in m^2; finite and positive.
 * @param reverberationTime Reverberation time in s; finite and positive.
 * @param speed Sound speed in m/s; finite and positive.
 * @param attenuation Air power attenuation in 1/m; finite and nonnegative.
 * @returns Dimensionless mean coefficient. */
export const eyringMeanCoefficient = scalar((api) => api.eyringMeanCoefficient.bind(api));
/** Millington reverberation time.
 * @customfunction MILLINGTON_REVERBERATION_TIME
 * @param volume Volume in m^3; finite and positive.
 * @param areas Area range in m^2; nonempty, finite and nonnegative.
 * @param coefficients Coefficient range, dimensionless; finite in [0, 1], matching areas.
 * @param speed Sound speed in m/s; finite and positive.
 * @param attenuation Air power attenuation in 1/m; finite and nonnegative.
 * @returns Time in s. */
export function millingtonReverberationTime(
  volume: number,
  areas: Range,
  coefficients: Range,
  speed: number,
  attenuation: number,
): number {
  return call(() =>
    engine().f64.millingtonReverberationTime(
      volume,
      speed,
      attenuation,
      areas.flat(),
      coefficients.flat(),
    ),
  );
}
/** Room constant from absorption.
 * @customfunction ROOM_CONSTANT
 * @param absorptionArea Absorption area in m^2; finite and positive.
 * @param meanCoefficient Mean coefficient, dimensionless; finite in [0, 1).
 * @returns Room constant in m^2. */
export const roomConstant = scalar((api) => api.roomConstant.bind(api));
/** Distance of equal direct and reverberant energy.
 * @customfunction CRITICAL_DISTANCE
 * @param directivity Directivity factor, dimensionless; finite and positive.
 * @param roomConstant Room constant in m^2; finite and positive.
 * @returns Distance in m. */
export const criticalDistance = scalar((api) => api.criticalDistance.bind(api));
/** Direct plus reverberant sound level.
 * @customfunction DIRECT_REVERBERANT_LEVEL
 * @param powerLevel Power level in dB; finite and positive.
 * @param directivity Directivity factor, dimensionless; finite and positive.
 * @param distance Distance in m; finite and positive.
 * @param roomConstant Room constant in m^2; finite and positive.
 * @returns Level in dB. */
export const directReverberantLevel = scalar((api) => api.directReverberantLevel.bind(api));
/** Schroeder transition frequency.
 * @customfunction SCHROEDER_FREQUENCY
 * @param reverberationTime Reverberation time in s; finite and positive.
 * @param volume Volume in m^3; finite and positive.
 * @param speed Sound speed in m/s; finite and positive.
 * @returns Frequency in Hz. */
export const schroederFrequency = scalar((api) => api.schroederFrequency.bind(api));
/** Rectangular room mode frequency.
 * @customfunction RECTANGULAR_MODE_FREQUENCY
 * @param lengths Three lengths in m; finite and positive.
 * @param orders Three mode orders; integers in [0, 4294967295], not all zero.
 * @param speed Sound speed in m/s; finite and positive.
 * @returns Frequency in Hz. */
export function rectangularModeFrequency(lengths: Range, orders: Range, speed: number): number {
  return call(() => engine().f64.rectangularModeFrequency(speed, lengths.flat(), orders.flat()));
}
/** Weyl room mode count.
 * @customfunction MODE_COUNT
 * @param volume Volume in m^3; finite and positive.
 * @param area Total surface area in m^2; finite and positive.
 * @param edgeLength Total edge length in m; finite and positive.
 * @param frequency Frequency in Hz; finite and nonnegative.
 * @param speed Sound speed in m/s; finite and positive.
 * @returns Dimensionless mode count. */
export const modeCount = scalar((api) => api.modeCount.bind(api));
/** Weyl room modal density.
 * @customfunction MODAL_DENSITY
 * @param volume Volume in m^3; finite and positive.
 * @param area Total surface area in m^2; finite and positive.
 * @param edgeLength Total edge length in m; finite and positive.
 * @param frequency Frequency in Hz; finite and nonnegative.
 * @param speed Sound speed in m/s; finite and positive.
 * @returns Modes per Hz. */
export const modalDensity = scalar((api) => api.modalDensity.bind(api));
/** Mean free path between wall reflections.
 * @customfunction MEAN_FREE_PATH
 * @param volume Volume in m^3; finite and positive.
 * @param area Total surface area in m^2; finite and positive.
 * @returns Path in m. */
export const meanFreePath = scalar((api) => api.meanFreePath.bind(api));
/** Fitzroy reverberation time.
 * @customfunction FITZROY_REVERBERATION_TIME
 * @param volume Volume in m^3; finite and positive.
 * @param areas Three wall-pair areas in m^2; finite and positive.
 * @param coefficients Three wall-pair coefficients, dimensionless; finite in (0, 1].
 * @param speed Sound speed in m/s; finite and positive.
 * @returns Time in s. */
export function fitzroyReverberationTime(
  volume: number,
  areas: Range,
  coefficients: Range,
  speed: number,
): number {
  return call(() =>
    engine().f64.fitzroyReverberationTime(volume, speed, areas.flat(), coefficients.flat()),
  );
}
/** A frequency weighting correction.
 * @customfunction A_WEIGHTING
 * @param frequency Frequency in Hz; finite and positive.
 * @returns Correction in dB. */
export const aWeighting = scalar((api) => api.aWeighting.bind(api));
/** C frequency weighting correction.
 * @customfunction C_WEIGHTING
 * @param frequency Frequency in Hz; finite and positive.
 * @returns Correction in dB. */
export const cWeighting = scalar((api) => api.cWeighting.bind(api));
/** Selected frequency weighting correction.
 * @customfunction FREQUENCY_WEIGHTING
 * @param weighting Weighting enum: 0 A, 1 C, 2 Z.
 * @param frequency Frequency in Hz; finite and positive.
 * @returns Correction in dB. */
export const frequencyWeighting = scalar((api) => api.frequencyWeighting.bind(api));
/** Matched-pole frequency weighting filter.
 * @customfunction WEIGHTING_FILTER
 * @param weighting Weighting enum: 0 A, 1 C, 2 Z.
 * @param sampleRate Sample rate in Hz; finite and positive, above 2000 for A/C.
 * @returns Dimensionless column: b0,b1,b2,a0,a1,a2 per active section. */
export function weightingFilter(weighting: number, sampleRate: number): Range {
  return call(() => engine().f64.weightingFilter(weighting, sampleRate)).map(column);
}
/** Magnitude response of a normalized SOS cascade.
 * @customfunction SOS_RESPONSE_DB
 * @param sos Finite normalized SOS range; b0,b1,b2,1,a1,a2 per section.
 * @param frequency Frequency in Hz; finite, positive and below half the sample rate.
 * @param sampleRate Sample rate in Hz; finite and positive.
 * @returns Response in dB. */
export function sosResponseDb(sos: Range, frequency: number, sampleRate: number): number {
  return call(() => engine().f64.sosResponseDb(frequency, sampleRate, sos.flat()));
}
/** Filter a sample block with a normalized SOS cascade.
 * @customfunction SOS_FILTER
 * @param sos Finite normalized SOS range; b0,b1,b2,1,a1,a2 per section.
 * @param state Finite initial state range; two values per SOS section.
 * @param input Finite input sample range in the signal unit.
 * @returns Column of filtered samples followed by updated state, in the signal unit. */
export function sosFilter(sos: Range, state: Range, input: Range): Range {
  return call(() => engine().f64.sosFilter(sos.flat(), state.flat(), input.flat())).map(column);
}
/** Frequency weighted fractional octave band levels.
 * @customfunction WEIGHTED_BAND_LEVELS
 * @param weighting Weighting enum: 0 A, 1 C, 2 Z.
 * @param fraction Octave denominator; integer in [1, 4294967295].
 * @param firstIndex First band index; integer in [-2147483648, 2147483647].
 * @param bandLevels Nonempty finite level range in dB, ascending band indices.
 * @returns Levels in dB as a column. */
export function weightedBandLevels(
  weighting: number,
  fraction: number,
  firstIndex: number,
  bandLevels: Range,
): Range {
  return call(() =>
    engine().f64.weightedBandLevels(weighting, fraction, firstIndex, bandLevels.flat()),
  ).map(column);
}
/** Energy total of frequency weighted bands.
 * @customfunction WEIGHTED_TOTAL_LEVEL
 * @param weighting Weighting enum: 0 A, 1 C, 2 Z.
 * @param fraction Octave denominator; integer in [1, 4294967295].
 * @param firstIndex First band index; integer in [-2147483648, 2147483647].
 * @param bandLevels Nonempty finite level range in dB, ascending band indices.
 * @returns Level in dB. */
export function weightedTotalLevel(
  weighting: number,
  fraction: number,
  firstIndex: number,
  bandLevels: Range,
): number {
  return call(() =>
    engine().f64.weightedTotalLevel(weighting, fraction, firstIndex, bandLevels.flat()),
  );
}

/** Level of each fractional octave band of a recording.
 * @customfunction RECORDING_BAND_LEVELS
 * @param fraction Octave denominator; integer in [1, 4294967295].
 * @param firstIndex First band index; integer in [-2147483648, 2147483647].
 * @param order Filter order; integer in [1, 4].
 * @param sampleRate Sample rate in Hz; finite and positive.
 * @param calibration Factor from sample values to pascal; finite and positive.
 * @param reference Reference pressure in Pa; finite and positive.
 * @param bands Number of bands to give; integer, at least 1.
 * @param samples Nonempty finite range of pressure samples, in time order.
 * @returns Levels in dB as a column, one for each band. */
export function recordingBandLevels(
  fraction: number,
  firstIndex: number,
  order: number,
  sampleRate: number,
  calibration: number,
  reference: number,
  bands: number,
  samples: Range,
): Range {
  return call(() =>
    engine().f64.recordingBandLevels(
      fraction,
      firstIndex,
      order,
      sampleRate,
      calibration,
      reference,
      bands,
      samples.flat(),
    ),
  ).map(column);
}
/** A, C or Z level of a whole recording.
 * @customfunction RECORDING_TOTAL_LEVEL
 * @param weighting Weighting enum: 0 A, 1 C, 2 Z.
 * @param sampleRate Sample rate in Hz; finite and positive.
 * @param calibration Factor from sample values to pascal; finite and positive.
 * @param reference Reference pressure in Pa; finite and positive.
 * @param samples Nonempty finite range of pressure samples, in time order.
 * @returns Level in dB. */
export function recordingTotalLevel(
  weighting: number,
  sampleRate: number,
  calibration: number,
  reference: number,
  samples: Range,
): number {
  return call(() =>
    engine().f64.recordingTotalLevel(weighting, sampleRate, calibration, reference, samples.flat()),
  );
}
/** Weighted level of a recording at each sample, with Fast or Slow time weighting.
 * @customfunction RECORDING_LEVEL_SERIES
 * @param weighting Weighting enum: 0 A, 1 C, 2 Z.
 * @param sampleRate Sample rate in Hz; finite and positive.
 * @param calibration Factor from sample values to pascal; finite and positive.
 * @param reference Reference pressure in Pa; finite and positive.
 * @param timeConstant Time constant in s: 0.125 is Fast, 1 is Slow; finite and positive.
 * @param samples Nonempty finite range of pressure samples, in time order.
 * @returns Levels in dB as a column, one for each sample. */
export function recordingLevelSeries(
  weighting: number,
  sampleRate: number,
  calibration: number,
  reference: number,
  timeConstant: number,
  samples: Range,
): Range {
  return call(() =>
    engine().f64.recordingLevelSeries(
      weighting,
      sampleRate,
      calibration,
      reference,
      timeConstant,
      samples.flat(),
    ),
  ).map(column);
}
/** Integrated loudness of a programme in LUFS.
 * @customfunction PROGRAMME_LOUDNESS
 * @param layout Layout enum: 0 mono, 1 stereo, 2 5.1.
 * @param sampleRate Sample rate in Hz; finite and positive.
 * @param samples Finite range with one row for each frame and one column for each channel of the layout.
 * @returns Loudness in LUFS. */
export function programmeLoudness(layout: number, sampleRate: number, samples: Range): number {
  const frames = samples.length;
  const width = samples[0]?.length ?? 0;
  const planar = Array.from({ length: width }, (_, c) =>
    samples.map((row) => row[c] ?? Number.NaN),
  ).flat();
  return call(() => engine().f64.programmeLoudness(layout, frames, sampleRate, planar));
}
/** Tells you the highest octave-fraction band that a sample rate can show.
 * @customfunction HIGHEST_BAND_INDEX
 * @param fraction Bands in each octave; integer in [1, 4294967295].
 * @param sampleRate Sample rate; finite and positive.
 * @returns Band index, a whole number. */
export function highestBandIndex(fraction: number, sampleRate: number): number {
  return call(() => engine().f64.highestBandIndex(fraction, sampleRate));
}
/** Gives the factor from sample values to pascal, from a recording of a calibrator.
 * @customfunction CALIBRATION_FACTOR
 * @param knownRms Known RMS pressure of the calibrator; finite and positive.
 * @param samples Recording of the calibrator; nonempty finite range, not all zero.
 * @returns Pascal per sample unit. */
export function calibrationFactor(knownRms: number, samples: Range): number {
  return call(() => engine().f64.calibrationFactor(knownRms, samples.flat()));
}
/** Gives the uncertainty in dB of a calibration factor that has an uncertainty.
 * @customfunction CALIBRATION_LEVEL_U
 * @param calibration Calibration factor; finite and positive.
 * @param calibrationU Standard uncertainty of the factor; finite, not negative.
 * @returns Uncertainty in dB. */
export function calibrationLevelU(calibration: number, calibrationU: number): number {
  return call(() => engine().f64.calibrationLevelU(calibration, calibrationU));
}
/** Gives the filter sections of a bank of adjacent bands.
 * @customfunction BAND_BANK_DESIGN
 * @param fraction Bands in each octave; integer in [1, 4294967295].
 * @param firstIndex Index of the first band; integer in [-2147483648, 2147483647].
 * @param order Order of the band filters; integer in [1, 4].
 * @param sampleRate Sample rate; finite and positive.
 * @param bands Number of bands; integer, at least 1.
 * @returns Column of numbers: b0,b1,b2,a0,a1,a2 for each section, `order` sections for each band. */
export function bandBankDesign(
  fraction: number,
  firstIndex: number,
  order: number,
  sampleRate: number,
  bands: number,
): Range {
  return call(() =>
    engine().f64.bandBankDesign(fraction, firstIndex, order, sampleRate, bands),
  ).map(column);
}
/** Adds the energy of a part of a recording to the energy of each band.
 * @customfunction BAND_BANK_ACCUMULATE
 * @param order Order of the band filters; integer in [1, 4].
 * @param sos Sections from BAND_BANK_DESIGN; six values for each section; a multiple of the order.
 * @param state Filter state; zeros for the first part; two values for each section.
 * @param calibration Factor from sample values to pascal; finite and positive.
 * @param energy Energy of each band so far; zeros for the first part; one finite value for each band.
 * @param samples The part of the recording; finite range.
 * @returns Column of numbers: the new state, then the new energy of each band. */
export function bandBankAccumulate(
  order: number,
  sos: Range,
  state: Range,
  calibration: number,
  energy: Range,
  samples: Range,
): Range {
  return call(() =>
    engine().f64.bandBankAccumulate(
      order,
      sos.flat(),
      state.flat(),
      calibration,
      energy.flat(),
      samples.flat(),
    ),
  ).map(column);
}
/** Gives the band levels in dB from the summed energies.
 * @customfunction BAND_BANK_LEVELS
 * @param count Count of samples that made the energies; integer, at least 1.
 * @param reference Reference pressure; finite and positive.
 * @param energy Summed energy of each band; finite range, not negative.
 * @returns Column of numbers. Levels in dB. */
export function bandBankLevels(count: number, reference: number, energy: Range): Range {
  return call(() => engine().f64.bandBankLevels(count, reference, energy.flat())).map(column);
}
/** Adds the weighted energy of a part of a recording.
 * @customfunction WEIGHTED_ENERGY_ACCUMULATE
 * @param sos Sections of the weighting filter; six values for each section.
 * @param state Filter state; zeros for the first part; two values for each section.
 * @param calibration Factor from sample values to pascal; finite and positive.
 * @param energy Energy so far; 0 for the first part; finite.
 * @param samples The part of the recording; finite range.
 * @returns Column of numbers: the new state, then the new energy as the last cell. */
export function weightedEnergyAccumulate(
  sos: Range,
  state: Range,
  calibration: number,
  energy: number,
  samples: Range,
): Range {
  return call(() =>
    engine().f64.weightedEnergyAccumulate(
      sos.flat(),
      state.flat(),
      calibration,
      energy,
      samples.flat(),
    ),
  ).map(column);
}
/** Gives the weight of each channel of a layout for loudness.
 * @customfunction CHANNEL_WEIGHTS
 * @param layout Layout enum: 0 mono, 1 stereo, 2 5.1; one of 0, 1, 2.
 * @returns Column of numbers: one weight for each channel. */
export function channelWeights(layout: number): Range {
  return call(() => engine().f64.channelWeights(layout)).map(column);
}
/** Gives the two filter sections of the K-weighting for loudness.
 * @customfunction K_WEIGHTING_DESIGN
 * @param sampleRate Sample rate; finite and positive.
 * @returns Column of 12 numbers: two sections of b0,b1,b2,a0,a1,a2. */
export function kWeightingDesign(sampleRate: number): Range {
  return call(() => engine().f64.kWeightingDesign(sampleRate)).map(column);
}
/** Gives the count of samples in one segment of 100 ms.
 * @customfunction SEGMENT_LENGTH
 * @param sampleRate Sample rate; finite and positive.
 * @returns Count of samples. */
export function segmentLength(sampleRate: number): number {
  return call(() => engine().f64.segmentLength(sampleRate));
}
/** Gives the weighted power of each segment of 100 ms of a programme.
 * @customfunction SEGMENT_POWERS
 * @param sampleRate Sample rate; finite and positive.
 * @param weights Weight of each channel from CHANNEL_WEIGHTS; one finite value for each channel.
 * @param state Filter state; zeros for the first part; four values for each channel.
 * @param samples One row for each frame and one column for each channel; finite range.
 * @returns Column of numbers: the power of each segment, then the new state (four cells for each channel). */
export function segmentPowers(
  sampleRate: number,
  weights: Range,
  state: Range,
  samples: Range,
): Range {
  const frames = samples.length;
  const width = samples[0]?.length ?? 0;
  const planar = Array.from({ length: width }, (_, c) =>
    samples.map((row) => row[c] ?? Number.NaN),
  ).flat();
  return call(() =>
    engine().f64.segmentPowers(frames, sampleRate, weights.flat(), state.flat(), planar),
  ).map(column);
}
/** Gives the loudness in LUFS of a weighted power.
 * @customfunction LOUDNESS_FROM_POWER
 * @param power Weighted mean square; finite and positive.
 * @returns Loudness in LUFS. */
export function loudnessFromPower(power: number): number {
  return call(() => engine().f64.loudnessFromPower(power));
}
/** Gives the uncertainty in LU of a loudness from a power and its uncertainty.
 * @customfunction LOUDNESS_FROM_POWER_U
 * @param power Weighted mean square; finite and positive.
 * @param powerU Standard uncertainty of the power; finite, not negative.
 * @returns Uncertainty in LU. */
export function loudnessFromPowerU(power: number, powerU: number): number {
  return call(() => engine().f64.loudnessFromPowerU(power, powerU));
}
/** Gives the loudness of each sliding window of segments.
 * @customfunction WINDOWED_LOUDNESS
 * @param window Segments in each window; integer, at least 1.
 * @param segments Segment powers from SEGMENT_POWERS; finite range, not negative, at least `window` values.
 * @returns Column of numbers. Loudness in LUFS for each window. */
export function windowedLoudness(window: number, segments: Range): Range {
  return call(() => engine().f64.windowedLoudness(window, segments.flat())).map(column);
}
/** Gives the momentary loudness (400 ms) at each segment from the fourth.
 * @customfunction MOMENTARY_LOUDNESS_SERIES
 * @param segments Segment powers from SEGMENT_POWERS; finite range, not negative, at least 4 values.
 * @returns Column of numbers. Loudness in LUFS. */
export function momentaryLoudnessSeries(segments: Range): Range {
  return call(() => engine().f64.momentaryLoudnessSeries(segments.flat())).map(column);
}
/** Gives the short-term loudness (3 s) at each segment from the 30th.
 * @customfunction SHORT_TERM_LOUDNESS_SERIES
 * @param segments Segment powers from SEGMENT_POWERS; finite range, not negative, at least 30 values.
 * @returns Column of numbers. Loudness in LUFS. */
export function shortTermLoudnessSeries(segments: Range): Range {
  return call(() => engine().f64.shortTermLoudnessSeries(segments.flat())).map(column);
}
/** Gives the gated loudness of a programme from its segment powers.
 * @customfunction INTEGRATED_LOUDNESS
 * @param segments Segment powers from SEGMENT_POWERS; finite range, not negative, at least 4 values.
 * @returns Loudness in LUFS. */
export function integratedLoudness(segments: Range): number {
  return call(() => engine().f64.integratedLoudness(segments.flat()));
}

/** Gives the sum of sound sources and the level at a distance in one call.
 * @customfunction LEVEL_SUM_AND_DISTANCE
 * @param levels Source levels in dB; finite range, at least one value.
 * @param referenceDistance Distance of the source levels in m; finite and above zero.
 * @param distance Distance of the listener in m; finite and above zero.
 * @returns Column: level sum in dB, attenuation in dB, level in dB, loudest source index from 0, excess of the sum above the loudest source in dB. */
export function levelSumAndDistance(
  levels: Range,
  referenceDistance: number,
  distance: number,
): Range {
  return call(() => {
    const r = engine().f64.levelSumAndDistance(referenceDistance, distance, levels.flat());
    return [r.levelSum, r.attenuation, r.level, r.loudest, r.aboveLoudest];
  }).map(column);
}

// Uncertain forms: the plain inputs in order, then one standard deviation for each real input.
// The result is one row: value, std_dev, note. An empty standard deviation cell is 0.
/** Speed of sound in dry air at a temperature. With standard deviations.
 * @customfunction SPEED_OF_SOUND_AIR_U
 * @param temperature Temperature in kelvin; finite and above zero.
 * @param temperatureStdDev Standard deviation of temperature, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function speedOfSoundAirU(temperature: number, temperatureStdDev: number): Row {
  return measuredRow((api) =>
    api.speedOfSoundAir({ value: temperature, stdDev: deviation(temperatureStdDev) }),
  );
}
/** Density of dry air at a temperature and a pressure. With standard deviations.
 * @customfunction AIR_DENSITY_U
 * @param temperature Temperature in kelvin; finite and above zero.
 * @param pressure Absolute pressure in pascal; finite and above zero.
 * @param temperatureStdDev Standard deviation of temperature, in its unit; empty or 0 is exact; finite, not negative.
 * @param pressureStdDev Standard deviation of pressure, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function airDensityU(
  temperature: number,
  pressure: number,
  temperatureStdDev: number,
  pressureStdDev: number,
): Row {
  return measuredRow((api) =>
    api.airDensity(
      { value: temperature, stdDev: deviation(temperatureStdDev) },
      { value: pressure, stdDev: deviation(pressureStdDev) },
    ),
  );
}
/** Characteristic impedance of dry air. With standard deviations.
 * @customfunction CHARACTERISTIC_IMPEDANCE_AIR_U
 * @param temperature Temperature in K; finite and positive.
 * @param pressure Absolute pressure in Pa; finite and positive.
 * @param temperatureStdDev Standard deviation of temperature, in its unit; empty or 0 is exact; finite, not negative.
 * @param pressureStdDev Standard deviation of pressure, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function characteristicImpedanceAirU(
  temperature: number,
  pressure: number,
  temperatureStdDev: number,
  pressureStdDev: number,
): Row {
  return measuredRow((api) =>
    api.characteristicImpedanceAir(
      { value: temperature, stdDev: deviation(temperatureStdDev) },
      { value: pressure, stdDev: deviation(pressureStdDev) },
    ),
  );
}
/** Wavelength from speed and frequency. With standard deviations.
 * @customfunction WAVELENGTH_U
 * @param speed Sound speed in m/s; finite and positive.
 * @param frequency Frequency in Hz; finite and positive.
 * @param speedStdDev Standard deviation of speed, in its unit; empty or 0 is exact; finite, not negative.
 * @param frequencyStdDev Standard deviation of frequency, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function wavelengthU(
  speed: number,
  frequency: number,
  speedStdDev: number,
  frequencyStdDev: number,
): Row {
  return measuredRow((api) =>
    api.wavelength(
      { value: speed, stdDev: deviation(speedStdDev) },
      { value: frequency, stdDev: deviation(frequencyStdDev) },
    ),
  );
}
/** Molar mass of humid air for a water vapour mole fraction. With standard deviations.
 * @customfunction MOLAR_MASS_HUMID_AIR_U
 * @param vapourFraction Water vapour mole fraction in [0, 1].
 * @param vapourFractionStdDev Standard deviation of vapourFraction, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function molarMassHumidAirU(vapourFraction: number, vapourFractionStdDev: number): Row {
  return measuredRow((api) =>
    api.molarMassHumidAir({ value: vapourFraction, stdDev: deviation(vapourFractionStdDev) }),
  );
}
/** Heat capacity ratio of the ideal humid air mixture. With standard deviations.
 * @customfunction HEAT_CAPACITY_RATIO_HUMID_AIR_U
 * @param vapourFraction Water vapour mole fraction in [0, 1].
 * @param vapourFractionStdDev Standard deviation of vapourFraction, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function heatCapacityRatioHumidAirU(
  vapourFraction: number,
  vapourFractionStdDev: number,
): Row {
  return measuredRow((api) =>
    api.heatCapacityRatioHumidAir({
      value: vapourFraction,
      stdDev: deviation(vapourFractionStdDev),
    }),
  );
}
/** Speed of sound in ideal humid air. With standard deviations.
 * @customfunction SPEED_OF_SOUND_HUMID_AIR_U
 * @param temperature Temperature in K; finite and positive.
 * @param vapourFraction Vapour mole fraction; finite in [0, 1].
 * @param temperatureStdDev Standard deviation of temperature, in its unit; empty or 0 is exact; finite, not negative.
 * @param vapourFractionStdDev Standard deviation of vapourFraction, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function speedOfSoundHumidAirU(
  temperature: number,
  vapourFraction: number,
  temperatureStdDev: number,
  vapourFractionStdDev: number,
): Row {
  return measuredRow((api) =>
    api.speedOfSoundHumidAir(
      { value: temperature, stdDev: deviation(temperatureStdDev) },
      { value: vapourFraction, stdDev: deviation(vapourFractionStdDev) },
    ),
  );
}
/** Density of ideal humid air. With standard deviations.
 * @customfunction HUMID_AIR_DENSITY_U
 * @param temperature Temperature in K; finite and positive.
 * @param pressure Absolute pressure in Pa; finite and positive.
 * @param vapourFraction Vapour mole fraction; finite in [0, 1].
 * @param temperatureStdDev Standard deviation of temperature, in its unit; empty or 0 is exact; finite, not negative.
 * @param pressureStdDev Standard deviation of pressure, in its unit; empty or 0 is exact; finite, not negative.
 * @param vapourFractionStdDev Standard deviation of vapourFraction, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function humidAirDensityU(
  temperature: number,
  pressure: number,
  vapourFraction: number,
  temperatureStdDev: number,
  pressureStdDev: number,
  vapourFractionStdDev: number,
): Row {
  return measuredRow((api) =>
    api.humidAirDensity(
      { value: temperature, stdDev: deviation(temperatureStdDev) },
      { value: pressure, stdDev: deviation(pressureStdDev) },
      { value: vapourFraction, stdDev: deviation(vapourFractionStdDev) },
    ),
  );
}
/** Decibel level of a power ratio. With standard deviations.
 * @customfunction DB_FROM_POWER_RATIO_U
 * @param ratio Dimensionless ratio; finite and nonnegative.
 * @param ratioStdDev Standard deviation of ratio, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function dbFromPowerRatioU(ratio: number, ratioStdDev: number): Row {
  return measuredRow((api) =>
    api.dbFromPowerRatio({ value: ratio, stdDev: deviation(ratioStdDev) }),
  );
}
/** Decibel level of an amplitude ratio. With standard deviations.
 * @customfunction DB_FROM_AMPLITUDE_RATIO_U
 * @param ratio Dimensionless ratio; finite and nonnegative.
 * @param ratioStdDev Standard deviation of ratio, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function dbFromAmplitudeRatioU(ratio: number, ratioStdDev: number): Row {
  return measuredRow((api) =>
    api.dbFromAmplitudeRatio({ value: ratio, stdDev: deviation(ratioStdDev) }),
  );
}
/** Power ratio from a decibel level. With standard deviations.
 * @customfunction POWER_RATIO_FROM_DB_U
 * @param level Level in dB; finite.
 * @param levelStdDev Standard deviation of level, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function powerRatioFromDbU(level: number, levelStdDev: number): Row {
  return measuredRow((api) =>
    api.powerRatioFromDb({ value: level, stdDev: deviation(levelStdDev) }),
  );
}
/** Amplitude ratio from a decibel level. With standard deviations.
 * @customfunction AMPLITUDE_RATIO_FROM_DB_U
 * @param level Level in dB; finite.
 * @param levelStdDev Standard deviation of level, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function amplitudeRatioFromDbU(level: number, levelStdDev: number): Row {
  return measuredRow((api) =>
    api.amplitudeRatioFromDb({ value: level, stdDev: deviation(levelStdDev) }),
  );
}
/** Remove background energy from a total level. With standard deviations.
 * @customfunction DB_DIFFERENCE_U
 * @param total Total level in dB; finite and above background.
 * @param background Background level in dB; finite.
 * @param totalStdDev Standard deviation of total, in its unit; empty or 0 is exact; finite, not negative.
 * @param backgroundStdDev Standard deviation of background, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function dbDifferenceU(
  total: number,
  background: number,
  totalStdDev: number,
  backgroundStdDev: number,
): Row {
  return measuredRow((api) =>
    api.dbDifference(
      { value: total, stdDev: deviation(totalStdDev) },
      { value: background, stdDev: deviation(backgroundStdDev) },
    ),
  );
}
/** Sound exposure level from Leq and duration. With standard deviations.
 * @customfunction EXPOSURE_LEVEL_FROM_LEQ_U
 * @param leq Equivalent level in dB; finite.
 * @param duration Duration in s; finite and positive.
 * @param leqStdDev Standard deviation of leq, in its unit; empty or 0 is exact; finite, not negative.
 * @param durationStdDev Standard deviation of duration, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function exposureLevelFromLeqU(
  leq: number,
  duration: number,
  leqStdDev: number,
  durationStdDev: number,
): Row {
  return measuredRow((api) =>
    api.exposureLevelFromLeq(
      { value: leq, stdDev: deviation(leqStdDev) },
      { value: duration, stdDev: deviation(durationStdDev) },
    ),
  );
}
/** Allowed duration for a noise criterion. With standard deviations.
 * @customfunction ALLOWED_DURATION_U
 * @param level Level in dB; finite.
 * @param criterionLevel Criterion level in dB; finite.
 * @param criterionDuration Criterion duration in the desired time unit; finite and positive.
 * @param exchangeRate Exchange rate in dB; finite and positive.
 * @param levelStdDev Standard deviation of level, in its unit; empty or 0 is exact; finite, not negative.
 * @param criterionLevelStdDev Standard deviation of criterionLevel, in its unit; empty or 0 is exact; finite, not negative.
 * @param criterionDurationStdDev Standard deviation of criterionDuration, in its unit; empty or 0 is exact; finite, not negative.
 * @param exchangeRateStdDev Standard deviation of exchangeRate, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function allowedDurationU(
  level: number,
  criterionLevel: number,
  criterionDuration: number,
  exchangeRate: number,
  levelStdDev: number,
  criterionLevelStdDev: number,
  criterionDurationStdDev: number,
  exchangeRateStdDev: number,
): Row {
  return measuredRow((api) =>
    api.allowedDuration(
      { value: level, stdDev: deviation(levelStdDev) },
      { value: criterionLevel, stdDev: deviation(criterionLevelStdDev) },
      { value: criterionDuration, stdDev: deviation(criterionDurationStdDev) },
      { value: exchangeRate, stdDev: deviation(exchangeRateStdDev) },
    ),
  );
}
/** Time weighted average from noise dose. With standard deviations.
 * @customfunction DOSE_TO_TWA_U
 * @param dose Dose in percent; finite and nonnegative.
 * @param criterionLevel Criterion level in dB; finite.
 * @param exchangeRate Exchange rate in dB; finite and positive.
 * @param doseStdDev Standard deviation of dose, in its unit; empty or 0 is exact; finite, not negative.
 * @param criterionLevelStdDev Standard deviation of criterionLevel, in its unit; empty or 0 is exact; finite, not negative.
 * @param exchangeRateStdDev Standard deviation of exchangeRate, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function doseToTwaU(
  dose: number,
  criterionLevel: number,
  exchangeRate: number,
  doseStdDev: number,
  criterionLevelStdDev: number,
  exchangeRateStdDev: number,
): Row {
  return measuredRow((api) =>
    api.doseToTwa(
      { value: dose, stdDev: deviation(doseStdDev) },
      { value: criterionLevel, stdDev: deviation(criterionLevelStdDev) },
      { value: exchangeRate, stdDev: deviation(exchangeRateStdDev) },
    ),
  );
}
/** Normal incidence mass law transmission loss. With standard deviations.
 * @customfunction MASS_LAW_NORMAL_U
 * @param surfaceMass Surface mass in kg/m^2; finite and positive.
 * @param frequency Frequency in Hz; finite and positive.
 * @param impedance Fluid impedance in rayl; finite and positive.
 * @param surfaceMassStdDev Standard deviation of surfaceMass, in its unit; empty or 0 is exact; finite, not negative.
 * @param frequencyStdDev Standard deviation of frequency, in its unit; empty or 0 is exact; finite, not negative.
 * @param impedanceStdDev Standard deviation of impedance, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function massLawNormalU(
  surfaceMass: number,
  frequency: number,
  impedance: number,
  surfaceMassStdDev: number,
  frequencyStdDev: number,
  impedanceStdDev: number,
): Row {
  return measuredRow((api) =>
    api.massLawNormal(
      { value: surfaceMass, stdDev: deviation(surfaceMassStdDev) },
      { value: frequency, stdDev: deviation(frequencyStdDev) },
      { value: impedance, stdDev: deviation(impedanceStdDev) },
    ),
  );
}
/** Diffuse field mass law transmission loss. With standard deviations.
 * @customfunction MASS_LAW_DIFFUSE_U
 * @param surfaceMass Surface mass in kg/m^2; finite and positive.
 * @param frequency Frequency in Hz; finite and positive.
 * @param impedance Fluid impedance in rayl; finite and positive.
 * @param limitAngle Limit angle in radians; finite in (0, pi/2].
 * @param surfaceMassStdDev Standard deviation of surfaceMass, in its unit; empty or 0 is exact; finite, not negative.
 * @param frequencyStdDev Standard deviation of frequency, in its unit; empty or 0 is exact; finite, not negative.
 * @param impedanceStdDev Standard deviation of impedance, in its unit; empty or 0 is exact; finite, not negative.
 * @param limitAngleStdDev Standard deviation of limitAngle, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function massLawDiffuseU(
  surfaceMass: number,
  frequency: number,
  impedance: number,
  limitAngle: number,
  surfaceMassStdDev: number,
  frequencyStdDev: number,
  impedanceStdDev: number,
  limitAngleStdDev: number,
): Row {
  return measuredRow((api) =>
    api.massLawDiffuse(
      { value: surfaceMass, stdDev: deviation(surfaceMassStdDev) },
      { value: frequency, stdDev: deviation(frequencyStdDev) },
      { value: impedance, stdDev: deviation(impedanceStdDev) },
      { value: limitAngle, stdDev: deviation(limitAngleStdDev) },
    ),
  );
}
/** Plate coincidence frequency. With standard deviations.
 * @customfunction CRITICAL_FREQUENCY_U
 * @param speed Sound speed in m/s; finite and positive.
 * @param thickness Plate thickness in m; finite and positive.
 * @param youngModulus Young modulus in Pa; finite and positive.
 * @param density Density in kg/m^3; finite and positive.
 * @param poissonRatio Poisson ratio, dimensionless; finite in [0, 1).
 * @param speedStdDev Standard deviation of speed, in its unit; empty or 0 is exact; finite, not negative.
 * @param thicknessStdDev Standard deviation of thickness, in its unit; empty or 0 is exact; finite, not negative.
 * @param youngModulusStdDev Standard deviation of youngModulus, in its unit; empty or 0 is exact; finite, not negative.
 * @param densityStdDev Standard deviation of density, in its unit; empty or 0 is exact; finite, not negative.
 * @param poissonRatioStdDev Standard deviation of poissonRatio, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function criticalFrequencyU(
  speed: number,
  thickness: number,
  youngModulus: number,
  density: number,
  poissonRatio: number,
  speedStdDev: number,
  thicknessStdDev: number,
  youngModulusStdDev: number,
  densityStdDev: number,
  poissonRatioStdDev: number,
): Row {
  return measuredRow((api) =>
    api.criticalFrequency(
      { value: speed, stdDev: deviation(speedStdDev) },
      { value: thickness, stdDev: deviation(thicknessStdDev) },
      { value: youngModulus, stdDev: deviation(youngModulusStdDev) },
      { value: density, stdDev: deviation(densityStdDev) },
      { value: poissonRatio, stdDev: deviation(poissonRatioStdDev) },
    ),
  );
}
/** Sabine reverberation time. With standard deviations.
 * @customfunction SABINE_REVERBERATION_TIME_U
 * @param volume Volume in m^3; finite and positive.
 * @param absorptionArea Absorption area in m^2; finite and nonnegative.
 * @param speed Sound speed in m/s; finite and positive.
 * @param attenuation Air power attenuation in 1/m; finite and nonnegative.
 * @param volumeStdDev Standard deviation of volume, in its unit; empty or 0 is exact; finite, not negative.
 * @param absorptionAreaStdDev Standard deviation of absorptionArea, in its unit; empty or 0 is exact; finite, not negative.
 * @param speedStdDev Standard deviation of speed, in its unit; empty or 0 is exact; finite, not negative.
 * @param attenuationStdDev Standard deviation of attenuation, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function sabineReverberationTimeU(
  volume: number,
  absorptionArea: number,
  speed: number,
  attenuation: number,
  volumeStdDev: number,
  absorptionAreaStdDev: number,
  speedStdDev: number,
  attenuationStdDev: number,
): Row {
  return measuredRow((api) =>
    api.sabineReverberationTime(
      { value: volume, stdDev: deviation(volumeStdDev) },
      { value: absorptionArea, stdDev: deviation(absorptionAreaStdDev) },
      { value: speed, stdDev: deviation(speedStdDev) },
      { value: attenuation, stdDev: deviation(attenuationStdDev) },
    ),
  );
}
/** Eyring reverberation time. With standard deviations.
 * @customfunction EYRING_REVERBERATION_TIME_U
 * @param volume Volume in m^3; finite and positive.
 * @param surfaceArea Surface area in m^2; finite and positive.
 * @param meanCoefficient Mean coefficient, dimensionless; finite in [0, 1].
 * @param speed Sound speed in m/s; finite and positive.
 * @param attenuation Air power attenuation in 1/m; finite and nonnegative.
 * @param volumeStdDev Standard deviation of volume, in its unit; empty or 0 is exact; finite, not negative.
 * @param surfaceAreaStdDev Standard deviation of surfaceArea, in its unit; empty or 0 is exact; finite, not negative.
 * @param meanCoefficientStdDev Standard deviation of meanCoefficient, in its unit; empty or 0 is exact; finite, not negative.
 * @param speedStdDev Standard deviation of speed, in its unit; empty or 0 is exact; finite, not negative.
 * @param attenuationStdDev Standard deviation of attenuation, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function eyringReverberationTimeU(
  volume: number,
  surfaceArea: number,
  meanCoefficient: number,
  speed: number,
  attenuation: number,
  volumeStdDev: number,
  surfaceAreaStdDev: number,
  meanCoefficientStdDev: number,
  speedStdDev: number,
  attenuationStdDev: number,
): Row {
  return measuredRow((api) =>
    api.eyringReverberationTime(
      { value: volume, stdDev: deviation(volumeStdDev) },
      { value: surfaceArea, stdDev: deviation(surfaceAreaStdDev) },
      { value: meanCoefficient, stdDev: deviation(meanCoefficientStdDev) },
      { value: speed, stdDev: deviation(speedStdDev) },
      { value: attenuation, stdDev: deviation(attenuationStdDev) },
    ),
  );
}
/** Absorption area for a target Sabine time. With standard deviations.
 * @customfunction SABINE_ABSORPTION_AREA_U
 * @param volume Volume in m^3; finite and positive.
 * @param reverberationTime Reverberation time in s; finite and positive.
 * @param speed Sound speed in m/s; finite and positive.
 * @param attenuation Air power attenuation in 1/m; finite and nonnegative.
 * @param volumeStdDev Standard deviation of volume, in its unit; empty or 0 is exact; finite, not negative.
 * @param reverberationTimeStdDev Standard deviation of reverberationTime, in its unit; empty or 0 is exact; finite, not negative.
 * @param speedStdDev Standard deviation of speed, in its unit; empty or 0 is exact; finite, not negative.
 * @param attenuationStdDev Standard deviation of attenuation, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function sabineAbsorptionAreaU(
  volume: number,
  reverberationTime: number,
  speed: number,
  attenuation: number,
  volumeStdDev: number,
  reverberationTimeStdDev: number,
  speedStdDev: number,
  attenuationStdDev: number,
): Row {
  return measuredRow((api) =>
    api.sabineAbsorptionArea(
      { value: volume, stdDev: deviation(volumeStdDev) },
      { value: reverberationTime, stdDev: deviation(reverberationTimeStdDev) },
      { value: speed, stdDev: deviation(speedStdDev) },
      { value: attenuation, stdDev: deviation(attenuationStdDev) },
    ),
  );
}
/** Mean coefficient for a target Eyring time. With standard deviations.
 * @customfunction EYRING_MEAN_COEFFICIENT_U
 * @param volume Volume in m^3; finite and positive.
 * @param surfaceArea Surface area in m^2; finite and positive.
 * @param reverberationTime Reverberation time in s; finite and positive.
 * @param speed Sound speed in m/s; finite and positive.
 * @param attenuation Air power attenuation in 1/m; finite and nonnegative.
 * @param volumeStdDev Standard deviation of volume, in its unit; empty or 0 is exact; finite, not negative.
 * @param surfaceAreaStdDev Standard deviation of surfaceArea, in its unit; empty or 0 is exact; finite, not negative.
 * @param reverberationTimeStdDev Standard deviation of reverberationTime, in its unit; empty or 0 is exact; finite, not negative.
 * @param speedStdDev Standard deviation of speed, in its unit; empty or 0 is exact; finite, not negative.
 * @param attenuationStdDev Standard deviation of attenuation, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function eyringMeanCoefficientU(
  volume: number,
  surfaceArea: number,
  reverberationTime: number,
  speed: number,
  attenuation: number,
  volumeStdDev: number,
  surfaceAreaStdDev: number,
  reverberationTimeStdDev: number,
  speedStdDev: number,
  attenuationStdDev: number,
): Row {
  return measuredRow((api) =>
    api.eyringMeanCoefficient(
      { value: volume, stdDev: deviation(volumeStdDev) },
      { value: surfaceArea, stdDev: deviation(surfaceAreaStdDev) },
      { value: reverberationTime, stdDev: deviation(reverberationTimeStdDev) },
      { value: speed, stdDev: deviation(speedStdDev) },
      { value: attenuation, stdDev: deviation(attenuationStdDev) },
    ),
  );
}
/** Room constant from absorption. With standard deviations.
 * @customfunction ROOM_CONSTANT_U
 * @param absorptionArea Absorption area in m^2; finite and positive.
 * @param meanCoefficient Mean coefficient, dimensionless; finite in [0, 1).
 * @param absorptionAreaStdDev Standard deviation of absorptionArea, in its unit; empty or 0 is exact; finite, not negative.
 * @param meanCoefficientStdDev Standard deviation of meanCoefficient, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function roomConstantU(
  absorptionArea: number,
  meanCoefficient: number,
  absorptionAreaStdDev: number,
  meanCoefficientStdDev: number,
): Row {
  return measuredRow((api) =>
    api.roomConstant(
      { value: absorptionArea, stdDev: deviation(absorptionAreaStdDev) },
      { value: meanCoefficient, stdDev: deviation(meanCoefficientStdDev) },
    ),
  );
}
/** Distance of equal direct and reverberant energy. With standard deviations.
 * @customfunction CRITICAL_DISTANCE_U
 * @param directivity Directivity factor, dimensionless; finite and positive.
 * @param roomConstant Room constant in m^2; finite and positive.
 * @param directivityStdDev Standard deviation of directivity, in its unit; empty or 0 is exact; finite, not negative.
 * @param roomConstantStdDev Standard deviation of roomConstant, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function criticalDistanceU(
  directivity: number,
  roomConstant: number,
  directivityStdDev: number,
  roomConstantStdDev: number,
): Row {
  return measuredRow((api) =>
    api.criticalDistance(
      { value: directivity, stdDev: deviation(directivityStdDev) },
      { value: roomConstant, stdDev: deviation(roomConstantStdDev) },
    ),
  );
}
/** Direct plus reverberant sound level. With standard deviations.
 * @customfunction DIRECT_REVERBERANT_LEVEL_U
 * @param powerLevel Power level in dB; finite and positive.
 * @param directivity Directivity factor, dimensionless; finite and positive.
 * @param distance Distance in m; finite and positive.
 * @param roomConstant Room constant in m^2; finite and positive.
 * @param powerLevelStdDev Standard deviation of powerLevel, in its unit; empty or 0 is exact; finite, not negative.
 * @param directivityStdDev Standard deviation of directivity, in its unit; empty or 0 is exact; finite, not negative.
 * @param distanceStdDev Standard deviation of distance, in its unit; empty or 0 is exact; finite, not negative.
 * @param roomConstantStdDev Standard deviation of roomConstant, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function directReverberantLevelU(
  powerLevel: number,
  directivity: number,
  distance: number,
  roomConstant: number,
  powerLevelStdDev: number,
  directivityStdDev: number,
  distanceStdDev: number,
  roomConstantStdDev: number,
): Row {
  return measuredRow((api) =>
    api.directReverberantLevel(
      { value: powerLevel, stdDev: deviation(powerLevelStdDev) },
      { value: directivity, stdDev: deviation(directivityStdDev) },
      { value: distance, stdDev: deviation(distanceStdDev) },
      { value: roomConstant, stdDev: deviation(roomConstantStdDev) },
    ),
  );
}
/** Schroeder transition frequency. With standard deviations.
 * @customfunction SCHROEDER_FREQUENCY_U
 * @param reverberationTime Reverberation time in s; finite and positive.
 * @param volume Volume in m^3; finite and positive.
 * @param speed Sound speed in m/s; finite and positive.
 * @param reverberationTimeStdDev Standard deviation of reverberationTime, in its unit; empty or 0 is exact; finite, not negative.
 * @param volumeStdDev Standard deviation of volume, in its unit; empty or 0 is exact; finite, not negative.
 * @param speedStdDev Standard deviation of speed, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function schroederFrequencyU(
  reverberationTime: number,
  volume: number,
  speed: number,
  reverberationTimeStdDev: number,
  volumeStdDev: number,
  speedStdDev: number,
): Row {
  return measuredRow((api) =>
    api.schroederFrequency(
      { value: reverberationTime, stdDev: deviation(reverberationTimeStdDev) },
      { value: volume, stdDev: deviation(volumeStdDev) },
      { value: speed, stdDev: deviation(speedStdDev) },
    ),
  );
}
/** Weyl room mode count. With standard deviations.
 * @customfunction MODE_COUNT_U
 * @param volume Volume in m^3; finite and positive.
 * @param area Total surface area in m^2; finite and positive.
 * @param edgeLength Total edge length in m; finite and positive.
 * @param frequency Frequency in Hz; finite and nonnegative.
 * @param speed Sound speed in m/s; finite and positive.
 * @param volumeStdDev Standard deviation of volume, in its unit; empty or 0 is exact; finite, not negative.
 * @param areaStdDev Standard deviation of area, in its unit; empty or 0 is exact; finite, not negative.
 * @param edgeLengthStdDev Standard deviation of edgeLength, in its unit; empty or 0 is exact; finite, not negative.
 * @param frequencyStdDev Standard deviation of frequency, in its unit; empty or 0 is exact; finite, not negative.
 * @param speedStdDev Standard deviation of speed, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function modeCountU(
  volume: number,
  area: number,
  edgeLength: number,
  frequency: number,
  speed: number,
  volumeStdDev: number,
  areaStdDev: number,
  edgeLengthStdDev: number,
  frequencyStdDev: number,
  speedStdDev: number,
): Row {
  return measuredRow((api) =>
    api.modeCount(
      { value: volume, stdDev: deviation(volumeStdDev) },
      { value: area, stdDev: deviation(areaStdDev) },
      { value: edgeLength, stdDev: deviation(edgeLengthStdDev) },
      { value: frequency, stdDev: deviation(frequencyStdDev) },
      { value: speed, stdDev: deviation(speedStdDev) },
    ),
  );
}
/** Weyl room modal density. With standard deviations.
 * @customfunction MODAL_DENSITY_U
 * @param volume Volume in m^3; finite and positive.
 * @param area Total surface area in m^2; finite and positive.
 * @param edgeLength Total edge length in m; finite and positive.
 * @param frequency Frequency in Hz; finite and nonnegative.
 * @param speed Sound speed in m/s; finite and positive.
 * @param volumeStdDev Standard deviation of volume, in its unit; empty or 0 is exact; finite, not negative.
 * @param areaStdDev Standard deviation of area, in its unit; empty or 0 is exact; finite, not negative.
 * @param edgeLengthStdDev Standard deviation of edgeLength, in its unit; empty or 0 is exact; finite, not negative.
 * @param frequencyStdDev Standard deviation of frequency, in its unit; empty or 0 is exact; finite, not negative.
 * @param speedStdDev Standard deviation of speed, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function modalDensityU(
  volume: number,
  area: number,
  edgeLength: number,
  frequency: number,
  speed: number,
  volumeStdDev: number,
  areaStdDev: number,
  edgeLengthStdDev: number,
  frequencyStdDev: number,
  speedStdDev: number,
): Row {
  return measuredRow((api) =>
    api.modalDensity(
      { value: volume, stdDev: deviation(volumeStdDev) },
      { value: area, stdDev: deviation(areaStdDev) },
      { value: edgeLength, stdDev: deviation(edgeLengthStdDev) },
      { value: frequency, stdDev: deviation(frequencyStdDev) },
      { value: speed, stdDev: deviation(speedStdDev) },
    ),
  );
}
/** Mean free path between wall reflections. With standard deviations.
 * @customfunction MEAN_FREE_PATH_U
 * @param volume Volume in m^3; finite and positive.
 * @param area Total surface area in m^2; finite and positive.
 * @param volumeStdDev Standard deviation of volume, in its unit; empty or 0 is exact; finite, not negative.
 * @param areaStdDev Standard deviation of area, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function meanFreePathU(
  volume: number,
  area: number,
  volumeStdDev: number,
  areaStdDev: number,
): Row {
  return measuredRow((api) =>
    api.meanFreePath(
      { value: volume, stdDev: deviation(volumeStdDev) },
      { value: area, stdDev: deviation(areaStdDev) },
    ),
  );
}
/** A frequency weighting correction. With standard deviations.
 * @customfunction A_WEIGHTING_U
 * @param frequency Frequency in Hz; finite and positive.
 * @param frequencyStdDev Standard deviation of frequency, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function aWeightingU(frequency: number, frequencyStdDev: number): Row {
  return measuredRow((api) =>
    api.aWeighting({ value: frequency, stdDev: deviation(frequencyStdDev) }),
  );
}
/** C frequency weighting correction. With standard deviations.
 * @customfunction C_WEIGHTING_U
 * @param frequency Frequency in Hz; finite and positive.
 * @param frequencyStdDev Standard deviation of frequency, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function cWeightingU(frequency: number, frequencyStdDev: number): Row {
  return measuredRow((api) =>
    api.cWeighting({ value: frequency, stdDev: deviation(frequencyStdDev) }),
  );
}
/** Selected frequency weighting correction. With standard deviations.
 * @customfunction FREQUENCY_WEIGHTING_U
 * @param weighting Weighting enum: 0 A, 1 C, 2 Z.
 * @param frequency Frequency in Hz; finite and positive.
 * @param frequencyStdDev Standard deviation of frequency, in its unit; empty or 0 is exact; finite, not negative.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning. */
export function frequencyWeightingU(
  weighting: number,
  frequency: number,
  frequencyStdDev: number,
): Row {
  return measuredRow((api) =>
    api.frequencyWeighting(weighting, { value: frequency, stdDev: deviation(frequencyStdDev) }),
  );
}
