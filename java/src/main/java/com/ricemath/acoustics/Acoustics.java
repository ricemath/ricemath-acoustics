package com.ricemath.acoustics;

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

    // BEGIN GENERATED MEASURED OVERLOADS: python3 -I tools/gen_java_propagate.py

    /** airDensity with measured inputs; the value is the plain result.
     * @param temperature measured temperature
     * @param pressure measured pressure
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult airDensity(Measured temperature, Measured pressure) {
        return airDensity(temperature, pressure, (double[][])null);
    }

    /** airDensity with measured inputs; the value is the plain result.
     * @param temperature measured temperature
     * @param pressure measured pressure
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult airDensity(Measured temperature, Measured pressure, double[][] correlation) {
        return airDensityPropagate(new double[]{temperature.value(), pressure.value()}, new double[]{temperature.stdDev(), pressure.stdDev()}, correlation);
    }

    /** airDensity with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult airDensityPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("air_density", "airDensity", null, new String[]{"temperature", "pressure"}, values, stdDevs, correlation);
    }

    /** characteristicImpedanceAir with measured inputs; the value is the plain result.
     * @param temperature measured temperature
     * @param pressure measured pressure
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult characteristicImpedanceAir(Measured temperature, Measured pressure) {
        return characteristicImpedanceAir(temperature, pressure, (double[][])null);
    }

    /** characteristicImpedanceAir with measured inputs; the value is the plain result.
     * @param temperature measured temperature
     * @param pressure measured pressure
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult characteristicImpedanceAir(Measured temperature, Measured pressure, double[][] correlation) {
        return characteristicImpedanceAirPropagate(new double[]{temperature.value(), pressure.value()}, new double[]{temperature.stdDev(), pressure.stdDev()}, correlation);
    }

    /** characteristicImpedanceAir with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult characteristicImpedanceAirPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("characteristic_impedance_air", "characteristicImpedanceAir", null, new String[]{"temperature", "pressure"}, values, stdDevs, correlation);
    }

    /** heatCapacityRatioHumidAir with measured inputs; the value is the plain result.
     * @param vapourFraction measured vapourFraction
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult heatCapacityRatioHumidAir(Measured vapourFraction) {
        return heatCapacityRatioHumidAir(vapourFraction, (double[][])null);
    }

    /** heatCapacityRatioHumidAir with measured inputs; the value is the plain result.
     * @param vapourFraction measured vapourFraction
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult heatCapacityRatioHumidAir(Measured vapourFraction, double[][] correlation) {
        return heatCapacityRatioHumidAirPropagate(new double[]{vapourFraction.value()}, new double[]{vapourFraction.stdDev()}, correlation);
    }

    /** heatCapacityRatioHumidAir with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult heatCapacityRatioHumidAirPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("heat_capacity_ratio_humid_air", "heatCapacityRatioHumidAir", null, new String[]{"vapourFraction"}, values, stdDevs, correlation);
    }

    /** humidAirDensity with measured inputs; the value is the plain result.
     * @param temperature measured temperature
     * @param pressure measured pressure
     * @param vapourFraction measured vapourFraction
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult humidAirDensity(Measured temperature, Measured pressure, Measured vapourFraction) {
        return humidAirDensity(temperature, pressure, vapourFraction, (double[][])null);
    }

    /** humidAirDensity with measured inputs; the value is the plain result.
     * @param temperature measured temperature
     * @param pressure measured pressure
     * @param vapourFraction measured vapourFraction
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult humidAirDensity(Measured temperature, Measured pressure, Measured vapourFraction, double[][] correlation) {
        return humidAirDensityPropagate(new double[]{temperature.value(), pressure.value(), vapourFraction.value()}, new double[]{temperature.stdDev(), pressure.stdDev(), vapourFraction.stdDev()}, correlation);
    }

    /** humidAirDensity with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult humidAirDensityPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("humid_air_density", "humidAirDensity", null, new String[]{"temperature", "pressure", "vapourFraction"}, values, stdDevs, correlation);
    }

    /** molarMassHumidAir with measured inputs; the value is the plain result.
     * @param vapourFraction measured vapourFraction
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult molarMassHumidAir(Measured vapourFraction) {
        return molarMassHumidAir(vapourFraction, (double[][])null);
    }

    /** molarMassHumidAir with measured inputs; the value is the plain result.
     * @param vapourFraction measured vapourFraction
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult molarMassHumidAir(Measured vapourFraction, double[][] correlation) {
        return molarMassHumidAirPropagate(new double[]{vapourFraction.value()}, new double[]{vapourFraction.stdDev()}, correlation);
    }

    /** molarMassHumidAir with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult molarMassHumidAirPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("molar_mass_humid_air", "molarMassHumidAir", null, new String[]{"vapourFraction"}, values, stdDevs, correlation);
    }

    /** speedOfSoundAir with measured inputs; the value is the plain result.
     * @param temperature measured temperature
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult speedOfSoundAir(Measured temperature) {
        return speedOfSoundAir(temperature, (double[][])null);
    }

    /** speedOfSoundAir with measured inputs; the value is the plain result.
     * @param temperature measured temperature
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult speedOfSoundAir(Measured temperature, double[][] correlation) {
        return speedOfSoundAirPropagate(new double[]{temperature.value()}, new double[]{temperature.stdDev()}, correlation);
    }

    /** speedOfSoundAir with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult speedOfSoundAirPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("speed_of_sound_air", "speedOfSoundAir", null, new String[]{"temperature"}, values, stdDevs, correlation);
    }

    /** speedOfSoundHumidAir with measured inputs; the value is the plain result.
     * @param temperature measured temperature
     * @param vapourFraction measured vapourFraction
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult speedOfSoundHumidAir(Measured temperature, Measured vapourFraction) {
        return speedOfSoundHumidAir(temperature, vapourFraction, (double[][])null);
    }

    /** speedOfSoundHumidAir with measured inputs; the value is the plain result.
     * @param temperature measured temperature
     * @param vapourFraction measured vapourFraction
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult speedOfSoundHumidAir(Measured temperature, Measured vapourFraction, double[][] correlation) {
        return speedOfSoundHumidAirPropagate(new double[]{temperature.value(), vapourFraction.value()}, new double[]{temperature.stdDev(), vapourFraction.stdDev()}, correlation);
    }

    /** speedOfSoundHumidAir with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult speedOfSoundHumidAirPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("speed_of_sound_humid_air", "speedOfSoundHumidAir", null, new String[]{"temperature", "vapourFraction"}, values, stdDevs, correlation);
    }

    /** wavelength with measured inputs; the value is the plain result.
     * @param speed measured speed
     * @param frequency measured frequency
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult wavelength(Measured speed, Measured frequency) {
        return wavelength(speed, frequency, (double[][])null);
    }

    /** wavelength with measured inputs; the value is the plain result.
     * @param speed measured speed
     * @param frequency measured frequency
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult wavelength(Measured speed, Measured frequency, double[][] correlation) {
        return wavelengthPropagate(new double[]{speed.value(), frequency.value()}, new double[]{speed.stdDev(), frequency.stdDev()}, correlation);
    }

    /** wavelength with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult wavelengthPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("wavelength", "wavelength", null, new String[]{"speed", "frequency"}, values, stdDevs, correlation);
    }

    /** amplitudeRatioFromDb with measured inputs; the value is the plain result.
     * @param level measured level
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult amplitudeRatioFromDb(Measured level) {
        return amplitudeRatioFromDb(level, (double[][])null);
    }

    /** amplitudeRatioFromDb with measured inputs; the value is the plain result.
     * @param level measured level
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult amplitudeRatioFromDb(Measured level, double[][] correlation) {
        return amplitudeRatioFromDbPropagate(new double[]{level.value()}, new double[]{level.stdDev()}, correlation);
    }

    /** amplitudeRatioFromDb with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult amplitudeRatioFromDbPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("amplitude_ratio_from_db", "amplitudeRatioFromDb", null, new String[]{"level"}, values, stdDevs, correlation);
    }

    /** dbDifference with measured inputs; the value is the plain result.
     * @param total measured total
     * @param background measured background
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult dbDifference(Measured total, Measured background) {
        return dbDifference(total, background, (double[][])null);
    }

    /** dbDifference with measured inputs; the value is the plain result.
     * @param total measured total
     * @param background measured background
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult dbDifference(Measured total, Measured background, double[][] correlation) {
        return dbDifferencePropagate(new double[]{total.value(), background.value()}, new double[]{total.stdDev(), background.stdDev()}, correlation);
    }

    /** dbDifference with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult dbDifferencePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("db_difference", "dbDifference", null, new String[]{"total", "background"}, values, stdDevs, correlation);
    }

    /** dbFromAmplitudeRatio with measured inputs; the value is the plain result.
     * @param ratio measured ratio
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult dbFromAmplitudeRatio(Measured ratio) {
        return dbFromAmplitudeRatio(ratio, (double[][])null);
    }

    /** dbFromAmplitudeRatio with measured inputs; the value is the plain result.
     * @param ratio measured ratio
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult dbFromAmplitudeRatio(Measured ratio, double[][] correlation) {
        return dbFromAmplitudeRatioPropagate(new double[]{ratio.value()}, new double[]{ratio.stdDev()}, correlation);
    }

    /** dbFromAmplitudeRatio with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult dbFromAmplitudeRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("db_from_amplitude_ratio", "dbFromAmplitudeRatio", null, new String[]{"ratio"}, values, stdDevs, correlation);
    }

    /** dbFromPowerRatio with measured inputs; the value is the plain result.
     * @param ratio measured ratio
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult dbFromPowerRatio(Measured ratio) {
        return dbFromPowerRatio(ratio, (double[][])null);
    }

    /** dbFromPowerRatio with measured inputs; the value is the plain result.
     * @param ratio measured ratio
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult dbFromPowerRatio(Measured ratio, double[][] correlation) {
        return dbFromPowerRatioPropagate(new double[]{ratio.value()}, new double[]{ratio.stdDev()}, correlation);
    }

    /** dbFromPowerRatio with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult dbFromPowerRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("db_from_power_ratio", "dbFromPowerRatio", null, new String[]{"ratio"}, values, stdDevs, correlation);
    }

    /** powerRatioFromDb with measured inputs; the value is the plain result.
     * @param level measured level
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult powerRatioFromDb(Measured level) {
        return powerRatioFromDb(level, (double[][])null);
    }

    /** powerRatioFromDb with measured inputs; the value is the plain result.
     * @param level measured level
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult powerRatioFromDb(Measured level, double[][] correlation) {
        return powerRatioFromDbPropagate(new double[]{level.value()}, new double[]{level.stdDev()}, correlation);
    }

    /** powerRatioFromDb with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult powerRatioFromDbPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("power_ratio_from_db", "powerRatioFromDb", null, new String[]{"level"}, values, stdDevs, correlation);
    }

    /** allowedDuration with measured inputs; the value is the plain result.
     * @param level measured level
     * @param criterionLevel measured criterionLevel
     * @param criterionDuration measured criterionDuration
     * @param exchangeRate measured exchangeRate
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult allowedDuration(Measured level, Measured criterionLevel, Measured criterionDuration, Measured exchangeRate) {
        return allowedDuration(level, criterionLevel, criterionDuration, exchangeRate, (double[][])null);
    }

    /** allowedDuration with measured inputs; the value is the plain result.
     * @param level measured level
     * @param criterionLevel measured criterionLevel
     * @param criterionDuration measured criterionDuration
     * @param exchangeRate measured exchangeRate
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult allowedDuration(Measured level, Measured criterionLevel, Measured criterionDuration, Measured exchangeRate, double[][] correlation) {
        return allowedDurationPropagate(new double[]{level.value(), criterionLevel.value(), criterionDuration.value(), exchangeRate.value()}, new double[]{level.stdDev(), criterionLevel.stdDev(), criterionDuration.stdDev(), exchangeRate.stdDev()}, correlation);
    }

    /** allowedDuration with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult allowedDurationPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("allowed_duration", "allowedDuration", null, new String[]{"level", "criterionLevel", "criterionDuration", "exchangeRate"}, values, stdDevs, correlation);
    }

    /** doseToTwa with measured inputs; the value is the plain result.
     * @param dose measured dose
     * @param criterionLevel measured criterionLevel
     * @param exchangeRate measured exchangeRate
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult doseToTwa(Measured dose, Measured criterionLevel, Measured exchangeRate) {
        return doseToTwa(dose, criterionLevel, exchangeRate, (double[][])null);
    }

    /** doseToTwa with measured inputs; the value is the plain result.
     * @param dose measured dose
     * @param criterionLevel measured criterionLevel
     * @param exchangeRate measured exchangeRate
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult doseToTwa(Measured dose, Measured criterionLevel, Measured exchangeRate, double[][] correlation) {
        return doseToTwaPropagate(new double[]{dose.value(), criterionLevel.value(), exchangeRate.value()}, new double[]{dose.stdDev(), criterionLevel.stdDev(), exchangeRate.stdDev()}, correlation);
    }

    /** doseToTwa with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult doseToTwaPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("dose_to_twa", "doseToTwa", null, new String[]{"dose", "criterionLevel", "exchangeRate"}, values, stdDevs, correlation);
    }

    /** exposureLevelFromLeq with measured inputs; the value is the plain result.
     * @param leq measured leq
     * @param duration measured duration
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult exposureLevelFromLeq(Measured leq, Measured duration) {
        return exposureLevelFromLeq(leq, duration, (double[][])null);
    }

    /** exposureLevelFromLeq with measured inputs; the value is the plain result.
     * @param leq measured leq
     * @param duration measured duration
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult exposureLevelFromLeq(Measured leq, Measured duration, double[][] correlation) {
        return exposureLevelFromLeqPropagate(new double[]{leq.value(), duration.value()}, new double[]{leq.stdDev(), duration.stdDev()}, correlation);
    }

    /** exposureLevelFromLeq with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult exposureLevelFromLeqPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("exposure_level_from_leq", "exposureLevelFromLeq", null, new String[]{"leq", "duration"}, values, stdDevs, correlation);
    }

    /** criticalFrequency with measured inputs; the value is the plain result.
     * @param speed measured speed
     * @param thickness measured thickness
     * @param youngModulus measured youngModulus
     * @param density measured density
     * @param poissonRatio measured poissonRatio
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult criticalFrequency(Measured speed, Measured thickness, Measured youngModulus, Measured density, Measured poissonRatio) {
        return criticalFrequency(speed, thickness, youngModulus, density, poissonRatio, (double[][])null);
    }

    /** criticalFrequency with measured inputs; the value is the plain result.
     * @param speed measured speed
     * @param thickness measured thickness
     * @param youngModulus measured youngModulus
     * @param density measured density
     * @param poissonRatio measured poissonRatio
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult criticalFrequency(Measured speed, Measured thickness, Measured youngModulus, Measured density, Measured poissonRatio, double[][] correlation) {
        return criticalFrequencyPropagate(new double[]{speed.value(), thickness.value(), youngModulus.value(), density.value(), poissonRatio.value()}, new double[]{speed.stdDev(), thickness.stdDev(), youngModulus.stdDev(), density.stdDev(), poissonRatio.stdDev()}, correlation);
    }

    /** criticalFrequency with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult criticalFrequencyPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("critical_frequency", "criticalFrequency", null, new String[]{"speed", "thickness", "youngModulus", "density", "poissonRatio"}, values, stdDevs, correlation);
    }

    /** massLawDiffuse with measured inputs; the value is the plain result.
     * @param surfaceMass measured surfaceMass
     * @param frequency measured frequency
     * @param impedance measured impedance
     * @param limitAngle measured limitAngle
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult massLawDiffuse(Measured surfaceMass, Measured frequency, Measured impedance, Measured limitAngle) {
        return massLawDiffuse(surfaceMass, frequency, impedance, limitAngle, (double[][])null);
    }

    /** massLawDiffuse with measured inputs; the value is the plain result.
     * @param surfaceMass measured surfaceMass
     * @param frequency measured frequency
     * @param impedance measured impedance
     * @param limitAngle measured limitAngle
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult massLawDiffuse(Measured surfaceMass, Measured frequency, Measured impedance, Measured limitAngle, double[][] correlation) {
        return massLawDiffusePropagate(new double[]{surfaceMass.value(), frequency.value(), impedance.value(), limitAngle.value()}, new double[]{surfaceMass.stdDev(), frequency.stdDev(), impedance.stdDev(), limitAngle.stdDev()}, correlation);
    }

    /** massLawDiffuse with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult massLawDiffusePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("mass_law_diffuse", "massLawDiffuse", null, new String[]{"surfaceMass", "frequency", "impedance", "limitAngle"}, values, stdDevs, correlation);
    }

    /** massLawNormal with measured inputs; the value is the plain result.
     * @param surfaceMass measured surfaceMass
     * @param frequency measured frequency
     * @param impedance measured impedance
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult massLawNormal(Measured surfaceMass, Measured frequency, Measured impedance) {
        return massLawNormal(surfaceMass, frequency, impedance, (double[][])null);
    }

    /** massLawNormal with measured inputs; the value is the plain result.
     * @param surfaceMass measured surfaceMass
     * @param frequency measured frequency
     * @param impedance measured impedance
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult massLawNormal(Measured surfaceMass, Measured frequency, Measured impedance, double[][] correlation) {
        return massLawNormalPropagate(new double[]{surfaceMass.value(), frequency.value(), impedance.value()}, new double[]{surfaceMass.stdDev(), frequency.stdDev(), impedance.stdDev()}, correlation);
    }

    /** massLawNormal with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult massLawNormalPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("mass_law_normal", "massLawNormal", null, new String[]{"surfaceMass", "frequency", "impedance"}, values, stdDevs, correlation);
    }

    /** criticalDistance with measured inputs; the value is the plain result.
     * @param directivity measured directivity
     * @param roomConstant measured roomConstant
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult criticalDistance(Measured directivity, Measured roomConstant) {
        return criticalDistance(directivity, roomConstant, (double[][])null);
    }

    /** criticalDistance with measured inputs; the value is the plain result.
     * @param directivity measured directivity
     * @param roomConstant measured roomConstant
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult criticalDistance(Measured directivity, Measured roomConstant, double[][] correlation) {
        return criticalDistancePropagate(new double[]{directivity.value(), roomConstant.value()}, new double[]{directivity.stdDev(), roomConstant.stdDev()}, correlation);
    }

    /** criticalDistance with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult criticalDistancePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("critical_distance", "criticalDistance", null, new String[]{"directivity", "roomConstant"}, values, stdDevs, correlation);
    }

    /** directReverberantLevel with measured inputs; the value is the plain result.
     * @param powerLevel measured powerLevel
     * @param directivity measured directivity
     * @param distance measured distance
     * @param roomConstant measured roomConstant
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult directReverberantLevel(Measured powerLevel, Measured directivity, Measured distance, Measured roomConstant) {
        return directReverberantLevel(powerLevel, directivity, distance, roomConstant, (double[][])null);
    }

    /** directReverberantLevel with measured inputs; the value is the plain result.
     * @param powerLevel measured powerLevel
     * @param directivity measured directivity
     * @param distance measured distance
     * @param roomConstant measured roomConstant
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult directReverberantLevel(Measured powerLevel, Measured directivity, Measured distance, Measured roomConstant, double[][] correlation) {
        return directReverberantLevelPropagate(new double[]{powerLevel.value(), directivity.value(), distance.value(), roomConstant.value()}, new double[]{powerLevel.stdDev(), directivity.stdDev(), distance.stdDev(), roomConstant.stdDev()}, correlation);
    }

    /** directReverberantLevel with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult directReverberantLevelPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("direct_reverberant_level", "directReverberantLevel", null, new String[]{"powerLevel", "directivity", "distance", "roomConstant"}, values, stdDevs, correlation);
    }

    /** eyringMeanCoefficient with measured inputs; the value is the plain result.
     * @param volume measured volume
     * @param surfaceArea measured surfaceArea
     * @param reverberationTime measured reverberationTime
     * @param speed measured speed
     * @param attenuation measured attenuation
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult eyringMeanCoefficient(Measured volume, Measured surfaceArea, Measured reverberationTime, Measured speed, Measured attenuation) {
        return eyringMeanCoefficient(volume, surfaceArea, reverberationTime, speed, attenuation, (double[][])null);
    }

    /** eyringMeanCoefficient with measured inputs; the value is the plain result.
     * @param volume measured volume
     * @param surfaceArea measured surfaceArea
     * @param reverberationTime measured reverberationTime
     * @param speed measured speed
     * @param attenuation measured attenuation
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult eyringMeanCoefficient(Measured volume, Measured surfaceArea, Measured reverberationTime, Measured speed, Measured attenuation, double[][] correlation) {
        return eyringMeanCoefficientPropagate(new double[]{volume.value(), surfaceArea.value(), reverberationTime.value(), speed.value(), attenuation.value()}, new double[]{volume.stdDev(), surfaceArea.stdDev(), reverberationTime.stdDev(), speed.stdDev(), attenuation.stdDev()}, correlation);
    }

    /** eyringMeanCoefficient with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult eyringMeanCoefficientPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("eyring_mean_coefficient", "eyringMeanCoefficient", null, new String[]{"volume", "surfaceArea", "reverberationTime", "speed", "attenuation"}, values, stdDevs, correlation);
    }

    /** eyringReverberationTime with measured inputs; the value is the plain result.
     * @param volume measured volume
     * @param surfaceArea measured surfaceArea
     * @param meanCoefficient measured meanCoefficient
     * @param speed measured speed
     * @param attenuation measured attenuation
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult eyringReverberationTime(Measured volume, Measured surfaceArea, Measured meanCoefficient, Measured speed, Measured attenuation) {
        return eyringReverberationTime(volume, surfaceArea, meanCoefficient, speed, attenuation, (double[][])null);
    }

    /** eyringReverberationTime with measured inputs; the value is the plain result.
     * @param volume measured volume
     * @param surfaceArea measured surfaceArea
     * @param meanCoefficient measured meanCoefficient
     * @param speed measured speed
     * @param attenuation measured attenuation
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult eyringReverberationTime(Measured volume, Measured surfaceArea, Measured meanCoefficient, Measured speed, Measured attenuation, double[][] correlation) {
        return eyringReverberationTimePropagate(new double[]{volume.value(), surfaceArea.value(), meanCoefficient.value(), speed.value(), attenuation.value()}, new double[]{volume.stdDev(), surfaceArea.stdDev(), meanCoefficient.stdDev(), speed.stdDev(), attenuation.stdDev()}, correlation);
    }

    /** eyringReverberationTime with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult eyringReverberationTimePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("eyring_reverberation_time", "eyringReverberationTime", null, new String[]{"volume", "surfaceArea", "meanCoefficient", "speed", "attenuation"}, values, stdDevs, correlation);
    }

    /** meanFreePath with measured inputs; the value is the plain result.
     * @param volume measured volume
     * @param area measured area
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult meanFreePath(Measured volume, Measured area) {
        return meanFreePath(volume, area, (double[][])null);
    }

    /** meanFreePath with measured inputs; the value is the plain result.
     * @param volume measured volume
     * @param area measured area
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult meanFreePath(Measured volume, Measured area, double[][] correlation) {
        return meanFreePathPropagate(new double[]{volume.value(), area.value()}, new double[]{volume.stdDev(), area.stdDev()}, correlation);
    }

    /** meanFreePath with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult meanFreePathPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("mean_free_path", "meanFreePath", null, new String[]{"volume", "area"}, values, stdDevs, correlation);
    }

    /** modalDensity with measured inputs; the value is the plain result.
     * @param volume measured volume
     * @param area measured area
     * @param edgeLength measured edgeLength
     * @param frequency measured frequency
     * @param speed measured speed
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult modalDensity(Measured volume, Measured area, Measured edgeLength, Measured frequency, Measured speed) {
        return modalDensity(volume, area, edgeLength, frequency, speed, (double[][])null);
    }

    /** modalDensity with measured inputs; the value is the plain result.
     * @param volume measured volume
     * @param area measured area
     * @param edgeLength measured edgeLength
     * @param frequency measured frequency
     * @param speed measured speed
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult modalDensity(Measured volume, Measured area, Measured edgeLength, Measured frequency, Measured speed, double[][] correlation) {
        return modalDensityPropagate(new double[]{volume.value(), area.value(), edgeLength.value(), frequency.value(), speed.value()}, new double[]{volume.stdDev(), area.stdDev(), edgeLength.stdDev(), frequency.stdDev(), speed.stdDev()}, correlation);
    }

    /** modalDensity with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult modalDensityPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("modal_density", "modalDensity", null, new String[]{"volume", "area", "edgeLength", "frequency", "speed"}, values, stdDevs, correlation);
    }

    /** modeCount with measured inputs; the value is the plain result.
     * @param volume measured volume
     * @param area measured area
     * @param edgeLength measured edgeLength
     * @param frequency measured frequency
     * @param speed measured speed
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult modeCount(Measured volume, Measured area, Measured edgeLength, Measured frequency, Measured speed) {
        return modeCount(volume, area, edgeLength, frequency, speed, (double[][])null);
    }

    /** modeCount with measured inputs; the value is the plain result.
     * @param volume measured volume
     * @param area measured area
     * @param edgeLength measured edgeLength
     * @param frequency measured frequency
     * @param speed measured speed
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult modeCount(Measured volume, Measured area, Measured edgeLength, Measured frequency, Measured speed, double[][] correlation) {
        return modeCountPropagate(new double[]{volume.value(), area.value(), edgeLength.value(), frequency.value(), speed.value()}, new double[]{volume.stdDev(), area.stdDev(), edgeLength.stdDev(), frequency.stdDev(), speed.stdDev()}, correlation);
    }

    /** modeCount with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult modeCountPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("mode_count", "modeCount", null, new String[]{"volume", "area", "edgeLength", "frequency", "speed"}, values, stdDevs, correlation);
    }

    /** roomConstant with measured inputs; the value is the plain result.
     * @param absorptionArea measured absorptionArea
     * @param meanCoefficient measured meanCoefficient
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult roomConstant(Measured absorptionArea, Measured meanCoefficient) {
        return roomConstant(absorptionArea, meanCoefficient, (double[][])null);
    }

    /** roomConstant with measured inputs; the value is the plain result.
     * @param absorptionArea measured absorptionArea
     * @param meanCoefficient measured meanCoefficient
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult roomConstant(Measured absorptionArea, Measured meanCoefficient, double[][] correlation) {
        return roomConstantPropagate(new double[]{absorptionArea.value(), meanCoefficient.value()}, new double[]{absorptionArea.stdDev(), meanCoefficient.stdDev()}, correlation);
    }

    /** roomConstant with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult roomConstantPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("room_constant", "roomConstant", null, new String[]{"absorptionArea", "meanCoefficient"}, values, stdDevs, correlation);
    }

    /** sabineAbsorptionArea with measured inputs; the value is the plain result.
     * @param volume measured volume
     * @param reverberationTime measured reverberationTime
     * @param speed measured speed
     * @param attenuation measured attenuation
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult sabineAbsorptionArea(Measured volume, Measured reverberationTime, Measured speed, Measured attenuation) {
        return sabineAbsorptionArea(volume, reverberationTime, speed, attenuation, (double[][])null);
    }

    /** sabineAbsorptionArea with measured inputs; the value is the plain result.
     * @param volume measured volume
     * @param reverberationTime measured reverberationTime
     * @param speed measured speed
     * @param attenuation measured attenuation
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult sabineAbsorptionArea(Measured volume, Measured reverberationTime, Measured speed, Measured attenuation, double[][] correlation) {
        return sabineAbsorptionAreaPropagate(new double[]{volume.value(), reverberationTime.value(), speed.value(), attenuation.value()}, new double[]{volume.stdDev(), reverberationTime.stdDev(), speed.stdDev(), attenuation.stdDev()}, correlation);
    }

    /** sabineAbsorptionArea with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult sabineAbsorptionAreaPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("sabine_absorption_area", "sabineAbsorptionArea", null, new String[]{"volume", "reverberationTime", "speed", "attenuation"}, values, stdDevs, correlation);
    }

    /** sabineReverberationTime with measured inputs; the value is the plain result.
     * @param volume measured volume
     * @param absorptionArea measured absorptionArea
     * @param speed measured speed
     * @param attenuation measured attenuation
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult sabineReverberationTime(Measured volume, Measured absorptionArea, Measured speed, Measured attenuation) {
        return sabineReverberationTime(volume, absorptionArea, speed, attenuation, (double[][])null);
    }

    /** sabineReverberationTime with measured inputs; the value is the plain result.
     * @param volume measured volume
     * @param absorptionArea measured absorptionArea
     * @param speed measured speed
     * @param attenuation measured attenuation
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult sabineReverberationTime(Measured volume, Measured absorptionArea, Measured speed, Measured attenuation, double[][] correlation) {
        return sabineReverberationTimePropagate(new double[]{volume.value(), absorptionArea.value(), speed.value(), attenuation.value()}, new double[]{volume.stdDev(), absorptionArea.stdDev(), speed.stdDev(), attenuation.stdDev()}, correlation);
    }

    /** sabineReverberationTime with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult sabineReverberationTimePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("sabine_reverberation_time", "sabineReverberationTime", null, new String[]{"volume", "absorptionArea", "speed", "attenuation"}, values, stdDevs, correlation);
    }

    /** schroederFrequency with measured inputs; the value is the plain result.
     * @param reverberationTime measured reverberationTime
     * @param volume measured volume
     * @param speed measured speed
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult schroederFrequency(Measured reverberationTime, Measured volume, Measured speed) {
        return schroederFrequency(reverberationTime, volume, speed, (double[][])null);
    }

    /** schroederFrequency with measured inputs; the value is the plain result.
     * @param reverberationTime measured reverberationTime
     * @param volume measured volume
     * @param speed measured speed
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult schroederFrequency(Measured reverberationTime, Measured volume, Measured speed, double[][] correlation) {
        return schroederFrequencyPropagate(new double[]{reverberationTime.value(), volume.value(), speed.value()}, new double[]{reverberationTime.stdDev(), volume.stdDev(), speed.stdDev()}, correlation);
    }

    /** schroederFrequency with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult schroederFrequencyPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("schroeder_frequency", "schroederFrequency", null, new String[]{"reverberationTime", "volume", "speed"}, values, stdDevs, correlation);
    }

    /** aWeighting with measured inputs; the value is the plain result.
     * @param frequency measured frequency
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult aWeighting(Measured frequency) {
        return aWeighting(frequency, (double[][])null);
    }

    /** aWeighting with measured inputs; the value is the plain result.
     * @param frequency measured frequency
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult aWeighting(Measured frequency, double[][] correlation) {
        return aWeightingPropagate(new double[]{frequency.value()}, new double[]{frequency.stdDev()}, correlation);
    }

    /** aWeighting with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult aWeightingPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("a_weighting", "aWeighting", null, new String[]{"frequency"}, values, stdDevs, correlation);
    }

    /** cWeighting with measured inputs; the value is the plain result.
     * @param frequency measured frequency
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult cWeighting(Measured frequency) {
        return cWeighting(frequency, (double[][])null);
    }

    /** cWeighting with measured inputs; the value is the plain result.
     * @param frequency measured frequency
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult cWeighting(Measured frequency, double[][] correlation) {
        return cWeightingPropagate(new double[]{frequency.value()}, new double[]{frequency.stdDev()}, correlation);
    }

    /** cWeighting with measured inputs; the value is the plain result.
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult cWeightingPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("c_weighting", "cWeighting", null, new String[]{"frequency"}, values, stdDevs, correlation);
    }

    /** frequencyWeighting with measured inputs; the value is the plain result.
     * @param weighting the weighting selector, as in the plain call
     * @param frequency measured frequency
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult frequencyWeighting(int weighting, Measured frequency) {
        return frequencyWeighting(weighting, frequency, (double[][])null);
    }

    /** frequencyWeighting with measured inputs; the value is the plain result.
     * @param weighting the weighting selector, as in the plain call
     * @param frequency measured frequency
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult frequencyWeighting(int weighting, Measured frequency, double[][] correlation) {
        return frequencyWeightingPropagate(weighting, new double[]{frequency.value()}, new double[]{frequency.stdDev()}, correlation);
    }

    /** frequencyWeighting with measured inputs; the value is the plain result.
     * @param weighting the weighting selector, as in the plain call
     * @param values the nominal inputs, in plain-call order
     * @param stdDevs the standard deviations, in the same order
     * @param correlation correlation matrix of the inputs, or null for the identity
     * @return the value, standard deviation, gradient and warnings
     * @throws AcousticsException if the C library rejects the call
     */
    public static MeasuredResult frequencyWeightingPropagate(int weighting, double[] values, double[] stdDevs, double[][] correlation) {
        return Native.propagate("frequency_weighting", "frequencyWeighting", weighting, new String[]{"frequency"}, values, stdDevs, correlation);
    }
    // END GENERATED MEASURED OVERLOADS
}
