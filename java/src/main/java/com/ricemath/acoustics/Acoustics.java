package com.ricemath.acoustics;

import java.util.Map;

/** Sound calculations over the C library. Units are SI unless stated otherwise.
 * Each call uses its own confined arena. Do not modify an input array during a call.
 * Mutable buffers (out, scratch, state, sos for filter design, and levels for
 * exceedanceLevel) are copied back before return, including after a native error.
 * Unsigned C integers use the raw bits of Java int values.
 */
public final class Acoustics {
    private Acoustics() {}

    /** A frequency band, in Hz.
     * @param lower lower edge
     * @param centre centre frequency
     * @param upper upper edge
     */
    public record Band(double lower, double centre, double upper) {}

    /** A single precision frequency band, in Hz.
     * @param lower lower edge
     * @param centre centre frequency
     * @param upper upper edge
     */
    public record BandF32(float lower, float centre, float upper) {}

    /** The level of several sources together at a distance, in dB.
     * @param levelSum level of all sources together at the reference distance
     * @param attenuation level lost from the reference distance to the distance
     * @param level level of the sum at the distance
     * @param loudest index of the loudest source, from 0
     * @param aboveLoudest how far the sum is above the loudest source
     */
    public record LevelAtDistance(double levelSum, double attenuation, double level, int loudest, double aboveLoudest) {}

    /** A single precision level of several sources together at a distance, in dB.
     * @param levelSum level of all sources together at the reference distance
     * @param attenuation level lost from the reference distance to the distance
     * @param level level of the sum at the distance
     * @param loudest index of the loudest source, from 0
     * @param aboveLoudest how far the sum is above the loudest source
     */
    public record LevelAtDistanceF32(float levelSum, float attenuation, float level, int loudest, float aboveLoudest) {}

    /** Library version.
     * @return native version string */
    public static String version() { return (String)Native.utility("version", true); }

    /** Decode an error code.
     * @param code encoded C error
     * @return error category */
    public static AcousticsException.Kind errorKind(int code) {
        return AcousticsException.kindOf((Integer)Native.utility("error_kind", false, code));
    }

    /** Describe an error code.
     * @param code encoded C error
     * @return native category name */
    public static String errorKindName(int code) {
        return (String)Native.utility("error_kind_name", true, code);
    }

    /** Power-ratio level, in dB.
     * @param ratio input ratio
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double dbFromPowerRatio(double ratio) {
        return (Double)Native.call("db_from_power_ratio", "dp", 'd', ratio, null);
    }

    /** Power-ratio level, in dB.
     * @param ratio input ratio
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float dbFromPowerRatio(float ratio) {
        return (Float)Native.call("db_from_power_ratio_f32", "fp", 'f', ratio, null);
    }

    /** Amplitude-ratio level, in dB.
     * @param ratio input ratio
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double dbFromAmplitudeRatio(double ratio) {
        return (Double)Native.call("db_from_amplitude_ratio", "dp", 'd', ratio, null);
    }

    /** Amplitude-ratio level, in dB.
     * @param ratio input ratio
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float dbFromAmplitudeRatio(float ratio) {
        return (Float)Native.call("db_from_amplitude_ratio_f32", "fp", 'f', ratio, null);
    }

    /** Power ratio from a level in dB, dimensionless.
     * @param level input level
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double powerRatioFromDb(double level) {
        return (Double)Native.call("power_ratio_from_db", "dp", 'd', level, null);
    }

    /** Power ratio from a level in dB, dimensionless.
     * @param level input level
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float powerRatioFromDb(float level) {
        return (Float)Native.call("power_ratio_from_db_f32", "fp", 'f', level, null);
    }

    /** Amplitude ratio from a level in dB, dimensionless.
     * @param level input level
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double amplitudeRatioFromDb(double level) {
        return (Double)Native.call("amplitude_ratio_from_db", "dp", 'd', level, null);
    }

    /** Amplitude ratio from a level in dB, dimensionless.
     * @param level input level
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float amplitudeRatioFromDb(float level) {
        return (Float)Native.call("amplitude_ratio_from_db_f32", "fp", 'f', level, null);
    }

    /** The energy sum of levels, in dB.
     * @param levels caller-owned flat array; mutable buffers are copied back
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double dbSum(double[] levels) {
        return (Double)Native.call("db_sum", "Dlp", 'd', levels, (long)levels.length, null);
    }

    /** The energy sum of levels, in dB.
     * @param levels caller-owned flat array; mutable buffers are copied back
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float dbSum(float[] levels) {
        return (Float)Native.call("db_sum_f32", "Flp", 'f', levels, (long)levels.length, null);
    }

    /** The energy mean of levels, in dB.
     * @param levels caller-owned flat array; mutable buffers are copied back
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double dbMean(double[] levels) {
        return (Double)Native.call("db_mean", "Dlp", 'd', levels, (long)levels.length, null);
    }

    /** The energy mean of levels, in dB.
     * @param levels caller-owned flat array; mutable buffers are copied back
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float dbMean(float[] levels) {
        return (Float)Native.call("db_mean_f32", "Flp", 'f', levels, (long)levels.length, null);
    }

    /** The energy difference of levels, in dB.
     * @param total input total
     * @param background input background
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double dbDifference(double total, double background) {
        return (Double)Native.call("db_difference", "ddp", 'd', total, background, null);
    }

    /** The energy difference of levels, in dB.
     * @param total input total
     * @param background input background
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float dbDifference(float total, float background) {
        return (Float)Native.call("db_difference_f32", "ffp", 'f', total, background, null);
    }

    /** Dry-air sound speed at temperature in K, in m/s.
     * @param temperature input temperature
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double speedOfSoundAir(double temperature) {
        return (Double)Native.call("speed_of_sound_air", "dp", 'd', temperature, null);
    }

    /** Dry-air sound speed at temperature in K, in m/s.
     * @param temperature input temperature
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float speedOfSoundAir(float temperature) {
        return (Float)Native.call("speed_of_sound_air_f32", "fp", 'f', temperature, null);
    }

    /** Dry-air density at temperature in K and pressure in Pa, in kg/m^3.
     * @param temperature input temperature
     * @param pressure input pressure
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double airDensity(double temperature, double pressure) {
        return (Double)Native.call("air_density", "ddp", 'd', temperature, pressure, null);
    }

    /** Dry-air density at temperature in K and pressure in Pa, in kg/m^3.
     * @param temperature input temperature
     * @param pressure input pressure
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float airDensity(float temperature, float pressure) {
        return (Float)Native.call("air_density_f32", "ffp", 'f', temperature, pressure, null);
    }

    /** Dry-air impedance at temperature in K and pressure in Pa, in rayl.
     * @param temperature input temperature
     * @param pressure input pressure
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double characteristicImpedanceAir(double temperature, double pressure) {
        return (Double)Native.call("characteristic_impedance_air", "ddp", 'd', temperature, pressure, null);
    }

    /** Dry-air impedance at temperature in K and pressure in Pa, in rayl.
     * @param temperature input temperature
     * @param pressure input pressure
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float characteristicImpedanceAir(float temperature, float pressure) {
        return (Float)Native.call("characteristic_impedance_air_f32", "ffp", 'f', temperature, pressure, null);
    }

    /** Wavelength at speed in m/s and frequency in Hz, in m.
     * @param speed input speed
     * @param frequency input frequency
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double wavelength(double speed, double frequency) {
        return (Double)Native.call("wavelength", "ddp", 'd', speed, frequency, null);
    }

    /** Wavelength at speed in m/s and frequency in Hz, in m.
     * @param speed input speed
     * @param frequency input frequency
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float wavelength(float speed, float frequency) {
        return (Float)Native.call("wavelength_f32", "ffp", 'f', speed, frequency, null);
    }

    /** Normal mass-law loss for kg/m^2, Hz and rayl inputs, in dB.
     * @param surfaceMass input surfaceMass
     * @param frequency input frequency
     * @param impedance input impedance
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double massLawNormal(double surfaceMass, double frequency, double impedance) {
        return (Double)Native.call("mass_law_normal", "dddp", 'd', surfaceMass, frequency, impedance, null);
    }

    /** Normal mass-law loss for kg/m^2, Hz and rayl inputs, in dB.
     * @param surfaceMass input surfaceMass
     * @param frequency input frequency
     * @param impedance input impedance
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float massLawNormal(float surfaceMass, float frequency, float impedance) {
        return (Float)Native.call("mass_law_normal_f32", "fffp", 'f', surfaceMass, frequency, impedance, null);
    }

    /** Diffuse mass-law loss for kg/m^2, Hz, rayl and radian inputs, in dB.
     * @param surfaceMass input surfaceMass
     * @param frequency input frequency
     * @param impedance input impedance
     * @param limitAngle input limitAngle
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double massLawDiffuse(double surfaceMass, double frequency, double impedance, double limitAngle) {
        return (Double)Native.call("mass_law_diffuse", "ddddp", 'd', surfaceMass, frequency, impedance, limitAngle, null);
    }

    /** Diffuse mass-law loss for kg/m^2, Hz, rayl and radian inputs, in dB.
     * @param surfaceMass input surfaceMass
     * @param frequency input frequency
     * @param impedance input impedance
     * @param limitAngle input limitAngle
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float massLawDiffuse(float surfaceMass, float frequency, float impedance, float limitAngle) {
        return (Float)Native.call("mass_law_diffuse_f32", "ffffp", 'f', surfaceMass, frequency, impedance, limitAngle, null);
    }

    /** Plate critical frequency for m/s, m, Pa, kg/m^3 and dimensionless inputs, in Hz.
     * @param speed input speed
     * @param thickness input thickness
     * @param youngModulus input youngModulus
     * @param density input density
     * @param poissonRatio input poissonRatio
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double criticalFrequency(double speed, double thickness, double youngModulus, double density, double poissonRatio) {
        return (Double)Native.call("critical_frequency", "dddddp", 'd', speed, thickness, youngModulus, density, poissonRatio, null);
    }

    /** Plate critical frequency for m/s, m, Pa, kg/m^3 and dimensionless inputs, in Hz.
     * @param speed input speed
     * @param thickness input thickness
     * @param youngModulus input youngModulus
     * @param density input density
     * @param poissonRatio input poissonRatio
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float criticalFrequency(float speed, float thickness, float youngModulus, float density, float poissonRatio) {
        return (Float)Native.call("critical_frequency_f32", "fffffp", 'f', speed, thickness, youngModulus, density, poissonRatio, null);
    }

    /** Exact band centre in Hz.
     * @param fraction input fraction
     * @param index input index
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double exactCentreFrequency(int fraction, int index) {
        return (Double)Native.call("exact_centre_frequency", "iip", 'd', fraction, index, null);
    }

    /** Exact band centre in Hz.
     * @param fraction input fraction
     * @param index input index
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float exactCentreFrequencyF32(int fraction, int index) {
        return (Float)Native.call("exact_centre_frequency_f32", "iip", 'f', fraction, index, null);
    }

    /** Level of several sources together and the level at a distance, in one record.
     * @param levels levels in dB, each measured alone at the reference distance
     * @param referenceDistance distance of the levels, in m
     * @param distance distance of the result, in m
     * @return the record
     * @throws AcousticsException if the C library rejects the call
     */
    public static LevelAtDistance levelSumAndDistance(double[] levels, double referenceDistance, double distance) {
        return (LevelAtDistance)Native.call("level_sum_and_distance", "Dlddp", 'r', levels, (long)levels.length, referenceDistance, distance, null);
    }

    /** Level of several sources together and the level at a distance, in one record.
     * @param levels levels in dB, each measured alone at the reference distance
     * @param referenceDistance distance of the levels, in m
     * @param distance distance of the result, in m
     * @return the record
     * @throws AcousticsException if the C library rejects the call
     */
    public static LevelAtDistanceF32 levelSumAndDistance(float[] levels, float referenceDistance, float distance) {
        return (LevelAtDistanceF32)Native.call("level_sum_and_distance_f32", "Flffp", 'R', levels, (long)levels.length, referenceDistance, distance, null);
    }

    /** Band edges and centre in Hz.
     * @param fraction input fraction
     * @param index input index
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static Band bandEdges(int fraction, int index) {
        return (Band)Native.call("band_edges", "iip", 'b', fraction, index, null);
    }

    /** Band edges and centre in Hz.
     * @param fraction input fraction
     * @param index input index
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static BandF32 bandEdgesF32(int fraction, int index) {
        return (BandF32)Native.call("band_edges_f32", "iip", 'B', fraction, index, null);
    }

    /** Band index at frequency in Hz.
     * @param fraction input fraction
     * @param frequency input frequency
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static int bandIndex(int fraction, double frequency) {
        return (Integer)Native.call("band_index", "idp", 'i', fraction, frequency, null);
    }

    /** Band index at frequency in Hz.
     * @param fraction input fraction
     * @param frequency input frequency
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static int bandIndex(int fraction, float frequency) {
        return (Integer)Native.call("band_index_f32", "ifp", 'i', fraction, frequency, null);
    }

    /** A frequency weighting in dB.
     * @param frequency input frequency
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double aWeighting(double frequency) {
        return (Double)Native.call("a_weighting", "dp", 'd', frequency, null);
    }

    /** A frequency weighting in dB.
     * @param frequency input frequency
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float aWeighting(float frequency) {
        return (Float)Native.call("a_weighting_f32", "fp", 'f', frequency, null);
    }

    /** C frequency weighting in dB.
     * @param frequency input frequency
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double cWeighting(double frequency) {
        return (Double)Native.call("c_weighting", "dp", 'd', frequency, null);
    }

    /** C frequency weighting in dB.
     * @param frequency input frequency
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float cWeighting(float frequency) {
        return (Float)Native.call("c_weighting_f32", "fp", 'f', frequency, null);
    }

    /** Selected frequency weighting in dB.
     * @param weighting input weighting
     * @param frequency input frequency
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double frequencyWeighting(int weighting, double frequency) {
        return (Double)Native.call("frequency_weighting", "idp", 'd', weighting, frequency, null);
    }

    /** Selected frequency weighting in dB.
     * @param weighting input weighting
     * @param frequency input frequency
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float frequencyWeighting(int weighting, float frequency) {
        return (Float)Native.call("frequency_weighting_f32", "ifp", 'f', weighting, frequency, null);
    }

    /** Equivalent pressure level in dB.
     * @param pressures caller-owned flat array; mutable buffers are copied back
     * @param reference input reference
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double equivalentLevel(double[] pressures, double reference) {
        return (Double)Native.call("equivalent_level", "Dldp", 'd', pressures, (long)pressures.length, reference, null);
    }

    /** Equivalent pressure level in dB.
     * @param pressures caller-owned flat array; mutable buffers are copied back
     * @param reference input reference
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float equivalentLevel(float[] pressures, float reference) {
        return (Float)Native.call("equivalent_level_f32", "Flfp", 'f', pressures, (long)pressures.length, reference, null);
    }

    /** Exposure level in dB at sample rate in Hz.
     * @param pressures caller-owned flat array; mutable buffers are copied back
     * @param sampleRate input sampleRate
     * @param reference input reference
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double exposureLevel(double[] pressures, double sampleRate, double reference) {
        return (Double)Native.call("exposure_level", "Dlddp", 'd', pressures, (long)pressures.length, sampleRate, reference, null);
    }

    /** Exposure level in dB at sample rate in Hz.
     * @param pressures caller-owned flat array; mutable buffers are copied back
     * @param sampleRate input sampleRate
     * @param reference input reference
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float exposureLevel(float[] pressures, float sampleRate, float reference) {
        return (Float)Native.call("exposure_level_f32", "Flffp", 'f', pressures, (long)pressures.length, sampleRate, reference, null);
    }

    /** Exposure level in dB from Leq and duration in seconds.
     * @param leq input leq
     * @param duration input duration
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double exposureLevelFromLeq(double leq, double duration) {
        return (Double)Native.call("exposure_level_from_leq", "ddp", 'd', leq, duration, null);
    }

    /** Exposure level in dB from Leq and duration in seconds.
     * @param leq input leq
     * @param duration input duration
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float exposureLevelFromLeq(float leq, float duration) {
        return (Float)Native.call("exposure_level_from_leq_f32", "ffp", 'f', leq, duration, null);
    }

    /** Exceedance level in dB; valid inputs sort levels largest first.
     * @param levels caller-owned flat array; mutable buffers are copied back
     * @param percent input percent
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double exceedanceLevel(double[] levels, double percent) {
        return (Double)Native.call("exceedance_level", "vldp", 'd', levels, (long)levels.length, percent, null);
    }

    /** Exceedance level in dB; valid inputs sort levels largest first.
     * @param levels caller-owned flat array; mutable buffers are copied back
     * @param percent input percent
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float exceedanceLevel(float[] levels, float percent) {
        return (Float)Native.call("exceedance_level_f32", "wlfp", 'f', levels, (long)levels.length, percent, null);
    }

    /** Absorption area in square metres.
     * @param areas caller-owned flat array; mutable buffers are copied back
     * @param coefficients caller-owned flat array; mutable buffers are copied back
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double absorptionArea(double[] areas, double[] coefficients) {
        return (Double)Native.call("absorption_area", "DlDlp", 'd', areas, (long)areas.length, coefficients, (long)coefficients.length, null);
    }

    /** Absorption area in square metres.
     * @param areas caller-owned flat array; mutable buffers are copied back
     * @param coefficients caller-owned flat array; mutable buffers are copied back
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float absorptionArea(float[] areas, float[] coefficients) {
        return (Float)Native.call("absorption_area_f32", "FlFlp", 'f', areas, (long)areas.length, coefficients, (long)coefficients.length, null);
    }

    /** Area-weighted absorption coefficient, dimensionless.
     * @param areas caller-owned flat array; mutable buffers are copied back
     * @param coefficients caller-owned flat array; mutable buffers are copied back
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double meanAbsorptionCoefficient(double[] areas, double[] coefficients) {
        return (Double)Native.call("mean_absorption_coefficient", "DlDlp", 'd', areas, (long)areas.length, coefficients, (long)coefficients.length, null);
    }

    /** Area-weighted absorption coefficient, dimensionless.
     * @param areas caller-owned flat array; mutable buffers are copied back
     * @param coefficients caller-owned flat array; mutable buffers are copied back
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float meanAbsorptionCoefficient(float[] areas, float[] coefficients) {
        return (Float)Native.call("mean_absorption_coefficient_f32", "FlFlp", 'f', areas, (long)areas.length, coefficients, (long)coefficients.length, null);
    }

    /** Sabine reverberation time in seconds for SI inputs.
     * @param volume input volume
     * @param absorptionArea input absorptionArea
     * @param speed input speed
     * @param attenuation input attenuation
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double sabineReverberationTime(double volume, double absorptionArea, double speed, double attenuation) {
        return (Double)Native.call("sabine_reverberation_time", "ddddp", 'd', volume, absorptionArea, speed, attenuation, null);
    }

    /** Sabine reverberation time in seconds for SI inputs.
     * @param volume input volume
     * @param absorptionArea input absorptionArea
     * @param speed input speed
     * @param attenuation input attenuation
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float sabineReverberationTime(float volume, float absorptionArea, float speed, float attenuation) {
        return (Float)Native.call("sabine_reverberation_time_f32", "ffffp", 'f', volume, absorptionArea, speed, attenuation, null);
    }

    /** Eyring reverberation time in seconds for SI inputs.
     * @param volume input volume
     * @param surfaceArea input surfaceArea
     * @param meanCoefficient input meanCoefficient
     * @param speed input speed
     * @param attenuation input attenuation
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double eyringReverberationTime(double volume, double surfaceArea, double meanCoefficient, double speed, double attenuation) {
        return (Double)Native.call("eyring_reverberation_time", "dddddp", 'd', volume, surfaceArea, meanCoefficient, speed, attenuation, null);
    }

    /** Eyring reverberation time in seconds for SI inputs.
     * @param volume input volume
     * @param surfaceArea input surfaceArea
     * @param meanCoefficient input meanCoefficient
     * @param speed input speed
     * @param attenuation input attenuation
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float eyringReverberationTime(float volume, float surfaceArea, float meanCoefficient, float speed, float attenuation) {
        return (Float)Native.call("eyring_reverberation_time_f32", "fffffp", 'f', volume, surfaceArea, meanCoefficient, speed, attenuation, null);
    }

    /** Millington reverberation time in seconds for SI inputs.
     * @param volume input volume
     * @param areas caller-owned flat array; mutable buffers are copied back
     * @param coefficients caller-owned flat array; mutable buffers are copied back
     * @param speed input speed
     * @param attenuation input attenuation
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double millingtonReverberationTime(double volume, double[] areas, double[] coefficients, double speed, double attenuation) {
        return (Double)Native.call("millington_reverberation_time", "dDlDlddp", 'd', volume, areas, (long)areas.length, coefficients, (long)coefficients.length, speed, attenuation, null);
    }

    /** Millington reverberation time in seconds for SI inputs.
     * @param volume input volume
     * @param areas caller-owned flat array; mutable buffers are copied back
     * @param coefficients caller-owned flat array; mutable buffers are copied back
     * @param speed input speed
     * @param attenuation input attenuation
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float millingtonReverberationTime(float volume, float[] areas, float[] coefficients, float speed, float attenuation) {
        return (Float)Native.call("millington_reverberation_time_f32", "fFlFlffp", 'f', volume, areas, (long)areas.length, coefficients, (long)coefficients.length, speed, attenuation, null);
    }

    /** Decay curve in dB; writes impulse_len slots and preserves later slots.
     * @param impulse caller-owned flat array; mutable buffers are copied back
     * @param out caller-owned flat array; mutable buffers are copied back
     * @return the output array
     * @throws AcousticsException if the C library rejects the call
     */
    public static double[] schroederDecay(double[] impulse, double[] out) {
        Native.call("schroeder_decay", "Dlvl", '0', impulse, (long)impulse.length, out, (long)out.length);
        return out;
    }

    /** Decay curve in dB; writes impulse_len slots and preserves later slots.
     * @param impulse caller-owned flat array; mutable buffers are copied back
     * @param out caller-owned flat array; mutable buffers are copied back
     * @return the output array
     * @throws AcousticsException if the C library rejects the call
     */
    public static float[] schroederDecay(float[] impulse, float[] out) {
        Native.call("schroeder_decay_f32", "Flwl", '0', impulse, (long)impulse.length, out, (long)out.length);
        return out;
    }

    /** Standard decay time in seconds; overwrites scratch.
     * @param impulse caller-owned flat array; mutable buffers are copied back
     * @param sampleRate input sampleRate
     * @param range input range
     * @param scratch caller-owned flat array; mutable buffers are copied back
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double decayTime(double[] impulse, double sampleRate, int range, double[] scratch) {
        return (Double)Native.call("decay_time", "Dldivlp", 'd', impulse, (long)impulse.length, sampleRate, range, scratch, (long)scratch.length, null);
    }

    /** Standard decay time in seconds; overwrites scratch.
     * @param impulse caller-owned flat array; mutable buffers are copied back
     * @param sampleRate input sampleRate
     * @param range input range
     * @param scratch caller-owned flat array; mutable buffers are copied back
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float decayTime(float[] impulse, float sampleRate, int range, float[] scratch) {
        return (Float)Native.call("decay_time_f32", "Flfiwlp", 'f', impulse, (long)impulse.length, sampleRate, range, scratch, (long)scratch.length, null);
    }

    /** Custom decay time in seconds; overwrites scratch.
     * @param impulse caller-owned flat array; mutable buffers are copied back
     * @param sampleRate input sampleRate
     * @param startDb input startDb
     * @param endDb input endDb
     * @param scratch caller-owned flat array; mutable buffers are copied back
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double decayTimeBetween(double[] impulse, double sampleRate, double startDb, double endDb, double[] scratch) {
        return (Double)Native.call("decay_time_between", "Dldddvlp", 'd', impulse, (long)impulse.length, sampleRate, startDb, endDb, scratch, (long)scratch.length, null);
    }

    /** Custom decay time in seconds; overwrites scratch.
     * @param impulse caller-owned flat array; mutable buffers are copied back
     * @param sampleRate input sampleRate
     * @param startDb input startDb
     * @param endDb input endDb
     * @param scratch caller-owned flat array; mutable buffers are copied back
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float decayTimeBetween(float[] impulse, float sampleRate, float startDb, float endDb, float[] scratch) {
        return (Float)Native.call("decay_time_between_f32", "Flfffwlp", 'f', impulse, (long)impulse.length, sampleRate, startDb, endDb, scratch, (long)scratch.length, null);
    }

    /** Clarity in dB at sample rate in Hz and early time in seconds.
     * @param impulse caller-owned flat array; mutable buffers are copied back
     * @param sampleRate input sampleRate
     * @param earlyTime input earlyTime
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double clarity(double[] impulse, double sampleRate, double earlyTime) {
        return (Double)Native.call("clarity", "Dlddp", 'd', impulse, (long)impulse.length, sampleRate, earlyTime, null);
    }

    /** Clarity in dB at sample rate in Hz and early time in seconds.
     * @param impulse caller-owned flat array; mutable buffers are copied back
     * @param sampleRate input sampleRate
     * @param earlyTime input earlyTime
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float clarity(float[] impulse, float sampleRate, float earlyTime) {
        return (Float)Native.call("clarity_f32", "Flffp", 'f', impulse, (long)impulse.length, sampleRate, earlyTime, null);
    }

    /** Early energy fraction at sample rate in Hz and early time in seconds.
     * @param impulse caller-owned flat array; mutable buffers are copied back
     * @param sampleRate input sampleRate
     * @param earlyTime input earlyTime
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double definition(double[] impulse, double sampleRate, double earlyTime) {
        return (Double)Native.call("definition", "Dlddp", 'd', impulse, (long)impulse.length, sampleRate, earlyTime, null);
    }

    /** Early energy fraction at sample rate in Hz and early time in seconds.
     * @param impulse caller-owned flat array; mutable buffers are copied back
     * @param sampleRate input sampleRate
     * @param earlyTime input earlyTime
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float definition(float[] impulse, float sampleRate, float earlyTime) {
        return (Float)Native.call("definition_f32", "Flffp", 'f', impulse, (long)impulse.length, sampleRate, earlyTime, null);
    }

    /** Energy-weighted centre time in seconds at sample rate in Hz.
     * @param impulse caller-owned flat array; mutable buffers are copied back
     * @param sampleRate input sampleRate
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double centreTime(double[] impulse, double sampleRate) {
        return (Double)Native.call("centre_time", "Dldp", 'd', impulse, (long)impulse.length, sampleRate, null);
    }

    /** Energy-weighted centre time in seconds at sample rate in Hz.
     * @param impulse caller-owned flat array; mutable buffers are copied back
     * @param sampleRate input sampleRate
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float centreTime(float[] impulse, float sampleRate) {
        return (Float)Native.call("centre_time_f32", "Flfp", 'f', impulse, (long)impulse.length, sampleRate, null);
    }

    /** Humid-air molar mass in kg/mol.
     * @param vapourFraction input vapourFraction
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double molarMassHumidAir(double vapourFraction) {
        return (Double)Native.call("molar_mass_humid_air", "dp", 'd', vapourFraction, null);
    }

    /** Humid-air molar mass in kg/mol.
     * @param vapourFraction input vapourFraction
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float molarMassHumidAir(float vapourFraction) {
        return (Float)Native.call("molar_mass_humid_air_f32", "fp", 'f', vapourFraction, null);
    }

    /** Humid-air heat capacity ratio.
     * @param vapourFraction input vapourFraction
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double heatCapacityRatioHumidAir(double vapourFraction) {
        return (Double)Native.call("heat_capacity_ratio_humid_air", "dp", 'd', vapourFraction, null);
    }

    /** Humid-air heat capacity ratio.
     * @param vapourFraction input vapourFraction
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float heatCapacityRatioHumidAir(float vapourFraction) {
        return (Float)Native.call("heat_capacity_ratio_humid_air_f32", "fp", 'f', vapourFraction, null);
    }

    /** Humid-air speed in m/s at temperature in K.
     * @param temperature input temperature
     * @param vapourFraction input vapourFraction
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double speedOfSoundHumidAir(double temperature, double vapourFraction) {
        return (Double)Native.call("speed_of_sound_humid_air", "ddp", 'd', temperature, vapourFraction, null);
    }

    /** Humid-air speed in m/s at temperature in K.
     * @param temperature input temperature
     * @param vapourFraction input vapourFraction
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float speedOfSoundHumidAir(float temperature, float vapourFraction) {
        return (Float)Native.call("speed_of_sound_humid_air_f32", "ffp", 'f', temperature, vapourFraction, null);
    }

    /** Humid-air density in kg/m^3 at temperature in K and pressure in Pa.
     * @param temperature input temperature
     * @param pressure input pressure
     * @param vapourFraction input vapourFraction
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double humidAirDensity(double temperature, double pressure, double vapourFraction) {
        return (Double)Native.call("humid_air_density", "dddp", 'd', temperature, pressure, vapourFraction, null);
    }

    /** Humid-air density in kg/m^3 at temperature in K and pressure in Pa.
     * @param temperature input temperature
     * @param pressure input pressure
     * @param vapourFraction input vapourFraction
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float humidAirDensity(float temperature, float pressure, float vapourFraction) {
        return (Float)Native.call("humid_air_density_f32", "fffp", 'f', temperature, pressure, vapourFraction, null);
    }

    /** Butterworth band-pass SOS; sos_len counts six-coefficient sections, out receives the written section count.
     * @param fraction input fraction
     * @param index input index
     * @param order input order
     * @param sampleRate input sampleRate
     * @param sos caller-owned flat array; mutable buffers are copied back
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static int bandFilter(int fraction, int index, int order, double sampleRate, double[] sos) {
        if (sos.length % 6 != 0) throw new IllegalArgumentException("sos must contain complete rows of 6 values");
        return (Integer)Native.call("band_filter", "iiidvlp", 'l', fraction, index, order, sampleRate, sos, (long)sos.length / 6, null);
    }

    /** Butterworth band-pass SOS; sos_len counts six-coefficient sections, out receives the written section count.
     * @param fraction input fraction
     * @param index input index
     * @param order input order
     * @param sampleRate input sampleRate
     * @param sos caller-owned flat array; mutable buffers are copied back
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static int bandFilter(int fraction, int index, int order, float sampleRate, float[] sos) {
        if (sos.length % 6 != 0) throw new IllegalArgumentException("sos must contain complete rows of 6 values");
        return (Integer)Native.call("band_filter_f32", "iiifwlp", 'l', fraction, index, order, sampleRate, sos, (long)sos.length / 6, null);
    }

    /** Exponential mean squares; writes pressures_len slots, preserves later slots; time constant in seconds.
     * @param pressures caller-owned flat array; mutable buffers are copied back
     * @param sampleRate input sampleRate
     * @param timeConstant input timeConstant
     * @param out caller-owned flat array; mutable buffers are copied back
     * @return the output array
     * @throws AcousticsException if the C library rejects the call
     */
    public static double[] exponentialMeanSquares(double[] pressures, double sampleRate, double timeConstant, double[] out) {
        Native.call("exponential_mean_squares", "Dlddvl", '0', pressures, (long)pressures.length, sampleRate, timeConstant, out, (long)out.length);
        return out;
    }

    /** Exponential mean squares; writes pressures_len slots, preserves later slots; time constant in seconds.
     * @param pressures caller-owned flat array; mutable buffers are copied back
     * @param sampleRate input sampleRate
     * @param timeConstant input timeConstant
     * @param out caller-owned flat array; mutable buffers are copied back
     * @return the output array
     * @throws AcousticsException if the C library rejects the call
     */
    public static float[] exponentialMeanSquares(float[] pressures, float sampleRate, float timeConstant, float[] out) {
        Native.call("exponential_mean_squares_f32", "Flffwl", '0', pressures, (long)pressures.length, sampleRate, timeConstant, out, (long)out.length);
        return out;
    }

    /** Maximum time-weighted level in dB; sample rate in Hz and time constant in seconds.
     * @param pressures caller-owned flat array; mutable buffers are copied back
     * @param sampleRate input sampleRate
     * @param timeConstant input timeConstant
     * @param reference input reference
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double maxTimeWeightedLevel(double[] pressures, double sampleRate, double timeConstant, double reference) {
        return (Double)Native.call("max_time_weighted_level", "Dldddp", 'd', pressures, (long)pressures.length, sampleRate, timeConstant, reference, null);
    }

    /** Maximum time-weighted level in dB; sample rate in Hz and time constant in seconds.
     * @param pressures caller-owned flat array; mutable buffers are copied back
     * @param sampleRate input sampleRate
     * @param timeConstant input timeConstant
     * @param reference input reference
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float maxTimeWeightedLevel(float[] pressures, float sampleRate, float timeConstant, float reference) {
        return (Float)Native.call("max_time_weighted_level_f32", "Flfffp", 'f', pressures, (long)pressures.length, sampleRate, timeConstant, reference, null);
    }

    /** Peak pressure level in dB.
     * @param pressures caller-owned flat array; mutable buffers are copied back
     * @param reference input reference
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double peakLevel(double[] pressures, double reference) {
        return (Double)Native.call("peak_level", "Dldp", 'd', pressures, (long)pressures.length, reference, null);
    }

    /** Peak pressure level in dB.
     * @param pressures caller-owned flat array; mutable buffers are copied back
     * @param reference input reference
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float peakLevel(float[] pressures, float reference) {
        return (Float)Native.call("peak_level_f32", "Flfp", 'f', pressures, (long)pressures.length, reference, null);
    }

    /** Daily exposure in dB; durations share one time unit.
     * @param levels caller-owned flat array; mutable buffers are copied back
     * @param durations caller-owned flat array; mutable buffers are copied back
     * @param referenceDuration input referenceDuration
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double dailyExposureLevel(double[] levels, double[] durations, double referenceDuration) {
        return (Double)Native.call("daily_exposure_level", "DlDldp", 'd', levels, (long)levels.length, durations, (long)durations.length, referenceDuration, null);
    }

    /** Daily exposure in dB; durations share one time unit.
     * @param levels caller-owned flat array; mutable buffers are copied back
     * @param durations caller-owned flat array; mutable buffers are copied back
     * @param referenceDuration input referenceDuration
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float dailyExposureLevel(float[] levels, float[] durations, float referenceDuration) {
        return (Float)Native.call("daily_exposure_level_f32", "FlFlfp", 'f', levels, (long)levels.length, durations, (long)durations.length, referenceDuration, null);
    }

    /** Noise dose in percent; durations share one time unit.
     * @param levels caller-owned flat array; mutable buffers are copied back
     * @param durations caller-owned flat array; mutable buffers are copied back
     * @param criterionLevel input criterionLevel
     * @param criterionDuration input criterionDuration
     * @param exchangeRate input exchangeRate
     * @param threshold input threshold
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double noiseDose(double[] levels, double[] durations, double criterionLevel, double criterionDuration, double exchangeRate, double threshold) {
        return (Double)Native.call("noise_dose", "DlDlddddp", 'd', levels, (long)levels.length, durations, (long)durations.length, criterionLevel, criterionDuration, exchangeRate, threshold, null);
    }

    /** Noise dose in percent; durations share one time unit.
     * @param levels caller-owned flat array; mutable buffers are copied back
     * @param durations caller-owned flat array; mutable buffers are copied back
     * @param criterionLevel input criterionLevel
     * @param criterionDuration input criterionDuration
     * @param exchangeRate input exchangeRate
     * @param threshold input threshold
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float noiseDose(float[] levels, float[] durations, float criterionLevel, float criterionDuration, float exchangeRate, float threshold) {
        return (Float)Native.call("noise_dose_f32", "FlFlffffp", 'f', levels, (long)levels.length, durations, (long)durations.length, criterionLevel, criterionDuration, exchangeRate, threshold, null);
    }

    /** Allowed duration.
     * @param level input level
     * @param criterionLevel input criterionLevel
     * @param criterionDuration input criterionDuration
     * @param exchangeRate input exchangeRate
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double allowedDuration(double level, double criterionLevel, double criterionDuration, double exchangeRate) {
        return (Double)Native.call("allowed_duration", "ddddp", 'd', level, criterionLevel, criterionDuration, exchangeRate, null);
    }

    /** Allowed duration.
     * @param level input level
     * @param criterionLevel input criterionLevel
     * @param criterionDuration input criterionDuration
     * @param exchangeRate input exchangeRate
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float allowedDuration(float level, float criterionLevel, float criterionDuration, float exchangeRate) {
        return (Float)Native.call("allowed_duration_f32", "ffffp", 'f', level, criterionLevel, criterionDuration, exchangeRate, null);
    }

    /** Dose to twa.
     * @param dose input dose
     * @param criterionLevel input criterionLevel
     * @param exchangeRate input exchangeRate
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double doseToTwa(double dose, double criterionLevel, double exchangeRate) {
        return (Double)Native.call("dose_to_twa", "dddp", 'd', dose, criterionLevel, exchangeRate, null);
    }

    /** Dose to twa.
     * @param dose input dose
     * @param criterionLevel input criterionLevel
     * @param exchangeRate input exchangeRate
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float doseToTwa(float dose, float criterionLevel, float exchangeRate) {
        return (Float)Native.call("dose_to_twa_f32", "fffp", 'f', dose, criterionLevel, exchangeRate, null);
    }

    /** Sabine absorption area in square metres.
     * @param volume input volume
     * @param reverberationTime input reverberationTime
     * @param speed input speed
     * @param attenuation input attenuation
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double sabineAbsorptionArea(double volume, double reverberationTime, double speed, double attenuation) {
        return (Double)Native.call("sabine_absorption_area", "ddddp", 'd', volume, reverberationTime, speed, attenuation, null);
    }

    /** Sabine absorption area in square metres.
     * @param volume input volume
     * @param reverberationTime input reverberationTime
     * @param speed input speed
     * @param attenuation input attenuation
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float sabineAbsorptionArea(float volume, float reverberationTime, float speed, float attenuation) {
        return (Float)Native.call("sabine_absorption_area_f32", "ffffp", 'f', volume, reverberationTime, speed, attenuation, null);
    }

    /** Eyring mean absorption coefficient, dimensionless.
     * @param volume input volume
     * @param surfaceArea input surfaceArea
     * @param reverberationTime input reverberationTime
     * @param speed input speed
     * @param attenuation input attenuation
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double eyringMeanCoefficient(double volume, double surfaceArea, double reverberationTime, double speed, double attenuation) {
        return (Double)Native.call("eyring_mean_coefficient", "dddddp", 'd', volume, surfaceArea, reverberationTime, speed, attenuation, null);
    }

    /** Eyring mean absorption coefficient, dimensionless.
     * @param volume input volume
     * @param surfaceArea input surfaceArea
     * @param reverberationTime input reverberationTime
     * @param speed input speed
     * @param attenuation input attenuation
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float eyringMeanCoefficient(float volume, float surfaceArea, float reverberationTime, float speed, float attenuation) {
        return (Float)Native.call("eyring_mean_coefficient_f32", "fffffp", 'f', volume, surfaceArea, reverberationTime, speed, attenuation, null);
    }

    /** Room constant in square metres.
     * @param absorptionArea input absorptionArea
     * @param meanCoefficient input meanCoefficient
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double roomConstant(double absorptionArea, double meanCoefficient) {
        return (Double)Native.call("room_constant", "ddp", 'd', absorptionArea, meanCoefficient, null);
    }

    /** Room constant in square metres.
     * @param absorptionArea input absorptionArea
     * @param meanCoefficient input meanCoefficient
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float roomConstant(float absorptionArea, float meanCoefficient) {
        return (Float)Native.call("room_constant_f32", "ffp", 'f', absorptionArea, meanCoefficient, null);
    }

    /** Critical distance in metres.
     * @param directivity input directivity
     * @param roomConstant input roomConstant
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double criticalDistance(double directivity, double roomConstant) {
        return (Double)Native.call("critical_distance", "ddp", 'd', directivity, roomConstant, null);
    }

    /** Critical distance in metres.
     * @param directivity input directivity
     * @param roomConstant input roomConstant
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float criticalDistance(float directivity, float roomConstant) {
        return (Float)Native.call("critical_distance_f32", "ffp", 'f', directivity, roomConstant, null);
    }

    /** Direct and reverberant sound level in dB.
     * @param powerLevel input powerLevel
     * @param directivity input directivity
     * @param distance input distance
     * @param roomConstant input roomConstant
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double directReverberantLevel(double powerLevel, double directivity, double distance, double roomConstant) {
        return (Double)Native.call("direct_reverberant_level", "ddddp", 'd', powerLevel, directivity, distance, roomConstant, null);
    }

    /** Direct and reverberant sound level in dB.
     * @param powerLevel input powerLevel
     * @param directivity input directivity
     * @param distance input distance
     * @param roomConstant input roomConstant
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float directReverberantLevel(float powerLevel, float directivity, float distance, float roomConstant) {
        return (Float)Native.call("direct_reverberant_level_f32", "ffffp", 'f', powerLevel, directivity, distance, roomConstant, null);
    }

    /** Schroeder frequency in Hz.
     * @param reverberationTime input reverberationTime
     * @param volume input volume
     * @param speed input speed
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double schroederFrequency(double reverberationTime, double volume, double speed) {
        return (Double)Native.call("schroeder_frequency", "dddp", 'd', reverberationTime, volume, speed, null);
    }

    /** Schroeder frequency in Hz.
     * @param reverberationTime input reverberationTime
     * @param volume input volume
     * @param speed input speed
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float schroederFrequency(float reverberationTime, float volume, float speed) {
        return (Float)Native.call("schroeder_frequency_f32", "fffp", 'f', reverberationTime, volume, speed, null);
    }

    /** Rectangular mode frequency in Hz; lengths in metres and orders each require exactly three elements.
     * @param lengths caller-owned flat array; mutable buffers are copied back
     * @param orders caller-owned flat array; mutable buffers are copied back
     * @param speed input speed
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double rectangularModeFrequency(double[] lengths, int[] orders, double speed) {
        return (Double)Native.call("rectangular_mode_frequency", "DlIldp", 'd', lengths, (long)lengths.length, orders, (long)orders.length, speed, null);
    }

    /** Rectangular mode frequency in Hz; lengths in metres and orders each require exactly three elements.
     * @param lengths caller-owned flat array; mutable buffers are copied back
     * @param orders caller-owned flat array; mutable buffers are copied back
     * @param speed input speed
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float rectangularModeFrequency(float[] lengths, int[] orders, float speed) {
        return (Float)Native.call("rectangular_mode_frequency_f32", "FlIlfp", 'f', lengths, (long)lengths.length, orders, (long)orders.length, speed, null);
    }

    /** Cumulative room mode count, dimensionless.
     * @param volume input volume
     * @param area input area
     * @param edgeLength input edgeLength
     * @param frequency input frequency
     * @param speed input speed
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double modeCount(double volume, double area, double edgeLength, double frequency, double speed) {
        return (Double)Native.call("mode_count", "dddddp", 'd', volume, area, edgeLength, frequency, speed, null);
    }

    /** Cumulative room mode count, dimensionless.
     * @param volume input volume
     * @param area input area
     * @param edgeLength input edgeLength
     * @param frequency input frequency
     * @param speed input speed
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float modeCount(float volume, float area, float edgeLength, float frequency, float speed) {
        return (Float)Native.call("mode_count_f32", "fffffp", 'f', volume, area, edgeLength, frequency, speed, null);
    }

    /** Modal density; SI units.
     * @param volume input volume
     * @param area input area
     * @param edgeLength input edgeLength
     * @param frequency input frequency
     * @param speed input speed
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double modalDensity(double volume, double area, double edgeLength, double frequency, double speed) {
        return (Double)Native.call("modal_density", "dddddp", 'd', volume, area, edgeLength, frequency, speed, null);
    }

    /** Modal density; SI units.
     * @param volume input volume
     * @param area input area
     * @param edgeLength input edgeLength
     * @param frequency input frequency
     * @param speed input speed
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float modalDensity(float volume, float area, float edgeLength, float frequency, float speed) {
        return (Float)Native.call("modal_density_f32", "fffffp", 'f', volume, area, edgeLength, frequency, speed, null);
    }

    /** Mean free path; SI units.
     * @param volume input volume
     * @param area input area
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double meanFreePath(double volume, double area) {
        return (Double)Native.call("mean_free_path", "ddp", 'd', volume, area, null);
    }

    /** Mean free path; SI units.
     * @param volume input volume
     * @param area input area
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float meanFreePath(float volume, float area) {
        return (Float)Native.call("mean_free_path_f32", "ffp", 'f', volume, area, null);
    }

    /** Fitzroy time in seconds; areas and coefficients each require exactly three elements.
     * @param volume input volume
     * @param areas caller-owned flat array; mutable buffers are copied back
     * @param coefficients caller-owned flat array; mutable buffers are copied back
     * @param speed input speed
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double fitzroyReverberationTime(double volume, double[] areas, double[] coefficients, double speed) {
        return (Double)Native.call("fitzroy_reverberation_time", "dDlDldp", 'd', volume, areas, (long)areas.length, coefficients, (long)coefficients.length, speed, null);
    }

    /** Fitzroy time in seconds; areas and coefficients each require exactly three elements.
     * @param volume input volume
     * @param areas caller-owned flat array; mutable buffers are copied back
     * @param coefficients caller-owned flat array; mutable buffers are copied back
     * @param speed input speed
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float fitzroyReverberationTime(float volume, float[] areas, float[] coefficients, float speed) {
        return (Float)Native.call("fitzroy_reverberation_time_f32", "fFlFlfp", 'f', volume, areas, (long)areas.length, coefficients, (long)coefficients.length, speed, null);
    }

    /** Weighting SOS; sos_len counts six-scalar rows; out receives the written row count.
     * @param weighting input weighting
     * @param sampleRate input sampleRate
     * @param sos caller-owned flat array; mutable buffers are copied back
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static int weightingFilter(int weighting, double sampleRate, double[] sos) {
        if (sos.length % 6 != 0) throw new IllegalArgumentException("sos must contain complete rows of 6 values");
        return (Integer)Native.call("weighting_filter", "idvlp", 'l', weighting, sampleRate, sos, (long)sos.length / 6, null);
    }

    /** Weighting SOS; sos_len counts six-scalar rows; out receives the written row count.
     * @param weighting input weighting
     * @param sampleRate input sampleRate
     * @param sos caller-owned flat array; mutable buffers are copied back
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static int weightingFilter(int weighting, float sampleRate, float[] sos) {
        if (sos.length % 6 != 0) throw new IllegalArgumentException("sos must contain complete rows of 6 values");
        return (Integer)Native.call("weighting_filter_f32", "ifwlp", 'l', weighting, sampleRate, sos, (long)sos.length / 6, null);
    }

    /** SOS response in dB; sos_len counts six-scalar rows.
     * @param sos caller-owned flat array; mutable buffers are copied back
     * @param frequency input frequency
     * @param sampleRate input sampleRate
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double sosResponseDb(double[] sos, double frequency, double sampleRate) {
        if (sos.length % 6 != 0) throw new IllegalArgumentException("sos must contain complete rows of 6 values");
        return (Double)Native.call("sos_response_db", "Dlddp", 'd', sos, (long)sos.length / 6, frequency, sampleRate, null);
    }

    /** SOS response in dB; sos_len counts six-scalar rows.
     * @param sos caller-owned flat array; mutable buffers are copied back
     * @param frequency input frequency
     * @param sampleRate input sampleRate
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float sosResponseDb(float[] sos, float frequency, float sampleRate) {
        if (sos.length % 6 != 0) throw new IllegalArgumentException("sos must contain complete rows of 6 values");
        return (Float)Native.call("sos_response_db_f32", "Flffp", 'f', sos, (long)sos.length / 6, frequency, sampleRate, null);
    }

    /** SOS filter; sos_len and state_len count rows of six and two scalars; writes input_len output slots and updates state.
     * @param sos caller-owned flat array; mutable buffers are copied back
     * @param state caller-owned flat array; mutable buffers are copied back
     * @param input caller-owned flat array; mutable buffers are copied back
     * @param out caller-owned flat array; mutable buffers are copied back
     * @return the output array
     * @throws AcousticsException if the C library rejects the call
     */
    public static double[] sosFilter(double[] sos, double[] state, double[] input, double[] out) {
        if (sos.length % 6 != 0 || state.length % 2 != 0) throw new IllegalArgumentException("sos/state must contain complete rows");
        Native.call("sos_filter", "DlvlDlvl", '0', sos, (long)sos.length / 6, state, (long)state.length / 2, input, (long)input.length, out, (long)out.length);
        return out;
    }

    /** SOS filter; sos_len and state_len count rows of six and two scalars; writes input_len output slots and updates state.
     * @param sos caller-owned flat array; mutable buffers are copied back
     * @param state caller-owned flat array; mutable buffers are copied back
     * @param input caller-owned flat array; mutable buffers are copied back
     * @param out caller-owned flat array; mutable buffers are copied back
     * @return the output array
     * @throws AcousticsException if the C library rejects the call
     */
    public static float[] sosFilter(float[] sos, float[] state, float[] input, float[] out) {
        if (sos.length % 6 != 0 || state.length % 2 != 0) throw new IllegalArgumentException("sos/state must contain complete rows");
        Native.call("sos_filter_f32", "FlwlFlwl", '0', sos, (long)sos.length / 6, state, (long)state.length / 2, input, (long)input.length, out, (long)out.length);
        return out;
    }

    /** Weighted band levels in dB; writes band_levels_len slots.
     * @param weighting input weighting
     * @param fraction input fraction
     * @param firstIndex input firstIndex
     * @param bandLevels caller-owned flat array; mutable buffers are copied back
     * @param out caller-owned flat array; mutable buffers are copied back
     * @return the output array
     * @throws AcousticsException if the C library rejects the call
     */
    public static double[] weightedBandLevels(int weighting, int fraction, int firstIndex, double[] bandLevels, double[] out) {
        Native.call("weighted_band_levels", "iiiDlvl", '0', weighting, fraction, firstIndex, bandLevels, (long)bandLevels.length, out, (long)out.length);
        return out;
    }

    /** Weighted band levels in dB; writes band_levels_len slots.
     * @param weighting input weighting
     * @param fraction input fraction
     * @param firstIndex input firstIndex
     * @param bandLevels caller-owned flat array; mutable buffers are copied back
     * @param out caller-owned flat array; mutable buffers are copied back
     * @return the output array
     * @throws AcousticsException if the C library rejects the call
     */
    public static float[] weightedBandLevels(int weighting, int fraction, int firstIndex, float[] bandLevels, float[] out) {
        Native.call("weighted_band_levels_f32", "iiiFlwl", '0', weighting, fraction, firstIndex, bandLevels, (long)bandLevels.length, out, (long)out.length);
        return out;
    }

    /** Weighted total level in dB.
     * @param weighting input weighting
     * @param fraction input fraction
     * @param firstIndex input firstIndex
     * @param bandLevels caller-owned flat array; mutable buffers are copied back
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double weightedTotalLevel(int weighting, int fraction, int firstIndex, double[] bandLevels) {
        return (Double)Native.call("weighted_total_level", "iiiDlp", 'd', weighting, fraction, firstIndex, bandLevels, (long)bandLevels.length, null);
    }

    /** Weighted total level in dB.
     * @param weighting input weighting
     * @param fraction input fraction
     * @param firstIndex input firstIndex
     * @param bandLevels caller-owned flat array; mutable buffers are copied back
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float weightedTotalLevel(int weighting, int fraction, int firstIndex, float[] bandLevels) {
        return (Float)Native.call("weighted_total_level_f32", "iiiFlp", 'f', weighting, fraction, firstIndex, bandLevels, (long)bandLevels.length, null);
    }

    /** Highest octave-fraction band index that the sample rate can give.
     * @param fraction input fraction
     * @param sampleRate input sampleRate
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static int highestBandIndex(int fraction, double sampleRate) {
        return (Integer)Native.call("highest_band_index", "idp", 'i', fraction, sampleRate, null);
    }

    /** Highest octave-fraction band index that the sample rate can give.
     * @param fraction input fraction
     * @param sampleRate input sampleRate
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static int highestBandIndex(int fraction, float sampleRate) {
        return (Integer)Native.call("highest_band_index_f32", "ifp", 'i', fraction, sampleRate, null);
    }

    /** Calibration factor from samples to pascal, from the known RMS in pascal.
     * @param samples input array
     * @param knownRms input knownRms
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double calibrationFactor(double[] samples, double knownRms) {
        return (Double)Native.call("calibration_factor", "Dldp", 'd', samples, (long)samples.length, knownRms, null);
    }

    /** Calibration factor from samples to pascal, from the known RMS in pascal.
     * @param samples input array
     * @param knownRms input knownRms
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float calibrationFactor(float[] samples, float knownRms) {
        return (Float)Native.call("calibration_factor_f32", "Flfp", 'f', samples, (long)samples.length, knownRms, null);
    }

    /** Calibration factor uncertainty in dB, first order.
     * @param calibration input calibration
     * @param calibrationU input calibrationU
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double calibrationLevelU(double calibration, double calibrationU) {
        return (Double)Native.call("calibration_level_u", "ddp", 'd', calibration, calibrationU, null);
    }

    /** Calibration factor uncertainty in dB, first order.
     * @param calibration input calibration
     * @param calibrationU input calibrationU
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float calibrationLevelU(float calibration, float calibrationU) {
        return (Float)Native.call("calibration_level_u_f32", "ffp", 'f', calibration, calibrationU, null);
    }

    /** Band-bank filter design; `sos_len` counts six-scalar rows; out receives the written row count.
     * @param fraction input fraction
     * @param firstIndex input firstIndex
     * @param order input order
     * @param sampleRate input sampleRate
     * @param sos caller-owned array; mutable buffers are copied back
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static int bandBankDesign(int fraction, int firstIndex, int order, double sampleRate, double[] sos) {
        if (sos.length % 6 != 0) throw new IllegalArgumentException("sos must contain complete rows of 6 values");
        return (Integer)Native.call("band_bank_design", "iiidvlp", 'l', fraction, firstIndex, order, sampleRate, sos, (long)sos.length / 6, null);
    }

    /** Band-bank filter design; `sos_len` counts six-scalar rows; out receives the written row count.
     * @param fraction input fraction
     * @param firstIndex input firstIndex
     * @param order input order
     * @param sampleRate input sampleRate
     * @param sos caller-owned array; mutable buffers are copied back
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static int bandBankDesign(int fraction, int firstIndex, int order, float sampleRate, float[] sos) {
        if (sos.length % 6 != 0) throw new IllegalArgumentException("sos must contain complete rows of 6 values");
        return (Integer)Native.call("band_bank_design_f32", "iiifwlp", 'l', fraction, firstIndex, order, sampleRate, sos, (long)sos.length / 6, null);
    }

    /** Add the band energies of a part of a recording; `sos_len` and `state_len` count rows of six and two scalars; `energy_len` counts bands.
     * @param order input order
     * @param sos input array
     * @param state caller-owned array; mutable buffers are copied back
     * @param samples input array
     * @param calibration input calibration
     * @param energy caller-owned array; mutable buffers are copied back
     * @throws AcousticsException if the C library rejects the call
     */
    public static void bandBankAccumulate(int order, double[] sos, double[] state, double[] samples, double calibration, double[] energy) {
        if (sos.length % 6 != 0) throw new IllegalArgumentException("sos must contain complete rows of 6 values");
        if (state.length % 2 != 0) throw new IllegalArgumentException("state must contain complete rows of 2 values");
        Native.call("band_bank_accumulate", "iDlvlDldvl", '0', order, sos, (long)sos.length / 6, state, (long)state.length / 2, samples, (long)samples.length, calibration, energy, (long)energy.length);
    }

    /** Add the band energies of a part of a recording; `sos_len` and `state_len` count rows of six and two scalars; `energy_len` counts bands.
     * @param order input order
     * @param sos input array
     * @param state caller-owned array; mutable buffers are copied back
     * @param samples input array
     * @param calibration input calibration
     * @param energy caller-owned array; mutable buffers are copied back
     * @throws AcousticsException if the C library rejects the call
     */
    public static void bandBankAccumulate(int order, float[] sos, float[] state, float[] samples, float calibration, float[] energy) {
        if (sos.length % 6 != 0) throw new IllegalArgumentException("sos must contain complete rows of 6 values");
        if (state.length % 2 != 0) throw new IllegalArgumentException("state must contain complete rows of 2 values");
        Native.call("band_bank_accumulate_f32", "iFlwlFlfwl", '0', order, sos, (long)sos.length / 6, state, (long)state.length / 2, samples, (long)samples.length, calibration, energy, (long)energy.length);
    }

    /** Band levels in dB from summed energies; `count` is the sample count; writes the bands of `out_len`.
     * @param energy input array
     * @param count input count
     * @param reference input reference
     * @param out caller-owned output array; filled by the call
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double[] bandBankLevels(double[] energy, int count, double reference, double[] out) {
        Native.call("band_bank_levels", "Dlldvl", '0', energy, (long)energy.length, (long)count, reference, out, (long)out.length);
        return out;
    }

    /** Band levels in dB from summed energies; `count` is the sample count; writes the bands of `out_len`.
     * @param energy input array
     * @param count input count
     * @param reference input reference
     * @param out caller-owned output array; filled by the call
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float[] bandBankLevels(float[] energy, int count, float reference, float[] out) {
        Native.call("band_bank_levels_f32", "Fllfwl", '0', energy, (long)energy.length, (long)count, reference, out, (long)out.length);
        return out;
    }

    /** Octave-band levels of a recording in dB; `sos_len` and `state_len` count rows; `out_len` counts bands.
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
    public static double[] recordingBandLevels(int fraction, int firstIndex, int order, double[] samples, double sampleRate, double calibration, double reference, double[] sos, double[] state, double[] out) {
        if (sos.length % 6 != 0) throw new IllegalArgumentException("sos must contain complete rows of 6 values");
        if (state.length % 2 != 0) throw new IllegalArgumentException("state must contain complete rows of 2 values");
        Native.call("recording_band_levels", "iiiDldddvlvlvl", '0', fraction, firstIndex, order, samples, (long)samples.length, sampleRate, calibration, reference, sos, (long)sos.length / 6, state, (long)state.length / 2, out, (long)out.length);
        return out;
    }

    /** Octave-band levels of a recording in dB; `sos_len` and `state_len` count rows; `out_len` counts bands.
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
    public static float[] recordingBandLevels(int fraction, int firstIndex, int order, float[] samples, float sampleRate, float calibration, float reference, float[] sos, float[] state, float[] out) {
        if (sos.length % 6 != 0) throw new IllegalArgumentException("sos must contain complete rows of 6 values");
        if (state.length % 2 != 0) throw new IllegalArgumentException("state must contain complete rows of 2 values");
        Native.call("recording_band_levels_f32", "iiiFlfffwlwlwl", '0', fraction, firstIndex, order, samples, (long)samples.length, sampleRate, calibration, reference, sos, (long)sos.length / 6, state, (long)state.length / 2, out, (long)out.length);
        return out;
    }

    /** Add the weighted energy of a part of a recording; rows as in the SOS filter.
     * @param sos input array
     * @param state caller-owned array; mutable buffers are copied back
     * @param samples input array
     * @param calibration input calibration
     * @param energy caller-owned array; mutable buffers are copied back
     * @throws AcousticsException if the C library rejects the call
     */
    public static void weightedEnergyAccumulate(double[] sos, double[] state, double[] samples, double calibration, double[] energy) {
        if (sos.length % 6 != 0) throw new IllegalArgumentException("sos must contain complete rows of 6 values");
        if (state.length % 2 != 0) throw new IllegalArgumentException("state must contain complete rows of 2 values");
        Native.call("weighted_energy_accumulate", "DlvlDldv", '0', sos, (long)sos.length / 6, state, (long)state.length / 2, samples, (long)samples.length, calibration, energy);
    }

    /** Add the weighted energy of a part of a recording; rows as in the SOS filter.
     * @param sos input array
     * @param state caller-owned array; mutable buffers are copied back
     * @param samples input array
     * @param calibration input calibration
     * @param energy caller-owned array; mutable buffers are copied back
     * @throws AcousticsException if the C library rejects the call
     */
    public static void weightedEnergyAccumulate(float[] sos, float[] state, float[] samples, float calibration, float[] energy) {
        if (sos.length % 6 != 0) throw new IllegalArgumentException("sos must contain complete rows of 6 values");
        if (state.length % 2 != 0) throw new IllegalArgumentException("state must contain complete rows of 2 values");
        Native.call("weighted_energy_accumulate_f32", "FlwlFlfw", '0', sos, (long)sos.length / 6, state, (long)state.length / 2, samples, (long)samples.length, calibration, energy);
    }

    /** Weighted total level of a recording in dB.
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
    public static double recordingTotalLevel(int weighting, double[] samples, double sampleRate, double calibration, double reference, double[] sos, double[] state) {
        if (sos.length % 6 != 0) throw new IllegalArgumentException("sos must contain complete rows of 6 values");
        if (state.length % 2 != 0) throw new IllegalArgumentException("state must contain complete rows of 2 values");
        return (Double)Native.call("recording_total_level", "iDldddvlvlp", 'd', weighting, samples, (long)samples.length, sampleRate, calibration, reference, sos, (long)sos.length / 6, state, (long)state.length / 2, null);
    }

    /** Weighted total level of a recording in dB.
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
    public static float recordingTotalLevel(int weighting, float[] samples, float sampleRate, float calibration, float reference, float[] sos, float[] state) {
        if (sos.length % 6 != 0) throw new IllegalArgumentException("sos must contain complete rows of 6 values");
        if (state.length % 2 != 0) throw new IllegalArgumentException("state must contain complete rows of 2 values");
        return (Float)Native.call("recording_total_level_f32", "iFlfffwlwlp", 'f', weighting, samples, (long)samples.length, sampleRate, calibration, reference, sos, (long)sos.length / 6, state, (long)state.length / 2, null);
    }

    /** Time-weighted level series of a recording in dB; writes `out_len` slots.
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
    public static double[] recordingLevelSeries(int weighting, double[] samples, double sampleRate, double calibration, double reference, double timeConstant, double[] sos, double[] state, double[] out) {
        if (sos.length % 6 != 0) throw new IllegalArgumentException("sos must contain complete rows of 6 values");
        if (state.length % 2 != 0) throw new IllegalArgumentException("state must contain complete rows of 2 values");
        Native.call("recording_level_series", "iDlddddvlvlvl", '0', weighting, samples, (long)samples.length, sampleRate, calibration, reference, timeConstant, sos, (long)sos.length / 6, state, (long)state.length / 2, out, (long)out.length);
        return out;
    }

    /** Time-weighted level series of a recording in dB; writes `out_len` slots.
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
    public static float[] recordingLevelSeries(int weighting, float[] samples, float sampleRate, float calibration, float reference, float timeConstant, float[] sos, float[] state, float[] out) {
        if (sos.length % 6 != 0) throw new IllegalArgumentException("sos must contain complete rows of 6 values");
        if (state.length % 2 != 0) throw new IllegalArgumentException("state must contain complete rows of 2 values");
        Native.call("recording_level_series_f32", "iFlffffwlwlwl", '0', weighting, samples, (long)samples.length, sampleRate, calibration, reference, timeConstant, sos, (long)sos.length / 6, state, (long)state.length / 2, out, (long)out.length);
        return out;
    }

    /** Channel weights of a layout; out receives the written count.
     * @param layout input layout
     * @param weights caller-owned array; mutable buffers are copied back
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static int channelWeights(int layout, double[] weights) {
        return (Integer)Native.call("channel_weights", "ivlp", 'l', layout, weights, (long)weights.length, null);
    }

    /** Channel weights of a layout; out receives the written count.
     * @param layout input layout
     * @param weights caller-owned array; mutable buffers are copied back
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static int channelWeights(int layout, float[] weights) {
        return (Integer)Native.call("channel_weights_f32", "iwlp", 'l', layout, weights, (long)weights.length, null);
    }

    /** K-weighting filter rows, twelve scalars: two rows of six; `out_len` must be at least twelve.
     * @param sampleRate input sampleRate
     * @param out caller-owned output array; filled by the call
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double[] kWeightingDesign(double sampleRate, double[] out) {
        Native.call("k_weighting_design", "dvl", '0', sampleRate, out, (long)out.length);
        return out;
    }

    /** K-weighting filter rows, twelve scalars: two rows of six; `out_len` must be at least twelve.
     * @param sampleRate input sampleRate
     * @param out caller-owned output array; filled by the call
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float[] kWeightingDesign(float sampleRate, float[] out) {
        Native.call("k_weighting_design_f32", "fwl", '0', sampleRate, out, (long)out.length);
        return out;
    }

    /** Samples in one 100 ms segment.
     * @param sampleRate input sampleRate
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static int segmentLength(double sampleRate) {
        return (Integer)Native.call("segment_length", "dp", 'l', sampleRate, null);
    }

    /** Samples in one 100 ms segment.
     * @param sampleRate input sampleRate
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static int segmentLength(float sampleRate) {
        return (Integer)Native.call("segment_length_f32", "fp", 'l', sampleRate, null);
    }

    /** Segment powers of planar channels (channel c at samples[c * frames..]); `state_len` counts channels of four scalars; `written` receives the segment count.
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
    public static int segmentPowers(double[] samples, int frames, int channelCount, double[] weights, double sampleRate, double[] state, double[] out) {
        if (state.length % 2 != 0) throw new IllegalArgumentException("state must contain complete rows of 2 values");
        return (Integer)Native.call("segment_powers", "DlllDldvlvlp", 'l', samples, (long)samples.length, (long)frames, (long)channelCount, weights, (long)weights.length, sampleRate, state, (long)state.length / 2, out, (long)out.length, null);
    }

    /** Segment powers of planar channels (channel c at samples[c * frames..]); `state_len` counts channels of four scalars; `written` receives the segment count.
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
    public static int segmentPowers(float[] samples, int frames, int channelCount, float[] weights, float sampleRate, float[] state, float[] out) {
        if (state.length % 2 != 0) throw new IllegalArgumentException("state must contain complete rows of 2 values");
        return (Integer)Native.call("segment_powers_f32", "FlllFlfwlwlp", 'l', samples, (long)samples.length, (long)frames, (long)channelCount, weights, (long)weights.length, sampleRate, state, (long)state.length / 2, out, (long)out.length, null);
    }

    /** Loudness in LUFS from a weighted power.
     * @param power input power
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double loudnessFromPower(double power) {
        return (Double)Native.call("loudness_from_power", "dp", 'd', power, null);
    }

    /** Loudness in LUFS from a weighted power.
     * @param power input power
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float loudnessFromPower(float power) {
        return (Float)Native.call("loudness_from_power_f32", "fp", 'f', power, null);
    }

    /** Loudness uncertainty in LU from a power and its uncertainty.
     * @param power input power
     * @param powerU input powerU
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double loudnessFromPowerU(double power, double powerU) {
        return (Double)Native.call("loudness_from_power_u", "ddp", 'd', power, powerU, null);
    }

    /** Loudness uncertainty in LU from a power and its uncertainty.
     * @param power input power
     * @param powerU input powerU
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float loudnessFromPowerU(float power, float powerU) {
        return (Float)Native.call("loudness_from_power_u_f32", "ffp", 'f', power, powerU, null);
    }

    /** Loudness of sliding windows of segments in LUFS; `written` receives the count.
     * @param segments input array
     * @param window input window
     * @param out caller-owned output array; filled by the call
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static int windowedLoudness(double[] segments, int window, double[] out) {
        return (Integer)Native.call("windowed_loudness", "Dllvlp", 'l', segments, (long)segments.length, (long)window, out, (long)out.length, null);
    }

    /** Loudness of sliding windows of segments in LUFS; `written` receives the count.
     * @param segments input array
     * @param window input window
     * @param out caller-owned output array; filled by the call
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static int windowedLoudness(float[] segments, int window, float[] out) {
        return (Integer)Native.call("windowed_loudness_f32", "Fllwlp", 'l', segments, (long)segments.length, (long)window, out, (long)out.length, null);
    }

    /** Momentary loudness series in LUFS; `written` receives the count.
     * @param segments input array
     * @param out caller-owned output array; filled by the call
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static int momentaryLoudnessSeries(double[] segments, double[] out) {
        return (Integer)Native.call("momentary_loudness_series", "Dlvlp", 'l', segments, (long)segments.length, out, (long)out.length, null);
    }

    /** Momentary loudness series in LUFS; `written` receives the count.
     * @param segments input array
     * @param out caller-owned output array; filled by the call
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static int momentaryLoudnessSeries(float[] segments, float[] out) {
        return (Integer)Native.call("momentary_loudness_series_f32", "Flwlp", 'l', segments, (long)segments.length, out, (long)out.length, null);
    }

    /** Short-term loudness series in LUFS; `written` receives the count.
     * @param segments input array
     * @param out caller-owned output array; filled by the call
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static int shortTermLoudnessSeries(double[] segments, double[] out) {
        return (Integer)Native.call("short_term_loudness_series", "Dlvlp", 'l', segments, (long)segments.length, out, (long)out.length, null);
    }

    /** Short-term loudness series in LUFS; `written` receives the count.
     * @param segments input array
     * @param out caller-owned output array; filled by the call
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static int shortTermLoudnessSeries(float[] segments, float[] out) {
        return (Integer)Native.call("short_term_loudness_series_f32", "Flwlp", 'l', segments, (long)segments.length, out, (long)out.length, null);
    }

    /** Gated integrated loudness in LUFS.
     * @param segments input array
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double integratedLoudness(double[] segments) {
        return (Double)Native.call("integrated_loudness", "Dlp", 'd', segments, (long)segments.length, null);
    }

    /** Gated integrated loudness in LUFS.
     * @param segments input array
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float integratedLoudness(float[] segments) {
        return (Float)Native.call("integrated_loudness_f32", "Flp", 'f', segments, (long)segments.length, null);
    }

    /** Programme loudness in LUFS of planar channels; `segments_len` slots of work memory.
     * @param layout input layout
     * @param samples input array
     * @param frames input frames
     * @param sampleRate input sampleRate
     * @param segments caller-owned array; mutable buffers are copied back
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static double programmeLoudness(int layout, double[] samples, int frames, double sampleRate, double[] segments) {
        return (Double)Native.call("programme_loudness", "iDlldvlp", 'd', layout, samples, (long)samples.length, (long)frames, sampleRate, segments, (long)segments.length, null);
    }

    /** Programme loudness in LUFS of planar channels; `segments_len` slots of work memory.
     * @param layout input layout
     * @param samples input array
     * @param frames input frames
     * @param sampleRate input sampleRate
     * @param segments caller-owned array; mutable buffers are copied back
     * @return the computed result
     * @throws AcousticsException if the C library rejects the call
     */
    public static float programmeLoudness(int layout, float[] samples, int frames, float sampleRate, float[] segments) {
        return (Float)Native.call("programme_loudness_f32", "iFllfwlp", 'f', layout, samples, (long)samples.length, (long)frames, sampleRate, segments, (long)segments.length, null);
    }

    // BEGIN GENERATED MEASURED OVERLOADS: python3 -I tools/gen_java_propagate.py

    private record Entry(String function, boolean weighting, String[] inputs) {}

    private static final Map<String, Entry> PROPAGATE = Map.ofEntries(
        Map.entry("airDensity", new Entry("air_density", false, new String[] {"temperature", "pressure"})),
        Map.entry("characteristicImpedanceAir", new Entry("characteristic_impedance_air", false, new String[] {"temperature", "pressure"})),
        Map.entry("heatCapacityRatioHumidAir", new Entry("heat_capacity_ratio_humid_air", false, new String[] {"vapourFraction"})),
        Map.entry("humidAirDensity", new Entry("humid_air_density", false, new String[] {"temperature", "pressure", "vapourFraction"})),
        Map.entry("molarMassHumidAir", new Entry("molar_mass_humid_air", false, new String[] {"vapourFraction"})),
        Map.entry("speedOfSoundAir", new Entry("speed_of_sound_air", false, new String[] {"temperature"})),
        Map.entry("speedOfSoundHumidAir", new Entry("speed_of_sound_humid_air", false, new String[] {"temperature", "vapourFraction"})),
        Map.entry("wavelength", new Entry("wavelength", false, new String[] {"speed", "frequency"})),
        Map.entry("amplitudeRatioFromDb", new Entry("amplitude_ratio_from_db", false, new String[] {"level"})),
        Map.entry("dbDifference", new Entry("db_difference", false, new String[] {"total", "background"})),
        Map.entry("dbFromAmplitudeRatio", new Entry("db_from_amplitude_ratio", false, new String[] {"ratio"})),
        Map.entry("dbFromPowerRatio", new Entry("db_from_power_ratio", false, new String[] {"ratio"})),
        Map.entry("powerRatioFromDb", new Entry("power_ratio_from_db", false, new String[] {"level"})),
        Map.entry("allowedDuration", new Entry("allowed_duration", false, new String[] {"level", "criterionLevel", "criterionDuration", "exchangeRate"})),
        Map.entry("doseToTwa", new Entry("dose_to_twa", false, new String[] {"dose", "criterionLevel", "exchangeRate"})),
        Map.entry("exposureLevelFromLeq", new Entry("exposure_level_from_leq", false, new String[] {"leq", "duration"})),
        Map.entry("criticalFrequency", new Entry("critical_frequency", false, new String[] {"speed", "thickness", "youngModulus", "density", "poissonRatio"})),
        Map.entry("massLawDiffuse", new Entry("mass_law_diffuse", false, new String[] {"surfaceMass", "frequency", "impedance", "limitAngle"})),
        Map.entry("massLawNormal", new Entry("mass_law_normal", false, new String[] {"surfaceMass", "frequency", "impedance"})),
        Map.entry("criticalDistance", new Entry("critical_distance", false, new String[] {"directivity", "roomConstant"})),
        Map.entry("directReverberantLevel", new Entry("direct_reverberant_level", false, new String[] {"powerLevel", "directivity", "distance", "roomConstant"})),
        Map.entry("eyringMeanCoefficient", new Entry("eyring_mean_coefficient", false, new String[] {"volume", "surfaceArea", "reverberationTime", "speed", "attenuation"})),
        Map.entry("eyringReverberationTime", new Entry("eyring_reverberation_time", false, new String[] {"volume", "surfaceArea", "meanCoefficient", "speed", "attenuation"})),
        Map.entry("meanFreePath", new Entry("mean_free_path", false, new String[] {"volume", "area"})),
        Map.entry("modalDensity", new Entry("modal_density", false, new String[] {"volume", "area", "edgeLength", "frequency", "speed"})),
        Map.entry("modeCount", new Entry("mode_count", false, new String[] {"volume", "area", "edgeLength", "frequency", "speed"})),
        Map.entry("roomConstant", new Entry("room_constant", false, new String[] {"absorptionArea", "meanCoefficient"})),
        Map.entry("sabineAbsorptionArea", new Entry("sabine_absorption_area", false, new String[] {"volume", "reverberationTime", "speed", "attenuation"})),
        Map.entry("sabineReverberationTime", new Entry("sabine_reverberation_time", false, new String[] {"volume", "absorptionArea", "speed", "attenuation"})),
        Map.entry("schroederFrequency", new Entry("schroeder_frequency", false, new String[] {"reverberationTime", "volume", "speed"})),
        Map.entry("aWeighting", new Entry("a_weighting", false, new String[] {"frequency"})),
        Map.entry("cWeighting", new Entry("c_weighting", false, new String[] {"frequency"})),
        Map.entry("frequencyWeighting", new Entry("frequency_weighting", true, new String[] {"frequency"})));

    private static Entry entry(String function, boolean weighting) {
        Entry e = PROPAGATE.get(function);
        if (e == null || e.weighting() != weighting) {
            throw new AcousticsException(AcousticsException.Kind.INVALID_INPUT, "function",
                    "no measured call named " + function);
        }
        return e;
    }

    /** Propagate measured inputs through a plain function, selected by its Java name.
     * @param function the Java method name, for example airDensity
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the name is unknown or the C library rejects the call
     */
    public static MeasuredResult propagate(String function, double[] values, double[] stdDevs,
            double[][] correlation) {
        Entry e = entry(function, false);
        return Native.propagate(e.function(), function, null, e.inputs(), values, stdDevs,
                correlation);
    }

    /** Propagate measured inputs through a plain function that has a leading selector.
     * @param function the Java method name, for example frequencyWeighting
     * @param weighting the selector, as in the plain call
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the name is unknown or the C library rejects the call
     */
    public static MeasuredResult propagate(String function, int weighting, double[] values,
            double[] stdDevs, double[][] correlation) {
        Entry e = entry(function, true);
        return Native.propagate(e.function(), function, weighting, e.inputs(), values, stdDevs,
                correlation);
    }

    /** airDensity with measured inputs and no correlation (the identity matrix).
     * @param temperature measured temperature
     * @param pressure measured pressure
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult airDensity(Measured temperature, Measured pressure) {
        return propagate("airDensity", new double[] {temperature.value(), pressure.value()}, new double[] {temperature.stdDev(), pressure.stdDev()}, null);
    }

    /** characteristicImpedanceAir with measured inputs and no correlation (the identity matrix).
     * @param temperature measured temperature
     * @param pressure measured pressure
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult characteristicImpedanceAir(Measured temperature, Measured pressure) {
        return propagate("characteristicImpedanceAir", new double[] {temperature.value(), pressure.value()}, new double[] {temperature.stdDev(), pressure.stdDev()}, null);
    }

    /** heatCapacityRatioHumidAir with measured inputs and no correlation (the identity matrix).
     * @param vapourFraction measured vapourFraction
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult heatCapacityRatioHumidAir(Measured vapourFraction) {
        return propagate("heatCapacityRatioHumidAir", new double[] {vapourFraction.value()}, new double[] {vapourFraction.stdDev()}, null);
    }

    /** humidAirDensity with measured inputs and no correlation (the identity matrix).
     * @param temperature measured temperature
     * @param pressure measured pressure
     * @param vapourFraction measured vapourFraction
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult humidAirDensity(Measured temperature, Measured pressure, Measured vapourFraction) {
        return propagate("humidAirDensity", new double[] {temperature.value(), pressure.value(), vapourFraction.value()}, new double[] {temperature.stdDev(), pressure.stdDev(), vapourFraction.stdDev()}, null);
    }

    /** molarMassHumidAir with measured inputs and no correlation (the identity matrix).
     * @param vapourFraction measured vapourFraction
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult molarMassHumidAir(Measured vapourFraction) {
        return propagate("molarMassHumidAir", new double[] {vapourFraction.value()}, new double[] {vapourFraction.stdDev()}, null);
    }

    /** speedOfSoundAir with measured inputs and no correlation (the identity matrix).
     * @param temperature measured temperature
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult speedOfSoundAir(Measured temperature) {
        return propagate("speedOfSoundAir", new double[] {temperature.value()}, new double[] {temperature.stdDev()}, null);
    }

    /** speedOfSoundHumidAir with measured inputs and no correlation (the identity matrix).
     * @param temperature measured temperature
     * @param vapourFraction measured vapourFraction
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult speedOfSoundHumidAir(Measured temperature, Measured vapourFraction) {
        return propagate("speedOfSoundHumidAir", new double[] {temperature.value(), vapourFraction.value()}, new double[] {temperature.stdDev(), vapourFraction.stdDev()}, null);
    }

    /** wavelength with measured inputs and no correlation (the identity matrix).
     * @param speed measured speed
     * @param frequency measured frequency
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult wavelength(Measured speed, Measured frequency) {
        return propagate("wavelength", new double[] {speed.value(), frequency.value()}, new double[] {speed.stdDev(), frequency.stdDev()}, null);
    }

    /** amplitudeRatioFromDb with measured inputs and no correlation (the identity matrix).
     * @param level measured level
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult amplitudeRatioFromDb(Measured level) {
        return propagate("amplitudeRatioFromDb", new double[] {level.value()}, new double[] {level.stdDev()}, null);
    }

    /** dbDifference with measured inputs and no correlation (the identity matrix).
     * @param total measured total
     * @param background measured background
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult dbDifference(Measured total, Measured background) {
        return propagate("dbDifference", new double[] {total.value(), background.value()}, new double[] {total.stdDev(), background.stdDev()}, null);
    }

    /** dbFromAmplitudeRatio with measured inputs and no correlation (the identity matrix).
     * @param ratio measured ratio
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult dbFromAmplitudeRatio(Measured ratio) {
        return propagate("dbFromAmplitudeRatio", new double[] {ratio.value()}, new double[] {ratio.stdDev()}, null);
    }

    /** dbFromPowerRatio with measured inputs and no correlation (the identity matrix).
     * @param ratio measured ratio
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult dbFromPowerRatio(Measured ratio) {
        return propagate("dbFromPowerRatio", new double[] {ratio.value()}, new double[] {ratio.stdDev()}, null);
    }

    /** powerRatioFromDb with measured inputs and no correlation (the identity matrix).
     * @param level measured level
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult powerRatioFromDb(Measured level) {
        return propagate("powerRatioFromDb", new double[] {level.value()}, new double[] {level.stdDev()}, null);
    }

    /** allowedDuration with measured inputs and no correlation (the identity matrix).
     * @param level measured level
     * @param criterionLevel measured criterionLevel
     * @param criterionDuration measured criterionDuration
     * @param exchangeRate measured exchangeRate
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult allowedDuration(Measured level, Measured criterionLevel, Measured criterionDuration, Measured exchangeRate) {
        return propagate("allowedDuration", new double[] {level.value(), criterionLevel.value(), criterionDuration.value(), exchangeRate.value()}, new double[] {level.stdDev(), criterionLevel.stdDev(), criterionDuration.stdDev(), exchangeRate.stdDev()}, null);
    }

    /** doseToTwa with measured inputs and no correlation (the identity matrix).
     * @param dose measured dose
     * @param criterionLevel measured criterionLevel
     * @param exchangeRate measured exchangeRate
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult doseToTwa(Measured dose, Measured criterionLevel, Measured exchangeRate) {
        return propagate("doseToTwa", new double[] {dose.value(), criterionLevel.value(), exchangeRate.value()}, new double[] {dose.stdDev(), criterionLevel.stdDev(), exchangeRate.stdDev()}, null);
    }

    /** exposureLevelFromLeq with measured inputs and no correlation (the identity matrix).
     * @param leq measured leq
     * @param duration measured duration
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult exposureLevelFromLeq(Measured leq, Measured duration) {
        return propagate("exposureLevelFromLeq", new double[] {leq.value(), duration.value()}, new double[] {leq.stdDev(), duration.stdDev()}, null);
    }

    /** criticalFrequency with measured inputs and no correlation (the identity matrix).
     * @param speed measured speed
     * @param thickness measured thickness
     * @param youngModulus measured youngModulus
     * @param density measured density
     * @param poissonRatio measured poissonRatio
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult criticalFrequency(Measured speed, Measured thickness, Measured youngModulus, Measured density, Measured poissonRatio) {
        return propagate("criticalFrequency", new double[] {speed.value(), thickness.value(), youngModulus.value(), density.value(), poissonRatio.value()}, new double[] {speed.stdDev(), thickness.stdDev(), youngModulus.stdDev(), density.stdDev(), poissonRatio.stdDev()}, null);
    }

    /** massLawDiffuse with measured inputs and no correlation (the identity matrix).
     * @param surfaceMass measured surfaceMass
     * @param frequency measured frequency
     * @param impedance measured impedance
     * @param limitAngle measured limitAngle
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult massLawDiffuse(Measured surfaceMass, Measured frequency, Measured impedance, Measured limitAngle) {
        return propagate("massLawDiffuse", new double[] {surfaceMass.value(), frequency.value(), impedance.value(), limitAngle.value()}, new double[] {surfaceMass.stdDev(), frequency.stdDev(), impedance.stdDev(), limitAngle.stdDev()}, null);
    }

    /** massLawNormal with measured inputs and no correlation (the identity matrix).
     * @param surfaceMass measured surfaceMass
     * @param frequency measured frequency
     * @param impedance measured impedance
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult massLawNormal(Measured surfaceMass, Measured frequency, Measured impedance) {
        return propagate("massLawNormal", new double[] {surfaceMass.value(), frequency.value(), impedance.value()}, new double[] {surfaceMass.stdDev(), frequency.stdDev(), impedance.stdDev()}, null);
    }

    /** criticalDistance with measured inputs and no correlation (the identity matrix).
     * @param directivity measured directivity
     * @param roomConstant measured roomConstant
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult criticalDistance(Measured directivity, Measured roomConstant) {
        return propagate("criticalDistance", new double[] {directivity.value(), roomConstant.value()}, new double[] {directivity.stdDev(), roomConstant.stdDev()}, null);
    }

    /** directReverberantLevel with measured inputs and no correlation (the identity matrix).
     * @param powerLevel measured powerLevel
     * @param directivity measured directivity
     * @param distance measured distance
     * @param roomConstant measured roomConstant
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult directReverberantLevel(Measured powerLevel, Measured directivity, Measured distance, Measured roomConstant) {
        return propagate("directReverberantLevel", new double[] {powerLevel.value(), directivity.value(), distance.value(), roomConstant.value()}, new double[] {powerLevel.stdDev(), directivity.stdDev(), distance.stdDev(), roomConstant.stdDev()}, null);
    }

    /** eyringMeanCoefficient with measured inputs and no correlation (the identity matrix).
     * @param volume measured volume
     * @param surfaceArea measured surfaceArea
     * @param reverberationTime measured reverberationTime
     * @param speed measured speed
     * @param attenuation measured attenuation
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult eyringMeanCoefficient(Measured volume, Measured surfaceArea, Measured reverberationTime, Measured speed, Measured attenuation) {
        return propagate("eyringMeanCoefficient", new double[] {volume.value(), surfaceArea.value(), reverberationTime.value(), speed.value(), attenuation.value()}, new double[] {volume.stdDev(), surfaceArea.stdDev(), reverberationTime.stdDev(), speed.stdDev(), attenuation.stdDev()}, null);
    }

    /** eyringReverberationTime with measured inputs and no correlation (the identity matrix).
     * @param volume measured volume
     * @param surfaceArea measured surfaceArea
     * @param meanCoefficient measured meanCoefficient
     * @param speed measured speed
     * @param attenuation measured attenuation
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult eyringReverberationTime(Measured volume, Measured surfaceArea, Measured meanCoefficient, Measured speed, Measured attenuation) {
        return propagate("eyringReverberationTime", new double[] {volume.value(), surfaceArea.value(), meanCoefficient.value(), speed.value(), attenuation.value()}, new double[] {volume.stdDev(), surfaceArea.stdDev(), meanCoefficient.stdDev(), speed.stdDev(), attenuation.stdDev()}, null);
    }

    /** meanFreePath with measured inputs and no correlation (the identity matrix).
     * @param volume measured volume
     * @param area measured area
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult meanFreePath(Measured volume, Measured area) {
        return propagate("meanFreePath", new double[] {volume.value(), area.value()}, new double[] {volume.stdDev(), area.stdDev()}, null);
    }

    /** modalDensity with measured inputs and no correlation (the identity matrix).
     * @param volume measured volume
     * @param area measured area
     * @param edgeLength measured edgeLength
     * @param frequency measured frequency
     * @param speed measured speed
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult modalDensity(Measured volume, Measured area, Measured edgeLength, Measured frequency, Measured speed) {
        return propagate("modalDensity", new double[] {volume.value(), area.value(), edgeLength.value(), frequency.value(), speed.value()}, new double[] {volume.stdDev(), area.stdDev(), edgeLength.stdDev(), frequency.stdDev(), speed.stdDev()}, null);
    }

    /** modeCount with measured inputs and no correlation (the identity matrix).
     * @param volume measured volume
     * @param area measured area
     * @param edgeLength measured edgeLength
     * @param frequency measured frequency
     * @param speed measured speed
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult modeCount(Measured volume, Measured area, Measured edgeLength, Measured frequency, Measured speed) {
        return propagate("modeCount", new double[] {volume.value(), area.value(), edgeLength.value(), frequency.value(), speed.value()}, new double[] {volume.stdDev(), area.stdDev(), edgeLength.stdDev(), frequency.stdDev(), speed.stdDev()}, null);
    }

    /** roomConstant with measured inputs and no correlation (the identity matrix).
     * @param absorptionArea measured absorptionArea
     * @param meanCoefficient measured meanCoefficient
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult roomConstant(Measured absorptionArea, Measured meanCoefficient) {
        return propagate("roomConstant", new double[] {absorptionArea.value(), meanCoefficient.value()}, new double[] {absorptionArea.stdDev(), meanCoefficient.stdDev()}, null);
    }

    /** sabineAbsorptionArea with measured inputs and no correlation (the identity matrix).
     * @param volume measured volume
     * @param reverberationTime measured reverberationTime
     * @param speed measured speed
     * @param attenuation measured attenuation
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult sabineAbsorptionArea(Measured volume, Measured reverberationTime, Measured speed, Measured attenuation) {
        return propagate("sabineAbsorptionArea", new double[] {volume.value(), reverberationTime.value(), speed.value(), attenuation.value()}, new double[] {volume.stdDev(), reverberationTime.stdDev(), speed.stdDev(), attenuation.stdDev()}, null);
    }

    /** sabineReverberationTime with measured inputs and no correlation (the identity matrix).
     * @param volume measured volume
     * @param absorptionArea measured absorptionArea
     * @param speed measured speed
     * @param attenuation measured attenuation
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult sabineReverberationTime(Measured volume, Measured absorptionArea, Measured speed, Measured attenuation) {
        return propagate("sabineReverberationTime", new double[] {volume.value(), absorptionArea.value(), speed.value(), attenuation.value()}, new double[] {volume.stdDev(), absorptionArea.stdDev(), speed.stdDev(), attenuation.stdDev()}, null);
    }

    /** schroederFrequency with measured inputs and no correlation (the identity matrix).
     * @param reverberationTime measured reverberationTime
     * @param volume measured volume
     * @param speed measured speed
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult schroederFrequency(Measured reverberationTime, Measured volume, Measured speed) {
        return propagate("schroederFrequency", new double[] {reverberationTime.value(), volume.value(), speed.value()}, new double[] {reverberationTime.stdDev(), volume.stdDev(), speed.stdDev()}, null);
    }

    /** aWeighting with measured inputs and no correlation (the identity matrix).
     * @param frequency measured frequency
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult aWeighting(Measured frequency) {
        return propagate("aWeighting", new double[] {frequency.value()}, new double[] {frequency.stdDev()}, null);
    }

    /** cWeighting with measured inputs and no correlation (the identity matrix).
     * @param frequency measured frequency
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult cWeighting(Measured frequency) {
        return propagate("cWeighting", new double[] {frequency.value()}, new double[] {frequency.stdDev()}, null);
    }

    /** frequencyWeighting with measured inputs and no correlation (the identity matrix).
     * @param weighting the weighting selector, as in the plain call
     * @param frequency measured frequency
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult frequencyWeighting(int weighting, Measured frequency) {
        return propagate("frequencyWeighting", weighting, new double[] {frequency.value()}, new double[] {frequency.stdDev()}, null);
    }
    // END GENERATED MEASURED OVERLOADS
}
