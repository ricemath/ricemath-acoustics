import { call, engine } from "./engine.ts";

/**
 * Speed of sound in dry air at a temperature.
 * @customfunction SPEED_OF_SOUND_AIR
 * @param temperature Temperature in kelvin; finite and above zero.
 * @returns Speed of sound in m/s.
 */
export function speedOfSoundAir(temperature: number): number {
  return call(() => engine().f64.speedOfSoundAir(temperature));
}

/**
 * Density of dry air at a temperature and a pressure.
 * @customfunction AIR_DENSITY
 * @param temperature Temperature in kelvin; finite and above zero.
 * @param pressure Absolute pressure in pascal; finite and above zero.
 * @returns Density in kg/m^3.
 */
export function airDensity(temperature: number, pressure: number): number {
  return call(() => engine().f64.airDensity(temperature, pressure));
}

/**
 * Molar mass of humid air for a water vapour mole fraction.
 * @customfunction MOLAR_MASS_HUMID_AIR
 * @param vapourFraction Water vapour mole fraction in [0, 1].
 * @returns Molar mass in kg/mol.
 */
export function molarMassHumidAir(vapourFraction: number): number {
  return call(() => engine().f64.molarMassHumidAir(vapourFraction));
}

/**
 * Heat capacity ratio of the ideal humid air mixture.
 * @customfunction HEAT_CAPACITY_RATIO_HUMID_AIR
 * @param vapourFraction Water vapour mole fraction in [0, 1].
 * @returns Heat capacity ratio, dimensionless.
 */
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
export function bandEdges(fraction: number, index: number): number[][] {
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
 * @param sampleRate Sample rate in Hz; finite and positive.
 * @returns Dimensionless coefficients as a column; b0,b1,b2,a0,a1,a2 per section. */
export function bandFilter(
  fraction: number,
  index: number,
  order: number,
  sampleRate: number,
): number[][] {
  return call(() =>
    engine()
      .f64.bandFilter(fraction, index, order, sampleRate)
      .map((value) => [value]),
  );
}

/** Early to late impulse energy ratio.
 * @customfunction CLARITY
 * @param impulse Impulse range from direct sound; nonempty, finite samples.
 * @param sampleRate Sample rate in Hz; finite and positive.
 * @param earlyTime Early interval in s; finite and positive.
 * @returns Clarity in dB. */
export function clarity(impulse: number[][], sampleRate: number, earlyTime: number): number {
  return call(() => engine().f64.clarity(sampleRate, earlyTime, impulse.flat()));
}

/** Early fraction of impulse energy.
 * @customfunction DEFINITION
 * @param impulse Impulse range from direct sound; nonempty, finite samples.
 * @param sampleRate Sample rate in Hz; finite and positive.
 * @param earlyTime Early interval in s; finite and positive.
 * @returns Dimensionless fraction in [0, 1]. */
export function definition(impulse: number[][], sampleRate: number, earlyTime: number): number {
  return call(() => engine().f64.definition(sampleRate, earlyTime, impulse.flat()));
}

/** Energy centre time of an impulse response.
 * @customfunction CENTRE_TIME
 * @param impulse Impulse range from direct sound; nonempty, finite samples.
 * @param sampleRate Sample rate in Hz; finite and positive.
 * @returns Centre time in s. */
export function centreTime(impulse: number[][], sampleRate: number): number {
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
export function dbSum(levels: number[][]): number {
  return call(() => engine().f64.dbSum(levels.flat()));
}

/** Energy mean of levels.
 * @customfunction DB_MEAN
 * @param levels Level range in dB; nonempty and finite.
 * @returns Level in dB. */
export function dbMean(levels: number[][]): number {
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
export function schroederDecay(impulse: number[][]): number[][] {
  return call(() =>
    engine()
      .f64.schroederDecay(impulse.flat())
      .map((value) => [value]),
  );
}

/** Reverberation time over a standard decay range.
 * @customfunction DECAY_TIME
 * @param impulse Impulse range from direct sound; nonempty, finite samples.
 * @param sampleRate Sample rate in Hz; finite and positive.
 * @param range Decay enum: 0 EarlyDecay, 1 T20, 2 T30.
 * @returns Reverberation time in s. */
export function decayTime(impulse: number[][], sampleRate: number, range: number): number {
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
  impulse: number[][],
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
export function equivalentLevel(pressures: number[][], reference: number): number {
  return call(() => engine().f64.equivalentLevel(reference, pressures.flat()));
}

/** Sound exposure level relative to one second.
 * @customfunction EXPOSURE_LEVEL
 * @param pressures Pressure range in Pa; nonempty and finite.
 * @param sampleRate Sample rate in Hz; finite and positive.
 * @param reference Reference pressure in Pa; finite and positive.
 * @returns Exposure level in dB. */
export function exposureLevel(
  pressures: number[][],
  sampleRate: number,
  reference: number,
): number {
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
export function exceedanceLevel(levels: number[][], percent: number): number {
  return call(() => engine().f64.exceedanceLevel(percent, levels.flat()));
}

/** Exponential pressure mean square from zero initial state.
 * @customfunction EXPONENTIAL_MEAN_SQUARES
 * @param pressures Pressure range in Pa; nonempty and finite.
 * @param sampleRate Sample rate in Hz; finite and positive.
 * @param timeConstant Averaging time in s; finite and positive.
 * @returns Mean squares in Pa^2 as a column. */
export function exponentialMeanSquares(
  pressures: number[][],
  sampleRate: number,
  timeConstant: number,
): number[][] {
  return call(() =>
    engine()
      .f64.exponentialMeanSquares(sampleRate, timeConstant, pressures.flat())
      .map((value) => [value]),
  );
}

/** Maximum exponentially time weighted pressure level.
 * @customfunction MAX_TIME_WEIGHTED_LEVEL
 * @param pressures Pressure range in Pa; nonempty and finite.
 * @param sampleRate Sample rate in Hz; finite and positive.
 * @param timeConstant Averaging time in s; finite and positive.
 * @param reference Reference pressure in Pa; finite and positive.
 * @returns Maximum level in dB. */
export function maxTimeWeightedLevel(
  pressures: number[][],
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
export function peakLevel(pressures: number[][], reference: number): number {
  return call(() => engine().f64.peakLevel(reference, pressures.flat()));
}

/** Exposure normalized to a reference duration.
 * @customfunction DAILY_EXPOSURE_LEVEL
 * @param levels Level range in dB; nonempty and finite.
 * @param durations Duration range in s; finite, nonnegative, same count as levels.
 * @param referenceDuration Reference duration in s; finite and positive.
 * @returns Exposure level in dB. */
export function dailyExposureLevel(
  levels: number[][],
  durations: number[][],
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
  levels: number[][],
  durations: number[][],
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
