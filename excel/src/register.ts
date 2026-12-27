import { load } from "../../wasm/js/acoustics.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import type { ExcelErrorCode } from "./engine.ts";
import * as functions from "./functions.ts";

// Ambient declarations for the few Office.js members used here (no typings package).
declare const Office: { onReady(callback?: () => Promise<void>): Promise<unknown> };
declare const CustomFunctions: {
  associate(id: string, implementation: (...args: never[]) => unknown): void;
  Error: new (code: unknown, message?: string) => Error;
  ErrorCode: { invalidNumber: unknown; notAvailable: unknown; invalidValue: unknown };
};

/** Every custom function id of functions.json and its implementation. */
export const FUNCTION_MAP = {
  SPEED_OF_SOUND_AIR: functions.speedOfSoundAir,
  AIR_DENSITY: functions.airDensity,
  MOLAR_MASS_HUMID_AIR: functions.molarMassHumidAir,
  HEAT_CAPACITY_RATIO_HUMID_AIR: functions.heatCapacityRatioHumidAir,
  SPEED_OF_SOUND_HUMID_AIR: functions.speedOfSoundHumidAir,
  HUMID_AIR_DENSITY: functions.humidAirDensity,
  CHARACTERISTIC_IMPEDANCE_AIR: functions.characteristicImpedanceAir,
  WAVELENGTH: functions.wavelength,
  EXACT_CENTRE_FREQUENCY: functions.exactCentreFrequency,
  BAND_EDGES: functions.bandEdges,
  BAND_INDEX: functions.bandIndex,
  BAND_FILTER: functions.bandFilter,
  CLARITY: functions.clarity,
  DEFINITION: functions.definition,
  CENTRE_TIME: functions.centreTime,
  DB_FROM_POWER_RATIO: functions.dbFromPowerRatio,
  DB_FROM_AMPLITUDE_RATIO: functions.dbFromAmplitudeRatio,
  POWER_RATIO_FROM_DB: functions.powerRatioFromDb,
  AMPLITUDE_RATIO_FROM_DB: functions.amplitudeRatioFromDb,
  DB_SUM: functions.dbSum,
  DB_MEAN: functions.dbMean,
  DB_DIFFERENCE: functions.dbDifference,
  SCHROEDER_DECAY: functions.schroederDecay,
  DECAY_TIME: functions.decayTime,
  DECAY_TIME_BETWEEN: functions.decayTimeBetween,
  EQUIVALENT_LEVEL: functions.equivalentLevel,
  EXPOSURE_LEVEL: functions.exposureLevel,
  EXPOSURE_LEVEL_FROM_LEQ: functions.exposureLevelFromLeq,
  EXCEEDANCE_LEVEL: functions.exceedanceLevel,
  EXPONENTIAL_MEAN_SQUARES: functions.exponentialMeanSquares,
  MAX_TIME_WEIGHTED_LEVEL: functions.maxTimeWeightedLevel,
  PEAK_LEVEL: functions.peakLevel,
  DAILY_EXPOSURE_LEVEL: functions.dailyExposureLevel,
  NOISE_DOSE: functions.noiseDose,
  ALLOWED_DURATION: functions.allowedDuration,
  DOSE_TO_TWA: functions.doseToTwa,
  MASS_LAW_NORMAL: functions.massLawNormal,
  MASS_LAW_DIFFUSE: functions.massLawDiffuse,
  CRITICAL_FREQUENCY: functions.criticalFrequency,
  ABSORPTION_AREA: functions.absorptionArea,
  MEAN_ABSORPTION_COEFFICIENT: functions.meanAbsorptionCoefficient,
  SABINE_REVERBERATION_TIME: functions.sabineReverberationTime,
  EYRING_REVERBERATION_TIME: functions.eyringReverberationTime,
  SABINE_ABSORPTION_AREA: functions.sabineAbsorptionArea,
  EYRING_MEAN_COEFFICIENT: functions.eyringMeanCoefficient,
  MILLINGTON_REVERBERATION_TIME: functions.millingtonReverberationTime,
  ROOM_CONSTANT: functions.roomConstant,
  CRITICAL_DISTANCE: functions.criticalDistance,
  DIRECT_REVERBERANT_LEVEL: functions.directReverberantLevel,
  SCHROEDER_FREQUENCY: functions.schroederFrequency,
  RECTANGULAR_MODE_FREQUENCY: functions.rectangularModeFrequency,
  MODE_COUNT: functions.modeCount,
  MODAL_DENSITY: functions.modalDensity,
  MEAN_FREE_PATH: functions.meanFreePath,
  FITZROY_REVERBERATION_TIME: functions.fitzroyReverberationTime,
  A_WEIGHTING: functions.aWeighting,
  C_WEIGHTING: functions.cWeighting,
  FREQUENCY_WEIGHTING: functions.frequencyWeighting,
  WEIGHTING_FILTER: functions.weightingFilter,
  SOS_RESPONSE_DB: functions.sosResponseDb,
  SOS_FILTER: functions.sosFilter,
  WEIGHTED_BAND_LEVELS: functions.weightedBandLevels,
  WEIGHTED_TOTAL_LEVEL: functions.weightedTotalLevel,
  RECORDING_BAND_LEVELS: functions.recordingBandLevels,
  RECORDING_TOTAL_LEVEL: functions.recordingTotalLevel,
  RECORDING_LEVEL_SERIES: functions.recordingLevelSeries,
  PROGRAMME_LOUDNESS: functions.programmeLoudness,
  HIGHEST_BAND_INDEX: functions.highestBandIndex,
  CALIBRATION_FACTOR: functions.calibrationFactor,
  CALIBRATION_LEVEL_U: functions.calibrationLevelU,
  BAND_BANK_DESIGN: functions.bandBankDesign,
  BAND_BANK_ACCUMULATE: functions.bandBankAccumulate,
  BAND_BANK_LEVELS: functions.bandBankLevels,
  WEIGHTED_ENERGY_ACCUMULATE: functions.weightedEnergyAccumulate,
  CHANNEL_WEIGHTS: functions.channelWeights,
  K_WEIGHTING_DESIGN: functions.kWeightingDesign,
  SEGMENT_LENGTH: functions.segmentLength,
  SEGMENT_POWERS: functions.segmentPowers,
  LOUDNESS_FROM_POWER: functions.loudnessFromPower,
  LOUDNESS_FROM_POWER_U: functions.loudnessFromPowerU,
  WINDOWED_LOUDNESS: functions.windowedLoudness,
  MOMENTARY_LOUDNESS_SERIES: functions.momentaryLoudnessSeries,
  SHORT_TERM_LOUDNESS_SERIES: functions.shortTermLoudnessSeries,
  INTEGRATED_LOUDNESS: functions.integratedLoudness,
  LEVEL_SUM_AND_DISTANCE: functions.levelSumAndDistance,
  SPEED_OF_SOUND_AIR_U: functions.speedOfSoundAirU,
  AIR_DENSITY_U: functions.airDensityU,
  CHARACTERISTIC_IMPEDANCE_AIR_U: functions.characteristicImpedanceAirU,
  WAVELENGTH_U: functions.wavelengthU,
  MOLAR_MASS_HUMID_AIR_U: functions.molarMassHumidAirU,
  HEAT_CAPACITY_RATIO_HUMID_AIR_U: functions.heatCapacityRatioHumidAirU,
  SPEED_OF_SOUND_HUMID_AIR_U: functions.speedOfSoundHumidAirU,
  HUMID_AIR_DENSITY_U: functions.humidAirDensityU,
  DB_FROM_POWER_RATIO_U: functions.dbFromPowerRatioU,
  DB_FROM_AMPLITUDE_RATIO_U: functions.dbFromAmplitudeRatioU,
  POWER_RATIO_FROM_DB_U: functions.powerRatioFromDbU,
  AMPLITUDE_RATIO_FROM_DB_U: functions.amplitudeRatioFromDbU,
  DB_DIFFERENCE_U: functions.dbDifferenceU,
  EXPOSURE_LEVEL_FROM_LEQ_U: functions.exposureLevelFromLeqU,
  ALLOWED_DURATION_U: functions.allowedDurationU,
  DOSE_TO_TWA_U: functions.doseToTwaU,
  MASS_LAW_NORMAL_U: functions.massLawNormalU,
  MASS_LAW_DIFFUSE_U: functions.massLawDiffuseU,
  CRITICAL_FREQUENCY_U: functions.criticalFrequencyU,
  SABINE_REVERBERATION_TIME_U: functions.sabineReverberationTimeU,
  EYRING_REVERBERATION_TIME_U: functions.eyringReverberationTimeU,
  SABINE_ABSORPTION_AREA_U: functions.sabineAbsorptionAreaU,
  EYRING_MEAN_COEFFICIENT_U: functions.eyringMeanCoefficientU,
  ROOM_CONSTANT_U: functions.roomConstantU,
  CRITICAL_DISTANCE_U: functions.criticalDistanceU,
  DIRECT_REVERBERANT_LEVEL_U: functions.directReverberantLevelU,
  SCHROEDER_FREQUENCY_U: functions.schroederFrequencyU,
  MODE_COUNT_U: functions.modeCountU,
  MODAL_DENSITY_U: functions.modalDensityU,
  MEAN_FREE_PATH_U: functions.meanFreePathU,
  A_WEIGHTING_U: functions.aWeightingU,
  C_WEIGHTING_U: functions.cWeightingU,
  FREQUENCY_WEIGHTING_U: functions.frequencyWeightingU,
};

/** Sets up the engine and the error factory, then associates every id. */
export async function register(wasmUrl = "acoustics.wasm"): Promise<void> {
  const host = globalThis as unknown as {
    fetch: (url: string) => Promise<{ arrayBuffer: () => Promise<ArrayBuffer> }>;
  };
  const response = await host.fetch(wasmUrl);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  } satisfies Record<ExcelErrorCode, unknown>;
  setErrorFactory((code, message) => new CustomFunctions.Error(codes[code], message));
  for (const [id, implementation] of Object.entries(FUNCTION_MAP)) {
    CustomFunctions.associate(id, implementation);
  }
}

await Office.onReady(async (): Promise<void> => {
  await register();
});
