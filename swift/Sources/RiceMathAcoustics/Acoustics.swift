// DO NOT EDIT. Made by tools/gen_swift.py from the C headers.
// Run python3 -I tools/gen_swift.py to make this file again.

import CRiceMathAcoustics

/// The sound functions of the C library. Each function calls one C function.
public enum Acoustics {
    /// Calls the C function `rm_acoustics_db_from_power_ratio`. Throws `AcousticsError` when the library rejects an input.
    public static func dbFromPowerRatio(ratio: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_db_from_power_ratio(ratio, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_db_from_power_ratio_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func dbFromPowerRatio(ratio: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_db_from_power_ratio_f32(ratio, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_db_from_amplitude_ratio`. Throws `AcousticsError` when the library rejects an input.
    public static func dbFromAmplitudeRatio(ratio: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_db_from_amplitude_ratio(ratio, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_db_from_amplitude_ratio_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func dbFromAmplitudeRatio(ratio: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_db_from_amplitude_ratio_f32(ratio, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_power_ratio_from_db`. Throws `AcousticsError` when the library rejects an input.
    public static func powerRatioFromDb(level: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_power_ratio_from_db(level, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_power_ratio_from_db_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func powerRatioFromDb(level: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_power_ratio_from_db_f32(level, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_amplitude_ratio_from_db`. Throws `AcousticsError` when the library rejects an input.
    public static func amplitudeRatioFromDb(level: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_amplitude_ratio_from_db(level, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_amplitude_ratio_from_db_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func amplitudeRatioFromDb(level: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_amplitude_ratio_from_db_f32(level, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_db_sum`. Throws `AcousticsError` when the library rejects an input.
    public static func dbSum(levels: [Double]) throws -> Double {
        let levelsC = Native.copy(levels)
        defer { levelsC.deallocate() }
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_db_sum(levelsC, levels.count, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_db_sum_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func dbSum(levels: [Float]) throws -> Float {
        let levelsC = Native.copy(levels)
        defer { levelsC.deallocate() }
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_db_sum_f32(levelsC, levels.count, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_db_mean`. Throws `AcousticsError` when the library rejects an input.
    public static func dbMean(levels: [Double]) throws -> Double {
        let levelsC = Native.copy(levels)
        defer { levelsC.deallocate() }
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_db_mean(levelsC, levels.count, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_db_mean_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func dbMean(levels: [Float]) throws -> Float {
        let levelsC = Native.copy(levels)
        defer { levelsC.deallocate() }
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_db_mean_f32(levelsC, levels.count, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_db_difference`. Throws `AcousticsError` when the library rejects an input.
    public static func dbDifference(total: Double, background: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_db_difference(total, background, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_db_difference_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func dbDifference(total: Float, background: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_db_difference_f32(total, background, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_speed_of_sound_air`. Throws `AcousticsError` when the library rejects an input.
    public static func speedOfSoundAir(temperature: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_speed_of_sound_air(temperature, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_speed_of_sound_air_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func speedOfSoundAir(temperature: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_speed_of_sound_air_f32(temperature, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_air_density`. Throws `AcousticsError` when the library rejects an input.
    public static func airDensity(temperature: Double, pressure: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_air_density(temperature, pressure, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_air_density_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func airDensity(temperature: Float, pressure: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_air_density_f32(temperature, pressure, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_characteristic_impedance_air`. Throws `AcousticsError` when the library rejects an input.
    public static func characteristicImpedanceAir(temperature: Double, pressure: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_characteristic_impedance_air(temperature, pressure, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_characteristic_impedance_air_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func characteristicImpedanceAir(temperature: Float, pressure: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_characteristic_impedance_air_f32(temperature, pressure, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_wavelength`. Throws `AcousticsError` when the library rejects an input.
    public static func wavelength(speed: Double, frequency: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_wavelength(speed, frequency, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_wavelength_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func wavelength(speed: Float, frequency: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_wavelength_f32(speed, frequency, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_mass_law_normal`. Throws `AcousticsError` when the library rejects an input.
    public static func massLawNormal(surfaceMass: Double, frequency: Double, impedance: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_mass_law_normal(surfaceMass, frequency, impedance, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_mass_law_normal_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func massLawNormal(surfaceMass: Float, frequency: Float, impedance: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_mass_law_normal_f32(surfaceMass, frequency, impedance, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_mass_law_diffuse`. Throws `AcousticsError` when the library rejects an input.
    public static func massLawDiffuse(surfaceMass: Double, frequency: Double, impedance: Double, limitAngle: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_mass_law_diffuse(surfaceMass, frequency, impedance, limitAngle, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_mass_law_diffuse_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func massLawDiffuse(surfaceMass: Float, frequency: Float, impedance: Float, limitAngle: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_mass_law_diffuse_f32(surfaceMass, frequency, impedance, limitAngle, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_critical_frequency`. Throws `AcousticsError` when the library rejects an input.
    public static func criticalFrequency(speed: Double, thickness: Double, youngModulus: Double, density: Double, poissonRatio: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_critical_frequency(speed, thickness, youngModulus, density, poissonRatio, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_critical_frequency_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func criticalFrequency(speed: Float, thickness: Float, youngModulus: Float, density: Float, poissonRatio: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_critical_frequency_f32(speed, thickness, youngModulus, density, poissonRatio, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_exact_centre_frequency`. Throws `AcousticsError` when the library rejects an input.
    public static func exactCentreFrequency(fraction: UInt32, index: Int32) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_exact_centre_frequency(fraction, index, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_exact_centre_frequency_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func exactCentreFrequencyF32(fraction: UInt32, index: Int32) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_exact_centre_frequency_f32(fraction, index, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_band_edges`. Throws `AcousticsError` when the library rejects an input.
    public static func bandEdges(fraction: UInt32, index: Int32) throws -> Band {
        var out = rm_acoustics_band()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_band_edges(fraction, index, &out, &detail)
        try Native.check(status, detail)
        return Band(lower: out.lower, centre: out.centre, upper: out.upper)
    }

    /// Calls the C function `rm_acoustics_band_edges_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func bandEdgesF32(fraction: UInt32, index: Int32) throws -> BandFloat {
        var out = rm_acoustics_band_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_band_edges_f32(fraction, index, &out, &detail)
        try Native.check(status, detail)
        return BandFloat(lower: out.lower, centre: out.centre, upper: out.upper)
    }

    /// Calls the C function `rm_acoustics_band_index`. Throws `AcousticsError` when the library rejects an input.
    public static func bandIndex(fraction: UInt32, frequency: Double) throws -> Int32 {
        var out = Int32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_band_index(fraction, frequency, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_band_index_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func bandIndex(fraction: UInt32, frequency: Float) throws -> Int32 {
        var out = Int32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_band_index_f32(fraction, frequency, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_a_weighting`. Throws `AcousticsError` when the library rejects an input.
    public static func aWeighting(frequency: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_a_weighting(frequency, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_a_weighting_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func aWeighting(frequency: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_a_weighting_f32(frequency, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_c_weighting`. Throws `AcousticsError` when the library rejects an input.
    public static func cWeighting(frequency: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_c_weighting(frequency, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_c_weighting_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func cWeighting(frequency: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_c_weighting_f32(frequency, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_frequency_weighting`. Throws `AcousticsError` when the library rejects an input.
    public static func frequencyWeighting(weighting: Int32, frequency: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_frequency_weighting(weighting, frequency, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_frequency_weighting_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func frequencyWeighting(weighting: Int32, frequency: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_frequency_weighting_f32(weighting, frequency, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_equivalent_level`. Throws `AcousticsError` when the library rejects an input.
    public static func equivalentLevel(pressures: [Double], reference: Double) throws -> Double {
        let pressuresC = Native.copy(pressures)
        defer { pressuresC.deallocate() }
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_equivalent_level(pressuresC, pressures.count, reference, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_equivalent_level_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func equivalentLevel(pressures: [Float], reference: Float) throws -> Float {
        let pressuresC = Native.copy(pressures)
        defer { pressuresC.deallocate() }
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_equivalent_level_f32(pressuresC, pressures.count, reference, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_exposure_level`. Throws `AcousticsError` when the library rejects an input.
    public static func exposureLevel(pressures: [Double], sampleRate: Double, reference: Double) throws -> Double {
        let pressuresC = Native.copy(pressures)
        defer { pressuresC.deallocate() }
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_exposure_level(pressuresC, pressures.count, sampleRate, reference, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_exposure_level_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func exposureLevel(pressures: [Float], sampleRate: Float, reference: Float) throws -> Float {
        let pressuresC = Native.copy(pressures)
        defer { pressuresC.deallocate() }
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_exposure_level_f32(pressuresC, pressures.count, sampleRate, reference, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_exposure_level_from_leq`. Throws `AcousticsError` when the library rejects an input.
    public static func exposureLevelFromLeq(leq: Double, duration: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_exposure_level_from_leq(leq, duration, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_exposure_level_from_leq_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func exposureLevelFromLeq(leq: Float, duration: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_exposure_level_from_leq_f32(leq, duration, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_exceedance_level`. Throws `AcousticsError` when the library rejects an input.
    public static func exceedanceLevel(levels: inout [Double], percent: Double) throws -> Double {
        let levelsC = Native.copy(levels)
        defer { levelsC.deallocate() }
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_exceedance_level(levelsC, levels.count, percent, &out, &detail)
        try Native.check(status, detail)
        levels = Native.read(levelsC, levels.count)
        return out
    }

    /// Calls the C function `rm_acoustics_exceedance_level_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func exceedanceLevel(levels: inout [Float], percent: Float) throws -> Float {
        let levelsC = Native.copy(levels)
        defer { levelsC.deallocate() }
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_exceedance_level_f32(levelsC, levels.count, percent, &out, &detail)
        try Native.check(status, detail)
        levels = Native.read(levelsC, levels.count)
        return out
    }

    /// Calls the C function `rm_acoustics_absorption_area`. Throws `AcousticsError` when the library rejects an input.
    public static func absorptionArea(areas: [Double], coefficients: [Double]) throws -> Double {
        let areasC = Native.copy(areas)
        defer { areasC.deallocate() }
        let coefficientsC = Native.copy(coefficients)
        defer { coefficientsC.deallocate() }
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_absorption_area(areasC, areas.count, coefficientsC, coefficients.count, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_absorption_area_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func absorptionArea(areas: [Float], coefficients: [Float]) throws -> Float {
        let areasC = Native.copy(areas)
        defer { areasC.deallocate() }
        let coefficientsC = Native.copy(coefficients)
        defer { coefficientsC.deallocate() }
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_absorption_area_f32(areasC, areas.count, coefficientsC, coefficients.count, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_mean_absorption_coefficient`. Throws `AcousticsError` when the library rejects an input.
    public static func meanAbsorptionCoefficient(areas: [Double], coefficients: [Double]) throws -> Double {
        let areasC = Native.copy(areas)
        defer { areasC.deallocate() }
        let coefficientsC = Native.copy(coefficients)
        defer { coefficientsC.deallocate() }
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_mean_absorption_coefficient(areasC, areas.count, coefficientsC, coefficients.count, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_mean_absorption_coefficient_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func meanAbsorptionCoefficient(areas: [Float], coefficients: [Float]) throws -> Float {
        let areasC = Native.copy(areas)
        defer { areasC.deallocate() }
        let coefficientsC = Native.copy(coefficients)
        defer { coefficientsC.deallocate() }
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_mean_absorption_coefficient_f32(areasC, areas.count, coefficientsC, coefficients.count, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_sabine_reverberation_time`. Throws `AcousticsError` when the library rejects an input.
    public static func sabineReverberationTime(volume: Double, absorptionArea: Double, speed: Double, attenuation: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_sabine_reverberation_time(volume, absorptionArea, speed, attenuation, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_sabine_reverberation_time_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func sabineReverberationTime(volume: Float, absorptionArea: Float, speed: Float, attenuation: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_sabine_reverberation_time_f32(volume, absorptionArea, speed, attenuation, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_eyring_reverberation_time`. Throws `AcousticsError` when the library rejects an input.
    public static func eyringReverberationTime(volume: Double, surfaceArea: Double, meanCoefficient: Double, speed: Double, attenuation: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_eyring_reverberation_time(volume, surfaceArea, meanCoefficient, speed, attenuation, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_eyring_reverberation_time_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func eyringReverberationTime(volume: Float, surfaceArea: Float, meanCoefficient: Float, speed: Float, attenuation: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_eyring_reverberation_time_f32(volume, surfaceArea, meanCoefficient, speed, attenuation, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_millington_reverberation_time`. Throws `AcousticsError` when the library rejects an input.
    public static func millingtonReverberationTime(volume: Double, areas: [Double], coefficients: [Double], speed: Double, attenuation: Double) throws -> Double {
        let areasC = Native.copy(areas)
        defer { areasC.deallocate() }
        let coefficientsC = Native.copy(coefficients)
        defer { coefficientsC.deallocate() }
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_millington_reverberation_time(volume, areasC, areas.count, coefficientsC, coefficients.count, speed, attenuation, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_millington_reverberation_time_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func millingtonReverberationTime(volume: Float, areas: [Float], coefficients: [Float], speed: Float, attenuation: Float) throws -> Float {
        let areasC = Native.copy(areas)
        defer { areasC.deallocate() }
        let coefficientsC = Native.copy(coefficients)
        defer { coefficientsC.deallocate() }
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_millington_reverberation_time_f32(volume, areasC, areas.count, coefficientsC, coefficients.count, speed, attenuation, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_schroeder_decay`. Throws `AcousticsError` when the library rejects an input.
    public static func schroederDecay(impulse: [Double], outLen: Int) throws -> [Double] {
        let impulseC = Native.copy(impulse)
        defer { impulseC.deallocate() }
        _ = try Native.size(outLen, "out")
        let outC = Native.buffer(outLen, Double(0))
        defer { outC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_schroeder_decay(impulseC, impulse.count, outC, outLen, &detail)
        try Native.check(status, detail)
        return Native.read(outC, outLen)
    }

    /// Calls the C function `rm_acoustics_schroeder_decay_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func schroederDecay(impulse: [Float], outLen: Int) throws -> [Float] {
        let impulseC = Native.copy(impulse)
        defer { impulseC.deallocate() }
        _ = try Native.size(outLen, "out")
        let outC = Native.buffer(outLen, Float(0))
        defer { outC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_schroeder_decay_f32(impulseC, impulse.count, outC, outLen, &detail)
        try Native.check(status, detail)
        return Native.read(outC, outLen)
    }

    /// Calls the C function `rm_acoustics_decay_time`. Throws `AcousticsError` when the library rejects an input.
    public static func decayTime(impulse: [Double], sampleRate: Double, range: Int32) throws -> Double {
        let impulseC = Native.copy(impulse)
        defer { impulseC.deallocate() }
        let scratchLen = impulse.count
        let scratchC = Native.buffer(scratchLen, Double(0))
        defer { scratchC.deallocate() }
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_decay_time(impulseC, impulse.count, sampleRate, range, scratchC, scratchLen, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_decay_time_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func decayTime(impulse: [Float], sampleRate: Float, range: Int32) throws -> Float {
        let impulseC = Native.copy(impulse)
        defer { impulseC.deallocate() }
        let scratchLen = impulse.count
        let scratchC = Native.buffer(scratchLen, Float(0))
        defer { scratchC.deallocate() }
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_decay_time_f32(impulseC, impulse.count, sampleRate, range, scratchC, scratchLen, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_decay_time_between`. Throws `AcousticsError` when the library rejects an input.
    public static func decayTimeBetween(impulse: [Double], sampleRate: Double, startDb: Double, endDb: Double) throws -> Double {
        let impulseC = Native.copy(impulse)
        defer { impulseC.deallocate() }
        let scratchLen = impulse.count
        let scratchC = Native.buffer(scratchLen, Double(0))
        defer { scratchC.deallocate() }
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_decay_time_between(impulseC, impulse.count, sampleRate, startDb, endDb, scratchC, scratchLen, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_decay_time_between_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func decayTimeBetween(impulse: [Float], sampleRate: Float, startDb: Float, endDb: Float) throws -> Float {
        let impulseC = Native.copy(impulse)
        defer { impulseC.deallocate() }
        let scratchLen = impulse.count
        let scratchC = Native.buffer(scratchLen, Float(0))
        defer { scratchC.deallocate() }
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_decay_time_between_f32(impulseC, impulse.count, sampleRate, startDb, endDb, scratchC, scratchLen, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_clarity`. Throws `AcousticsError` when the library rejects an input.
    public static func clarity(impulse: [Double], sampleRate: Double, earlyTime: Double) throws -> Double {
        let impulseC = Native.copy(impulse)
        defer { impulseC.deallocate() }
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_clarity(impulseC, impulse.count, sampleRate, earlyTime, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_clarity_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func clarity(impulse: [Float], sampleRate: Float, earlyTime: Float) throws -> Float {
        let impulseC = Native.copy(impulse)
        defer { impulseC.deallocate() }
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_clarity_f32(impulseC, impulse.count, sampleRate, earlyTime, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_definition`. Throws `AcousticsError` when the library rejects an input.
    public static func definition(impulse: [Double], sampleRate: Double, earlyTime: Double) throws -> Double {
        let impulseC = Native.copy(impulse)
        defer { impulseC.deallocate() }
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_definition(impulseC, impulse.count, sampleRate, earlyTime, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_definition_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func definition(impulse: [Float], sampleRate: Float, earlyTime: Float) throws -> Float {
        let impulseC = Native.copy(impulse)
        defer { impulseC.deallocate() }
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_definition_f32(impulseC, impulse.count, sampleRate, earlyTime, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_centre_time`. Throws `AcousticsError` when the library rejects an input.
    public static func centreTime(impulse: [Double], sampleRate: Double) throws -> Double {
        let impulseC = Native.copy(impulse)
        defer { impulseC.deallocate() }
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_centre_time(impulseC, impulse.count, sampleRate, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_centre_time_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func centreTime(impulse: [Float], sampleRate: Float) throws -> Float {
        let impulseC = Native.copy(impulse)
        defer { impulseC.deallocate() }
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_centre_time_f32(impulseC, impulse.count, sampleRate, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_molar_mass_humid_air`. Throws `AcousticsError` when the library rejects an input.
    public static func molarMassHumidAir(vapourFraction: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_molar_mass_humid_air(vapourFraction, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_molar_mass_humid_air_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func molarMassHumidAir(vapourFraction: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_molar_mass_humid_air_f32(vapourFraction, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_heat_capacity_ratio_humid_air`. Throws `AcousticsError` when the library rejects an input.
    public static func heatCapacityRatioHumidAir(vapourFraction: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_heat_capacity_ratio_humid_air(vapourFraction, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_heat_capacity_ratio_humid_air_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func heatCapacityRatioHumidAir(vapourFraction: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_heat_capacity_ratio_humid_air_f32(vapourFraction, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_speed_of_sound_humid_air`. Throws `AcousticsError` when the library rejects an input.
    public static func speedOfSoundHumidAir(temperature: Double, vapourFraction: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_speed_of_sound_humid_air(temperature, vapourFraction, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_speed_of_sound_humid_air_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func speedOfSoundHumidAir(temperature: Float, vapourFraction: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_speed_of_sound_humid_air_f32(temperature, vapourFraction, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_humid_air_density`. Throws `AcousticsError` when the library rejects an input.
    public static func humidAirDensity(temperature: Double, pressure: Double, vapourFraction: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_humid_air_density(temperature, pressure, vapourFraction, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_humid_air_density_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func humidAirDensity(temperature: Float, pressure: Float, vapourFraction: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_humid_air_density_f32(temperature, pressure, vapourFraction, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_band_filter`. Throws `AcousticsError` when the library rejects an input.
    public static func bandFilter(fraction: UInt32, index: Int32, order: UInt32, sampleRate: Double, sos: inout [Double]) throws -> Int {
        let sosC = Native.copy(sos)
        defer { sosC.deallocate() }
        var out = Int()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_band_filter(fraction, index, order, sampleRate, sosC, sos.count / 6, &out, &detail)
        try Native.check(status, detail)
        sos = Native.read(sosC, sos.count)
        return out
    }

    /// Calls the C function `rm_acoustics_band_filter_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func bandFilter(fraction: UInt32, index: Int32, order: UInt32, sampleRate: Float, sos: inout [Float]) throws -> Int {
        let sosC = Native.copy(sos)
        defer { sosC.deallocate() }
        var out = Int()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_band_filter_f32(fraction, index, order, sampleRate, sosC, sos.count / 6, &out, &detail)
        try Native.check(status, detail)
        sos = Native.read(sosC, sos.count)
        return out
    }

    /// Calls the C function `rm_acoustics_exponential_mean_squares`. Throws `AcousticsError` when the library rejects an input.
    public static func exponentialMeanSquares(pressures: [Double], sampleRate: Double, timeConstant: Double, outLen: Int) throws -> [Double] {
        let pressuresC = Native.copy(pressures)
        defer { pressuresC.deallocate() }
        _ = try Native.size(outLen, "out")
        let outC = Native.buffer(outLen, Double(0))
        defer { outC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_exponential_mean_squares(pressuresC, pressures.count, sampleRate, timeConstant, outC, outLen, &detail)
        try Native.check(status, detail)
        return Native.read(outC, outLen)
    }

    /// Calls the C function `rm_acoustics_exponential_mean_squares_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func exponentialMeanSquares(pressures: [Float], sampleRate: Float, timeConstant: Float, outLen: Int) throws -> [Float] {
        let pressuresC = Native.copy(pressures)
        defer { pressuresC.deallocate() }
        _ = try Native.size(outLen, "out")
        let outC = Native.buffer(outLen, Float(0))
        defer { outC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_exponential_mean_squares_f32(pressuresC, pressures.count, sampleRate, timeConstant, outC, outLen, &detail)
        try Native.check(status, detail)
        return Native.read(outC, outLen)
    }

    /// Calls the C function `rm_acoustics_max_time_weighted_level`. Throws `AcousticsError` when the library rejects an input.
    public static func maxTimeWeightedLevel(pressures: [Double], sampleRate: Double, timeConstant: Double, reference: Double) throws -> Double {
        let pressuresC = Native.copy(pressures)
        defer { pressuresC.deallocate() }
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_max_time_weighted_level(pressuresC, pressures.count, sampleRate, timeConstant, reference, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_max_time_weighted_level_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func maxTimeWeightedLevel(pressures: [Float], sampleRate: Float, timeConstant: Float, reference: Float) throws -> Float {
        let pressuresC = Native.copy(pressures)
        defer { pressuresC.deallocate() }
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_max_time_weighted_level_f32(pressuresC, pressures.count, sampleRate, timeConstant, reference, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_peak_level`. Throws `AcousticsError` when the library rejects an input.
    public static func peakLevel(pressures: [Double], reference: Double) throws -> Double {
        let pressuresC = Native.copy(pressures)
        defer { pressuresC.deallocate() }
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_peak_level(pressuresC, pressures.count, reference, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_peak_level_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func peakLevel(pressures: [Float], reference: Float) throws -> Float {
        let pressuresC = Native.copy(pressures)
        defer { pressuresC.deallocate() }
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_peak_level_f32(pressuresC, pressures.count, reference, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_daily_exposure_level`. Throws `AcousticsError` when the library rejects an input.
    public static func dailyExposureLevel(levels: [Double], durations: [Double], referenceDuration: Double) throws -> Double {
        let levelsC = Native.copy(levels)
        defer { levelsC.deallocate() }
        let durationsC = Native.copy(durations)
        defer { durationsC.deallocate() }
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_daily_exposure_level(levelsC, levels.count, durationsC, durations.count, referenceDuration, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_daily_exposure_level_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func dailyExposureLevel(levels: [Float], durations: [Float], referenceDuration: Float) throws -> Float {
        let levelsC = Native.copy(levels)
        defer { levelsC.deallocate() }
        let durationsC = Native.copy(durations)
        defer { durationsC.deallocate() }
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_daily_exposure_level_f32(levelsC, levels.count, durationsC, durations.count, referenceDuration, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_noise_dose`. Throws `AcousticsError` when the library rejects an input.
    public static func noiseDose(levels: [Double], durations: [Double], criterionLevel: Double, criterionDuration: Double, exchangeRate: Double, threshold: Double) throws -> Double {
        let levelsC = Native.copy(levels)
        defer { levelsC.deallocate() }
        let durationsC = Native.copy(durations)
        defer { durationsC.deallocate() }
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_noise_dose(levelsC, levels.count, durationsC, durations.count, criterionLevel, criterionDuration, exchangeRate, threshold, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_noise_dose_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func noiseDose(levels: [Float], durations: [Float], criterionLevel: Float, criterionDuration: Float, exchangeRate: Float, threshold: Float) throws -> Float {
        let levelsC = Native.copy(levels)
        defer { levelsC.deallocate() }
        let durationsC = Native.copy(durations)
        defer { durationsC.deallocate() }
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_noise_dose_f32(levelsC, levels.count, durationsC, durations.count, criterionLevel, criterionDuration, exchangeRate, threshold, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_allowed_duration`. Throws `AcousticsError` when the library rejects an input.
    public static func allowedDuration(level: Double, criterionLevel: Double, criterionDuration: Double, exchangeRate: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_allowed_duration(level, criterionLevel, criterionDuration, exchangeRate, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_allowed_duration_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func allowedDuration(level: Float, criterionLevel: Float, criterionDuration: Float, exchangeRate: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_allowed_duration_f32(level, criterionLevel, criterionDuration, exchangeRate, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_dose_to_twa`. Throws `AcousticsError` when the library rejects an input.
    public static func doseToTwa(dose: Double, criterionLevel: Double, exchangeRate: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_dose_to_twa(dose, criterionLevel, exchangeRate, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_dose_to_twa_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func doseToTwa(dose: Float, criterionLevel: Float, exchangeRate: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_dose_to_twa_f32(dose, criterionLevel, exchangeRate, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_sabine_absorption_area`. Throws `AcousticsError` when the library rejects an input.
    public static func sabineAbsorptionArea(volume: Double, reverberationTime: Double, speed: Double, attenuation: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_sabine_absorption_area(volume, reverberationTime, speed, attenuation, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_sabine_absorption_area_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func sabineAbsorptionArea(volume: Float, reverberationTime: Float, speed: Float, attenuation: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_sabine_absorption_area_f32(volume, reverberationTime, speed, attenuation, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_eyring_mean_coefficient`. Throws `AcousticsError` when the library rejects an input.
    public static func eyringMeanCoefficient(volume: Double, surfaceArea: Double, reverberationTime: Double, speed: Double, attenuation: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_eyring_mean_coefficient(volume, surfaceArea, reverberationTime, speed, attenuation, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_eyring_mean_coefficient_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func eyringMeanCoefficient(volume: Float, surfaceArea: Float, reverberationTime: Float, speed: Float, attenuation: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_eyring_mean_coefficient_f32(volume, surfaceArea, reverberationTime, speed, attenuation, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_room_constant`. Throws `AcousticsError` when the library rejects an input.
    public static func roomConstant(absorptionArea: Double, meanCoefficient: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_room_constant(absorptionArea, meanCoefficient, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_room_constant_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func roomConstant(absorptionArea: Float, meanCoefficient: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_room_constant_f32(absorptionArea, meanCoefficient, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_critical_distance`. Throws `AcousticsError` when the library rejects an input.
    public static func criticalDistance(directivity: Double, roomConstant: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_critical_distance(directivity, roomConstant, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_critical_distance_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func criticalDistance(directivity: Float, roomConstant: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_critical_distance_f32(directivity, roomConstant, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_direct_reverberant_level`. Throws `AcousticsError` when the library rejects an input.
    public static func directReverberantLevel(powerLevel: Double, directivity: Double, distance: Double, roomConstant: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_direct_reverberant_level(powerLevel, directivity, distance, roomConstant, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_direct_reverberant_level_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func directReverberantLevel(powerLevel: Float, directivity: Float, distance: Float, roomConstant: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_direct_reverberant_level_f32(powerLevel, directivity, distance, roomConstant, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_schroeder_frequency`. Throws `AcousticsError` when the library rejects an input.
    public static func schroederFrequency(reverberationTime: Double, volume: Double, speed: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_schroeder_frequency(reverberationTime, volume, speed, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_schroeder_frequency_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func schroederFrequency(reverberationTime: Float, volume: Float, speed: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_schroeder_frequency_f32(reverberationTime, volume, speed, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_rectangular_mode_frequency`. Throws `AcousticsError` when the library rejects an input.
    public static func rectangularModeFrequency(lengths: [Double], orders: [UInt32], speed: Double) throws -> Double {
        let lengthsC = Native.copy(lengths)
        defer { lengthsC.deallocate() }
        let ordersC = Native.copy(orders)
        defer { ordersC.deallocate() }
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_rectangular_mode_frequency(lengthsC, lengths.count, ordersC, orders.count, speed, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_rectangular_mode_frequency_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func rectangularModeFrequency(lengths: [Float], orders: [UInt32], speed: Float) throws -> Float {
        let lengthsC = Native.copy(lengths)
        defer { lengthsC.deallocate() }
        let ordersC = Native.copy(orders)
        defer { ordersC.deallocate() }
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_rectangular_mode_frequency_f32(lengthsC, lengths.count, ordersC, orders.count, speed, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_mode_count`. Throws `AcousticsError` when the library rejects an input.
    public static func modeCount(volume: Double, area: Double, edgeLength: Double, frequency: Double, speed: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_mode_count(volume, area, edgeLength, frequency, speed, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_mode_count_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func modeCount(volume: Float, area: Float, edgeLength: Float, frequency: Float, speed: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_mode_count_f32(volume, area, edgeLength, frequency, speed, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_modal_density`. Throws `AcousticsError` when the library rejects an input.
    public static func modalDensity(volume: Double, area: Double, edgeLength: Double, frequency: Double, speed: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_modal_density(volume, area, edgeLength, frequency, speed, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_modal_density_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func modalDensity(volume: Float, area: Float, edgeLength: Float, frequency: Float, speed: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_modal_density_f32(volume, area, edgeLength, frequency, speed, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_mean_free_path`. Throws `AcousticsError` when the library rejects an input.
    public static func meanFreePath(volume: Double, area: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_mean_free_path(volume, area, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_mean_free_path_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func meanFreePath(volume: Float, area: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_mean_free_path_f32(volume, area, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_fitzroy_reverberation_time`. Throws `AcousticsError` when the library rejects an input.
    public static func fitzroyReverberationTime(volume: Double, areas: [Double], coefficients: [Double], speed: Double) throws -> Double {
        let areasC = Native.copy(areas)
        defer { areasC.deallocate() }
        let coefficientsC = Native.copy(coefficients)
        defer { coefficientsC.deallocate() }
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_fitzroy_reverberation_time(volume, areasC, areas.count, coefficientsC, coefficients.count, speed, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_fitzroy_reverberation_time_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func fitzroyReverberationTime(volume: Float, areas: [Float], coefficients: [Float], speed: Float) throws -> Float {
        let areasC = Native.copy(areas)
        defer { areasC.deallocate() }
        let coefficientsC = Native.copy(coefficients)
        defer { coefficientsC.deallocate() }
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_fitzroy_reverberation_time_f32(volume, areasC, areas.count, coefficientsC, coefficients.count, speed, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_weighting_filter`. Throws `AcousticsError` when the library rejects an input.
    public static func weightingFilter(weighting: Int32, sampleRate: Double, sos: inout [Double]) throws -> Int {
        let sosC = Native.copy(sos)
        defer { sosC.deallocate() }
        var out = Int()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_weighting_filter(weighting, sampleRate, sosC, sos.count / 6, &out, &detail)
        try Native.check(status, detail)
        sos = Native.read(sosC, sos.count)
        return out
    }

    /// Calls the C function `rm_acoustics_weighting_filter_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func weightingFilter(weighting: Int32, sampleRate: Float, sos: inout [Float]) throws -> Int {
        let sosC = Native.copy(sos)
        defer { sosC.deallocate() }
        var out = Int()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_weighting_filter_f32(weighting, sampleRate, sosC, sos.count / 6, &out, &detail)
        try Native.check(status, detail)
        sos = Native.read(sosC, sos.count)
        return out
    }

    /// Calls the C function `rm_acoustics_sos_response_db`. Throws `AcousticsError` when the library rejects an input.
    public static func sosResponseDb(sos: [Double], frequency: Double, sampleRate: Double) throws -> Double {
        let sosC = Native.copy(sos)
        defer { sosC.deallocate() }
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_sos_response_db(sosC, sos.count / 6, frequency, sampleRate, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_sos_response_db_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func sosResponseDb(sos: [Float], frequency: Float, sampleRate: Float) throws -> Float {
        let sosC = Native.copy(sos)
        defer { sosC.deallocate() }
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_sos_response_db_f32(sosC, sos.count / 6, frequency, sampleRate, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_sos_filter`. Throws `AcousticsError` when the library rejects an input.
    public static func sosFilter(sos: [Double], state: inout [Double], input: [Double], outLen: Int) throws -> [Double] {
        let sosC = Native.copy(sos)
        defer { sosC.deallocate() }
        let stateC = Native.copy(state)
        defer { stateC.deallocate() }
        let inputC = Native.copy(input)
        defer { inputC.deallocate() }
        _ = try Native.size(outLen, "out")
        let outC = Native.buffer(outLen, Double(0))
        defer { outC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_sos_filter(sosC, sos.count / 6, stateC, state.count / 2, inputC, input.count, outC, outLen, &detail)
        try Native.check(status, detail)
        state = Native.read(stateC, state.count)
        return Native.read(outC, outLen)
    }

    /// Calls the C function `rm_acoustics_sos_filter_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func sosFilter(sos: [Float], state: inout [Float], input: [Float], outLen: Int) throws -> [Float] {
        let sosC = Native.copy(sos)
        defer { sosC.deallocate() }
        let stateC = Native.copy(state)
        defer { stateC.deallocate() }
        let inputC = Native.copy(input)
        defer { inputC.deallocate() }
        _ = try Native.size(outLen, "out")
        let outC = Native.buffer(outLen, Float(0))
        defer { outC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_sos_filter_f32(sosC, sos.count / 6, stateC, state.count / 2, inputC, input.count, outC, outLen, &detail)
        try Native.check(status, detail)
        state = Native.read(stateC, state.count)
        return Native.read(outC, outLen)
    }

    /// Calls the C function `rm_acoustics_weighted_band_levels`. Throws `AcousticsError` when the library rejects an input.
    public static func weightedBandLevels(weighting: Int32, fraction: UInt32, firstIndex: Int32, bandLevels: [Double], outLen: Int) throws -> [Double] {
        let bandLevelsC = Native.copy(bandLevels)
        defer { bandLevelsC.deallocate() }
        _ = try Native.size(outLen, "out")
        let outC = Native.buffer(outLen, Double(0))
        defer { outC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_weighted_band_levels(weighting, fraction, firstIndex, bandLevelsC, bandLevels.count, outC, outLen, &detail)
        try Native.check(status, detail)
        return Native.read(outC, outLen)
    }

    /// Calls the C function `rm_acoustics_weighted_band_levels_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func weightedBandLevels(weighting: Int32, fraction: UInt32, firstIndex: Int32, bandLevels: [Float], outLen: Int) throws -> [Float] {
        let bandLevelsC = Native.copy(bandLevels)
        defer { bandLevelsC.deallocate() }
        _ = try Native.size(outLen, "out")
        let outC = Native.buffer(outLen, Float(0))
        defer { outC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_weighted_band_levels_f32(weighting, fraction, firstIndex, bandLevelsC, bandLevels.count, outC, outLen, &detail)
        try Native.check(status, detail)
        return Native.read(outC, outLen)
    }

    /// Calls the C function `rm_acoustics_weighted_total_level`. Throws `AcousticsError` when the library rejects an input.
    public static func weightedTotalLevel(weighting: Int32, fraction: UInt32, firstIndex: Int32, bandLevels: [Double]) throws -> Double {
        let bandLevelsC = Native.copy(bandLevels)
        defer { bandLevelsC.deallocate() }
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_weighted_total_level(weighting, fraction, firstIndex, bandLevelsC, bandLevels.count, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_weighted_total_level_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func weightedTotalLevel(weighting: Int32, fraction: UInt32, firstIndex: Int32, bandLevels: [Float]) throws -> Float {
        let bandLevelsC = Native.copy(bandLevels)
        defer { bandLevelsC.deallocate() }
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_weighted_total_level_f32(weighting, fraction, firstIndex, bandLevelsC, bandLevels.count, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_highest_band_index`. Throws `AcousticsError` when the library rejects an input.
    public static func highestBandIndex(fraction: UInt32, sampleRate: Double) throws -> Int32 {
        var out = Int32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_highest_band_index(fraction, sampleRate, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_highest_band_index_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func highestBandIndex(fraction: UInt32, sampleRate: Float) throws -> Int32 {
        var out = Int32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_highest_band_index_f32(fraction, sampleRate, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_calibration_factor`. Throws `AcousticsError` when the library rejects an input.
    public static func calibrationFactor(samples: [Double], knownRms: Double) throws -> Double {
        let samplesC = Native.copy(samples)
        defer { samplesC.deallocate() }
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_calibration_factor(samplesC, samples.count, knownRms, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_calibration_factor_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func calibrationFactor(samples: [Float], knownRms: Float) throws -> Float {
        let samplesC = Native.copy(samples)
        defer { samplesC.deallocate() }
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_calibration_factor_f32(samplesC, samples.count, knownRms, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_calibration_level_u`. Throws `AcousticsError` when the library rejects an input.
    public static func calibrationLevelU(calibration: Double, calibrationU: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_calibration_level_u(calibration, calibrationU, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_calibration_level_u_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func calibrationLevelU(calibration: Float, calibrationU: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_calibration_level_u_f32(calibration, calibrationU, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_band_bank_design`. Throws `AcousticsError` when the library rejects an input.
    public static func bandBankDesign(fraction: UInt32, firstIndex: Int32, order: UInt32, sampleRate: Double, sos: inout [Double]) throws -> Int {
        let sosC = Native.copy(sos)
        defer { sosC.deallocate() }
        var out = Int()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_band_bank_design(fraction, firstIndex, order, sampleRate, sosC, sos.count / 6, &out, &detail)
        try Native.check(status, detail)
        sos = Native.read(sosC, sos.count)
        return out
    }

    /// Calls the C function `rm_acoustics_band_bank_design_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func bandBankDesign(fraction: UInt32, firstIndex: Int32, order: UInt32, sampleRate: Float, sos: inout [Float]) throws -> Int {
        let sosC = Native.copy(sos)
        defer { sosC.deallocate() }
        var out = Int()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_band_bank_design_f32(fraction, firstIndex, order, sampleRate, sosC, sos.count / 6, &out, &detail)
        try Native.check(status, detail)
        sos = Native.read(sosC, sos.count)
        return out
    }

    /// Calls the C function `rm_acoustics_band_bank_accumulate`. Throws `AcousticsError` when the library rejects an input.
    public static func bandBankAccumulate(order: UInt32, sos: [Double], state: inout [Double], samples: [Double], calibration: Double, energy: inout [Double]) throws -> Void {
        let sosC = Native.copy(sos)
        defer { sosC.deallocate() }
        let stateC = Native.copy(state)
        defer { stateC.deallocate() }
        let samplesC = Native.copy(samples)
        defer { samplesC.deallocate() }
        let energyC = Native.copy(energy)
        defer { energyC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_band_bank_accumulate(order, sosC, sos.count / 6, stateC, state.count / 2, samplesC, samples.count, calibration, energyC, energy.count, &detail)
        try Native.check(status, detail)
        state = Native.read(stateC, state.count)
        energy = Native.read(energyC, energy.count)
    }

    /// Calls the C function `rm_acoustics_band_bank_accumulate_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func bandBankAccumulate(order: UInt32, sos: [Float], state: inout [Float], samples: [Float], calibration: Float, energy: inout [Float]) throws -> Void {
        let sosC = Native.copy(sos)
        defer { sosC.deallocate() }
        let stateC = Native.copy(state)
        defer { stateC.deallocate() }
        let samplesC = Native.copy(samples)
        defer { samplesC.deallocate() }
        let energyC = Native.copy(energy)
        defer { energyC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_band_bank_accumulate_f32(order, sosC, sos.count / 6, stateC, state.count / 2, samplesC, samples.count, calibration, energyC, energy.count, &detail)
        try Native.check(status, detail)
        state = Native.read(stateC, state.count)
        energy = Native.read(energyC, energy.count)
    }

    /// Calls the C function `rm_acoustics_band_bank_levels`. Throws `AcousticsError` when the library rejects an input.
    public static func bandBankLevels(energy: [Double], count: Int, reference: Double, outLen: Int) throws -> [Double] {
        let energyC = Native.copy(energy)
        defer { energyC.deallocate() }
        _ = try Native.size(outLen, "out")
        let outC = Native.buffer(outLen, Double(0))
        defer { outC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_band_bank_levels(energyC, energy.count, count, reference, outC, outLen, &detail)
        try Native.check(status, detail)
        return Native.read(outC, outLen)
    }

    /// Calls the C function `rm_acoustics_band_bank_levels_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func bandBankLevels(energy: [Float], count: Int, reference: Float, outLen: Int) throws -> [Float] {
        let energyC = Native.copy(energy)
        defer { energyC.deallocate() }
        _ = try Native.size(outLen, "out")
        let outC = Native.buffer(outLen, Float(0))
        defer { outC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_band_bank_levels_f32(energyC, energy.count, count, reference, outC, outLen, &detail)
        try Native.check(status, detail)
        return Native.read(outC, outLen)
    }

    /// Calls the C function `rm_acoustics_recording_band_levels`. Throws `AcousticsError` when the library rejects an input.
    public static func recordingBandLevels(fraction: UInt32, firstIndex: Int32, order: UInt32, samples: [Double], sampleRate: Double, calibration: Double, reference: Double, sos: inout [Double], state: inout [Double], outLen: Int) throws -> [Double] {
        let samplesC = Native.copy(samples)
        defer { samplesC.deallocate() }
        let sosC = Native.copy(sos)
        defer { sosC.deallocate() }
        let stateC = Native.copy(state)
        defer { stateC.deallocate() }
        _ = try Native.size(outLen, "out")
        let outC = Native.buffer(outLen, Double(0))
        defer { outC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_recording_band_levels(fraction, firstIndex, order, samplesC, samples.count, sampleRate, calibration, reference, sosC, sos.count / 6, stateC, state.count / 2, outC, outLen, &detail)
        try Native.check(status, detail)
        sos = Native.read(sosC, sos.count)
        state = Native.read(stateC, state.count)
        return Native.read(outC, outLen)
    }

    /// Calls the C function `rm_acoustics_recording_band_levels_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func recordingBandLevels(fraction: UInt32, firstIndex: Int32, order: UInt32, samples: [Float], sampleRate: Float, calibration: Float, reference: Float, sos: inout [Float], state: inout [Float], outLen: Int) throws -> [Float] {
        let samplesC = Native.copy(samples)
        defer { samplesC.deallocate() }
        let sosC = Native.copy(sos)
        defer { sosC.deallocate() }
        let stateC = Native.copy(state)
        defer { stateC.deallocate() }
        _ = try Native.size(outLen, "out")
        let outC = Native.buffer(outLen, Float(0))
        defer { outC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_recording_band_levels_f32(fraction, firstIndex, order, samplesC, samples.count, sampleRate, calibration, reference, sosC, sos.count / 6, stateC, state.count / 2, outC, outLen, &detail)
        try Native.check(status, detail)
        sos = Native.read(sosC, sos.count)
        state = Native.read(stateC, state.count)
        return Native.read(outC, outLen)
    }

    /// Calls the C function `rm_acoustics_weighted_energy_accumulate`. Throws `AcousticsError` when the library rejects an input.
    public static func weightedEnergyAccumulate(sos: [Double], state: inout [Double], samples: [Double], calibration: Double, energy: inout Double) throws -> Void {
        let sosC = Native.copy(sos)
        defer { sosC.deallocate() }
        let stateC = Native.copy(state)
        defer { stateC.deallocate() }
        let samplesC = Native.copy(samples)
        defer { samplesC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_weighted_energy_accumulate(sosC, sos.count / 6, stateC, state.count / 2, samplesC, samples.count, calibration, &energy, &detail)
        try Native.check(status, detail)
        state = Native.read(stateC, state.count)
    }

    /// Calls the C function `rm_acoustics_weighted_energy_accumulate_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func weightedEnergyAccumulate(sos: [Float], state: inout [Float], samples: [Float], calibration: Float, energy: inout Float) throws -> Void {
        let sosC = Native.copy(sos)
        defer { sosC.deallocate() }
        let stateC = Native.copy(state)
        defer { stateC.deallocate() }
        let samplesC = Native.copy(samples)
        defer { samplesC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_weighted_energy_accumulate_f32(sosC, sos.count / 6, stateC, state.count / 2, samplesC, samples.count, calibration, &energy, &detail)
        try Native.check(status, detail)
        state = Native.read(stateC, state.count)
    }

    /// Calls the C function `rm_acoustics_recording_total_level`. Throws `AcousticsError` when the library rejects an input.
    public static func recordingTotalLevel(weighting: Int32, samples: [Double], sampleRate: Double, calibration: Double, reference: Double, sos: inout [Double], state: inout [Double]) throws -> Double {
        let samplesC = Native.copy(samples)
        defer { samplesC.deallocate() }
        let sosC = Native.copy(sos)
        defer { sosC.deallocate() }
        let stateC = Native.copy(state)
        defer { stateC.deallocate() }
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_recording_total_level(weighting, samplesC, samples.count, sampleRate, calibration, reference, sosC, sos.count / 6, stateC, state.count / 2, &out, &detail)
        try Native.check(status, detail)
        sos = Native.read(sosC, sos.count)
        state = Native.read(stateC, state.count)
        return out
    }

    /// Calls the C function `rm_acoustics_recording_total_level_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func recordingTotalLevel(weighting: Int32, samples: [Float], sampleRate: Float, calibration: Float, reference: Float, sos: inout [Float], state: inout [Float]) throws -> Float {
        let samplesC = Native.copy(samples)
        defer { samplesC.deallocate() }
        let sosC = Native.copy(sos)
        defer { sosC.deallocate() }
        let stateC = Native.copy(state)
        defer { stateC.deallocate() }
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_recording_total_level_f32(weighting, samplesC, samples.count, sampleRate, calibration, reference, sosC, sos.count / 6, stateC, state.count / 2, &out, &detail)
        try Native.check(status, detail)
        sos = Native.read(sosC, sos.count)
        state = Native.read(stateC, state.count)
        return out
    }

    /// Calls the C function `rm_acoustics_recording_level_series`. Throws `AcousticsError` when the library rejects an input.
    public static func recordingLevelSeries(weighting: Int32, samples: [Double], sampleRate: Double, calibration: Double, reference: Double, timeConstant: Double, sos: inout [Double], state: inout [Double], outLen: Int) throws -> [Double] {
        let samplesC = Native.copy(samples)
        defer { samplesC.deallocate() }
        let sosC = Native.copy(sos)
        defer { sosC.deallocate() }
        let stateC = Native.copy(state)
        defer { stateC.deallocate() }
        _ = try Native.size(outLen, "out")
        let outC = Native.buffer(outLen, Double(0))
        defer { outC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_recording_level_series(weighting, samplesC, samples.count, sampleRate, calibration, reference, timeConstant, sosC, sos.count / 6, stateC, state.count / 2, outC, outLen, &detail)
        try Native.check(status, detail)
        sos = Native.read(sosC, sos.count)
        state = Native.read(stateC, state.count)
        return Native.read(outC, outLen)
    }

    /// Calls the C function `rm_acoustics_recording_level_series_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func recordingLevelSeries(weighting: Int32, samples: [Float], sampleRate: Float, calibration: Float, reference: Float, timeConstant: Float, sos: inout [Float], state: inout [Float], outLen: Int) throws -> [Float] {
        let samplesC = Native.copy(samples)
        defer { samplesC.deallocate() }
        let sosC = Native.copy(sos)
        defer { sosC.deallocate() }
        let stateC = Native.copy(state)
        defer { stateC.deallocate() }
        _ = try Native.size(outLen, "out")
        let outC = Native.buffer(outLen, Float(0))
        defer { outC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_recording_level_series_f32(weighting, samplesC, samples.count, sampleRate, calibration, reference, timeConstant, sosC, sos.count / 6, stateC, state.count / 2, outC, outLen, &detail)
        try Native.check(status, detail)
        sos = Native.read(sosC, sos.count)
        state = Native.read(stateC, state.count)
        return Native.read(outC, outLen)
    }

    /// Calls the C function `rm_acoustics_channel_weights`. Throws `AcousticsError` when the library rejects an input.
    public static func channelWeights(layout: Int32, weights: inout [Double]) throws -> Int {
        let weightsC = Native.copy(weights)
        defer { weightsC.deallocate() }
        var out = Int()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_channel_weights(layout, weightsC, weights.count, &out, &detail)
        try Native.check(status, detail)
        weights = Native.read(weightsC, weights.count)
        return out
    }

    /// Calls the C function `rm_acoustics_channel_weights_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func channelWeights(layout: Int32, weights: inout [Float]) throws -> Int {
        let weightsC = Native.copy(weights)
        defer { weightsC.deallocate() }
        var out = Int()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_channel_weights_f32(layout, weightsC, weights.count, &out, &detail)
        try Native.check(status, detail)
        weights = Native.read(weightsC, weights.count)
        return out
    }

    /// Calls the C function `rm_acoustics_k_weighting_design`. Throws `AcousticsError` when the library rejects an input.
    public static func kWeightingDesign(sampleRate: Double, outLen: Int) throws -> [Double] {
        _ = try Native.size(outLen, "out")
        let outC = Native.buffer(outLen, Double(0))
        defer { outC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_k_weighting_design(sampleRate, outC, outLen, &detail)
        try Native.check(status, detail)
        return Native.read(outC, outLen)
    }

    /// Calls the C function `rm_acoustics_k_weighting_design_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func kWeightingDesign(sampleRate: Float, outLen: Int) throws -> [Float] {
        _ = try Native.size(outLen, "out")
        let outC = Native.buffer(outLen, Float(0))
        defer { outC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_k_weighting_design_f32(sampleRate, outC, outLen, &detail)
        try Native.check(status, detail)
        return Native.read(outC, outLen)
    }

    /// Calls the C function `rm_acoustics_segment_length`. Throws `AcousticsError` when the library rejects an input.
    public static func segmentLength(sampleRate: Double) throws -> Int {
        var out = Int()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_segment_length(sampleRate, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_segment_length_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func segmentLength(sampleRate: Float) throws -> Int {
        var out = Int()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_segment_length_f32(sampleRate, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_segment_powers`. Throws `AcousticsError` when the library rejects an input.
    public static func segmentPowers(samples: [Double], frames: Int, channelCount: Int, weights: [Double], sampleRate: Double, state: inout [Double], outLen: Int) throws -> (out: [Double], written: Int) {
        let samplesC = Native.copy(samples)
        defer { samplesC.deallocate() }
        let weightsC = Native.copy(weights)
        defer { weightsC.deallocate() }
        let stateC = Native.copy(state)
        defer { stateC.deallocate() }
        _ = try Native.size(outLen, "out")
        let outC = Native.buffer(outLen, Double(0))
        defer { outC.deallocate() }
        var written = Int()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_segment_powers(samplesC, samples.count, frames, channelCount, weightsC, weights.count, sampleRate, stateC, state.count / 4, outC, outLen, &written, &detail)
        try Native.check(status, detail)
        state = Native.read(stateC, state.count)
        return (out: Native.read(outC, outLen), written: written)
    }

    /// Calls the C function `rm_acoustics_segment_powers_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func segmentPowers(samples: [Float], frames: Int, channelCount: Int, weights: [Float], sampleRate: Float, state: inout [Float], outLen: Int) throws -> (out: [Float], written: Int) {
        let samplesC = Native.copy(samples)
        defer { samplesC.deallocate() }
        let weightsC = Native.copy(weights)
        defer { weightsC.deallocate() }
        let stateC = Native.copy(state)
        defer { stateC.deallocate() }
        _ = try Native.size(outLen, "out")
        let outC = Native.buffer(outLen, Float(0))
        defer { outC.deallocate() }
        var written = Int()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_segment_powers_f32(samplesC, samples.count, frames, channelCount, weightsC, weights.count, sampleRate, stateC, state.count / 2, outC, outLen, &written, &detail)
        try Native.check(status, detail)
        state = Native.read(stateC, state.count)
        return (out: Native.read(outC, outLen), written: written)
    }

    /// Calls the C function `rm_acoustics_loudness_from_power`. Throws `AcousticsError` when the library rejects an input.
    public static func loudnessFromPower(power: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_loudness_from_power(power, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_loudness_from_power_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func loudnessFromPower(power: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_loudness_from_power_f32(power, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_loudness_from_power_u`. Throws `AcousticsError` when the library rejects an input.
    public static func loudnessFromPowerU(power: Double, powerU: Double) throws -> Double {
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_loudness_from_power_u(power, powerU, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_loudness_from_power_u_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func loudnessFromPowerU(power: Float, powerU: Float) throws -> Float {
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_loudness_from_power_u_f32(power, powerU, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_windowed_loudness`. Throws `AcousticsError` when the library rejects an input.
    public static func windowedLoudness(segments: [Double], window: Int, outLen: Int) throws -> (out: [Double], written: Int) {
        let segmentsC = Native.copy(segments)
        defer { segmentsC.deallocate() }
        _ = try Native.size(outLen, "out")
        let outC = Native.buffer(outLen, Double(0))
        defer { outC.deallocate() }
        var written = Int()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_windowed_loudness(segmentsC, segments.count, window, outC, outLen, &written, &detail)
        try Native.check(status, detail)
        return (out: Native.read(outC, outLen), written: written)
    }

    /// Calls the C function `rm_acoustics_windowed_loudness_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func windowedLoudness(segments: [Float], window: Int, outLen: Int) throws -> (out: [Float], written: Int) {
        let segmentsC = Native.copy(segments)
        defer { segmentsC.deallocate() }
        _ = try Native.size(outLen, "out")
        let outC = Native.buffer(outLen, Float(0))
        defer { outC.deallocate() }
        var written = Int()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_windowed_loudness_f32(segmentsC, segments.count, window, outC, outLen, &written, &detail)
        try Native.check(status, detail)
        return (out: Native.read(outC, outLen), written: written)
    }

    /// Calls the C function `rm_acoustics_momentary_loudness_series`. Throws `AcousticsError` when the library rejects an input.
    public static func momentaryLoudnessSeries(segments: [Double], outLen: Int) throws -> (out: [Double], written: Int) {
        let segmentsC = Native.copy(segments)
        defer { segmentsC.deallocate() }
        _ = try Native.size(outLen, "out")
        let outC = Native.buffer(outLen, Double(0))
        defer { outC.deallocate() }
        var written = Int()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_momentary_loudness_series(segmentsC, segments.count, outC, outLen, &written, &detail)
        try Native.check(status, detail)
        return (out: Native.read(outC, outLen), written: written)
    }

    /// Calls the C function `rm_acoustics_momentary_loudness_series_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func momentaryLoudnessSeries(segments: [Float], outLen: Int) throws -> (out: [Float], written: Int) {
        let segmentsC = Native.copy(segments)
        defer { segmentsC.deallocate() }
        _ = try Native.size(outLen, "out")
        let outC = Native.buffer(outLen, Float(0))
        defer { outC.deallocate() }
        var written = Int()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_momentary_loudness_series_f32(segmentsC, segments.count, outC, outLen, &written, &detail)
        try Native.check(status, detail)
        return (out: Native.read(outC, outLen), written: written)
    }

    /// Calls the C function `rm_acoustics_short_term_loudness_series`. Throws `AcousticsError` when the library rejects an input.
    public static func shortTermLoudnessSeries(segments: [Double], outLen: Int) throws -> (out: [Double], written: Int) {
        let segmentsC = Native.copy(segments)
        defer { segmentsC.deallocate() }
        _ = try Native.size(outLen, "out")
        let outC = Native.buffer(outLen, Double(0))
        defer { outC.deallocate() }
        var written = Int()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_short_term_loudness_series(segmentsC, segments.count, outC, outLen, &written, &detail)
        try Native.check(status, detail)
        return (out: Native.read(outC, outLen), written: written)
    }

    /// Calls the C function `rm_acoustics_short_term_loudness_series_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func shortTermLoudnessSeries(segments: [Float], outLen: Int) throws -> (out: [Float], written: Int) {
        let segmentsC = Native.copy(segments)
        defer { segmentsC.deallocate() }
        _ = try Native.size(outLen, "out")
        let outC = Native.buffer(outLen, Float(0))
        defer { outC.deallocate() }
        var written = Int()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_short_term_loudness_series_f32(segmentsC, segments.count, outC, outLen, &written, &detail)
        try Native.check(status, detail)
        return (out: Native.read(outC, outLen), written: written)
    }

    /// Calls the C function `rm_acoustics_integrated_loudness`. Throws `AcousticsError` when the library rejects an input.
    public static func integratedLoudness(segments: [Double]) throws -> Double {
        let segmentsC = Native.copy(segments)
        defer { segmentsC.deallocate() }
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_integrated_loudness(segmentsC, segments.count, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_integrated_loudness_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func integratedLoudness(segments: [Float]) throws -> Float {
        let segmentsC = Native.copy(segments)
        defer { segmentsC.deallocate() }
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_integrated_loudness_f32(segmentsC, segments.count, &out, &detail)
        try Native.check(status, detail)
        return out
    }

    /// Calls the C function `rm_acoustics_programme_loudness`. Throws `AcousticsError` when the library rejects an input.
    public static func programmeLoudness(layout: Int32, samples: [Double], frames: Int, sampleRate: Double, segments: inout [Double]) throws -> Double {
        let samplesC = Native.copy(samples)
        defer { samplesC.deallocate() }
        let segmentsC = Native.copy(segments)
        defer { segmentsC.deallocate() }
        var out = Double()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_programme_loudness(layout, samplesC, samples.count, frames, sampleRate, segmentsC, segments.count, &out, &detail)
        try Native.check(status, detail)
        segments = Native.read(segmentsC, segments.count)
        return out
    }

    /// Calls the C function `rm_acoustics_programme_loudness_f32`. Throws `AcousticsError` when the library rejects an input.
    public static func programmeLoudness(layout: Int32, samples: [Float], frames: Int, sampleRate: Float, segments: inout [Float]) throws -> Float {
        let samplesC = Native.copy(samples)
        defer { samplesC.deallocate() }
        let segmentsC = Native.copy(segments)
        defer { segmentsC.deallocate() }
        var out = Float()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_programme_loudness_f32(layout, samplesC, samples.count, frames, sampleRate, segmentsC, segments.count, &out, &detail)
        try Native.check(status, detail)
        segments = Native.read(segmentsC, segments.count)
        return out
    }

    /// Calls the C function `rm_acoustics_error_kind`.
    public static func errorKind(code: Int32) -> Int32 {
        rm_acoustics_error_kind(code)
    }

    /// Calls the C function `rm_acoustics_error_kind_name`.
    public static func errorKindName(code: Int32) -> String {
        Native.string(rm_acoustics_error_kind_name(code))
    }

    /// Calls the C function `rm_acoustics_version`.
    public static func version() -> String {
        Native.string(rm_acoustics_version())
    }

    /// Calls the C function `rm_acoustics_air_density_u`. Throws `AcousticsError` when the library rejects an input.
    public static func airDensityU(temperature: Measured, pressure: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_air_density_u(rm_measured(value: temperature.value, std_dev: temperature.stdDev), rm_measured(value: pressure.value, std_dev: pressure.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_air_density_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func airDensityPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 2
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_air_density_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_air_density_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func airDensityU(temperature: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_air_density_f32_u(rm_measured_f32(value: temperature.value, std_dev: temperature.stdDev), rm_measured_f32(value: pressure.value, std_dev: pressure.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_air_density_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func airDensityPropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 2
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_air_density_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_characteristic_impedance_air_u`. Throws `AcousticsError` when the library rejects an input.
    public static func characteristicImpedanceAirU(temperature: Measured, pressure: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_characteristic_impedance_air_u(rm_measured(value: temperature.value, std_dev: temperature.stdDev), rm_measured(value: pressure.value, std_dev: pressure.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_characteristic_impedance_air_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func characteristicImpedanceAirPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 2
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_characteristic_impedance_air_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_characteristic_impedance_air_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func characteristicImpedanceAirU(temperature: MeasuredFloat, pressure: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_characteristic_impedance_air_f32_u(rm_measured_f32(value: temperature.value, std_dev: temperature.stdDev), rm_measured_f32(value: pressure.value, std_dev: pressure.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_characteristic_impedance_air_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func characteristicImpedanceAirPropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 2
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_characteristic_impedance_air_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_heat_capacity_ratio_humid_air_u`. Throws `AcousticsError` when the library rejects an input.
    public static func heatCapacityRatioHumidAirU(vapourFraction: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_heat_capacity_ratio_humid_air_u(rm_measured(value: vapourFraction.value, std_dev: vapourFraction.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_heat_capacity_ratio_humid_air_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func heatCapacityRatioHumidAirPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 1
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_heat_capacity_ratio_humid_air_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_heat_capacity_ratio_humid_air_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func heatCapacityRatioHumidAirU(vapourFraction: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_heat_capacity_ratio_humid_air_f32_u(rm_measured_f32(value: vapourFraction.value, std_dev: vapourFraction.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_heat_capacity_ratio_humid_air_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func heatCapacityRatioHumidAirPropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 1
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_heat_capacity_ratio_humid_air_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_humid_air_density_u`. Throws `AcousticsError` when the library rejects an input.
    public static func humidAirDensityU(temperature: Measured, pressure: Measured, vapourFraction: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_humid_air_density_u(rm_measured(value: temperature.value, std_dev: temperature.stdDev), rm_measured(value: pressure.value, std_dev: pressure.stdDev), rm_measured(value: vapourFraction.value, std_dev: vapourFraction.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_humid_air_density_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func humidAirDensityPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 3
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_humid_air_density_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_humid_air_density_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func humidAirDensityU(temperature: MeasuredFloat, pressure: MeasuredFloat, vapourFraction: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_humid_air_density_f32_u(rm_measured_f32(value: temperature.value, std_dev: temperature.stdDev), rm_measured_f32(value: pressure.value, std_dev: pressure.stdDev), rm_measured_f32(value: vapourFraction.value, std_dev: vapourFraction.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_humid_air_density_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func humidAirDensityPropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 3
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_humid_air_density_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_molar_mass_humid_air_u`. Throws `AcousticsError` when the library rejects an input.
    public static func molarMassHumidAirU(vapourFraction: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_molar_mass_humid_air_u(rm_measured(value: vapourFraction.value, std_dev: vapourFraction.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_molar_mass_humid_air_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func molarMassHumidAirPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 1
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_molar_mass_humid_air_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_molar_mass_humid_air_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func molarMassHumidAirU(vapourFraction: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_molar_mass_humid_air_f32_u(rm_measured_f32(value: vapourFraction.value, std_dev: vapourFraction.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_molar_mass_humid_air_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func molarMassHumidAirPropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 1
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_molar_mass_humid_air_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_speed_of_sound_air_u`. Throws `AcousticsError` when the library rejects an input.
    public static func speedOfSoundAirU(temperature: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_speed_of_sound_air_u(rm_measured(value: temperature.value, std_dev: temperature.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_speed_of_sound_air_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func speedOfSoundAirPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 1
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_speed_of_sound_air_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_speed_of_sound_air_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func speedOfSoundAirU(temperature: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_speed_of_sound_air_f32_u(rm_measured_f32(value: temperature.value, std_dev: temperature.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_speed_of_sound_air_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func speedOfSoundAirPropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 1
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_speed_of_sound_air_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_speed_of_sound_humid_air_u`. Throws `AcousticsError` when the library rejects an input.
    public static func speedOfSoundHumidAirU(temperature: Measured, vapourFraction: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_speed_of_sound_humid_air_u(rm_measured(value: temperature.value, std_dev: temperature.stdDev), rm_measured(value: vapourFraction.value, std_dev: vapourFraction.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_speed_of_sound_humid_air_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func speedOfSoundHumidAirPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 2
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_speed_of_sound_humid_air_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_speed_of_sound_humid_air_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func speedOfSoundHumidAirU(temperature: MeasuredFloat, vapourFraction: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_speed_of_sound_humid_air_f32_u(rm_measured_f32(value: temperature.value, std_dev: temperature.stdDev), rm_measured_f32(value: vapourFraction.value, std_dev: vapourFraction.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_speed_of_sound_humid_air_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func speedOfSoundHumidAirPropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 2
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_speed_of_sound_humid_air_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_wavelength_u`. Throws `AcousticsError` when the library rejects an input.
    public static func wavelengthU(speed: Measured, frequency: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_wavelength_u(rm_measured(value: speed.value, std_dev: speed.stdDev), rm_measured(value: frequency.value, std_dev: frequency.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_wavelength_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func wavelengthPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 2
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_wavelength_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_wavelength_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func wavelengthU(speed: MeasuredFloat, frequency: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_wavelength_f32_u(rm_measured_f32(value: speed.value, std_dev: speed.stdDev), rm_measured_f32(value: frequency.value, std_dev: frequency.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_wavelength_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func wavelengthPropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 2
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_wavelength_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_amplitude_ratio_from_db_u`. Throws `AcousticsError` when the library rejects an input.
    public static func amplitudeRatioFromDbU(level: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_amplitude_ratio_from_db_u(rm_measured(value: level.value, std_dev: level.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_amplitude_ratio_from_db_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func amplitudeRatioFromDbPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 1
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_amplitude_ratio_from_db_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_amplitude_ratio_from_db_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func amplitudeRatioFromDbU(level: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_amplitude_ratio_from_db_f32_u(rm_measured_f32(value: level.value, std_dev: level.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_amplitude_ratio_from_db_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func amplitudeRatioFromDbPropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 1
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_amplitude_ratio_from_db_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_db_difference_u`. Throws `AcousticsError` when the library rejects an input.
    public static func dbDifferenceU(total: Measured, background: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_db_difference_u(rm_measured(value: total.value, std_dev: total.stdDev), rm_measured(value: background.value, std_dev: background.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_db_difference_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func dbDifferencePropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 2
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_db_difference_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_db_difference_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func dbDifferenceU(total: MeasuredFloat, background: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_db_difference_f32_u(rm_measured_f32(value: total.value, std_dev: total.stdDev), rm_measured_f32(value: background.value, std_dev: background.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_db_difference_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func dbDifferencePropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 2
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_db_difference_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_db_from_amplitude_ratio_u`. Throws `AcousticsError` when the library rejects an input.
    public static func dbFromAmplitudeRatioU(ratio: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_db_from_amplitude_ratio_u(rm_measured(value: ratio.value, std_dev: ratio.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_db_from_amplitude_ratio_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func dbFromAmplitudeRatioPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 1
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_db_from_amplitude_ratio_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_db_from_amplitude_ratio_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func dbFromAmplitudeRatioU(ratio: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_db_from_amplitude_ratio_f32_u(rm_measured_f32(value: ratio.value, std_dev: ratio.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_db_from_amplitude_ratio_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func dbFromAmplitudeRatioPropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 1
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_db_from_amplitude_ratio_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_db_from_power_ratio_u`. Throws `AcousticsError` when the library rejects an input.
    public static func dbFromPowerRatioU(ratio: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_db_from_power_ratio_u(rm_measured(value: ratio.value, std_dev: ratio.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_db_from_power_ratio_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func dbFromPowerRatioPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 1
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_db_from_power_ratio_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_db_from_power_ratio_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func dbFromPowerRatioU(ratio: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_db_from_power_ratio_f32_u(rm_measured_f32(value: ratio.value, std_dev: ratio.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_db_from_power_ratio_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func dbFromPowerRatioPropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 1
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_db_from_power_ratio_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_power_ratio_from_db_u`. Throws `AcousticsError` when the library rejects an input.
    public static func powerRatioFromDbU(level: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_power_ratio_from_db_u(rm_measured(value: level.value, std_dev: level.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_power_ratio_from_db_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func powerRatioFromDbPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 1
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_power_ratio_from_db_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_power_ratio_from_db_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func powerRatioFromDbU(level: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_power_ratio_from_db_f32_u(rm_measured_f32(value: level.value, std_dev: level.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_power_ratio_from_db_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func powerRatioFromDbPropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 1
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_power_ratio_from_db_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_allowed_duration_u`. Throws `AcousticsError` when the library rejects an input.
    public static func allowedDurationU(level: Measured, criterionLevel: Measured, criterionDuration: Measured, exchangeRate: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_allowed_duration_u(rm_measured(value: level.value, std_dev: level.stdDev), rm_measured(value: criterionLevel.value, std_dev: criterionLevel.stdDev), rm_measured(value: criterionDuration.value, std_dev: criterionDuration.stdDev), rm_measured(value: exchangeRate.value, std_dev: exchangeRate.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_allowed_duration_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func allowedDurationPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 4
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_allowed_duration_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_allowed_duration_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func allowedDurationU(level: MeasuredFloat, criterionLevel: MeasuredFloat, criterionDuration: MeasuredFloat, exchangeRate: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_allowed_duration_f32_u(rm_measured_f32(value: level.value, std_dev: level.stdDev), rm_measured_f32(value: criterionLevel.value, std_dev: criterionLevel.stdDev), rm_measured_f32(value: criterionDuration.value, std_dev: criterionDuration.stdDev), rm_measured_f32(value: exchangeRate.value, std_dev: exchangeRate.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_allowed_duration_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func allowedDurationPropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 4
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_allowed_duration_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_dose_to_twa_u`. Throws `AcousticsError` when the library rejects an input.
    public static func doseToTwaU(dose: Measured, criterionLevel: Measured, exchangeRate: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_dose_to_twa_u(rm_measured(value: dose.value, std_dev: dose.stdDev), rm_measured(value: criterionLevel.value, std_dev: criterionLevel.stdDev), rm_measured(value: exchangeRate.value, std_dev: exchangeRate.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_dose_to_twa_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func doseToTwaPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 3
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_dose_to_twa_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_dose_to_twa_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func doseToTwaU(dose: MeasuredFloat, criterionLevel: MeasuredFloat, exchangeRate: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_dose_to_twa_f32_u(rm_measured_f32(value: dose.value, std_dev: dose.stdDev), rm_measured_f32(value: criterionLevel.value, std_dev: criterionLevel.stdDev), rm_measured_f32(value: exchangeRate.value, std_dev: exchangeRate.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_dose_to_twa_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func doseToTwaPropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 3
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_dose_to_twa_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_exposure_level_from_leq_u`. Throws `AcousticsError` when the library rejects an input.
    public static func exposureLevelFromLeqU(leq: Measured, duration: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_exposure_level_from_leq_u(rm_measured(value: leq.value, std_dev: leq.stdDev), rm_measured(value: duration.value, std_dev: duration.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_exposure_level_from_leq_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func exposureLevelFromLeqPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 2
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_exposure_level_from_leq_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_exposure_level_from_leq_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func exposureLevelFromLeqU(leq: MeasuredFloat, duration: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_exposure_level_from_leq_f32_u(rm_measured_f32(value: leq.value, std_dev: leq.stdDev), rm_measured_f32(value: duration.value, std_dev: duration.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_exposure_level_from_leq_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func exposureLevelFromLeqPropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 2
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_exposure_level_from_leq_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_critical_frequency_u`. Throws `AcousticsError` when the library rejects an input.
    public static func criticalFrequencyU(speed: Measured, thickness: Measured, youngModulus: Measured, density: Measured, poissonRatio: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_critical_frequency_u(rm_measured(value: speed.value, std_dev: speed.stdDev), rm_measured(value: thickness.value, std_dev: thickness.stdDev), rm_measured(value: youngModulus.value, std_dev: youngModulus.stdDev), rm_measured(value: density.value, std_dev: density.stdDev), rm_measured(value: poissonRatio.value, std_dev: poissonRatio.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_critical_frequency_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func criticalFrequencyPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 5
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_critical_frequency_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_critical_frequency_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func criticalFrequencyU(speed: MeasuredFloat, thickness: MeasuredFloat, youngModulus: MeasuredFloat, density: MeasuredFloat, poissonRatio: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_critical_frequency_f32_u(rm_measured_f32(value: speed.value, std_dev: speed.stdDev), rm_measured_f32(value: thickness.value, std_dev: thickness.stdDev), rm_measured_f32(value: youngModulus.value, std_dev: youngModulus.stdDev), rm_measured_f32(value: density.value, std_dev: density.stdDev), rm_measured_f32(value: poissonRatio.value, std_dev: poissonRatio.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_critical_frequency_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func criticalFrequencyPropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 5
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_critical_frequency_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_mass_law_diffuse_u`. Throws `AcousticsError` when the library rejects an input.
    public static func massLawDiffuseU(surfaceMass: Measured, frequency: Measured, impedance: Measured, limitAngle: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_mass_law_diffuse_u(rm_measured(value: surfaceMass.value, std_dev: surfaceMass.stdDev), rm_measured(value: frequency.value, std_dev: frequency.stdDev), rm_measured(value: impedance.value, std_dev: impedance.stdDev), rm_measured(value: limitAngle.value, std_dev: limitAngle.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_mass_law_diffuse_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func massLawDiffusePropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 4
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_mass_law_diffuse_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_mass_law_diffuse_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func massLawDiffuseU(surfaceMass: MeasuredFloat, frequency: MeasuredFloat, impedance: MeasuredFloat, limitAngle: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_mass_law_diffuse_f32_u(rm_measured_f32(value: surfaceMass.value, std_dev: surfaceMass.stdDev), rm_measured_f32(value: frequency.value, std_dev: frequency.stdDev), rm_measured_f32(value: impedance.value, std_dev: impedance.stdDev), rm_measured_f32(value: limitAngle.value, std_dev: limitAngle.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_mass_law_diffuse_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func massLawDiffusePropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 4
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_mass_law_diffuse_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_mass_law_normal_u`. Throws `AcousticsError` when the library rejects an input.
    public static func massLawNormalU(surfaceMass: Measured, frequency: Measured, impedance: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_mass_law_normal_u(rm_measured(value: surfaceMass.value, std_dev: surfaceMass.stdDev), rm_measured(value: frequency.value, std_dev: frequency.stdDev), rm_measured(value: impedance.value, std_dev: impedance.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_mass_law_normal_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func massLawNormalPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 3
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_mass_law_normal_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_mass_law_normal_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func massLawNormalU(surfaceMass: MeasuredFloat, frequency: MeasuredFloat, impedance: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_mass_law_normal_f32_u(rm_measured_f32(value: surfaceMass.value, std_dev: surfaceMass.stdDev), rm_measured_f32(value: frequency.value, std_dev: frequency.stdDev), rm_measured_f32(value: impedance.value, std_dev: impedance.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_mass_law_normal_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func massLawNormalPropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 3
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_mass_law_normal_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_critical_distance_u`. Throws `AcousticsError` when the library rejects an input.
    public static func criticalDistanceU(directivity: Measured, roomConstant: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_critical_distance_u(rm_measured(value: directivity.value, std_dev: directivity.stdDev), rm_measured(value: roomConstant.value, std_dev: roomConstant.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_critical_distance_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func criticalDistancePropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 2
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_critical_distance_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_critical_distance_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func criticalDistanceU(directivity: MeasuredFloat, roomConstant: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_critical_distance_f32_u(rm_measured_f32(value: directivity.value, std_dev: directivity.stdDev), rm_measured_f32(value: roomConstant.value, std_dev: roomConstant.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_critical_distance_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func criticalDistancePropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 2
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_critical_distance_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_direct_reverberant_level_u`. Throws `AcousticsError` when the library rejects an input.
    public static func directReverberantLevelU(powerLevel: Measured, directivity: Measured, distance: Measured, roomConstant: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_direct_reverberant_level_u(rm_measured(value: powerLevel.value, std_dev: powerLevel.stdDev), rm_measured(value: directivity.value, std_dev: directivity.stdDev), rm_measured(value: distance.value, std_dev: distance.stdDev), rm_measured(value: roomConstant.value, std_dev: roomConstant.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_direct_reverberant_level_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func directReverberantLevelPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 4
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_direct_reverberant_level_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_direct_reverberant_level_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func directReverberantLevelU(powerLevel: MeasuredFloat, directivity: MeasuredFloat, distance: MeasuredFloat, roomConstant: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_direct_reverberant_level_f32_u(rm_measured_f32(value: powerLevel.value, std_dev: powerLevel.stdDev), rm_measured_f32(value: directivity.value, std_dev: directivity.stdDev), rm_measured_f32(value: distance.value, std_dev: distance.stdDev), rm_measured_f32(value: roomConstant.value, std_dev: roomConstant.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_direct_reverberant_level_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func directReverberantLevelPropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 4
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_direct_reverberant_level_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_eyring_mean_coefficient_u`. Throws `AcousticsError` when the library rejects an input.
    public static func eyringMeanCoefficientU(volume: Measured, surfaceArea: Measured, reverberationTime: Measured, speed: Measured, attenuation: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_eyring_mean_coefficient_u(rm_measured(value: volume.value, std_dev: volume.stdDev), rm_measured(value: surfaceArea.value, std_dev: surfaceArea.stdDev), rm_measured(value: reverberationTime.value, std_dev: reverberationTime.stdDev), rm_measured(value: speed.value, std_dev: speed.stdDev), rm_measured(value: attenuation.value, std_dev: attenuation.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_eyring_mean_coefficient_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func eyringMeanCoefficientPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 5
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_eyring_mean_coefficient_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_eyring_mean_coefficient_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func eyringMeanCoefficientU(volume: MeasuredFloat, surfaceArea: MeasuredFloat, reverberationTime: MeasuredFloat, speed: MeasuredFloat, attenuation: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_eyring_mean_coefficient_f32_u(rm_measured_f32(value: volume.value, std_dev: volume.stdDev), rm_measured_f32(value: surfaceArea.value, std_dev: surfaceArea.stdDev), rm_measured_f32(value: reverberationTime.value, std_dev: reverberationTime.stdDev), rm_measured_f32(value: speed.value, std_dev: speed.stdDev), rm_measured_f32(value: attenuation.value, std_dev: attenuation.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_eyring_mean_coefficient_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func eyringMeanCoefficientPropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 5
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_eyring_mean_coefficient_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_eyring_reverberation_time_u`. Throws `AcousticsError` when the library rejects an input.
    public static func eyringReverberationTimeU(volume: Measured, surfaceArea: Measured, meanCoefficient: Measured, speed: Measured, attenuation: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_eyring_reverberation_time_u(rm_measured(value: volume.value, std_dev: volume.stdDev), rm_measured(value: surfaceArea.value, std_dev: surfaceArea.stdDev), rm_measured(value: meanCoefficient.value, std_dev: meanCoefficient.stdDev), rm_measured(value: speed.value, std_dev: speed.stdDev), rm_measured(value: attenuation.value, std_dev: attenuation.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_eyring_reverberation_time_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func eyringReverberationTimePropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 5
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_eyring_reverberation_time_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_eyring_reverberation_time_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func eyringReverberationTimeU(volume: MeasuredFloat, surfaceArea: MeasuredFloat, meanCoefficient: MeasuredFloat, speed: MeasuredFloat, attenuation: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_eyring_reverberation_time_f32_u(rm_measured_f32(value: volume.value, std_dev: volume.stdDev), rm_measured_f32(value: surfaceArea.value, std_dev: surfaceArea.stdDev), rm_measured_f32(value: meanCoefficient.value, std_dev: meanCoefficient.stdDev), rm_measured_f32(value: speed.value, std_dev: speed.stdDev), rm_measured_f32(value: attenuation.value, std_dev: attenuation.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_eyring_reverberation_time_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func eyringReverberationTimePropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 5
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_eyring_reverberation_time_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_mean_free_path_u`. Throws `AcousticsError` when the library rejects an input.
    public static func meanFreePathU(volume: Measured, area: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_mean_free_path_u(rm_measured(value: volume.value, std_dev: volume.stdDev), rm_measured(value: area.value, std_dev: area.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_mean_free_path_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func meanFreePathPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 2
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_mean_free_path_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_mean_free_path_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func meanFreePathU(volume: MeasuredFloat, area: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_mean_free_path_f32_u(rm_measured_f32(value: volume.value, std_dev: volume.stdDev), rm_measured_f32(value: area.value, std_dev: area.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_mean_free_path_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func meanFreePathPropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 2
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_mean_free_path_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_modal_density_u`. Throws `AcousticsError` when the library rejects an input.
    public static func modalDensityU(volume: Measured, area: Measured, edgeLength: Measured, frequency: Measured, speed: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_modal_density_u(rm_measured(value: volume.value, std_dev: volume.stdDev), rm_measured(value: area.value, std_dev: area.stdDev), rm_measured(value: edgeLength.value, std_dev: edgeLength.stdDev), rm_measured(value: frequency.value, std_dev: frequency.stdDev), rm_measured(value: speed.value, std_dev: speed.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_modal_density_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func modalDensityPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 5
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_modal_density_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_modal_density_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func modalDensityU(volume: MeasuredFloat, area: MeasuredFloat, edgeLength: MeasuredFloat, frequency: MeasuredFloat, speed: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_modal_density_f32_u(rm_measured_f32(value: volume.value, std_dev: volume.stdDev), rm_measured_f32(value: area.value, std_dev: area.stdDev), rm_measured_f32(value: edgeLength.value, std_dev: edgeLength.stdDev), rm_measured_f32(value: frequency.value, std_dev: frequency.stdDev), rm_measured_f32(value: speed.value, std_dev: speed.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_modal_density_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func modalDensityPropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 5
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_modal_density_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_mode_count_u`. Throws `AcousticsError` when the library rejects an input.
    public static func modeCountU(volume: Measured, area: Measured, edgeLength: Measured, frequency: Measured, speed: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_mode_count_u(rm_measured(value: volume.value, std_dev: volume.stdDev), rm_measured(value: area.value, std_dev: area.stdDev), rm_measured(value: edgeLength.value, std_dev: edgeLength.stdDev), rm_measured(value: frequency.value, std_dev: frequency.stdDev), rm_measured(value: speed.value, std_dev: speed.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_mode_count_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func modeCountPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 5
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_mode_count_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_mode_count_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func modeCountU(volume: MeasuredFloat, area: MeasuredFloat, edgeLength: MeasuredFloat, frequency: MeasuredFloat, speed: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_mode_count_f32_u(rm_measured_f32(value: volume.value, std_dev: volume.stdDev), rm_measured_f32(value: area.value, std_dev: area.stdDev), rm_measured_f32(value: edgeLength.value, std_dev: edgeLength.stdDev), rm_measured_f32(value: frequency.value, std_dev: frequency.stdDev), rm_measured_f32(value: speed.value, std_dev: speed.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_mode_count_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func modeCountPropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 5
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_mode_count_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_room_constant_u`. Throws `AcousticsError` when the library rejects an input.
    public static func roomConstantU(absorptionArea: Measured, meanCoefficient: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_room_constant_u(rm_measured(value: absorptionArea.value, std_dev: absorptionArea.stdDev), rm_measured(value: meanCoefficient.value, std_dev: meanCoefficient.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_room_constant_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func roomConstantPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 2
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_room_constant_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_room_constant_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func roomConstantU(absorptionArea: MeasuredFloat, meanCoefficient: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_room_constant_f32_u(rm_measured_f32(value: absorptionArea.value, std_dev: absorptionArea.stdDev), rm_measured_f32(value: meanCoefficient.value, std_dev: meanCoefficient.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_room_constant_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func roomConstantPropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 2
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_room_constant_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_sabine_absorption_area_u`. Throws `AcousticsError` when the library rejects an input.
    public static func sabineAbsorptionAreaU(volume: Measured, reverberationTime: Measured, speed: Measured, attenuation: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_sabine_absorption_area_u(rm_measured(value: volume.value, std_dev: volume.stdDev), rm_measured(value: reverberationTime.value, std_dev: reverberationTime.stdDev), rm_measured(value: speed.value, std_dev: speed.stdDev), rm_measured(value: attenuation.value, std_dev: attenuation.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_sabine_absorption_area_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func sabineAbsorptionAreaPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 4
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_sabine_absorption_area_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_sabine_absorption_area_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func sabineAbsorptionAreaU(volume: MeasuredFloat, reverberationTime: MeasuredFloat, speed: MeasuredFloat, attenuation: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_sabine_absorption_area_f32_u(rm_measured_f32(value: volume.value, std_dev: volume.stdDev), rm_measured_f32(value: reverberationTime.value, std_dev: reverberationTime.stdDev), rm_measured_f32(value: speed.value, std_dev: speed.stdDev), rm_measured_f32(value: attenuation.value, std_dev: attenuation.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_sabine_absorption_area_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func sabineAbsorptionAreaPropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 4
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_sabine_absorption_area_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_sabine_reverberation_time_u`. Throws `AcousticsError` when the library rejects an input.
    public static func sabineReverberationTimeU(volume: Measured, absorptionArea: Measured, speed: Measured, attenuation: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_sabine_reverberation_time_u(rm_measured(value: volume.value, std_dev: volume.stdDev), rm_measured(value: absorptionArea.value, std_dev: absorptionArea.stdDev), rm_measured(value: speed.value, std_dev: speed.stdDev), rm_measured(value: attenuation.value, std_dev: attenuation.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_sabine_reverberation_time_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func sabineReverberationTimePropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 4
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_sabine_reverberation_time_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_sabine_reverberation_time_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func sabineReverberationTimeU(volume: MeasuredFloat, absorptionArea: MeasuredFloat, speed: MeasuredFloat, attenuation: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_sabine_reverberation_time_f32_u(rm_measured_f32(value: volume.value, std_dev: volume.stdDev), rm_measured_f32(value: absorptionArea.value, std_dev: absorptionArea.stdDev), rm_measured_f32(value: speed.value, std_dev: speed.stdDev), rm_measured_f32(value: attenuation.value, std_dev: attenuation.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_sabine_reverberation_time_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func sabineReverberationTimePropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 4
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_sabine_reverberation_time_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_schroeder_frequency_u`. Throws `AcousticsError` when the library rejects an input.
    public static func schroederFrequencyU(reverberationTime: Measured, volume: Measured, speed: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_schroeder_frequency_u(rm_measured(value: reverberationTime.value, std_dev: reverberationTime.stdDev), rm_measured(value: volume.value, std_dev: volume.stdDev), rm_measured(value: speed.value, std_dev: speed.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_schroeder_frequency_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func schroederFrequencyPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 3
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_schroeder_frequency_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_schroeder_frequency_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func schroederFrequencyU(reverberationTime: MeasuredFloat, volume: MeasuredFloat, speed: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_schroeder_frequency_f32_u(rm_measured_f32(value: reverberationTime.value, std_dev: reverberationTime.stdDev), rm_measured_f32(value: volume.value, std_dev: volume.stdDev), rm_measured_f32(value: speed.value, std_dev: speed.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_schroeder_frequency_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func schroederFrequencyPropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 3
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_schroeder_frequency_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_a_weighting_u`. Throws `AcousticsError` when the library rejects an input.
    public static func aWeightingU(frequency: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_a_weighting_u(rm_measured(value: frequency.value, std_dev: frequency.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_a_weighting_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func aWeightingPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 1
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_a_weighting_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_a_weighting_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func aWeightingU(frequency: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_a_weighting_f32_u(rm_measured_f32(value: frequency.value, std_dev: frequency.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_a_weighting_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func aWeightingPropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 1
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_a_weighting_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_c_weighting_u`. Throws `AcousticsError` when the library rejects an input.
    public static func cWeightingU(frequency: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_c_weighting_u(rm_measured(value: frequency.value, std_dev: frequency.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_c_weighting_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func cWeightingPropagate(values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 1
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_c_weighting_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_c_weighting_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func cWeightingU(frequency: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_c_weighting_f32_u(rm_measured_f32(value: frequency.value, std_dev: frequency.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_c_weighting_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func cWeightingPropagate(values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 1
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_c_weighting_f32_propagate(valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_frequency_weighting_u`. Throws `AcousticsError` when the library rejects an input.
    public static func frequencyWeightingU(weighting: Int32, frequency: Measured) throws -> MeasuredResult {
        var out = rm_measured_out()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_frequency_weighting_u(weighting, rm_measured(value: frequency.value, std_dev: frequency.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_frequency_weighting_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func frequencyWeightingPropagate(weighting: Int32, values: [Double], stdDevs: [Double], correlation: [[Double]]? = nil) throws -> MeasuredResult {
        let n = 1
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Double>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out()
        let gradC = Native.buffer(n, Double(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_frequency_weighting_propagate(weighting, valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResult(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_frequency_weighting_f32_u`. Throws `AcousticsError` when the library rejects an input.
    public static func frequencyWeightingU(weighting: Int32, frequency: MeasuredFloat) throws -> MeasuredResultFloat {
        var out = rm_measured_out_f32()
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_frequency_weighting_f32_u(weighting, rm_measured_f32(value: frequency.value, std_dev: frequency.stdDev), &out, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note)
    }

    /// Calls the C function `rm_acoustics_frequency_weighting_f32_propagate`. Throws `AcousticsError` when the library rejects an input.
    public static func frequencyWeightingPropagate(weighting: Int32, values: [Float], stdDevs: [Float], correlation: [[Float]]? = nil) throws -> MeasuredResultFloat {
        let n = 1
        try Native.expect(values.count, n, "values")
        let valuesC = Native.copy(values)
        defer { valuesC.deallocate() }
        try Native.expect(stdDevs.count, n, "stdDevs")
        let stdDevsC = Native.copy(stdDevs)
        defer { stdDevsC.deallocate() }
        let correlationC: UnsafeMutablePointer<Float>? = try correlation.map { Native.copy(try Native.flat($0, n)) }
        defer { correlationC?.deallocate() }
        var out = rm_measured_out_f32()
        let gradC = Native.buffer(n, Float(0))
        defer { gradC.deallocate() }
        var detail = rm_acoustics_error_detail()
        let status = rm_acoustics_frequency_weighting_f32_propagate(weighting, valuesC, stdDevsC, correlationC, &out, gradC, &detail)
        try Native.check(status, detail)
        return MeasuredResultFloat(value: out.value, stdDev: out.std_dev, note: out.note, gradient: Native.read(gradC, n))
    }

    /// Calls the C function `rm_acoustics_note_text`.
    public static func noteText(note: Int32) -> String {
        Native.string(rm_acoustics_note_text(note))
    }
}
