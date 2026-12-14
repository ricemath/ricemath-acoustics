import { call, engine } from './engine.ts';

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
