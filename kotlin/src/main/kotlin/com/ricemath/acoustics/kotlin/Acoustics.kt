// DO NOT EDIT. Made by tools/gen_kotlin.py from the Java sources.
// Run python3 -I tools/gen_kotlin.py to make this file again.

@file:Suppress("unused")

package com.ricemath.acoustics.kotlin

import com.ricemath.acoustics.Acoustics as JavaAcoustics

typealias Measured = com.ricemath.acoustics.Measured
typealias MeasuredResult = com.ricemath.acoustics.MeasuredResult
typealias AcousticsException = com.ricemath.acoustics.AcousticsException
typealias ErrorKind = com.ricemath.acoustics.AcousticsException.Kind
typealias Band = com.ricemath.acoustics.Acoustics.Band
typealias BandF32 = com.ricemath.acoustics.Acoustics.BandF32
typealias LevelAtDistance = com.ricemath.acoustics.Acoustics.LevelAtDistance
typealias LevelAtDistanceF32 = com.ricemath.acoustics.Acoustics.LevelAtDistanceF32

/** A value with a standard deviation. Use a zero standard deviation for an exact value.
 * @param value the number
 * @param stdDev the standard deviation, zero or more */
fun measured(value: Double, stdDev: Double = 0.0): Measured = Measured(value, stdDev)

/**
 * Library version.
 * @return native version string
 */
fun version(): String =
    JavaAcoustics.version()

/**
 * Decode an error code.
 * @param code encoded C error
 * @return error category
 */
fun errorKind(code: Int): ErrorKind =
    JavaAcoustics.errorKind(code)

/**
 * Describe an error code.
 * @param code encoded C error
 * @return native category name
 */
fun errorKindName(code: Int): String =
    JavaAcoustics.errorKindName(code)

/**
 * Power-ratio level, in dB.
 * @param ratio input ratio
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun dbFromPowerRatio(ratio: Double): Double =
    JavaAcoustics.dbFromPowerRatio(ratio)

/**
 * Power-ratio level, in dB.
 * @param ratio input ratio
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun dbFromPowerRatio(ratio: Float): Float =
    JavaAcoustics.dbFromPowerRatio(ratio)

/**
 * Amplitude-ratio level, in dB.
 * @param ratio input ratio
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun dbFromAmplitudeRatio(ratio: Double): Double =
    JavaAcoustics.dbFromAmplitudeRatio(ratio)

/**
 * Amplitude-ratio level, in dB.
 * @param ratio input ratio
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun dbFromAmplitudeRatio(ratio: Float): Float =
    JavaAcoustics.dbFromAmplitudeRatio(ratio)

/**
 * Power ratio from a level in dB, dimensionless.
 * @param level input level
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun powerRatioFromDb(level: Double): Double =
    JavaAcoustics.powerRatioFromDb(level)

/**
 * Power ratio from a level in dB, dimensionless.
 * @param level input level
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun powerRatioFromDb(level: Float): Float =
    JavaAcoustics.powerRatioFromDb(level)

/**
 * Amplitude ratio from a level in dB, dimensionless.
 * @param level input level
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun amplitudeRatioFromDb(level: Double): Double =
    JavaAcoustics.amplitudeRatioFromDb(level)

/**
 * Amplitude ratio from a level in dB, dimensionless.
 * @param level input level
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun amplitudeRatioFromDb(level: Float): Float =
    JavaAcoustics.amplitudeRatioFromDb(level)

/**
 * The energy sum of levels, in dB.
 * @param levels caller-owned flat array; mutable buffers are copied back
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun dbSum(levels: DoubleArray): Double =
    JavaAcoustics.dbSum(levels)

/**
 * The energy sum of levels, in dB.
 * @param levels caller-owned flat array; mutable buffers are copied back
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun dbSum(levels: FloatArray): Float =
    JavaAcoustics.dbSum(levels)

/**
 * The energy mean of levels, in dB.
 * @param levels caller-owned flat array; mutable buffers are copied back
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun dbMean(levels: DoubleArray): Double =
    JavaAcoustics.dbMean(levels)

/**
 * The energy mean of levels, in dB.
 * @param levels caller-owned flat array; mutable buffers are copied back
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun dbMean(levels: FloatArray): Float =
    JavaAcoustics.dbMean(levels)

/**
 * The energy difference of levels, in dB.
 * @param total input total
 * @param background input background
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun dbDifference(total: Double, background: Double): Double =
    JavaAcoustics.dbDifference(total, background)

/**
 * The energy difference of levels, in dB.
 * @param total input total
 * @param background input background
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun dbDifference(total: Float, background: Float): Float =
    JavaAcoustics.dbDifference(total, background)

/**
 * Dry-air sound speed at temperature in K, in m/s.
 * @param temperature input temperature
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun speedOfSoundAir(temperature: Double): Double =
    JavaAcoustics.speedOfSoundAir(temperature)

/**
 * Dry-air sound speed at temperature in K, in m/s.
 * @param temperature input temperature
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun speedOfSoundAir(temperature: Float): Float =
    JavaAcoustics.speedOfSoundAir(temperature)

/**
 * Dry-air density at temperature in K and pressure in Pa, in kg/m^3.
 * @param temperature input temperature
 * @param pressure input pressure
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun airDensity(temperature: Double, pressure: Double): Double =
    JavaAcoustics.airDensity(temperature, pressure)

/**
 * Dry-air density at temperature in K and pressure in Pa, in kg/m^3.
 * @param temperature input temperature
 * @param pressure input pressure
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun airDensity(temperature: Float, pressure: Float): Float =
    JavaAcoustics.airDensity(temperature, pressure)

/**
 * Dry-air impedance at temperature in K and pressure in Pa, in rayl.
 * @param temperature input temperature
 * @param pressure input pressure
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun characteristicImpedanceAir(temperature: Double, pressure: Double): Double =
    JavaAcoustics.characteristicImpedanceAir(temperature, pressure)

/**
 * Dry-air impedance at temperature in K and pressure in Pa, in rayl.
 * @param temperature input temperature
 * @param pressure input pressure
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun characteristicImpedanceAir(temperature: Float, pressure: Float): Float =
    JavaAcoustics.characteristicImpedanceAir(temperature, pressure)

/**
 * Wavelength at speed in m/s and frequency in Hz, in m.
 * @param speed input speed
 * @param frequency input frequency
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun wavelength(speed: Double, frequency: Double): Double =
    JavaAcoustics.wavelength(speed, frequency)

/**
 * Wavelength at speed in m/s and frequency in Hz, in m.
 * @param speed input speed
 * @param frequency input frequency
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun wavelength(speed: Float, frequency: Float): Float =
    JavaAcoustics.wavelength(speed, frequency)

/**
 * Normal mass-law loss for kg/m^2, Hz and rayl inputs, in dB.
 * @param surfaceMass input surfaceMass
 * @param frequency input frequency
 * @param impedance input impedance
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun massLawNormal(surfaceMass: Double, frequency: Double, impedance: Double): Double =
    JavaAcoustics.massLawNormal(surfaceMass, frequency, impedance)

/**
 * Normal mass-law loss for kg/m^2, Hz and rayl inputs, in dB.
 * @param surfaceMass input surfaceMass
 * @param frequency input frequency
 * @param impedance input impedance
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun massLawNormal(surfaceMass: Float, frequency: Float, impedance: Float): Float =
    JavaAcoustics.massLawNormal(surfaceMass, frequency, impedance)

/**
 * Diffuse mass-law loss for kg/m^2, Hz, rayl and radian inputs, in dB.
 * @param surfaceMass input surfaceMass
 * @param frequency input frequency
 * @param impedance input impedance
 * @param limitAngle input limitAngle
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun massLawDiffuse(surfaceMass: Double, frequency: Double, impedance: Double, limitAngle: Double): Double =
    JavaAcoustics.massLawDiffuse(surfaceMass, frequency, impedance, limitAngle)

/**
 * Diffuse mass-law loss for kg/m^2, Hz, rayl and radian inputs, in dB.
 * @param surfaceMass input surfaceMass
 * @param frequency input frequency
 * @param impedance input impedance
 * @param limitAngle input limitAngle
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun massLawDiffuse(surfaceMass: Float, frequency: Float, impedance: Float, limitAngle: Float): Float =
    JavaAcoustics.massLawDiffuse(surfaceMass, frequency, impedance, limitAngle)

/**
 * Plate critical frequency for m/s, m, Pa, kg/m^3 and dimensionless inputs, in Hz.
 * @param speed input speed
 * @param thickness input thickness
 * @param youngModulus input youngModulus
 * @param density input density
 * @param poissonRatio input poissonRatio
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun criticalFrequency(speed: Double, thickness: Double, youngModulus: Double, density: Double, poissonRatio: Double): Double =
    JavaAcoustics.criticalFrequency(speed, thickness, youngModulus, density, poissonRatio)

/**
 * Plate critical frequency for m/s, m, Pa, kg/m^3 and dimensionless inputs, in Hz.
 * @param speed input speed
 * @param thickness input thickness
 * @param youngModulus input youngModulus
 * @param density input density
 * @param poissonRatio input poissonRatio
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun criticalFrequency(speed: Float, thickness: Float, youngModulus: Float, density: Float, poissonRatio: Float): Float =
    JavaAcoustics.criticalFrequency(speed, thickness, youngModulus, density, poissonRatio)

/**
 * Exact band centre in Hz.
 * @param fraction input fraction
 * @param index input index
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun exactCentreFrequency(fraction: Int, index: Int): Double =
    JavaAcoustics.exactCentreFrequency(fraction, index)

/**
 * Exact band centre in Hz.
 * @param fraction input fraction
 * @param index input index
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun exactCentreFrequencyF32(fraction: Int, index: Int): Float =
    JavaAcoustics.exactCentreFrequencyF32(fraction, index)

/**
 * Level of several sources together and the level at a distance, in one record.
 * @param levels levels in dB, each measured alone at the reference distance
 * @param referenceDistance distance of the levels, in m
 * @param distance distance of the result, in m
 * @return the record
 * @throws AcousticsException if the C library rejects the call
 */
fun levelSumAndDistance(levels: DoubleArray, referenceDistance: Double, distance: Double): LevelAtDistance =
    JavaAcoustics.levelSumAndDistance(levels, referenceDistance, distance)

/**
 * Level of several sources together and the level at a distance, in one record.
 * @param levels levels in dB, each measured alone at the reference distance
 * @param referenceDistance distance of the levels, in m
 * @param distance distance of the result, in m
 * @return the record
 * @throws AcousticsException if the C library rejects the call
 */
fun levelSumAndDistance(levels: FloatArray, referenceDistance: Float, distance: Float): LevelAtDistanceF32 =
    JavaAcoustics.levelSumAndDistance(levels, referenceDistance, distance)

/**
 * Band edges and centre in Hz.
 * @param fraction input fraction
 * @param index input index
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun bandEdges(fraction: Int, index: Int): Band =
    JavaAcoustics.bandEdges(fraction, index)

/**
 * Band edges and centre in Hz.
 * @param fraction input fraction
 * @param index input index
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun bandEdgesF32(fraction: Int, index: Int): BandF32 =
    JavaAcoustics.bandEdgesF32(fraction, index)

/**
 * Band index at frequency in Hz.
 * @param fraction input fraction
 * @param frequency input frequency
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun bandIndex(fraction: Int, frequency: Double): Int =
    JavaAcoustics.bandIndex(fraction, frequency)

/**
 * Band index at frequency in Hz.
 * @param fraction input fraction
 * @param frequency input frequency
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun bandIndex(fraction: Int, frequency: Float): Int =
    JavaAcoustics.bandIndex(fraction, frequency)

/**
 * A frequency weighting in dB.
 * @param frequency input frequency
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun aWeighting(frequency: Double): Double =
    JavaAcoustics.aWeighting(frequency)

/**
 * A frequency weighting in dB.
 * @param frequency input frequency
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun aWeighting(frequency: Float): Float =
    JavaAcoustics.aWeighting(frequency)

/**
 * C frequency weighting in dB.
 * @param frequency input frequency
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun cWeighting(frequency: Double): Double =
    JavaAcoustics.cWeighting(frequency)

/**
 * C frequency weighting in dB.
 * @param frequency input frequency
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun cWeighting(frequency: Float): Float =
    JavaAcoustics.cWeighting(frequency)

/**
 * Selected frequency weighting in dB.
 * @param weighting input weighting
 * @param frequency input frequency
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun frequencyWeighting(weighting: Int, frequency: Double): Double =
    JavaAcoustics.frequencyWeighting(weighting, frequency)

/**
 * Selected frequency weighting in dB.
 * @param weighting input weighting
 * @param frequency input frequency
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun frequencyWeighting(weighting: Int, frequency: Float): Float =
    JavaAcoustics.frequencyWeighting(weighting, frequency)

/**
 * Equivalent pressure level in dB.
 * @param pressures caller-owned flat array; mutable buffers are copied back
 * @param reference input reference
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun equivalentLevel(pressures: DoubleArray, reference: Double): Double =
    JavaAcoustics.equivalentLevel(pressures, reference)

/**
 * Equivalent pressure level in dB.
 * @param pressures caller-owned flat array; mutable buffers are copied back
 * @param reference input reference
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun equivalentLevel(pressures: FloatArray, reference: Float): Float =
    JavaAcoustics.equivalentLevel(pressures, reference)

/**
 * Exposure level in dB at sample rate in Hz.
 * @param pressures caller-owned flat array; mutable buffers are copied back
 * @param sampleRate input sampleRate
 * @param reference input reference
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun exposureLevel(pressures: DoubleArray, sampleRate: Double, reference: Double): Double =
    JavaAcoustics.exposureLevel(pressures, sampleRate, reference)

/**
 * Exposure level in dB at sample rate in Hz.
 * @param pressures caller-owned flat array; mutable buffers are copied back
 * @param sampleRate input sampleRate
 * @param reference input reference
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun exposureLevel(pressures: FloatArray, sampleRate: Float, reference: Float): Float =
    JavaAcoustics.exposureLevel(pressures, sampleRate, reference)

/**
 * Exposure level in dB from Leq and duration in seconds.
 * @param leq input leq
 * @param duration input duration
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun exposureLevelFromLeq(leq: Double, duration: Double): Double =
    JavaAcoustics.exposureLevelFromLeq(leq, duration)

/**
 * Exposure level in dB from Leq and duration in seconds.
 * @param leq input leq
 * @param duration input duration
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun exposureLevelFromLeq(leq: Float, duration: Float): Float =
    JavaAcoustics.exposureLevelFromLeq(leq, duration)

/**
 * Exceedance level in dB; valid inputs sort levels largest first.
 * @param levels caller-owned flat array; mutable buffers are copied back
 * @param percent input percent
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun exceedanceLevel(levels: DoubleArray, percent: Double): Double =
    JavaAcoustics.exceedanceLevel(levels, percent)

/**
 * Exceedance level in dB; valid inputs sort levels largest first.
 * @param levels caller-owned flat array; mutable buffers are copied back
 * @param percent input percent
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun exceedanceLevel(levels: FloatArray, percent: Float): Float =
    JavaAcoustics.exceedanceLevel(levels, percent)

/**
 * Absorption area in square metres.
 * @param areas caller-owned flat array; mutable buffers are copied back
 * @param coefficients caller-owned flat array; mutable buffers are copied back
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun absorptionArea(areas: DoubleArray, coefficients: DoubleArray): Double =
    JavaAcoustics.absorptionArea(areas, coefficients)

/**
 * Absorption area in square metres.
 * @param areas caller-owned flat array; mutable buffers are copied back
 * @param coefficients caller-owned flat array; mutable buffers are copied back
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun absorptionArea(areas: FloatArray, coefficients: FloatArray): Float =
    JavaAcoustics.absorptionArea(areas, coefficients)

/**
 * Area-weighted absorption coefficient, dimensionless.
 * @param areas caller-owned flat array; mutable buffers are copied back
 * @param coefficients caller-owned flat array; mutable buffers are copied back
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun meanAbsorptionCoefficient(areas: DoubleArray, coefficients: DoubleArray): Double =
    JavaAcoustics.meanAbsorptionCoefficient(areas, coefficients)

/**
 * Area-weighted absorption coefficient, dimensionless.
 * @param areas caller-owned flat array; mutable buffers are copied back
 * @param coefficients caller-owned flat array; mutable buffers are copied back
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun meanAbsorptionCoefficient(areas: FloatArray, coefficients: FloatArray): Float =
    JavaAcoustics.meanAbsorptionCoefficient(areas, coefficients)

/**
 * Sabine reverberation time in seconds for SI inputs.
 * @param volume input volume
 * @param absorptionArea input absorptionArea
 * @param speed input speed
 * @param attenuation input attenuation
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun sabineReverberationTime(volume: Double, absorptionArea: Double, speed: Double, attenuation: Double): Double =
    JavaAcoustics.sabineReverberationTime(volume, absorptionArea, speed, attenuation)

/**
 * Sabine reverberation time in seconds for SI inputs.
 * @param volume input volume
 * @param absorptionArea input absorptionArea
 * @param speed input speed
 * @param attenuation input attenuation
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun sabineReverberationTime(volume: Float, absorptionArea: Float, speed: Float, attenuation: Float): Float =
    JavaAcoustics.sabineReverberationTime(volume, absorptionArea, speed, attenuation)

/**
 * Eyring reverberation time in seconds for SI inputs.
 * @param volume input volume
 * @param surfaceArea input surfaceArea
 * @param meanCoefficient input meanCoefficient
 * @param speed input speed
 * @param attenuation input attenuation
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun eyringReverberationTime(volume: Double, surfaceArea: Double, meanCoefficient: Double, speed: Double, attenuation: Double): Double =
    JavaAcoustics.eyringReverberationTime(volume, surfaceArea, meanCoefficient, speed, attenuation)

/**
 * Eyring reverberation time in seconds for SI inputs.
 * @param volume input volume
 * @param surfaceArea input surfaceArea
 * @param meanCoefficient input meanCoefficient
 * @param speed input speed
 * @param attenuation input attenuation
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun eyringReverberationTime(volume: Float, surfaceArea: Float, meanCoefficient: Float, speed: Float, attenuation: Float): Float =
    JavaAcoustics.eyringReverberationTime(volume, surfaceArea, meanCoefficient, speed, attenuation)

/**
 * Millington reverberation time in seconds for SI inputs.
 * @param volume input volume
 * @param areas caller-owned flat array; mutable buffers are copied back
 * @param coefficients caller-owned flat array; mutable buffers are copied back
 * @param speed input speed
 * @param attenuation input attenuation
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun millingtonReverberationTime(volume: Double, areas: DoubleArray, coefficients: DoubleArray, speed: Double, attenuation: Double): Double =
    JavaAcoustics.millingtonReverberationTime(volume, areas, coefficients, speed, attenuation)

/**
 * Millington reverberation time in seconds for SI inputs.
 * @param volume input volume
 * @param areas caller-owned flat array; mutable buffers are copied back
 * @param coefficients caller-owned flat array; mutable buffers are copied back
 * @param speed input speed
 * @param attenuation input attenuation
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun millingtonReverberationTime(volume: Float, areas: FloatArray, coefficients: FloatArray, speed: Float, attenuation: Float): Float =
    JavaAcoustics.millingtonReverberationTime(volume, areas, coefficients, speed, attenuation)

/**
 * Decay curve in dB; writes impulse_len slots and preserves later slots.
 * @param impulse caller-owned flat array; mutable buffers are copied back
 * @param out caller-owned flat array; mutable buffers are copied back
 * @return the output array
 * @throws AcousticsException if the C library rejects the call
 */
fun schroederDecay(impulse: DoubleArray, out: DoubleArray): DoubleArray =
    JavaAcoustics.schroederDecay(impulse, out)

/**
 * Decay curve in dB; writes impulse_len slots and preserves later slots.
 * @param impulse caller-owned flat array; mutable buffers are copied back
 * @param out caller-owned flat array; mutable buffers are copied back
 * @return the output array
 * @throws AcousticsException if the C library rejects the call
 */
fun schroederDecay(impulse: FloatArray, out: FloatArray): FloatArray =
    JavaAcoustics.schroederDecay(impulse, out)

/**
 * Standard decay time in seconds; overwrites scratch.
 * @param impulse caller-owned flat array; mutable buffers are copied back
 * @param sampleRate input sampleRate
 * @param range input range
 * @param scratch caller-owned flat array; mutable buffers are copied back
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun decayTime(impulse: DoubleArray, sampleRate: Double, range: Int, scratch: DoubleArray): Double =
    JavaAcoustics.decayTime(impulse, sampleRate, range, scratch)

/**
 * Standard decay time in seconds; overwrites scratch.
 * @param impulse caller-owned flat array; mutable buffers are copied back
 * @param sampleRate input sampleRate
 * @param range input range
 * @param scratch caller-owned flat array; mutable buffers are copied back
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun decayTime(impulse: FloatArray, sampleRate: Float, range: Int, scratch: FloatArray): Float =
    JavaAcoustics.decayTime(impulse, sampleRate, range, scratch)

/**
 * Custom decay time in seconds; overwrites scratch.
 * @param impulse caller-owned flat array; mutable buffers are copied back
 * @param sampleRate input sampleRate
 * @param startDb input startDb
 * @param endDb input endDb
 * @param scratch caller-owned flat array; mutable buffers are copied back
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun decayTimeBetween(impulse: DoubleArray, sampleRate: Double, startDb: Double, endDb: Double, scratch: DoubleArray): Double =
    JavaAcoustics.decayTimeBetween(impulse, sampleRate, startDb, endDb, scratch)

/**
 * Custom decay time in seconds; overwrites scratch.
 * @param impulse caller-owned flat array; mutable buffers are copied back
 * @param sampleRate input sampleRate
 * @param startDb input startDb
 * @param endDb input endDb
 * @param scratch caller-owned flat array; mutable buffers are copied back
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun decayTimeBetween(impulse: FloatArray, sampleRate: Float, startDb: Float, endDb: Float, scratch: FloatArray): Float =
    JavaAcoustics.decayTimeBetween(impulse, sampleRate, startDb, endDb, scratch)

/**
 * Clarity in dB at sample rate in Hz and early time in seconds.
 * @param impulse caller-owned flat array; mutable buffers are copied back
 * @param sampleRate input sampleRate
 * @param earlyTime input earlyTime
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun clarity(impulse: DoubleArray, sampleRate: Double, earlyTime: Double): Double =
    JavaAcoustics.clarity(impulse, sampleRate, earlyTime)

/**
 * Clarity in dB at sample rate in Hz and early time in seconds.
 * @param impulse caller-owned flat array; mutable buffers are copied back
 * @param sampleRate input sampleRate
 * @param earlyTime input earlyTime
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun clarity(impulse: FloatArray, sampleRate: Float, earlyTime: Float): Float =
    JavaAcoustics.clarity(impulse, sampleRate, earlyTime)

/**
 * Early energy fraction at sample rate in Hz and early time in seconds.
 * @param impulse caller-owned flat array; mutable buffers are copied back
 * @param sampleRate input sampleRate
 * @param earlyTime input earlyTime
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun definition(impulse: DoubleArray, sampleRate: Double, earlyTime: Double): Double =
    JavaAcoustics.definition(impulse, sampleRate, earlyTime)

/**
 * Early energy fraction at sample rate in Hz and early time in seconds.
 * @param impulse caller-owned flat array; mutable buffers are copied back
 * @param sampleRate input sampleRate
 * @param earlyTime input earlyTime
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun definition(impulse: FloatArray, sampleRate: Float, earlyTime: Float): Float =
    JavaAcoustics.definition(impulse, sampleRate, earlyTime)

/**
 * Energy-weighted centre time in seconds at sample rate in Hz.
 * @param impulse caller-owned flat array; mutable buffers are copied back
 * @param sampleRate input sampleRate
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun centreTime(impulse: DoubleArray, sampleRate: Double): Double =
    JavaAcoustics.centreTime(impulse, sampleRate)

/**
 * Energy-weighted centre time in seconds at sample rate in Hz.
 * @param impulse caller-owned flat array; mutable buffers are copied back
 * @param sampleRate input sampleRate
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun centreTime(impulse: FloatArray, sampleRate: Float): Float =
    JavaAcoustics.centreTime(impulse, sampleRate)

/**
 * Humid-air molar mass in kg/mol.
 * @param vapourFraction input vapourFraction
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun molarMassHumidAir(vapourFraction: Double): Double =
    JavaAcoustics.molarMassHumidAir(vapourFraction)

/**
 * Humid-air molar mass in kg/mol.
 * @param vapourFraction input vapourFraction
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun molarMassHumidAir(vapourFraction: Float): Float =
    JavaAcoustics.molarMassHumidAir(vapourFraction)

/**
 * Humid-air heat capacity ratio.
 * @param vapourFraction input vapourFraction
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun heatCapacityRatioHumidAir(vapourFraction: Double): Double =
    JavaAcoustics.heatCapacityRatioHumidAir(vapourFraction)

/**
 * Humid-air heat capacity ratio.
 * @param vapourFraction input vapourFraction
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun heatCapacityRatioHumidAir(vapourFraction: Float): Float =
    JavaAcoustics.heatCapacityRatioHumidAir(vapourFraction)

/**
 * Humid-air speed in m/s at temperature in K.
 * @param temperature input temperature
 * @param vapourFraction input vapourFraction
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun speedOfSoundHumidAir(temperature: Double, vapourFraction: Double): Double =
    JavaAcoustics.speedOfSoundHumidAir(temperature, vapourFraction)

/**
 * Humid-air speed in m/s at temperature in K.
 * @param temperature input temperature
 * @param vapourFraction input vapourFraction
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun speedOfSoundHumidAir(temperature: Float, vapourFraction: Float): Float =
    JavaAcoustics.speedOfSoundHumidAir(temperature, vapourFraction)

/**
 * Humid-air density in kg/m^3 at temperature in K and pressure in Pa.
 * @param temperature input temperature
 * @param pressure input pressure
 * @param vapourFraction input vapourFraction
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun humidAirDensity(temperature: Double, pressure: Double, vapourFraction: Double): Double =
    JavaAcoustics.humidAirDensity(temperature, pressure, vapourFraction)

/**
 * Humid-air density in kg/m^3 at temperature in K and pressure in Pa.
 * @param temperature input temperature
 * @param pressure input pressure
 * @param vapourFraction input vapourFraction
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun humidAirDensity(temperature: Float, pressure: Float, vapourFraction: Float): Float =
    JavaAcoustics.humidAirDensity(temperature, pressure, vapourFraction)

/**
 * Butterworth band-pass SOS; sos_len counts six-coefficient sections, out receives the written section count.
 * @param fraction input fraction
 * @param index input index
 * @param order input order
 * @param sampleRate input sampleRate
 * @param sos caller-owned flat array; mutable buffers are copied back
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun bandFilter(fraction: Int, index: Int, order: Int, sampleRate: Double, sos: DoubleArray): Int =
    JavaAcoustics.bandFilter(fraction, index, order, sampleRate, sos)

/**
 * Butterworth band-pass SOS; sos_len counts six-coefficient sections, out receives the written section count.
 * @param fraction input fraction
 * @param index input index
 * @param order input order
 * @param sampleRate input sampleRate
 * @param sos caller-owned flat array; mutable buffers are copied back
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun bandFilter(fraction: Int, index: Int, order: Int, sampleRate: Float, sos: FloatArray): Int =
    JavaAcoustics.bandFilter(fraction, index, order, sampleRate, sos)

/**
 * Exponential mean squares; writes pressures_len slots, preserves later slots; time constant in seconds.
 * @param pressures caller-owned flat array; mutable buffers are copied back
 * @param sampleRate input sampleRate
 * @param timeConstant input timeConstant
 * @param out caller-owned flat array; mutable buffers are copied back
 * @return the output array
 * @throws AcousticsException if the C library rejects the call
 */
fun exponentialMeanSquares(pressures: DoubleArray, sampleRate: Double, timeConstant: Double, out: DoubleArray): DoubleArray =
    JavaAcoustics.exponentialMeanSquares(pressures, sampleRate, timeConstant, out)

/**
 * Exponential mean squares; writes pressures_len slots, preserves later slots; time constant in seconds.
 * @param pressures caller-owned flat array; mutable buffers are copied back
 * @param sampleRate input sampleRate
 * @param timeConstant input timeConstant
 * @param out caller-owned flat array; mutable buffers are copied back
 * @return the output array
 * @throws AcousticsException if the C library rejects the call
 */
fun exponentialMeanSquares(pressures: FloatArray, sampleRate: Float, timeConstant: Float, out: FloatArray): FloatArray =
    JavaAcoustics.exponentialMeanSquares(pressures, sampleRate, timeConstant, out)

/**
 * Maximum time-weighted level in dB; sample rate in Hz and time constant in seconds.
 * @param pressures caller-owned flat array; mutable buffers are copied back
 * @param sampleRate input sampleRate
 * @param timeConstant input timeConstant
 * @param reference input reference
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun maxTimeWeightedLevel(pressures: DoubleArray, sampleRate: Double, timeConstant: Double, reference: Double): Double =
    JavaAcoustics.maxTimeWeightedLevel(pressures, sampleRate, timeConstant, reference)

/**
 * Maximum time-weighted level in dB; sample rate in Hz and time constant in seconds.
 * @param pressures caller-owned flat array; mutable buffers are copied back
 * @param sampleRate input sampleRate
 * @param timeConstant input timeConstant
 * @param reference input reference
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun maxTimeWeightedLevel(pressures: FloatArray, sampleRate: Float, timeConstant: Float, reference: Float): Float =
    JavaAcoustics.maxTimeWeightedLevel(pressures, sampleRate, timeConstant, reference)

/**
 * Peak pressure level in dB.
 * @param pressures caller-owned flat array; mutable buffers are copied back
 * @param reference input reference
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun peakLevel(pressures: DoubleArray, reference: Double): Double =
    JavaAcoustics.peakLevel(pressures, reference)

/**
 * Peak pressure level in dB.
 * @param pressures caller-owned flat array; mutable buffers are copied back
 * @param reference input reference
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun peakLevel(pressures: FloatArray, reference: Float): Float =
    JavaAcoustics.peakLevel(pressures, reference)

/**
 * Daily exposure in dB; durations share one time unit.
 * @param levels caller-owned flat array; mutable buffers are copied back
 * @param durations caller-owned flat array; mutable buffers are copied back
 * @param referenceDuration input referenceDuration
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun dailyExposureLevel(levels: DoubleArray, durations: DoubleArray, referenceDuration: Double): Double =
    JavaAcoustics.dailyExposureLevel(levels, durations, referenceDuration)

/**
 * Daily exposure in dB; durations share one time unit.
 * @param levels caller-owned flat array; mutable buffers are copied back
 * @param durations caller-owned flat array; mutable buffers are copied back
 * @param referenceDuration input referenceDuration
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun dailyExposureLevel(levels: FloatArray, durations: FloatArray, referenceDuration: Float): Float =
    JavaAcoustics.dailyExposureLevel(levels, durations, referenceDuration)

/**
 * Noise dose in percent; durations share one time unit.
 * @param levels caller-owned flat array; mutable buffers are copied back
 * @param durations caller-owned flat array; mutable buffers are copied back
 * @param criterionLevel input criterionLevel
 * @param criterionDuration input criterionDuration
 * @param exchangeRate input exchangeRate
 * @param threshold input threshold
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun noiseDose(levels: DoubleArray, durations: DoubleArray, criterionLevel: Double, criterionDuration: Double, exchangeRate: Double, threshold: Double): Double =
    JavaAcoustics.noiseDose(levels, durations, criterionLevel, criterionDuration, exchangeRate, threshold)

/**
 * Noise dose in percent; durations share one time unit.
 * @param levels caller-owned flat array; mutable buffers are copied back
 * @param durations caller-owned flat array; mutable buffers are copied back
 * @param criterionLevel input criterionLevel
 * @param criterionDuration input criterionDuration
 * @param exchangeRate input exchangeRate
 * @param threshold input threshold
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun noiseDose(levels: FloatArray, durations: FloatArray, criterionLevel: Float, criterionDuration: Float, exchangeRate: Float, threshold: Float): Float =
    JavaAcoustics.noiseDose(levels, durations, criterionLevel, criterionDuration, exchangeRate, threshold)

/**
 * Allowed duration.
 * @param level input level
 * @param criterionLevel input criterionLevel
 * @param criterionDuration input criterionDuration
 * @param exchangeRate input exchangeRate
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun allowedDuration(level: Double, criterionLevel: Double, criterionDuration: Double, exchangeRate: Double): Double =
    JavaAcoustics.allowedDuration(level, criterionLevel, criterionDuration, exchangeRate)

/**
 * Allowed duration.
 * @param level input level
 * @param criterionLevel input criterionLevel
 * @param criterionDuration input criterionDuration
 * @param exchangeRate input exchangeRate
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun allowedDuration(level: Float, criterionLevel: Float, criterionDuration: Float, exchangeRate: Float): Float =
    JavaAcoustics.allowedDuration(level, criterionLevel, criterionDuration, exchangeRate)

/**
 * Dose to twa.
 * @param dose input dose
 * @param criterionLevel input criterionLevel
 * @param exchangeRate input exchangeRate
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun doseToTwa(dose: Double, criterionLevel: Double, exchangeRate: Double): Double =
    JavaAcoustics.doseToTwa(dose, criterionLevel, exchangeRate)

/**
 * Dose to twa.
 * @param dose input dose
 * @param criterionLevel input criterionLevel
 * @param exchangeRate input exchangeRate
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun doseToTwa(dose: Float, criterionLevel: Float, exchangeRate: Float): Float =
    JavaAcoustics.doseToTwa(dose, criterionLevel, exchangeRate)

/**
 * Sabine absorption area in square metres.
 * @param volume input volume
 * @param reverberationTime input reverberationTime
 * @param speed input speed
 * @param attenuation input attenuation
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun sabineAbsorptionArea(volume: Double, reverberationTime: Double, speed: Double, attenuation: Double): Double =
    JavaAcoustics.sabineAbsorptionArea(volume, reverberationTime, speed, attenuation)

/**
 * Sabine absorption area in square metres.
 * @param volume input volume
 * @param reverberationTime input reverberationTime
 * @param speed input speed
 * @param attenuation input attenuation
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun sabineAbsorptionArea(volume: Float, reverberationTime: Float, speed: Float, attenuation: Float): Float =
    JavaAcoustics.sabineAbsorptionArea(volume, reverberationTime, speed, attenuation)

/**
 * Eyring mean absorption coefficient, dimensionless.
 * @param volume input volume
 * @param surfaceArea input surfaceArea
 * @param reverberationTime input reverberationTime
 * @param speed input speed
 * @param attenuation input attenuation
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun eyringMeanCoefficient(volume: Double, surfaceArea: Double, reverberationTime: Double, speed: Double, attenuation: Double): Double =
    JavaAcoustics.eyringMeanCoefficient(volume, surfaceArea, reverberationTime, speed, attenuation)

/**
 * Eyring mean absorption coefficient, dimensionless.
 * @param volume input volume
 * @param surfaceArea input surfaceArea
 * @param reverberationTime input reverberationTime
 * @param speed input speed
 * @param attenuation input attenuation
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun eyringMeanCoefficient(volume: Float, surfaceArea: Float, reverberationTime: Float, speed: Float, attenuation: Float): Float =
    JavaAcoustics.eyringMeanCoefficient(volume, surfaceArea, reverberationTime, speed, attenuation)

/**
 * Room constant in square metres.
 * @param absorptionArea input absorptionArea
 * @param meanCoefficient input meanCoefficient
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun roomConstant(absorptionArea: Double, meanCoefficient: Double): Double =
    JavaAcoustics.roomConstant(absorptionArea, meanCoefficient)

/**
 * Room constant in square metres.
 * @param absorptionArea input absorptionArea
 * @param meanCoefficient input meanCoefficient
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun roomConstant(absorptionArea: Float, meanCoefficient: Float): Float =
    JavaAcoustics.roomConstant(absorptionArea, meanCoefficient)

/**
 * Critical distance in metres.
 * @param directivity input directivity
 * @param roomConstant input roomConstant
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun criticalDistance(directivity: Double, roomConstant: Double): Double =
    JavaAcoustics.criticalDistance(directivity, roomConstant)

/**
 * Critical distance in metres.
 * @param directivity input directivity
 * @param roomConstant input roomConstant
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun criticalDistance(directivity: Float, roomConstant: Float): Float =
    JavaAcoustics.criticalDistance(directivity, roomConstant)

/**
 * Direct and reverberant sound level in dB.
 * @param powerLevel input powerLevel
 * @param directivity input directivity
 * @param distance input distance
 * @param roomConstant input roomConstant
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun directReverberantLevel(powerLevel: Double, directivity: Double, distance: Double, roomConstant: Double): Double =
    JavaAcoustics.directReverberantLevel(powerLevel, directivity, distance, roomConstant)

/**
 * Direct and reverberant sound level in dB.
 * @param powerLevel input powerLevel
 * @param directivity input directivity
 * @param distance input distance
 * @param roomConstant input roomConstant
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun directReverberantLevel(powerLevel: Float, directivity: Float, distance: Float, roomConstant: Float): Float =
    JavaAcoustics.directReverberantLevel(powerLevel, directivity, distance, roomConstant)

/**
 * Schroeder frequency in Hz.
 * @param reverberationTime input reverberationTime
 * @param volume input volume
 * @param speed input speed
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun schroederFrequency(reverberationTime: Double, volume: Double, speed: Double): Double =
    JavaAcoustics.schroederFrequency(reverberationTime, volume, speed)

/**
 * Schroeder frequency in Hz.
 * @param reverberationTime input reverberationTime
 * @param volume input volume
 * @param speed input speed
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun schroederFrequency(reverberationTime: Float, volume: Float, speed: Float): Float =
    JavaAcoustics.schroederFrequency(reverberationTime, volume, speed)

/**
 * Rectangular mode frequency in Hz; lengths in metres and orders each require exactly three elements.
 * @param lengths caller-owned flat array; mutable buffers are copied back
 * @param orders caller-owned flat array; mutable buffers are copied back
 * @param speed input speed
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun rectangularModeFrequency(lengths: DoubleArray, orders: IntArray, speed: Double): Double =
    JavaAcoustics.rectangularModeFrequency(lengths, orders, speed)

/**
 * Rectangular mode frequency in Hz; lengths in metres and orders each require exactly three elements.
 * @param lengths caller-owned flat array; mutable buffers are copied back
 * @param orders caller-owned flat array; mutable buffers are copied back
 * @param speed input speed
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun rectangularModeFrequency(lengths: FloatArray, orders: IntArray, speed: Float): Float =
    JavaAcoustics.rectangularModeFrequency(lengths, orders, speed)

/**
 * Cumulative room mode count, dimensionless.
 * @param volume input volume
 * @param area input area
 * @param edgeLength input edgeLength
 * @param frequency input frequency
 * @param speed input speed
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun modeCount(volume: Double, area: Double, edgeLength: Double, frequency: Double, speed: Double): Double =
    JavaAcoustics.modeCount(volume, area, edgeLength, frequency, speed)

/**
 * Cumulative room mode count, dimensionless.
 * @param volume input volume
 * @param area input area
 * @param edgeLength input edgeLength
 * @param frequency input frequency
 * @param speed input speed
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun modeCount(volume: Float, area: Float, edgeLength: Float, frequency: Float, speed: Float): Float =
    JavaAcoustics.modeCount(volume, area, edgeLength, frequency, speed)

/**
 * Modal density; SI units.
 * @param volume input volume
 * @param area input area
 * @param edgeLength input edgeLength
 * @param frequency input frequency
 * @param speed input speed
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun modalDensity(volume: Double, area: Double, edgeLength: Double, frequency: Double, speed: Double): Double =
    JavaAcoustics.modalDensity(volume, area, edgeLength, frequency, speed)

/**
 * Modal density; SI units.
 * @param volume input volume
 * @param area input area
 * @param edgeLength input edgeLength
 * @param frequency input frequency
 * @param speed input speed
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun modalDensity(volume: Float, area: Float, edgeLength: Float, frequency: Float, speed: Float): Float =
    JavaAcoustics.modalDensity(volume, area, edgeLength, frequency, speed)

/**
 * Mean free path; SI units.
 * @param volume input volume
 * @param area input area
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun meanFreePath(volume: Double, area: Double): Double =
    JavaAcoustics.meanFreePath(volume, area)

/**
 * Mean free path; SI units.
 * @param volume input volume
 * @param area input area
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun meanFreePath(volume: Float, area: Float): Float =
    JavaAcoustics.meanFreePath(volume, area)

/**
 * Fitzroy time in seconds; areas and coefficients each require exactly three elements.
 * @param volume input volume
 * @param areas caller-owned flat array; mutable buffers are copied back
 * @param coefficients caller-owned flat array; mutable buffers are copied back
 * @param speed input speed
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun fitzroyReverberationTime(volume: Double, areas: DoubleArray, coefficients: DoubleArray, speed: Double): Double =
    JavaAcoustics.fitzroyReverberationTime(volume, areas, coefficients, speed)

/**
 * Fitzroy time in seconds; areas and coefficients each require exactly three elements.
 * @param volume input volume
 * @param areas caller-owned flat array; mutable buffers are copied back
 * @param coefficients caller-owned flat array; mutable buffers are copied back
 * @param speed input speed
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun fitzroyReverberationTime(volume: Float, areas: FloatArray, coefficients: FloatArray, speed: Float): Float =
    JavaAcoustics.fitzroyReverberationTime(volume, areas, coefficients, speed)

/**
 * Weighting SOS; sos_len counts six-scalar rows; out receives the written row count.
 * @param weighting input weighting
 * @param sampleRate input sampleRate
 * @param sos caller-owned flat array; mutable buffers are copied back
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun weightingFilter(weighting: Int, sampleRate: Double, sos: DoubleArray): Int =
    JavaAcoustics.weightingFilter(weighting, sampleRate, sos)

/**
 * Weighting SOS; sos_len counts six-scalar rows; out receives the written row count.
 * @param weighting input weighting
 * @param sampleRate input sampleRate
 * @param sos caller-owned flat array; mutable buffers are copied back
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun weightingFilter(weighting: Int, sampleRate: Float, sos: FloatArray): Int =
    JavaAcoustics.weightingFilter(weighting, sampleRate, sos)

/**
 * SOS response in dB; sos_len counts six-scalar rows.
 * @param sos caller-owned flat array; mutable buffers are copied back
 * @param frequency input frequency
 * @param sampleRate input sampleRate
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun sosResponseDb(sos: DoubleArray, frequency: Double, sampleRate: Double): Double =
    JavaAcoustics.sosResponseDb(sos, frequency, sampleRate)

/**
 * SOS response in dB; sos_len counts six-scalar rows.
 * @param sos caller-owned flat array; mutable buffers are copied back
 * @param frequency input frequency
 * @param sampleRate input sampleRate
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun sosResponseDb(sos: FloatArray, frequency: Float, sampleRate: Float): Float =
    JavaAcoustics.sosResponseDb(sos, frequency, sampleRate)

/**
 * SOS filter; sos_len and state_len count rows of six and two scalars; writes input_len output slots and updates state.
 * @param sos caller-owned flat array; mutable buffers are copied back
 * @param state caller-owned flat array; mutable buffers are copied back
 * @param input caller-owned flat array; mutable buffers are copied back
 * @param out caller-owned flat array; mutable buffers are copied back
 * @return the output array
 * @throws AcousticsException if the C library rejects the call
 */
fun sosFilter(sos: DoubleArray, state: DoubleArray, input: DoubleArray, out: DoubleArray): DoubleArray =
    JavaAcoustics.sosFilter(sos, state, input, out)

/**
 * SOS filter; sos_len and state_len count rows of six and two scalars; writes input_len output slots and updates state.
 * @param sos caller-owned flat array; mutable buffers are copied back
 * @param state caller-owned flat array; mutable buffers are copied back
 * @param input caller-owned flat array; mutable buffers are copied back
 * @param out caller-owned flat array; mutable buffers are copied back
 * @return the output array
 * @throws AcousticsException if the C library rejects the call
 */
fun sosFilter(sos: FloatArray, state: FloatArray, input: FloatArray, out: FloatArray): FloatArray =
    JavaAcoustics.sosFilter(sos, state, input, out)

/**
 * Weighted band levels in dB; writes band_levels_len slots.
 * @param weighting input weighting
 * @param fraction input fraction
 * @param firstIndex input firstIndex
 * @param bandLevels caller-owned flat array; mutable buffers are copied back
 * @param out caller-owned flat array; mutable buffers are copied back
 * @return the output array
 * @throws AcousticsException if the C library rejects the call
 */
fun weightedBandLevels(weighting: Int, fraction: Int, firstIndex: Int, bandLevels: DoubleArray, out: DoubleArray): DoubleArray =
    JavaAcoustics.weightedBandLevels(weighting, fraction, firstIndex, bandLevels, out)

/**
 * Weighted band levels in dB; writes band_levels_len slots.
 * @param weighting input weighting
 * @param fraction input fraction
 * @param firstIndex input firstIndex
 * @param bandLevels caller-owned flat array; mutable buffers are copied back
 * @param out caller-owned flat array; mutable buffers are copied back
 * @return the output array
 * @throws AcousticsException if the C library rejects the call
 */
fun weightedBandLevels(weighting: Int, fraction: Int, firstIndex: Int, bandLevels: FloatArray, out: FloatArray): FloatArray =
    JavaAcoustics.weightedBandLevels(weighting, fraction, firstIndex, bandLevels, out)

/**
 * Weighted total level in dB.
 * @param weighting input weighting
 * @param fraction input fraction
 * @param firstIndex input firstIndex
 * @param bandLevels caller-owned flat array; mutable buffers are copied back
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun weightedTotalLevel(weighting: Int, fraction: Int, firstIndex: Int, bandLevels: DoubleArray): Double =
    JavaAcoustics.weightedTotalLevel(weighting, fraction, firstIndex, bandLevels)

/**
 * Weighted total level in dB.
 * @param weighting input weighting
 * @param fraction input fraction
 * @param firstIndex input firstIndex
 * @param bandLevels caller-owned flat array; mutable buffers are copied back
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun weightedTotalLevel(weighting: Int, fraction: Int, firstIndex: Int, bandLevels: FloatArray): Float =
    JavaAcoustics.weightedTotalLevel(weighting, fraction, firstIndex, bandLevels)

/**
 * Highest octave-fraction band index that the sample rate can give.
 * @param fraction input fraction
 * @param sampleRate input sampleRate
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun highestBandIndex(fraction: Int, sampleRate: Double): Int =
    JavaAcoustics.highestBandIndex(fraction, sampleRate)

/**
 * Highest octave-fraction band index that the sample rate can give.
 * @param fraction input fraction
 * @param sampleRate input sampleRate
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun highestBandIndex(fraction: Int, sampleRate: Float): Int =
    JavaAcoustics.highestBandIndex(fraction, sampleRate)

/**
 * Calibration factor from samples to pascal, from the known RMS in pascal.
 * @param samples input array
 * @param knownRms input knownRms
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun calibrationFactor(samples: DoubleArray, knownRms: Double): Double =
    JavaAcoustics.calibrationFactor(samples, knownRms)

/**
 * Calibration factor from samples to pascal, from the known RMS in pascal.
 * @param samples input array
 * @param knownRms input knownRms
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun calibrationFactor(samples: FloatArray, knownRms: Float): Float =
    JavaAcoustics.calibrationFactor(samples, knownRms)

/**
 * Calibration factor uncertainty in dB, first order.
 * @param calibration input calibration
 * @param calibrationU input calibrationU
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun calibrationLevelU(calibration: Double, calibrationU: Double): Double =
    JavaAcoustics.calibrationLevelU(calibration, calibrationU)

/**
 * Calibration factor uncertainty in dB, first order.
 * @param calibration input calibration
 * @param calibrationU input calibrationU
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun calibrationLevelU(calibration: Float, calibrationU: Float): Float =
    JavaAcoustics.calibrationLevelU(calibration, calibrationU)

/**
 * Band-bank filter design; `sos_len` counts six-scalar rows; out receives the written row count.
 * @param fraction input fraction
 * @param firstIndex input firstIndex
 * @param order input order
 * @param sampleRate input sampleRate
 * @param sos caller-owned array; mutable buffers are copied back
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun bandBankDesign(fraction: Int, firstIndex: Int, order: Int, sampleRate: Double, sos: DoubleArray): Int =
    JavaAcoustics.bandBankDesign(fraction, firstIndex, order, sampleRate, sos)

/**
 * Band-bank filter design; `sos_len` counts six-scalar rows; out receives the written row count.
 * @param fraction input fraction
 * @param firstIndex input firstIndex
 * @param order input order
 * @param sampleRate input sampleRate
 * @param sos caller-owned array; mutable buffers are copied back
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun bandBankDesign(fraction: Int, firstIndex: Int, order: Int, sampleRate: Float, sos: FloatArray): Int =
    JavaAcoustics.bandBankDesign(fraction, firstIndex, order, sampleRate, sos)

/**
 * Add the band energies of a part of a recording; `sos_len` and `state_len` count rows of six and two scalars; `energy_len` counts bands.
 * @param order input order
 * @param sos input array
 * @param state caller-owned array; mutable buffers are copied back
 * @param samples input array
 * @param calibration input calibration
 * @param energy caller-owned array; mutable buffers are copied back
 * @throws AcousticsException if the C library rejects the call
 */
fun bandBankAccumulate(order: Int, sos: DoubleArray, state: DoubleArray, samples: DoubleArray, calibration: Double, energy: DoubleArray): Unit =
    JavaAcoustics.bandBankAccumulate(order, sos, state, samples, calibration, energy)

/**
 * Add the band energies of a part of a recording; `sos_len` and `state_len` count rows of six and two scalars; `energy_len` counts bands.
 * @param order input order
 * @param sos input array
 * @param state caller-owned array; mutable buffers are copied back
 * @param samples input array
 * @param calibration input calibration
 * @param energy caller-owned array; mutable buffers are copied back
 * @throws AcousticsException if the C library rejects the call
 */
fun bandBankAccumulate(order: Int, sos: FloatArray, state: FloatArray, samples: FloatArray, calibration: Float, energy: FloatArray): Unit =
    JavaAcoustics.bandBankAccumulate(order, sos, state, samples, calibration, energy)

/**
 * Band levels in dB from summed energies; `count` is the sample count; writes the bands of `out_len`.
 * @param energy input array
 * @param count input count
 * @param reference input reference
 * @param out caller-owned output array; filled by the call
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun bandBankLevels(energy: DoubleArray, count: Int, reference: Double, out: DoubleArray): DoubleArray =
    JavaAcoustics.bandBankLevels(energy, count, reference, out)

/**
 * Band levels in dB from summed energies; `count` is the sample count; writes the bands of `out_len`.
 * @param energy input array
 * @param count input count
 * @param reference input reference
 * @param out caller-owned output array; filled by the call
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun bandBankLevels(energy: FloatArray, count: Int, reference: Float, out: FloatArray): FloatArray =
    JavaAcoustics.bandBankLevels(energy, count, reference, out)

/**
 * Octave-band levels of a recording in dB; `sos_len` and `state_len` count rows; `out_len` counts bands.
 * @param fraction input fraction
 * @param firstIndex input firstIndex
 * @param order input order
 * @param samples input array
 * @param sampleRate input sampleRate
 * @param calibration input calibration
 * @param reference input reference
 * @param sos caller-owned array; mutable buffers are copied back
 * @param state caller-owned array; mutable buffers are copied back
 * @param out caller-owned output array; filled by the call
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun recordingBandLevels(fraction: Int, firstIndex: Int, order: Int, samples: DoubleArray, sampleRate: Double, calibration: Double, reference: Double, sos: DoubleArray, state: DoubleArray, out: DoubleArray): DoubleArray =
    JavaAcoustics.recordingBandLevels(fraction, firstIndex, order, samples, sampleRate, calibration, reference, sos, state, out)

/**
 * Octave-band levels of a recording in dB; `sos_len` and `state_len` count rows; `out_len` counts bands.
 * @param fraction input fraction
 * @param firstIndex input firstIndex
 * @param order input order
 * @param samples input array
 * @param sampleRate input sampleRate
 * @param calibration input calibration
 * @param reference input reference
 * @param sos caller-owned array; mutable buffers are copied back
 * @param state caller-owned array; mutable buffers are copied back
 * @param out caller-owned output array; filled by the call
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun recordingBandLevels(fraction: Int, firstIndex: Int, order: Int, samples: FloatArray, sampleRate: Float, calibration: Float, reference: Float, sos: FloatArray, state: FloatArray, out: FloatArray): FloatArray =
    JavaAcoustics.recordingBandLevels(fraction, firstIndex, order, samples, sampleRate, calibration, reference, sos, state, out)

/**
 * Add the weighted energy of a part of a recording; rows as in the SOS filter.
 * @param sos input array
 * @param state caller-owned array; mutable buffers are copied back
 * @param samples input array
 * @param calibration input calibration
 * @param energy caller-owned array; mutable buffers are copied back
 * @throws AcousticsException if the C library rejects the call
 */
fun weightedEnergyAccumulate(sos: DoubleArray, state: DoubleArray, samples: DoubleArray, calibration: Double, energy: DoubleArray): Unit =
    JavaAcoustics.weightedEnergyAccumulate(sos, state, samples, calibration, energy)

/**
 * Add the weighted energy of a part of a recording; rows as in the SOS filter.
 * @param sos input array
 * @param state caller-owned array; mutable buffers are copied back
 * @param samples input array
 * @param calibration input calibration
 * @param energy caller-owned array; mutable buffers are copied back
 * @throws AcousticsException if the C library rejects the call
 */
fun weightedEnergyAccumulate(sos: FloatArray, state: FloatArray, samples: FloatArray, calibration: Float, energy: FloatArray): Unit =
    JavaAcoustics.weightedEnergyAccumulate(sos, state, samples, calibration, energy)

/**
 * Weighted total level of a recording in dB.
 * @param weighting input weighting
 * @param samples input array
 * @param sampleRate input sampleRate
 * @param calibration input calibration
 * @param reference input reference
 * @param sos caller-owned array; mutable buffers are copied back
 * @param state caller-owned array; mutable buffers are copied back
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun recordingTotalLevel(weighting: Int, samples: DoubleArray, sampleRate: Double, calibration: Double, reference: Double, sos: DoubleArray, state: DoubleArray): Double =
    JavaAcoustics.recordingTotalLevel(weighting, samples, sampleRate, calibration, reference, sos, state)

/**
 * Weighted total level of a recording in dB.
 * @param weighting input weighting
 * @param samples input array
 * @param sampleRate input sampleRate
 * @param calibration input calibration
 * @param reference input reference
 * @param sos caller-owned array; mutable buffers are copied back
 * @param state caller-owned array; mutable buffers are copied back
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun recordingTotalLevel(weighting: Int, samples: FloatArray, sampleRate: Float, calibration: Float, reference: Float, sos: FloatArray, state: FloatArray): Float =
    JavaAcoustics.recordingTotalLevel(weighting, samples, sampleRate, calibration, reference, sos, state)

/**
 * Time-weighted level series of a recording in dB; writes `out_len` slots.
 * @param weighting input weighting
 * @param samples input array
 * @param sampleRate input sampleRate
 * @param calibration input calibration
 * @param reference input reference
 * @param timeConstant input timeConstant
 * @param sos caller-owned array; mutable buffers are copied back
 * @param state caller-owned array; mutable buffers are copied back
 * @param out caller-owned output array; filled by the call
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun recordingLevelSeries(weighting: Int, samples: DoubleArray, sampleRate: Double, calibration: Double, reference: Double, timeConstant: Double, sos: DoubleArray, state: DoubleArray, out: DoubleArray): DoubleArray =
    JavaAcoustics.recordingLevelSeries(weighting, samples, sampleRate, calibration, reference, timeConstant, sos, state, out)

/**
 * Time-weighted level series of a recording in dB; writes `out_len` slots.
 * @param weighting input weighting
 * @param samples input array
 * @param sampleRate input sampleRate
 * @param calibration input calibration
 * @param reference input reference
 * @param timeConstant input timeConstant
 * @param sos caller-owned array; mutable buffers are copied back
 * @param state caller-owned array; mutable buffers are copied back
 * @param out caller-owned output array; filled by the call
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun recordingLevelSeries(weighting: Int, samples: FloatArray, sampleRate: Float, calibration: Float, reference: Float, timeConstant: Float, sos: FloatArray, state: FloatArray, out: FloatArray): FloatArray =
    JavaAcoustics.recordingLevelSeries(weighting, samples, sampleRate, calibration, reference, timeConstant, sos, state, out)

/**
 * Channel weights of a layout; out receives the written count.
 * @param layout input layout
 * @param weights caller-owned array; mutable buffers are copied back
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun channelWeights(layout: Int, weights: DoubleArray): Int =
    JavaAcoustics.channelWeights(layout, weights)

/**
 * Channel weights of a layout; out receives the written count.
 * @param layout input layout
 * @param weights caller-owned array; mutable buffers are copied back
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun channelWeights(layout: Int, weights: FloatArray): Int =
    JavaAcoustics.channelWeights(layout, weights)

/**
 * K-weighting filter rows, twelve scalars: two rows of six; `out_len` must be at least twelve.
 * @param sampleRate input sampleRate
 * @param out caller-owned output array; filled by the call
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun kWeightingDesign(sampleRate: Double, out: DoubleArray): DoubleArray =
    JavaAcoustics.kWeightingDesign(sampleRate, out)

/**
 * K-weighting filter rows, twelve scalars: two rows of six; `out_len` must be at least twelve.
 * @param sampleRate input sampleRate
 * @param out caller-owned output array; filled by the call
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun kWeightingDesign(sampleRate: Float, out: FloatArray): FloatArray =
    JavaAcoustics.kWeightingDesign(sampleRate, out)

/**
 * Samples in one 100 ms segment.
 * @param sampleRate input sampleRate
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun segmentLength(sampleRate: Double): Int =
    JavaAcoustics.segmentLength(sampleRate)

/**
 * Samples in one 100 ms segment.
 * @param sampleRate input sampleRate
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun segmentLength(sampleRate: Float): Int =
    JavaAcoustics.segmentLength(sampleRate)

/**
 * Segment powers of planar channels (channel c at samples[c * frames..]); `state_len` counts channels of four scalars; `written` receives the segment count.
 * @param samples input array
 * @param frames input frames
 * @param channelCount input channelCount
 * @param weights input array
 * @param sampleRate input sampleRate
 * @param state caller-owned array; mutable buffers are copied back
 * @param out caller-owned output array; filled by the call
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun segmentPowers(samples: DoubleArray, frames: Int, channelCount: Int, weights: DoubleArray, sampleRate: Double, state: DoubleArray, out: DoubleArray): Int =
    JavaAcoustics.segmentPowers(samples, frames, channelCount, weights, sampleRate, state, out)

/**
 * Segment powers of planar channels (channel c at samples[c * frames..]); `state_len` counts channels of four scalars; `written` receives the segment count.
 * @param samples input array
 * @param frames input frames
 * @param channelCount input channelCount
 * @param weights input array
 * @param sampleRate input sampleRate
 * @param state caller-owned array; mutable buffers are copied back
 * @param out caller-owned output array; filled by the call
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun segmentPowers(samples: FloatArray, frames: Int, channelCount: Int, weights: FloatArray, sampleRate: Float, state: FloatArray, out: FloatArray): Int =
    JavaAcoustics.segmentPowers(samples, frames, channelCount, weights, sampleRate, state, out)

/**
 * Loudness in LUFS from a weighted power.
 * @param power input power
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun loudnessFromPower(power: Double): Double =
    JavaAcoustics.loudnessFromPower(power)

/**
 * Loudness in LUFS from a weighted power.
 * @param power input power
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun loudnessFromPower(power: Float): Float =
    JavaAcoustics.loudnessFromPower(power)

/**
 * Loudness uncertainty in LU from a power and its uncertainty.
 * @param power input power
 * @param powerU input powerU
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun loudnessFromPowerU(power: Double, powerU: Double): Double =
    JavaAcoustics.loudnessFromPowerU(power, powerU)

/**
 * Loudness uncertainty in LU from a power and its uncertainty.
 * @param power input power
 * @param powerU input powerU
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun loudnessFromPowerU(power: Float, powerU: Float): Float =
    JavaAcoustics.loudnessFromPowerU(power, powerU)

/**
 * Loudness of sliding windows of segments in LUFS; `written` receives the count.
 * @param segments input array
 * @param window input window
 * @param out caller-owned output array; filled by the call
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun windowedLoudness(segments: DoubleArray, window: Int, out: DoubleArray): Int =
    JavaAcoustics.windowedLoudness(segments, window, out)

/**
 * Loudness of sliding windows of segments in LUFS; `written` receives the count.
 * @param segments input array
 * @param window input window
 * @param out caller-owned output array; filled by the call
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun windowedLoudness(segments: FloatArray, window: Int, out: FloatArray): Int =
    JavaAcoustics.windowedLoudness(segments, window, out)

/**
 * Momentary loudness series in LUFS; `written` receives the count.
 * @param segments input array
 * @param out caller-owned output array; filled by the call
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun momentaryLoudnessSeries(segments: DoubleArray, out: DoubleArray): Int =
    JavaAcoustics.momentaryLoudnessSeries(segments, out)

/**
 * Momentary loudness series in LUFS; `written` receives the count.
 * @param segments input array
 * @param out caller-owned output array; filled by the call
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun momentaryLoudnessSeries(segments: FloatArray, out: FloatArray): Int =
    JavaAcoustics.momentaryLoudnessSeries(segments, out)

/**
 * Short-term loudness series in LUFS; `written` receives the count.
 * @param segments input array
 * @param out caller-owned output array; filled by the call
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun shortTermLoudnessSeries(segments: DoubleArray, out: DoubleArray): Int =
    JavaAcoustics.shortTermLoudnessSeries(segments, out)

/**
 * Short-term loudness series in LUFS; `written` receives the count.
 * @param segments input array
 * @param out caller-owned output array; filled by the call
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun shortTermLoudnessSeries(segments: FloatArray, out: FloatArray): Int =
    JavaAcoustics.shortTermLoudnessSeries(segments, out)

/**
 * Gated integrated loudness in LUFS.
 * @param segments input array
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun integratedLoudness(segments: DoubleArray): Double =
    JavaAcoustics.integratedLoudness(segments)

/**
 * Gated integrated loudness in LUFS.
 * @param segments input array
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun integratedLoudness(segments: FloatArray): Float =
    JavaAcoustics.integratedLoudness(segments)

/**
 * Programme loudness in LUFS of planar channels; `segments_len` slots of work memory.
 * @param layout input layout
 * @param samples input array
 * @param frames input frames
 * @param sampleRate input sampleRate
 * @param segments caller-owned array; mutable buffers are copied back
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun programmeLoudness(layout: Int, samples: DoubleArray, frames: Int, sampleRate: Double, segments: DoubleArray): Double =
    JavaAcoustics.programmeLoudness(layout, samples, frames, sampleRate, segments)

/**
 * Programme loudness in LUFS of planar channels; `segments_len` slots of work memory.
 * @param layout input layout
 * @param samples input array
 * @param frames input frames
 * @param sampleRate input sampleRate
 * @param segments caller-owned array; mutable buffers are copied back
 * @return the computed result
 * @throws AcousticsException if the C library rejects the call
 */
fun programmeLoudness(layout: Int, samples: FloatArray, frames: Int, sampleRate: Float, segments: FloatArray): Float =
    JavaAcoustics.programmeLoudness(layout, samples, frames, sampleRate, segments)

/**
 * Propagate measured inputs through a plain function, selected by its Java name.
 * @param function the Java method name, for example airDensity
 * @param values the nominal inputs, in plain-call order
 * @param stdDevs the standard deviations, in the same order
 * @param correlation correlation matrix of the inputs, or null for the identity
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the name is unknown or the C library rejects the call
 */
fun propagate(function: String, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaAcoustics.propagate(function, values, stdDevs, correlation)

/**
 * Propagate measured inputs through a plain function that has a leading selector.
 * @param function the Java method name, for example frequencyWeighting
 * @param weighting the selector, as in the plain call
 * @param values the nominal inputs, in plain-call order
 * @param stdDevs the standard deviations, in the same order
 * @param correlation correlation matrix of the inputs, or null for the identity
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the name is unknown or the C library rejects the call
 */
fun propagate(function: String, weighting: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaAcoustics.propagate(function, weighting, values, stdDevs, correlation)

/**
 * airDensity with measured inputs and no correlation (the identity matrix).
 * @param temperature measured temperature
 * @param pressure measured pressure
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun airDensity(temperature: Measured, pressure: Measured): MeasuredResult =
    JavaAcoustics.airDensity(temperature, pressure)

/**
 * characteristicImpedanceAir with measured inputs and no correlation (the identity matrix).
 * @param temperature measured temperature
 * @param pressure measured pressure
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun characteristicImpedanceAir(temperature: Measured, pressure: Measured): MeasuredResult =
    JavaAcoustics.characteristicImpedanceAir(temperature, pressure)

/**
 * heatCapacityRatioHumidAir with measured inputs and no correlation (the identity matrix).
 * @param vapourFraction measured vapourFraction
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun heatCapacityRatioHumidAir(vapourFraction: Measured): MeasuredResult =
    JavaAcoustics.heatCapacityRatioHumidAir(vapourFraction)

/**
 * humidAirDensity with measured inputs and no correlation (the identity matrix).
 * @param temperature measured temperature
 * @param pressure measured pressure
 * @param vapourFraction measured vapourFraction
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun humidAirDensity(temperature: Measured, pressure: Measured, vapourFraction: Measured): MeasuredResult =
    JavaAcoustics.humidAirDensity(temperature, pressure, vapourFraction)

/**
 * molarMassHumidAir with measured inputs and no correlation (the identity matrix).
 * @param vapourFraction measured vapourFraction
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun molarMassHumidAir(vapourFraction: Measured): MeasuredResult =
    JavaAcoustics.molarMassHumidAir(vapourFraction)

/**
 * speedOfSoundAir with measured inputs and no correlation (the identity matrix).
 * @param temperature measured temperature
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun speedOfSoundAir(temperature: Measured): MeasuredResult =
    JavaAcoustics.speedOfSoundAir(temperature)

/**
 * speedOfSoundHumidAir with measured inputs and no correlation (the identity matrix).
 * @param temperature measured temperature
 * @param vapourFraction measured vapourFraction
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun speedOfSoundHumidAir(temperature: Measured, vapourFraction: Measured): MeasuredResult =
    JavaAcoustics.speedOfSoundHumidAir(temperature, vapourFraction)

/**
 * wavelength with measured inputs and no correlation (the identity matrix).
 * @param speed measured speed
 * @param frequency measured frequency
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun wavelength(speed: Measured, frequency: Measured): MeasuredResult =
    JavaAcoustics.wavelength(speed, frequency)

/**
 * amplitudeRatioFromDb with measured inputs and no correlation (the identity matrix).
 * @param level measured level
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun amplitudeRatioFromDb(level: Measured): MeasuredResult =
    JavaAcoustics.amplitudeRatioFromDb(level)

/**
 * dbDifference with measured inputs and no correlation (the identity matrix).
 * @param total measured total
 * @param background measured background
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun dbDifference(total: Measured, background: Measured): MeasuredResult =
    JavaAcoustics.dbDifference(total, background)

/**
 * dbFromAmplitudeRatio with measured inputs and no correlation (the identity matrix).
 * @param ratio measured ratio
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun dbFromAmplitudeRatio(ratio: Measured): MeasuredResult =
    JavaAcoustics.dbFromAmplitudeRatio(ratio)

/**
 * dbFromPowerRatio with measured inputs and no correlation (the identity matrix).
 * @param ratio measured ratio
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun dbFromPowerRatio(ratio: Measured): MeasuredResult =
    JavaAcoustics.dbFromPowerRatio(ratio)

/**
 * powerRatioFromDb with measured inputs and no correlation (the identity matrix).
 * @param level measured level
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun powerRatioFromDb(level: Measured): MeasuredResult =
    JavaAcoustics.powerRatioFromDb(level)

/**
 * allowedDuration with measured inputs and no correlation (the identity matrix).
 * @param level measured level
 * @param criterionLevel measured criterionLevel
 * @param criterionDuration measured criterionDuration
 * @param exchangeRate measured exchangeRate
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun allowedDuration(level: Measured, criterionLevel: Measured, criterionDuration: Measured, exchangeRate: Measured): MeasuredResult =
    JavaAcoustics.allowedDuration(level, criterionLevel, criterionDuration, exchangeRate)

/**
 * doseToTwa with measured inputs and no correlation (the identity matrix).
 * @param dose measured dose
 * @param criterionLevel measured criterionLevel
 * @param exchangeRate measured exchangeRate
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun doseToTwa(dose: Measured, criterionLevel: Measured, exchangeRate: Measured): MeasuredResult =
    JavaAcoustics.doseToTwa(dose, criterionLevel, exchangeRate)

/**
 * exposureLevelFromLeq with measured inputs and no correlation (the identity matrix).
 * @param leq measured leq
 * @param duration measured duration
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun exposureLevelFromLeq(leq: Measured, duration: Measured): MeasuredResult =
    JavaAcoustics.exposureLevelFromLeq(leq, duration)

/**
 * criticalFrequency with measured inputs and no correlation (the identity matrix).
 * @param speed measured speed
 * @param thickness measured thickness
 * @param youngModulus measured youngModulus
 * @param density measured density
 * @param poissonRatio measured poissonRatio
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun criticalFrequency(speed: Measured, thickness: Measured, youngModulus: Measured, density: Measured, poissonRatio: Measured): MeasuredResult =
    JavaAcoustics.criticalFrequency(speed, thickness, youngModulus, density, poissonRatio)

/**
 * massLawDiffuse with measured inputs and no correlation (the identity matrix).
 * @param surfaceMass measured surfaceMass
 * @param frequency measured frequency
 * @param impedance measured impedance
 * @param limitAngle measured limitAngle
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun massLawDiffuse(surfaceMass: Measured, frequency: Measured, impedance: Measured, limitAngle: Measured): MeasuredResult =
    JavaAcoustics.massLawDiffuse(surfaceMass, frequency, impedance, limitAngle)

/**
 * massLawNormal with measured inputs and no correlation (the identity matrix).
 * @param surfaceMass measured surfaceMass
 * @param frequency measured frequency
 * @param impedance measured impedance
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun massLawNormal(surfaceMass: Measured, frequency: Measured, impedance: Measured): MeasuredResult =
    JavaAcoustics.massLawNormal(surfaceMass, frequency, impedance)

/**
 * criticalDistance with measured inputs and no correlation (the identity matrix).
 * @param directivity measured directivity
 * @param roomConstant measured roomConstant
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun criticalDistance(directivity: Measured, roomConstant: Measured): MeasuredResult =
    JavaAcoustics.criticalDistance(directivity, roomConstant)

/**
 * directReverberantLevel with measured inputs and no correlation (the identity matrix).
 * @param powerLevel measured powerLevel
 * @param directivity measured directivity
 * @param distance measured distance
 * @param roomConstant measured roomConstant
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun directReverberantLevel(powerLevel: Measured, directivity: Measured, distance: Measured, roomConstant: Measured): MeasuredResult =
    JavaAcoustics.directReverberantLevel(powerLevel, directivity, distance, roomConstant)

/**
 * eyringMeanCoefficient with measured inputs and no correlation (the identity matrix).
 * @param volume measured volume
 * @param surfaceArea measured surfaceArea
 * @param reverberationTime measured reverberationTime
 * @param speed measured speed
 * @param attenuation measured attenuation
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun eyringMeanCoefficient(volume: Measured, surfaceArea: Measured, reverberationTime: Measured, speed: Measured, attenuation: Measured): MeasuredResult =
    JavaAcoustics.eyringMeanCoefficient(volume, surfaceArea, reverberationTime, speed, attenuation)

/**
 * eyringReverberationTime with measured inputs and no correlation (the identity matrix).
 * @param volume measured volume
 * @param surfaceArea measured surfaceArea
 * @param meanCoefficient measured meanCoefficient
 * @param speed measured speed
 * @param attenuation measured attenuation
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun eyringReverberationTime(volume: Measured, surfaceArea: Measured, meanCoefficient: Measured, speed: Measured, attenuation: Measured): MeasuredResult =
    JavaAcoustics.eyringReverberationTime(volume, surfaceArea, meanCoefficient, speed, attenuation)

/**
 * meanFreePath with measured inputs and no correlation (the identity matrix).
 * @param volume measured volume
 * @param area measured area
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun meanFreePath(volume: Measured, area: Measured): MeasuredResult =
    JavaAcoustics.meanFreePath(volume, area)

/**
 * modalDensity with measured inputs and no correlation (the identity matrix).
 * @param volume measured volume
 * @param area measured area
 * @param edgeLength measured edgeLength
 * @param frequency measured frequency
 * @param speed measured speed
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun modalDensity(volume: Measured, area: Measured, edgeLength: Measured, frequency: Measured, speed: Measured): MeasuredResult =
    JavaAcoustics.modalDensity(volume, area, edgeLength, frequency, speed)

/**
 * modeCount with measured inputs and no correlation (the identity matrix).
 * @param volume measured volume
 * @param area measured area
 * @param edgeLength measured edgeLength
 * @param frequency measured frequency
 * @param speed measured speed
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun modeCount(volume: Measured, area: Measured, edgeLength: Measured, frequency: Measured, speed: Measured): MeasuredResult =
    JavaAcoustics.modeCount(volume, area, edgeLength, frequency, speed)

/**
 * roomConstant with measured inputs and no correlation (the identity matrix).
 * @param absorptionArea measured absorptionArea
 * @param meanCoefficient measured meanCoefficient
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun roomConstant(absorptionArea: Measured, meanCoefficient: Measured): MeasuredResult =
    JavaAcoustics.roomConstant(absorptionArea, meanCoefficient)

/**
 * sabineAbsorptionArea with measured inputs and no correlation (the identity matrix).
 * @param volume measured volume
 * @param reverberationTime measured reverberationTime
 * @param speed measured speed
 * @param attenuation measured attenuation
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun sabineAbsorptionArea(volume: Measured, reverberationTime: Measured, speed: Measured, attenuation: Measured): MeasuredResult =
    JavaAcoustics.sabineAbsorptionArea(volume, reverberationTime, speed, attenuation)

/**
 * sabineReverberationTime with measured inputs and no correlation (the identity matrix).
 * @param volume measured volume
 * @param absorptionArea measured absorptionArea
 * @param speed measured speed
 * @param attenuation measured attenuation
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun sabineReverberationTime(volume: Measured, absorptionArea: Measured, speed: Measured, attenuation: Measured): MeasuredResult =
    JavaAcoustics.sabineReverberationTime(volume, absorptionArea, speed, attenuation)

/**
 * schroederFrequency with measured inputs and no correlation (the identity matrix).
 * @param reverberationTime measured reverberationTime
 * @param volume measured volume
 * @param speed measured speed
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun schroederFrequency(reverberationTime: Measured, volume: Measured, speed: Measured): MeasuredResult =
    JavaAcoustics.schroederFrequency(reverberationTime, volume, speed)

/**
 * aWeighting with measured inputs and no correlation (the identity matrix).
 * @param frequency measured frequency
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun aWeighting(frequency: Measured): MeasuredResult =
    JavaAcoustics.aWeighting(frequency)

/**
 * cWeighting with measured inputs and no correlation (the identity matrix).
 * @param frequency measured frequency
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun cWeighting(frequency: Measured): MeasuredResult =
    JavaAcoustics.cWeighting(frequency)

/**
 * frequencyWeighting with measured inputs and no correlation (the identity matrix).
 * @param weighting the weighting selector, as in the plain call
 * @param frequency measured frequency
 * @return the value, standard deviation, gradient and warnings
 * @throws AcousticsException if the C library rejects the call
 */
fun frequencyWeighting(weighting: Int, frequency: Measured): MeasuredResult =
    JavaAcoustics.frequencyWeighting(weighting, frequency)
