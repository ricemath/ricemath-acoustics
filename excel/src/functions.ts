import { call, engine } from "./engine.ts";

type Range = number[][];
const column = (value: number): number[] => [value];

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

/** Allowed duration for a noise criterion.
 * @customfunction ALLOWED_DURATION
 * @param level Level in dB; finite.
 * @param criterionLevel Criterion level in dB; finite.
 * @param criterionDuration Criterion duration in the desired time unit; finite and positive.
 * @param exchangeRate Exchange rate in dB; finite and positive.
 * @returns Duration in the criterion duration unit. */
export function allowedDuration(
  level: number,
  criterionLevel: number,
  criterionDuration: number,
  exchangeRate: number,
): number {
  return call(() =>
    engine().f64.allowedDuration(level, criterionLevel, criterionDuration, exchangeRate),
  );
}

/** Time weighted average from noise dose.
 * @customfunction DOSE_TO_TWA
 * @param dose Dose in percent; finite and nonnegative.
 * @param criterionLevel Criterion level in dB; finite.
 * @param exchangeRate Exchange rate in dB; finite and positive.
 * @returns Level in dB. */
export function doseToTwa(dose: number, criterionLevel: number, exchangeRate: number): number {
  return call(() => engine().f64.doseToTwa(dose, criterionLevel, exchangeRate));
}

/** Normal incidence mass law transmission loss.
 * @customfunction MASS_LAW_NORMAL
 * @param surfaceMass Surface mass in kg/m^2; finite and positive.
 * @param frequency Frequency in Hz; finite and positive.
 * @param impedance Fluid impedance in rayl; finite and positive.
 * @returns Loss in dB. */
export function massLawNormal(surfaceMass: number, frequency: number, impedance: number): number {
  return call(() => engine().f64.massLawNormal(surfaceMass, frequency, impedance));
}

/** Diffuse field mass law transmission loss.
 * @customfunction MASS_LAW_DIFFUSE
 * @param surfaceMass Surface mass in kg/m^2; finite and positive.
 * @param frequency Frequency in Hz; finite and positive.
 * @param impedance Fluid impedance in rayl; finite and positive.
 * @param limitAngle Limit angle in radians; finite in (0, pi/2].
 * @returns Loss in dB. */
export function massLawDiffuse(
  surfaceMass: number,
  frequency: number,
  impedance: number,
  limitAngle: number,
): number {
  return call(() => engine().f64.massLawDiffuse(surfaceMass, frequency, impedance, limitAngle));
}

/** Plate coincidence frequency.
 * @customfunction CRITICAL_FREQUENCY
 * @param speed Sound speed in m/s; finite and positive.
 * @param thickness Plate thickness in m; finite and positive.
 * @param youngModulus Young modulus in Pa; finite and positive.
 * @param density Density in kg/m^3; finite and positive.
 * @param poissonRatio Poisson ratio, dimensionless; finite in [0, 1).
 * @returns Frequency in Hz. */
export function criticalFrequency(
  speed: number,
  thickness: number,
  youngModulus: number,
  density: number,
  poissonRatio: number,
): number {
  return call(() =>
    engine().f64.criticalFrequency(speed, thickness, youngModulus, density, poissonRatio),
  );
}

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
export function sabineReverberationTime(
  volume: number,
  absorptionArea: number,
  speed: number,
  attenuation: number,
): number {
  return call(() =>
    engine().f64.sabineReverberationTime(volume, absorptionArea, speed, attenuation),
  );
}

/** Eyring reverberation time.
 * @customfunction EYRING_REVERBERATION_TIME
 * @param volume Volume in m^3; finite and positive.
 * @param surfaceArea Surface area in m^2; finite and positive.
 * @param meanCoefficient Mean coefficient, dimensionless; finite in [0, 1].
 * @param speed Sound speed in m/s; finite and positive.
 * @param attenuation Air power attenuation in 1/m; finite and nonnegative.
 * @returns Time in s. */
export function eyringReverberationTime(
  volume: number,
  surfaceArea: number,
  meanCoefficient: number,
  speed: number,
  attenuation: number,
): number {
  return call(() =>
    engine().f64.eyringReverberationTime(volume, surfaceArea, meanCoefficient, speed, attenuation),
  );
}

/** Absorption area for a target Sabine time.
 * @customfunction SABINE_ABSORPTION_AREA
 * @param volume Volume in m^3; finite and positive.
 * @param reverberationTime Reverberation time in s; finite and positive.
 * @param speed Sound speed in m/s; finite and positive.
 * @param attenuation Air power attenuation in 1/m; finite and nonnegative.
 * @returns Absorption area in m^2. */
export function sabineAbsorptionArea(
  volume: number,
  reverberationTime: number,
  speed: number,
  attenuation: number,
): number {
  return call(() =>
    engine().f64.sabineAbsorptionArea(volume, reverberationTime, speed, attenuation),
  );
}

/** Mean coefficient for a target Eyring time.
 * @customfunction EYRING_MEAN_COEFFICIENT
 * @param volume Volume in m^3; finite and positive.
 * @param surfaceArea Surface area in m^2; finite and positive.
 * @param reverberationTime Reverberation time in s; finite and positive.
 * @param speed Sound speed in m/s; finite and positive.
 * @param attenuation Air power attenuation in 1/m; finite and nonnegative.
 * @returns Dimensionless mean coefficient. */
export function eyringMeanCoefficient(
  volume: number,
  surfaceArea: number,
  reverberationTime: number,
  speed: number,
  attenuation: number,
): number {
  return call(() =>
    engine().f64.eyringMeanCoefficient(volume, surfaceArea, reverberationTime, speed, attenuation),
  );
}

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
export function roomConstant(absorptionArea: number, meanCoefficient: number): number {
  return call(() => engine().f64.roomConstant(absorptionArea, meanCoefficient));
}

/** Distance of equal direct and reverberant energy.
 * @customfunction CRITICAL_DISTANCE
 * @param directivity Directivity factor, dimensionless; finite and positive.
 * @param roomConstant Room constant in m^2; finite and positive.
 * @returns Distance in m. */
export function criticalDistance(directivity: number, roomConstant: number): number {
  return call(() => engine().f64.criticalDistance(directivity, roomConstant));
}

/** Direct plus reverberant sound level.
 * @customfunction DIRECT_REVERBERANT_LEVEL
 * @param powerLevel Power level in dB; finite and positive.
 * @param directivity Directivity factor, dimensionless; finite and positive.
 * @param distance Distance in m; finite and positive.
 * @param roomConstant Room constant in m^2; finite and positive.
 * @returns Level in dB. */
export function directReverberantLevel(
  powerLevel: number,
  directivity: number,
  distance: number,
  roomConstant: number,
): number {
  return call(() =>
    engine().f64.directReverberantLevel(powerLevel, directivity, distance, roomConstant),
  );
}

/** Schroeder transition frequency.
 * @customfunction SCHROEDER_FREQUENCY
 * @param reverberationTime Reverberation time in s; finite and positive.
 * @param volume Volume in m^3; finite and positive.
 * @param speed Sound speed in m/s; finite and positive.
 * @returns Frequency in Hz. */
export function schroederFrequency(
  reverberationTime: number,
  volume: number,
  speed: number,
): number {
  return call(() => engine().f64.schroederFrequency(reverberationTime, volume, speed));
}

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
export function modeCount(
  volume: number,
  area: number,
  edgeLength: number,
  frequency: number,
  speed: number,
): number {
  return call(() => engine().f64.modeCount(volume, area, edgeLength, frequency, speed));
}

/** Weyl room modal density.
 * @customfunction MODAL_DENSITY
 * @param volume Volume in m^3; finite and positive.
 * @param area Total surface area in m^2; finite and positive.
 * @param edgeLength Total edge length in m; finite and positive.
 * @param frequency Frequency in Hz; finite and nonnegative.
 * @param speed Sound speed in m/s; finite and positive.
 * @returns Modes per Hz. */
export function modalDensity(
  volume: number,
  area: number,
  edgeLength: number,
  frequency: number,
  speed: number,
): number {
  return call(() => engine().f64.modalDensity(volume, area, edgeLength, frequency, speed));
}

/** Mean free path between wall reflections.
 * @customfunction MEAN_FREE_PATH
 * @param volume Volume in m^3; finite and positive.
 * @param area Total surface area in m^2; finite and positive.
 * @returns Path in m. */
export function meanFreePath(volume: number, area: number): number {
  return call(() => engine().f64.meanFreePath(volume, area));
}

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
export function aWeighting(frequency: number): number {
  return call(() => engine().f64.aWeighting(frequency));
}

/** C frequency weighting correction.
 * @customfunction C_WEIGHTING
 * @param frequency Frequency in Hz; finite and positive.
 * @returns Correction in dB. */
export function cWeighting(frequency: number): number {
  return call(() => engine().f64.cWeighting(frequency));
}

/** Selected frequency weighting correction.
 * @customfunction FREQUENCY_WEIGHTING
 * @param weighting Weighting enum: 0 A, 1 C, 2 Z.
 * @param frequency Frequency in Hz; finite and positive.
 * @returns Correction in dB. */
export function frequencyWeighting(weighting: number, frequency: number): number {
  return call(() => engine().f64.frequencyWeighting(weighting, frequency));
}

/** Bilinear frequency weighting filter.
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
