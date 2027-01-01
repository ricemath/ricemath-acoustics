// DO NOT EDIT. Made by tools/gen_swift.py from the C headers.
// Run python3 -I tools/gen_swift.py to make this file again.

import RiceMathAcoustics

/// One call of each function. The coverage test reads this file and runs the calls.
enum Calls {
    static let names: [String] = [
        "rm_acoustics_db_from_power_ratio",
        "rm_acoustics_db_from_power_ratio_f32",
        "rm_acoustics_db_from_amplitude_ratio",
        "rm_acoustics_db_from_amplitude_ratio_f32",
        "rm_acoustics_power_ratio_from_db",
        "rm_acoustics_power_ratio_from_db_f32",
        "rm_acoustics_amplitude_ratio_from_db",
        "rm_acoustics_amplitude_ratio_from_db_f32",
        "rm_acoustics_db_sum",
        "rm_acoustics_db_sum_f32",
        "rm_acoustics_db_mean",
        "rm_acoustics_db_mean_f32",
        "rm_acoustics_db_difference",
        "rm_acoustics_db_difference_f32",
        "rm_acoustics_speed_of_sound_air",
        "rm_acoustics_speed_of_sound_air_f32",
        "rm_acoustics_air_density",
        "rm_acoustics_air_density_f32",
        "rm_acoustics_characteristic_impedance_air",
        "rm_acoustics_characteristic_impedance_air_f32",
        "rm_acoustics_wavelength",
        "rm_acoustics_wavelength_f32",
        "rm_acoustics_mass_law_normal",
        "rm_acoustics_mass_law_normal_f32",
        "rm_acoustics_mass_law_diffuse",
        "rm_acoustics_mass_law_diffuse_f32",
        "rm_acoustics_critical_frequency",
        "rm_acoustics_critical_frequency_f32",
        "rm_acoustics_exact_centre_frequency",
        "rm_acoustics_exact_centre_frequency_f32",
        "rm_acoustics_band_edges",
        "rm_acoustics_band_edges_f32",
        "rm_acoustics_band_index",
        "rm_acoustics_band_index_f32",
        "rm_acoustics_a_weighting",
        "rm_acoustics_a_weighting_f32",
        "rm_acoustics_c_weighting",
        "rm_acoustics_c_weighting_f32",
        "rm_acoustics_frequency_weighting",
        "rm_acoustics_frequency_weighting_f32",
        "rm_acoustics_equivalent_level",
        "rm_acoustics_equivalent_level_f32",
        "rm_acoustics_exposure_level",
        "rm_acoustics_exposure_level_f32",
        "rm_acoustics_exposure_level_from_leq",
        "rm_acoustics_exposure_level_from_leq_f32",
        "rm_acoustics_exceedance_level",
        "rm_acoustics_exceedance_level_f32",
        "rm_acoustics_absorption_area",
        "rm_acoustics_absorption_area_f32",
        "rm_acoustics_mean_absorption_coefficient",
        "rm_acoustics_mean_absorption_coefficient_f32",
        "rm_acoustics_sabine_reverberation_time",
        "rm_acoustics_sabine_reverberation_time_f32",
        "rm_acoustics_eyring_reverberation_time",
        "rm_acoustics_eyring_reverberation_time_f32",
        "rm_acoustics_millington_reverberation_time",
        "rm_acoustics_millington_reverberation_time_f32",
        "rm_acoustics_schroeder_decay",
        "rm_acoustics_schroeder_decay_f32",
        "rm_acoustics_decay_time",
        "rm_acoustics_decay_time_f32",
        "rm_acoustics_decay_time_between",
        "rm_acoustics_decay_time_between_f32",
        "rm_acoustics_clarity",
        "rm_acoustics_clarity_f32",
        "rm_acoustics_definition",
        "rm_acoustics_definition_f32",
        "rm_acoustics_centre_time",
        "rm_acoustics_centre_time_f32",
        "rm_acoustics_molar_mass_humid_air",
        "rm_acoustics_molar_mass_humid_air_f32",
        "rm_acoustics_heat_capacity_ratio_humid_air",
        "rm_acoustics_heat_capacity_ratio_humid_air_f32",
        "rm_acoustics_speed_of_sound_humid_air",
        "rm_acoustics_speed_of_sound_humid_air_f32",
        "rm_acoustics_humid_air_density",
        "rm_acoustics_humid_air_density_f32",
        "rm_acoustics_band_filter",
        "rm_acoustics_band_filter_f32",
        "rm_acoustics_exponential_mean_squares",
        "rm_acoustics_exponential_mean_squares_f32",
        "rm_acoustics_max_time_weighted_level",
        "rm_acoustics_max_time_weighted_level_f32",
        "rm_acoustics_peak_level",
        "rm_acoustics_peak_level_f32",
        "rm_acoustics_daily_exposure_level",
        "rm_acoustics_daily_exposure_level_f32",
        "rm_acoustics_noise_dose",
        "rm_acoustics_noise_dose_f32",
        "rm_acoustics_allowed_duration",
        "rm_acoustics_allowed_duration_f32",
        "rm_acoustics_dose_to_twa",
        "rm_acoustics_dose_to_twa_f32",
        "rm_acoustics_sabine_absorption_area",
        "rm_acoustics_sabine_absorption_area_f32",
        "rm_acoustics_eyring_mean_coefficient",
        "rm_acoustics_eyring_mean_coefficient_f32",
        "rm_acoustics_room_constant",
        "rm_acoustics_room_constant_f32",
        "rm_acoustics_critical_distance",
        "rm_acoustics_critical_distance_f32",
        "rm_acoustics_direct_reverberant_level",
        "rm_acoustics_direct_reverberant_level_f32",
        "rm_acoustics_schroeder_frequency",
        "rm_acoustics_schroeder_frequency_f32",
        "rm_acoustics_rectangular_mode_frequency",
        "rm_acoustics_rectangular_mode_frequency_f32",
        "rm_acoustics_mode_count",
        "rm_acoustics_mode_count_f32",
        "rm_acoustics_modal_density",
        "rm_acoustics_modal_density_f32",
        "rm_acoustics_mean_free_path",
        "rm_acoustics_mean_free_path_f32",
        "rm_acoustics_fitzroy_reverberation_time",
        "rm_acoustics_fitzroy_reverberation_time_f32",
        "rm_acoustics_weighting_filter",
        "rm_acoustics_weighting_filter_f32",
        "rm_acoustics_sos_response_db",
        "rm_acoustics_sos_response_db_f32",
        "rm_acoustics_sos_filter",
        "rm_acoustics_sos_filter_f32",
        "rm_acoustics_weighted_band_levels",
        "rm_acoustics_weighted_band_levels_f32",
        "rm_acoustics_weighted_total_level",
        "rm_acoustics_weighted_total_level_f32",
        "rm_acoustics_highest_band_index",
        "rm_acoustics_highest_band_index_f32",
        "rm_acoustics_calibration_factor",
        "rm_acoustics_calibration_factor_f32",
        "rm_acoustics_calibration_level_u",
        "rm_acoustics_calibration_level_u_f32",
        "rm_acoustics_band_bank_design",
        "rm_acoustics_band_bank_design_f32",
        "rm_acoustics_band_bank_accumulate",
        "rm_acoustics_band_bank_accumulate_f32",
        "rm_acoustics_band_bank_levels",
        "rm_acoustics_band_bank_levels_f32",
        "rm_acoustics_recording_band_levels",
        "rm_acoustics_recording_band_levels_f32",
        "rm_acoustics_weighted_energy_accumulate",
        "rm_acoustics_weighted_energy_accumulate_f32",
        "rm_acoustics_recording_total_level",
        "rm_acoustics_recording_total_level_f32",
        "rm_acoustics_recording_level_series",
        "rm_acoustics_recording_level_series_f32",
        "rm_acoustics_channel_weights",
        "rm_acoustics_channel_weights_f32",
        "rm_acoustics_k_weighting_design",
        "rm_acoustics_k_weighting_design_f32",
        "rm_acoustics_segment_length",
        "rm_acoustics_segment_length_f32",
        "rm_acoustics_segment_powers",
        "rm_acoustics_segment_powers_f32",
        "rm_acoustics_loudness_from_power",
        "rm_acoustics_loudness_from_power_f32",
        "rm_acoustics_loudness_from_power_u",
        "rm_acoustics_loudness_from_power_u_f32",
        "rm_acoustics_windowed_loudness",
        "rm_acoustics_windowed_loudness_f32",
        "rm_acoustics_momentary_loudness_series",
        "rm_acoustics_momentary_loudness_series_f32",
        "rm_acoustics_short_term_loudness_series",
        "rm_acoustics_short_term_loudness_series_f32",
        "rm_acoustics_integrated_loudness",
        "rm_acoustics_integrated_loudness_f32",
        "rm_acoustics_programme_loudness",
        "rm_acoustics_programme_loudness_f32",
        "rm_acoustics_error_kind",
        "rm_acoustics_error_kind_name",
        "rm_acoustics_version",
        "rm_acoustics_air_density_u",
        "rm_acoustics_air_density_propagate",
        "rm_acoustics_air_density_f32_u",
        "rm_acoustics_air_density_f32_propagate",
        "rm_acoustics_characteristic_impedance_air_u",
        "rm_acoustics_characteristic_impedance_air_propagate",
        "rm_acoustics_characteristic_impedance_air_f32_u",
        "rm_acoustics_characteristic_impedance_air_f32_propagate",
        "rm_acoustics_heat_capacity_ratio_humid_air_u",
        "rm_acoustics_heat_capacity_ratio_humid_air_propagate",
        "rm_acoustics_heat_capacity_ratio_humid_air_f32_u",
        "rm_acoustics_heat_capacity_ratio_humid_air_f32_propagate",
        "rm_acoustics_humid_air_density_u",
        "rm_acoustics_humid_air_density_propagate",
        "rm_acoustics_humid_air_density_f32_u",
        "rm_acoustics_humid_air_density_f32_propagate",
        "rm_acoustics_molar_mass_humid_air_u",
        "rm_acoustics_molar_mass_humid_air_propagate",
        "rm_acoustics_molar_mass_humid_air_f32_u",
        "rm_acoustics_molar_mass_humid_air_f32_propagate",
        "rm_acoustics_speed_of_sound_air_u",
        "rm_acoustics_speed_of_sound_air_propagate",
        "rm_acoustics_speed_of_sound_air_f32_u",
        "rm_acoustics_speed_of_sound_air_f32_propagate",
        "rm_acoustics_speed_of_sound_humid_air_u",
        "rm_acoustics_speed_of_sound_humid_air_propagate",
        "rm_acoustics_speed_of_sound_humid_air_f32_u",
        "rm_acoustics_speed_of_sound_humid_air_f32_propagate",
        "rm_acoustics_wavelength_u",
        "rm_acoustics_wavelength_propagate",
        "rm_acoustics_wavelength_f32_u",
        "rm_acoustics_wavelength_f32_propagate",
        "rm_acoustics_amplitude_ratio_from_db_u",
        "rm_acoustics_amplitude_ratio_from_db_propagate",
        "rm_acoustics_amplitude_ratio_from_db_f32_u",
        "rm_acoustics_amplitude_ratio_from_db_f32_propagate",
        "rm_acoustics_db_difference_u",
        "rm_acoustics_db_difference_propagate",
        "rm_acoustics_db_difference_f32_u",
        "rm_acoustics_db_difference_f32_propagate",
        "rm_acoustics_db_from_amplitude_ratio_u",
        "rm_acoustics_db_from_amplitude_ratio_propagate",
        "rm_acoustics_db_from_amplitude_ratio_f32_u",
        "rm_acoustics_db_from_amplitude_ratio_f32_propagate",
        "rm_acoustics_db_from_power_ratio_u",
        "rm_acoustics_db_from_power_ratio_propagate",
        "rm_acoustics_db_from_power_ratio_f32_u",
        "rm_acoustics_db_from_power_ratio_f32_propagate",
        "rm_acoustics_power_ratio_from_db_u",
        "rm_acoustics_power_ratio_from_db_propagate",
        "rm_acoustics_power_ratio_from_db_f32_u",
        "rm_acoustics_power_ratio_from_db_f32_propagate",
        "rm_acoustics_allowed_duration_u",
        "rm_acoustics_allowed_duration_propagate",
        "rm_acoustics_allowed_duration_f32_u",
        "rm_acoustics_allowed_duration_f32_propagate",
        "rm_acoustics_dose_to_twa_u",
        "rm_acoustics_dose_to_twa_propagate",
        "rm_acoustics_dose_to_twa_f32_u",
        "rm_acoustics_dose_to_twa_f32_propagate",
        "rm_acoustics_exposure_level_from_leq_u",
        "rm_acoustics_exposure_level_from_leq_propagate",
        "rm_acoustics_exposure_level_from_leq_f32_u",
        "rm_acoustics_exposure_level_from_leq_f32_propagate",
        "rm_acoustics_critical_frequency_u",
        "rm_acoustics_critical_frequency_propagate",
        "rm_acoustics_critical_frequency_f32_u",
        "rm_acoustics_critical_frequency_f32_propagate",
        "rm_acoustics_mass_law_diffuse_u",
        "rm_acoustics_mass_law_diffuse_propagate",
        "rm_acoustics_mass_law_diffuse_f32_u",
        "rm_acoustics_mass_law_diffuse_f32_propagate",
        "rm_acoustics_mass_law_normal_u",
        "rm_acoustics_mass_law_normal_propagate",
        "rm_acoustics_mass_law_normal_f32_u",
        "rm_acoustics_mass_law_normal_f32_propagate",
        "rm_acoustics_critical_distance_u",
        "rm_acoustics_critical_distance_propagate",
        "rm_acoustics_critical_distance_f32_u",
        "rm_acoustics_critical_distance_f32_propagate",
        "rm_acoustics_direct_reverberant_level_u",
        "rm_acoustics_direct_reverberant_level_propagate",
        "rm_acoustics_direct_reverberant_level_f32_u",
        "rm_acoustics_direct_reverberant_level_f32_propagate",
        "rm_acoustics_eyring_mean_coefficient_u",
        "rm_acoustics_eyring_mean_coefficient_propagate",
        "rm_acoustics_eyring_mean_coefficient_f32_u",
        "rm_acoustics_eyring_mean_coefficient_f32_propagate",
        "rm_acoustics_eyring_reverberation_time_u",
        "rm_acoustics_eyring_reverberation_time_propagate",
        "rm_acoustics_eyring_reverberation_time_f32_u",
        "rm_acoustics_eyring_reverberation_time_f32_propagate",
        "rm_acoustics_mean_free_path_u",
        "rm_acoustics_mean_free_path_propagate",
        "rm_acoustics_mean_free_path_f32_u",
        "rm_acoustics_mean_free_path_f32_propagate",
        "rm_acoustics_modal_density_u",
        "rm_acoustics_modal_density_propagate",
        "rm_acoustics_modal_density_f32_u",
        "rm_acoustics_modal_density_f32_propagate",
        "rm_acoustics_mode_count_u",
        "rm_acoustics_mode_count_propagate",
        "rm_acoustics_mode_count_f32_u",
        "rm_acoustics_mode_count_f32_propagate",
        "rm_acoustics_room_constant_u",
        "rm_acoustics_room_constant_propagate",
        "rm_acoustics_room_constant_f32_u",
        "rm_acoustics_room_constant_f32_propagate",
        "rm_acoustics_sabine_absorption_area_u",
        "rm_acoustics_sabine_absorption_area_propagate",
        "rm_acoustics_sabine_absorption_area_f32_u",
        "rm_acoustics_sabine_absorption_area_f32_propagate",
        "rm_acoustics_sabine_reverberation_time_u",
        "rm_acoustics_sabine_reverberation_time_propagate",
        "rm_acoustics_sabine_reverberation_time_f32_u",
        "rm_acoustics_sabine_reverberation_time_f32_propagate",
        "rm_acoustics_schroeder_frequency_u",
        "rm_acoustics_schroeder_frequency_propagate",
        "rm_acoustics_schroeder_frequency_f32_u",
        "rm_acoustics_schroeder_frequency_f32_propagate",
        "rm_acoustics_a_weighting_u",
        "rm_acoustics_a_weighting_propagate",
        "rm_acoustics_a_weighting_f32_u",
        "rm_acoustics_a_weighting_f32_propagate",
        "rm_acoustics_c_weighting_u",
        "rm_acoustics_c_weighting_propagate",
        "rm_acoustics_c_weighting_f32_u",
        "rm_acoustics_c_weighting_f32_propagate",
        "rm_acoustics_frequency_weighting_u",
        "rm_acoustics_frequency_weighting_propagate",
        "rm_acoustics_frequency_weighting_f32_u",
        "rm_acoustics_frequency_weighting_f32_propagate",
        "rm_acoustics_note_text",
    ]

    /// Runs the call of one function; false when there is none.
    static func run(_ name: String) throws -> Bool {
        switch name {
        case "rm_acoustics_db_from_power_ratio":
            _ = try Acoustics.dbFromPowerRatio(ratio: Double(1.0))
            return true
        case "rm_acoustics_db_from_power_ratio_f32":
            _ = try Acoustics.dbFromPowerRatio(ratio: Float(1.0))
            return true
        case "rm_acoustics_db_from_amplitude_ratio":
            _ = try Acoustics.dbFromAmplitudeRatio(ratio: Double(1.0))
            return true
        case "rm_acoustics_db_from_amplitude_ratio_f32":
            _ = try Acoustics.dbFromAmplitudeRatio(ratio: Float(1.0))
            return true
        case "rm_acoustics_power_ratio_from_db":
            _ = try Acoustics.powerRatioFromDb(level: Double(1.0))
            return true
        case "rm_acoustics_power_ratio_from_db_f32":
            _ = try Acoustics.powerRatioFromDb(level: Float(1.0))
            return true
        case "rm_acoustics_amplitude_ratio_from_db":
            _ = try Acoustics.amplitudeRatioFromDb(level: Double(1.0))
            return true
        case "rm_acoustics_amplitude_ratio_from_db_f32":
            _ = try Acoustics.amplitudeRatioFromDb(level: Float(1.0))
            return true
        case "rm_acoustics_db_sum":
            _ = try Acoustics.dbSum(levels: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }))
            return true
        case "rm_acoustics_db_sum_f32":
            _ = try Acoustics.dbSum(levels: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }))
            return true
        case "rm_acoustics_db_mean":
            _ = try Acoustics.dbMean(levels: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }))
            return true
        case "rm_acoustics_db_mean_f32":
            _ = try Acoustics.dbMean(levels: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }))
            return true
        case "rm_acoustics_db_difference":
            _ = try Acoustics.dbDifference(total: Double(1.0), background: Double(1.0))
            return true
        case "rm_acoustics_db_difference_f32":
            _ = try Acoustics.dbDifference(total: Float(1.0), background: Float(1.0))
            return true
        case "rm_acoustics_speed_of_sound_air":
            _ = try Acoustics.speedOfSoundAir(temperature: Double(1.0))
            return true
        case "rm_acoustics_speed_of_sound_air_f32":
            _ = try Acoustics.speedOfSoundAir(temperature: Float(1.0))
            return true
        case "rm_acoustics_air_density":
            _ = try Acoustics.airDensity(temperature: Double(1.0), pressure: Double(1.0))
            return true
        case "rm_acoustics_air_density_f32":
            _ = try Acoustics.airDensity(temperature: Float(1.0), pressure: Float(1.0))
            return true
        case "rm_acoustics_characteristic_impedance_air":
            _ = try Acoustics.characteristicImpedanceAir(temperature: Double(1.0), pressure: Double(1.0))
            return true
        case "rm_acoustics_characteristic_impedance_air_f32":
            _ = try Acoustics.characteristicImpedanceAir(temperature: Float(1.0), pressure: Float(1.0))
            return true
        case "rm_acoustics_wavelength":
            _ = try Acoustics.wavelength(speed: Double(1.0), frequency: Double(1.0))
            return true
        case "rm_acoustics_wavelength_f32":
            _ = try Acoustics.wavelength(speed: Float(1.0), frequency: Float(1.0))
            return true
        case "rm_acoustics_mass_law_normal":
            _ = try Acoustics.massLawNormal(surfaceMass: Double(1.0), frequency: Double(1.0), impedance: Double(1.0))
            return true
        case "rm_acoustics_mass_law_normal_f32":
            _ = try Acoustics.massLawNormal(surfaceMass: Float(1.0), frequency: Float(1.0), impedance: Float(1.0))
            return true
        case "rm_acoustics_mass_law_diffuse":
            _ = try Acoustics.massLawDiffuse(surfaceMass: Double(1.0), frequency: Double(1.0), impedance: Double(1.0), limitAngle: Double(1.0))
            return true
        case "rm_acoustics_mass_law_diffuse_f32":
            _ = try Acoustics.massLawDiffuse(surfaceMass: Float(1.0), frequency: Float(1.0), impedance: Float(1.0), limitAngle: Float(1.0))
            return true
        case "rm_acoustics_critical_frequency":
            _ = try Acoustics.criticalFrequency(speed: Double(1.0), thickness: Double(1.0), youngModulus: Double(1.0), density: Double(1.0), poissonRatio: Double(1.0))
            return true
        case "rm_acoustics_critical_frequency_f32":
            _ = try Acoustics.criticalFrequency(speed: Float(1.0), thickness: Float(1.0), youngModulus: Float(1.0), density: Float(1.0), poissonRatio: Float(1.0))
            return true
        case "rm_acoustics_exact_centre_frequency":
            _ = try Acoustics.exactCentreFrequency(fraction: UInt32(1), index: Int32(1))
            return true
        case "rm_acoustics_exact_centre_frequency_f32":
            _ = try Acoustics.exactCentreFrequencyF32(fraction: UInt32(1), index: Int32(1))
            return true
        case "rm_acoustics_band_edges":
            _ = try Acoustics.bandEdges(fraction: UInt32(1), index: Int32(1))
            return true
        case "rm_acoustics_band_edges_f32":
            _ = try Acoustics.bandEdgesF32(fraction: UInt32(1), index: Int32(1))
            return true
        case "rm_acoustics_band_index":
            _ = try Acoustics.bandIndex(fraction: UInt32(1), frequency: Double(1.0))
            return true
        case "rm_acoustics_band_index_f32":
            _ = try Acoustics.bandIndex(fraction: UInt32(1), frequency: Float(1.0))
            return true
        case "rm_acoustics_a_weighting":
            _ = try Acoustics.aWeighting(frequency: Double(1.0))
            return true
        case "rm_acoustics_a_weighting_f32":
            _ = try Acoustics.aWeighting(frequency: Float(1.0))
            return true
        case "rm_acoustics_c_weighting":
            _ = try Acoustics.cWeighting(frequency: Double(1.0))
            return true
        case "rm_acoustics_c_weighting_f32":
            _ = try Acoustics.cWeighting(frequency: Float(1.0))
            return true
        case "rm_acoustics_frequency_weighting":
            _ = try Acoustics.frequencyWeighting(weighting: Int32(1), frequency: Double(1.0))
            return true
        case "rm_acoustics_frequency_weighting_f32":
            _ = try Acoustics.frequencyWeighting(weighting: Int32(1), frequency: Float(1.0))
            return true
        case "rm_acoustics_equivalent_level":
            _ = try Acoustics.equivalentLevel(pressures: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), reference: Double(1.0))
            return true
        case "rm_acoustics_equivalent_level_f32":
            _ = try Acoustics.equivalentLevel(pressures: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), reference: Float(1.0))
            return true
        case "rm_acoustics_exposure_level":
            _ = try Acoustics.exposureLevel(pressures: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), sampleRate: Double(1.0), reference: Double(1.0))
            return true
        case "rm_acoustics_exposure_level_f32":
            _ = try Acoustics.exposureLevel(pressures: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), sampleRate: Float(1.0), reference: Float(1.0))
            return true
        case "rm_acoustics_exposure_level_from_leq":
            _ = try Acoustics.exposureLevelFromLeq(leq: Double(1.0), duration: Double(1.0))
            return true
        case "rm_acoustics_exposure_level_from_leq_f32":
            _ = try Acoustics.exposureLevelFromLeq(leq: Float(1.0), duration: Float(1.0))
            return true
        case "rm_acoustics_exceedance_level":
            var levels = [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) })
            _ = try Acoustics.exceedanceLevel(levels: &levels, percent: Double(1.0))
            return true
        case "rm_acoustics_exceedance_level_f32":
            var levels = [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) })
            _ = try Acoustics.exceedanceLevel(levels: &levels, percent: Float(1.0))
            return true
        case "rm_acoustics_absorption_area":
            _ = try Acoustics.absorptionArea(areas: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), coefficients: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }))
            return true
        case "rm_acoustics_absorption_area_f32":
            _ = try Acoustics.absorptionArea(areas: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), coefficients: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }))
            return true
        case "rm_acoustics_mean_absorption_coefficient":
            _ = try Acoustics.meanAbsorptionCoefficient(areas: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), coefficients: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }))
            return true
        case "rm_acoustics_mean_absorption_coefficient_f32":
            _ = try Acoustics.meanAbsorptionCoefficient(areas: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), coefficients: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }))
            return true
        case "rm_acoustics_sabine_reverberation_time":
            _ = try Acoustics.sabineReverberationTime(volume: Double(1.0), absorptionArea: Double(1.0), speed: Double(1.0), attenuation: Double(1.0))
            return true
        case "rm_acoustics_sabine_reverberation_time_f32":
            _ = try Acoustics.sabineReverberationTime(volume: Float(1.0), absorptionArea: Float(1.0), speed: Float(1.0), attenuation: Float(1.0))
            return true
        case "rm_acoustics_eyring_reverberation_time":
            _ = try Acoustics.eyringReverberationTime(volume: Double(1.0), surfaceArea: Double(1.0), meanCoefficient: Double(1.0), speed: Double(1.0), attenuation: Double(1.0))
            return true
        case "rm_acoustics_eyring_reverberation_time_f32":
            _ = try Acoustics.eyringReverberationTime(volume: Float(1.0), surfaceArea: Float(1.0), meanCoefficient: Float(1.0), speed: Float(1.0), attenuation: Float(1.0))
            return true
        case "rm_acoustics_millington_reverberation_time":
            _ = try Acoustics.millingtonReverberationTime(volume: Double(1.0), areas: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), coefficients: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), speed: Double(1.0), attenuation: Double(1.0))
            return true
        case "rm_acoustics_millington_reverberation_time_f32":
            _ = try Acoustics.millingtonReverberationTime(volume: Float(1.0), areas: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), coefficients: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), speed: Float(1.0), attenuation: Float(1.0))
            return true
        case "rm_acoustics_schroeder_decay":
            _ = try Acoustics.schroederDecay(impulse: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), outLen: 4)
            return true
        case "rm_acoustics_schroeder_decay_f32":
            _ = try Acoustics.schroederDecay(impulse: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), outLen: 4)
            return true
        case "rm_acoustics_decay_time":
            _ = try Acoustics.decayTime(impulse: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), sampleRate: Double(1.0), range: Int32(1))
            return true
        case "rm_acoustics_decay_time_f32":
            _ = try Acoustics.decayTime(impulse: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), sampleRate: Float(1.0), range: Int32(1))
            return true
        case "rm_acoustics_decay_time_between":
            _ = try Acoustics.decayTimeBetween(impulse: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), sampleRate: Double(1.0), startDb: Double(1.0), endDb: Double(1.0))
            return true
        case "rm_acoustics_decay_time_between_f32":
            _ = try Acoustics.decayTimeBetween(impulse: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), sampleRate: Float(1.0), startDb: Float(1.0), endDb: Float(1.0))
            return true
        case "rm_acoustics_clarity":
            _ = try Acoustics.clarity(impulse: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), sampleRate: Double(1.0), earlyTime: Double(1.0))
            return true
        case "rm_acoustics_clarity_f32":
            _ = try Acoustics.clarity(impulse: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), sampleRate: Float(1.0), earlyTime: Float(1.0))
            return true
        case "rm_acoustics_definition":
            _ = try Acoustics.definition(impulse: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), sampleRate: Double(1.0), earlyTime: Double(1.0))
            return true
        case "rm_acoustics_definition_f32":
            _ = try Acoustics.definition(impulse: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), sampleRate: Float(1.0), earlyTime: Float(1.0))
            return true
        case "rm_acoustics_centre_time":
            _ = try Acoustics.centreTime(impulse: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), sampleRate: Double(1.0))
            return true
        case "rm_acoustics_centre_time_f32":
            _ = try Acoustics.centreTime(impulse: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), sampleRate: Float(1.0))
            return true
        case "rm_acoustics_molar_mass_humid_air":
            _ = try Acoustics.molarMassHumidAir(vapourFraction: Double(1.0))
            return true
        case "rm_acoustics_molar_mass_humid_air_f32":
            _ = try Acoustics.molarMassHumidAir(vapourFraction: Float(1.0))
            return true
        case "rm_acoustics_heat_capacity_ratio_humid_air":
            _ = try Acoustics.heatCapacityRatioHumidAir(vapourFraction: Double(1.0))
            return true
        case "rm_acoustics_heat_capacity_ratio_humid_air_f32":
            _ = try Acoustics.heatCapacityRatioHumidAir(vapourFraction: Float(1.0))
            return true
        case "rm_acoustics_speed_of_sound_humid_air":
            _ = try Acoustics.speedOfSoundHumidAir(temperature: Double(1.0), vapourFraction: Double(1.0))
            return true
        case "rm_acoustics_speed_of_sound_humid_air_f32":
            _ = try Acoustics.speedOfSoundHumidAir(temperature: Float(1.0), vapourFraction: Float(1.0))
            return true
        case "rm_acoustics_humid_air_density":
            _ = try Acoustics.humidAirDensity(temperature: Double(1.0), pressure: Double(1.0), vapourFraction: Double(1.0))
            return true
        case "rm_acoustics_humid_air_density_f32":
            _ = try Acoustics.humidAirDensity(temperature: Float(1.0), pressure: Float(1.0), vapourFraction: Float(1.0))
            return true
        case "rm_acoustics_band_filter":
            var sos = [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) })
            _ = try Acoustics.bandFilter(fraction: UInt32(1), index: Int32(1), order: UInt32(1), sampleRate: Double(1.0), sos: &sos)
            return true
        case "rm_acoustics_band_filter_f32":
            var sos = [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) })
            _ = try Acoustics.bandFilter(fraction: UInt32(1), index: Int32(1), order: UInt32(1), sampleRate: Float(1.0), sos: &sos)
            return true
        case "rm_acoustics_exponential_mean_squares":
            _ = try Acoustics.exponentialMeanSquares(pressures: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), sampleRate: Double(1.0), timeConstant: Double(1.0), outLen: 4)
            return true
        case "rm_acoustics_exponential_mean_squares_f32":
            _ = try Acoustics.exponentialMeanSquares(pressures: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), sampleRate: Float(1.0), timeConstant: Float(1.0), outLen: 4)
            return true
        case "rm_acoustics_max_time_weighted_level":
            _ = try Acoustics.maxTimeWeightedLevel(pressures: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), sampleRate: Double(1.0), timeConstant: Double(1.0), reference: Double(1.0))
            return true
        case "rm_acoustics_max_time_weighted_level_f32":
            _ = try Acoustics.maxTimeWeightedLevel(pressures: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), sampleRate: Float(1.0), timeConstant: Float(1.0), reference: Float(1.0))
            return true
        case "rm_acoustics_peak_level":
            _ = try Acoustics.peakLevel(pressures: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), reference: Double(1.0))
            return true
        case "rm_acoustics_peak_level_f32":
            _ = try Acoustics.peakLevel(pressures: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), reference: Float(1.0))
            return true
        case "rm_acoustics_daily_exposure_level":
            _ = try Acoustics.dailyExposureLevel(levels: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), durations: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), referenceDuration: Double(1.0))
            return true
        case "rm_acoustics_daily_exposure_level_f32":
            _ = try Acoustics.dailyExposureLevel(levels: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), durations: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), referenceDuration: Float(1.0))
            return true
        case "rm_acoustics_noise_dose":
            _ = try Acoustics.noiseDose(levels: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), durations: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), criterionLevel: Double(1.0), criterionDuration: Double(1.0), exchangeRate: Double(1.0), threshold: Double(1.0))
            return true
        case "rm_acoustics_noise_dose_f32":
            _ = try Acoustics.noiseDose(levels: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), durations: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), criterionLevel: Float(1.0), criterionDuration: Float(1.0), exchangeRate: Float(1.0), threshold: Float(1.0))
            return true
        case "rm_acoustics_allowed_duration":
            _ = try Acoustics.allowedDuration(level: Double(1.0), criterionLevel: Double(1.0), criterionDuration: Double(1.0), exchangeRate: Double(1.0))
            return true
        case "rm_acoustics_allowed_duration_f32":
            _ = try Acoustics.allowedDuration(level: Float(1.0), criterionLevel: Float(1.0), criterionDuration: Float(1.0), exchangeRate: Float(1.0))
            return true
        case "rm_acoustics_dose_to_twa":
            _ = try Acoustics.doseToTwa(dose: Double(1.0), criterionLevel: Double(1.0), exchangeRate: Double(1.0))
            return true
        case "rm_acoustics_dose_to_twa_f32":
            _ = try Acoustics.doseToTwa(dose: Float(1.0), criterionLevel: Float(1.0), exchangeRate: Float(1.0))
            return true
        case "rm_acoustics_sabine_absorption_area":
            _ = try Acoustics.sabineAbsorptionArea(volume: Double(1.0), reverberationTime: Double(1.0), speed: Double(1.0), attenuation: Double(1.0))
            return true
        case "rm_acoustics_sabine_absorption_area_f32":
            _ = try Acoustics.sabineAbsorptionArea(volume: Float(1.0), reverberationTime: Float(1.0), speed: Float(1.0), attenuation: Float(1.0))
            return true
        case "rm_acoustics_eyring_mean_coefficient":
            _ = try Acoustics.eyringMeanCoefficient(volume: Double(1.0), surfaceArea: Double(1.0), reverberationTime: Double(1.0), speed: Double(1.0), attenuation: Double(1.0))
            return true
        case "rm_acoustics_eyring_mean_coefficient_f32":
            _ = try Acoustics.eyringMeanCoefficient(volume: Float(1.0), surfaceArea: Float(1.0), reverberationTime: Float(1.0), speed: Float(1.0), attenuation: Float(1.0))
            return true
        case "rm_acoustics_room_constant":
            _ = try Acoustics.roomConstant(absorptionArea: Double(1.0), meanCoefficient: Double(1.0))
            return true
        case "rm_acoustics_room_constant_f32":
            _ = try Acoustics.roomConstant(absorptionArea: Float(1.0), meanCoefficient: Float(1.0))
            return true
        case "rm_acoustics_critical_distance":
            _ = try Acoustics.criticalDistance(directivity: Double(1.0), roomConstant: Double(1.0))
            return true
        case "rm_acoustics_critical_distance_f32":
            _ = try Acoustics.criticalDistance(directivity: Float(1.0), roomConstant: Float(1.0))
            return true
        case "rm_acoustics_direct_reverberant_level":
            _ = try Acoustics.directReverberantLevel(powerLevel: Double(1.0), directivity: Double(1.0), distance: Double(1.0), roomConstant: Double(1.0))
            return true
        case "rm_acoustics_direct_reverberant_level_f32":
            _ = try Acoustics.directReverberantLevel(powerLevel: Float(1.0), directivity: Float(1.0), distance: Float(1.0), roomConstant: Float(1.0))
            return true
        case "rm_acoustics_schroeder_frequency":
            _ = try Acoustics.schroederFrequency(reverberationTime: Double(1.0), volume: Double(1.0), speed: Double(1.0))
            return true
        case "rm_acoustics_schroeder_frequency_f32":
            _ = try Acoustics.schroederFrequency(reverberationTime: Float(1.0), volume: Float(1.0), speed: Float(1.0))
            return true
        case "rm_acoustics_rectangular_mode_frequency":
            _ = try Acoustics.rectangularModeFrequency(lengths: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), orders: [UInt32(1), 2, 3], speed: Double(1.0))
            return true
        case "rm_acoustics_rectangular_mode_frequency_f32":
            _ = try Acoustics.rectangularModeFrequency(lengths: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), orders: [UInt32(1), 2, 3], speed: Float(1.0))
            return true
        case "rm_acoustics_mode_count":
            _ = try Acoustics.modeCount(volume: Double(1.0), area: Double(1.0), edgeLength: Double(1.0), frequency: Double(1.0), speed: Double(1.0))
            return true
        case "rm_acoustics_mode_count_f32":
            _ = try Acoustics.modeCount(volume: Float(1.0), area: Float(1.0), edgeLength: Float(1.0), frequency: Float(1.0), speed: Float(1.0))
            return true
        case "rm_acoustics_modal_density":
            _ = try Acoustics.modalDensity(volume: Double(1.0), area: Double(1.0), edgeLength: Double(1.0), frequency: Double(1.0), speed: Double(1.0))
            return true
        case "rm_acoustics_modal_density_f32":
            _ = try Acoustics.modalDensity(volume: Float(1.0), area: Float(1.0), edgeLength: Float(1.0), frequency: Float(1.0), speed: Float(1.0))
            return true
        case "rm_acoustics_mean_free_path":
            _ = try Acoustics.meanFreePath(volume: Double(1.0), area: Double(1.0))
            return true
        case "rm_acoustics_mean_free_path_f32":
            _ = try Acoustics.meanFreePath(volume: Float(1.0), area: Float(1.0))
            return true
        case "rm_acoustics_fitzroy_reverberation_time":
            _ = try Acoustics.fitzroyReverberationTime(volume: Double(1.0), areas: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), coefficients: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), speed: Double(1.0))
            return true
        case "rm_acoustics_fitzroy_reverberation_time_f32":
            _ = try Acoustics.fitzroyReverberationTime(volume: Float(1.0), areas: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), coefficients: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), speed: Float(1.0))
            return true
        case "rm_acoustics_weighting_filter":
            var sos = [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) })
            _ = try Acoustics.weightingFilter(weighting: Int32(1), sampleRate: Double(1.0), sos: &sos)
            return true
        case "rm_acoustics_weighting_filter_f32":
            var sos = [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) })
            _ = try Acoustics.weightingFilter(weighting: Int32(1), sampleRate: Float(1.0), sos: &sos)
            return true
        case "rm_acoustics_sos_response_db":
            _ = try Acoustics.sosResponseDb(sos: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), frequency: Double(1.0), sampleRate: Double(1.0))
            return true
        case "rm_acoustics_sos_response_db_f32":
            _ = try Acoustics.sosResponseDb(sos: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), frequency: Float(1.0), sampleRate: Float(1.0))
            return true
        case "rm_acoustics_sos_filter":
            var state = [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) })
            _ = try Acoustics.sosFilter(sos: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), state: &state, input: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), outLen: 4)
            return true
        case "rm_acoustics_sos_filter_f32":
            var state = [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) })
            _ = try Acoustics.sosFilter(sos: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), state: &state, input: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), outLen: 4)
            return true
        case "rm_acoustics_weighted_band_levels":
            _ = try Acoustics.weightedBandLevels(weighting: Int32(1), fraction: UInt32(1), firstIndex: Int32(1), bandLevels: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), outLen: 4)
            return true
        case "rm_acoustics_weighted_band_levels_f32":
            _ = try Acoustics.weightedBandLevels(weighting: Int32(1), fraction: UInt32(1), firstIndex: Int32(1), bandLevels: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), outLen: 4)
            return true
        case "rm_acoustics_weighted_total_level":
            _ = try Acoustics.weightedTotalLevel(weighting: Int32(1), fraction: UInt32(1), firstIndex: Int32(1), bandLevels: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }))
            return true
        case "rm_acoustics_weighted_total_level_f32":
            _ = try Acoustics.weightedTotalLevel(weighting: Int32(1), fraction: UInt32(1), firstIndex: Int32(1), bandLevels: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }))
            return true
        case "rm_acoustics_highest_band_index":
            _ = try Acoustics.highestBandIndex(fraction: UInt32(1), sampleRate: Double(1.0))
            return true
        case "rm_acoustics_highest_band_index_f32":
            _ = try Acoustics.highestBandIndex(fraction: UInt32(1), sampleRate: Float(1.0))
            return true
        case "rm_acoustics_calibration_factor":
            _ = try Acoustics.calibrationFactor(samples: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), knownRms: Double(1.0))
            return true
        case "rm_acoustics_calibration_factor_f32":
            _ = try Acoustics.calibrationFactor(samples: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), knownRms: Float(1.0))
            return true
        case "rm_acoustics_calibration_level_u":
            _ = try Acoustics.calibrationLevelU(calibration: Double(1.0), calibrationU: Double(1.0))
            return true
        case "rm_acoustics_calibration_level_u_f32":
            _ = try Acoustics.calibrationLevelU(calibration: Float(1.0), calibrationU: Float(1.0))
            return true
        case "rm_acoustics_band_bank_design":
            var sos = [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) })
            _ = try Acoustics.bandBankDesign(fraction: UInt32(1), firstIndex: Int32(1), order: UInt32(1), sampleRate: Double(1.0), sos: &sos)
            return true
        case "rm_acoustics_band_bank_design_f32":
            var sos = [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) })
            _ = try Acoustics.bandBankDesign(fraction: UInt32(1), firstIndex: Int32(1), order: UInt32(1), sampleRate: Float(1.0), sos: &sos)
            return true
        case "rm_acoustics_band_bank_accumulate":
            var state = [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) })
            var energy = [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) })
            _ = try Acoustics.bandBankAccumulate(order: UInt32(1), sos: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), state: &state, samples: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), calibration: Double(1.0), energy: &energy)
            return true
        case "rm_acoustics_band_bank_accumulate_f32":
            var state = [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) })
            var energy = [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) })
            _ = try Acoustics.bandBankAccumulate(order: UInt32(1), sos: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), state: &state, samples: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), calibration: Float(1.0), energy: &energy)
            return true
        case "rm_acoustics_band_bank_levels":
            _ = try Acoustics.bandBankLevels(energy: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), count: Int(1), reference: Double(1.0), outLen: 4)
            return true
        case "rm_acoustics_band_bank_levels_f32":
            _ = try Acoustics.bandBankLevels(energy: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), count: Int(1), reference: Float(1.0), outLen: 4)
            return true
        case "rm_acoustics_recording_band_levels":
            var sos = [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) })
            var state = [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) })
            _ = try Acoustics.recordingBandLevels(fraction: UInt32(1), firstIndex: Int32(1), order: UInt32(1), samples: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), sampleRate: Double(1.0), calibration: Double(1.0), reference: Double(1.0), sos: &sos, state: &state, outLen: 4)
            return true
        case "rm_acoustics_recording_band_levels_f32":
            var sos = [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) })
            var state = [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) })
            _ = try Acoustics.recordingBandLevels(fraction: UInt32(1), firstIndex: Int32(1), order: UInt32(1), samples: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), sampleRate: Float(1.0), calibration: Float(1.0), reference: Float(1.0), sos: &sos, state: &state, outLen: 4)
            return true
        case "rm_acoustics_weighted_energy_accumulate":
            var state = [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) })
            var energy = Double(0)
            _ = try Acoustics.weightedEnergyAccumulate(sos: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), state: &state, samples: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), calibration: Double(1.0), energy: &energy)
            return true
        case "rm_acoustics_weighted_energy_accumulate_f32":
            var state = [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) })
            var energy = Float(0)
            _ = try Acoustics.weightedEnergyAccumulate(sos: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), state: &state, samples: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), calibration: Float(1.0), energy: &energy)
            return true
        case "rm_acoustics_recording_total_level":
            var sos = [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) })
            var state = [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) })
            _ = try Acoustics.recordingTotalLevel(weighting: Int32(1), samples: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), sampleRate: Double(1.0), calibration: Double(1.0), reference: Double(1.0), sos: &sos, state: &state)
            return true
        case "rm_acoustics_recording_total_level_f32":
            var sos = [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) })
            var state = [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) })
            _ = try Acoustics.recordingTotalLevel(weighting: Int32(1), samples: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), sampleRate: Float(1.0), calibration: Float(1.0), reference: Float(1.0), sos: &sos, state: &state)
            return true
        case "rm_acoustics_recording_level_series":
            var sos = [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) })
            var state = [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) })
            _ = try Acoustics.recordingLevelSeries(weighting: Int32(1), samples: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), sampleRate: Double(1.0), calibration: Double(1.0), reference: Double(1.0), timeConstant: Double(1.0), sos: &sos, state: &state, outLen: 4)
            return true
        case "rm_acoustics_recording_level_series_f32":
            var sos = [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) })
            var state = [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) })
            _ = try Acoustics.recordingLevelSeries(weighting: Int32(1), samples: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), sampleRate: Float(1.0), calibration: Float(1.0), reference: Float(1.0), timeConstant: Float(1.0), sos: &sos, state: &state, outLen: 4)
            return true
        case "rm_acoustics_channel_weights":
            var weights = [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) })
            _ = try Acoustics.channelWeights(layout: Int32(1), weights: &weights)
            return true
        case "rm_acoustics_channel_weights_f32":
            var weights = [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) })
            _ = try Acoustics.channelWeights(layout: Int32(1), weights: &weights)
            return true
        case "rm_acoustics_k_weighting_design":
            _ = try Acoustics.kWeightingDesign(sampleRate: Double(1.0), outLen: 4)
            return true
        case "rm_acoustics_k_weighting_design_f32":
            _ = try Acoustics.kWeightingDesign(sampleRate: Float(1.0), outLen: 4)
            return true
        case "rm_acoustics_segment_length":
            _ = try Acoustics.segmentLength(sampleRate: Double(1.0))
            return true
        case "rm_acoustics_segment_length_f32":
            _ = try Acoustics.segmentLength(sampleRate: Float(1.0))
            return true
        case "rm_acoustics_segment_powers":
            var state = [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) })
            _ = try Acoustics.segmentPowers(samples: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), frames: Int(1), channelCount: Int(1), weights: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), sampleRate: Double(1.0), state: &state, outLen: 4)
            return true
        case "rm_acoustics_segment_powers_f32":
            var state = [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) })
            _ = try Acoustics.segmentPowers(samples: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), frames: Int(1), channelCount: Int(1), weights: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), sampleRate: Float(1.0), state: &state, outLen: 4)
            return true
        case "rm_acoustics_loudness_from_power":
            _ = try Acoustics.loudnessFromPower(power: Double(1.0))
            return true
        case "rm_acoustics_loudness_from_power_f32":
            _ = try Acoustics.loudnessFromPower(power: Float(1.0))
            return true
        case "rm_acoustics_loudness_from_power_u":
            _ = try Acoustics.loudnessFromPowerU(power: Double(1.0), powerU: Double(1.0))
            return true
        case "rm_acoustics_loudness_from_power_u_f32":
            _ = try Acoustics.loudnessFromPowerU(power: Float(1.0), powerU: Float(1.0))
            return true
        case "rm_acoustics_windowed_loudness":
            _ = try Acoustics.windowedLoudness(segments: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), window: Int(1), outLen: 4)
            return true
        case "rm_acoustics_windowed_loudness_f32":
            _ = try Acoustics.windowedLoudness(segments: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), window: Int(1), outLen: 4)
            return true
        case "rm_acoustics_momentary_loudness_series":
            _ = try Acoustics.momentaryLoudnessSeries(segments: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), outLen: 4)
            return true
        case "rm_acoustics_momentary_loudness_series_f32":
            _ = try Acoustics.momentaryLoudnessSeries(segments: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), outLen: 4)
            return true
        case "rm_acoustics_short_term_loudness_series":
            _ = try Acoustics.shortTermLoudnessSeries(segments: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), outLen: 4)
            return true
        case "rm_acoustics_short_term_loudness_series_f32":
            _ = try Acoustics.shortTermLoudnessSeries(segments: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), outLen: 4)
            return true
        case "rm_acoustics_integrated_loudness":
            _ = try Acoustics.integratedLoudness(segments: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }))
            return true
        case "rm_acoustics_integrated_loudness_f32":
            _ = try Acoustics.integratedLoudness(segments: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }))
            return true
        case "rm_acoustics_programme_loudness":
            var segments = [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) })
            _ = try Acoustics.programmeLoudness(layout: Int32(1), samples: [Double]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Double($0) }), frames: Int(1), sampleRate: Double(1.0), segments: &segments)
            return true
        case "rm_acoustics_programme_loudness_f32":
            var segments = [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) })
            _ = try Acoustics.programmeLoudness(layout: Int32(1), samples: [Float]([0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625].map { Float($0) }), frames: Int(1), sampleRate: Float(1.0), segments: &segments)
            return true
        case "rm_acoustics_error_kind":
            _ = Acoustics.errorKind(code: Int32(1))
            return true
        case "rm_acoustics_error_kind_name":
            _ = Acoustics.errorKindName(code: Int32(1))
            return true
        case "rm_acoustics_version":
            _ = Acoustics.version()
            return true
        case "rm_acoustics_air_density_u":
            _ = try Acoustics.airDensityU(temperature: Measured(value: Double(1.0), stdDev: Double(0.1)), pressure: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_air_density_propagate":
            _ = try Acoustics.airDensityPropagate(values: [Double(1.0), Double(2.0)], stdDevs: [Double(1.0), Double(2.0)])
            return true
        case "rm_acoustics_air_density_f32_u":
            _ = try Acoustics.airDensityU(temperature: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), pressure: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_air_density_f32_propagate":
            _ = try Acoustics.airDensityPropagate(values: [Float(1.0), Float(2.0)], stdDevs: [Float(1.0), Float(2.0)])
            return true
        case "rm_acoustics_characteristic_impedance_air_u":
            _ = try Acoustics.characteristicImpedanceAirU(temperature: Measured(value: Double(1.0), stdDev: Double(0.1)), pressure: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_characteristic_impedance_air_propagate":
            _ = try Acoustics.characteristicImpedanceAirPropagate(values: [Double(1.0), Double(2.0)], stdDevs: [Double(1.0), Double(2.0)])
            return true
        case "rm_acoustics_characteristic_impedance_air_f32_u":
            _ = try Acoustics.characteristicImpedanceAirU(temperature: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), pressure: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_characteristic_impedance_air_f32_propagate":
            _ = try Acoustics.characteristicImpedanceAirPropagate(values: [Float(1.0), Float(2.0)], stdDevs: [Float(1.0), Float(2.0)])
            return true
        case "rm_acoustics_heat_capacity_ratio_humid_air_u":
            _ = try Acoustics.heatCapacityRatioHumidAirU(vapourFraction: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_heat_capacity_ratio_humid_air_propagate":
            _ = try Acoustics.heatCapacityRatioHumidAirPropagate(values: [Double(1.0)], stdDevs: [Double(1.0)])
            return true
        case "rm_acoustics_heat_capacity_ratio_humid_air_f32_u":
            _ = try Acoustics.heatCapacityRatioHumidAirU(vapourFraction: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_heat_capacity_ratio_humid_air_f32_propagate":
            _ = try Acoustics.heatCapacityRatioHumidAirPropagate(values: [Float(1.0)], stdDevs: [Float(1.0)])
            return true
        case "rm_acoustics_humid_air_density_u":
            _ = try Acoustics.humidAirDensityU(temperature: Measured(value: Double(1.0), stdDev: Double(0.1)), pressure: Measured(value: Double(1.0), stdDev: Double(0.1)), vapourFraction: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_humid_air_density_propagate":
            _ = try Acoustics.humidAirDensityPropagate(values: [Double(1.0), Double(2.0), Double(3.0)], stdDevs: [Double(1.0), Double(2.0), Double(3.0)])
            return true
        case "rm_acoustics_humid_air_density_f32_u":
            _ = try Acoustics.humidAirDensityU(temperature: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), pressure: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), vapourFraction: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_humid_air_density_f32_propagate":
            _ = try Acoustics.humidAirDensityPropagate(values: [Float(1.0), Float(2.0), Float(3.0)], stdDevs: [Float(1.0), Float(2.0), Float(3.0)])
            return true
        case "rm_acoustics_molar_mass_humid_air_u":
            _ = try Acoustics.molarMassHumidAirU(vapourFraction: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_molar_mass_humid_air_propagate":
            _ = try Acoustics.molarMassHumidAirPropagate(values: [Double(1.0)], stdDevs: [Double(1.0)])
            return true
        case "rm_acoustics_molar_mass_humid_air_f32_u":
            _ = try Acoustics.molarMassHumidAirU(vapourFraction: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_molar_mass_humid_air_f32_propagate":
            _ = try Acoustics.molarMassHumidAirPropagate(values: [Float(1.0)], stdDevs: [Float(1.0)])
            return true
        case "rm_acoustics_speed_of_sound_air_u":
            _ = try Acoustics.speedOfSoundAirU(temperature: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_speed_of_sound_air_propagate":
            _ = try Acoustics.speedOfSoundAirPropagate(values: [Double(1.0)], stdDevs: [Double(1.0)])
            return true
        case "rm_acoustics_speed_of_sound_air_f32_u":
            _ = try Acoustics.speedOfSoundAirU(temperature: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_speed_of_sound_air_f32_propagate":
            _ = try Acoustics.speedOfSoundAirPropagate(values: [Float(1.0)], stdDevs: [Float(1.0)])
            return true
        case "rm_acoustics_speed_of_sound_humid_air_u":
            _ = try Acoustics.speedOfSoundHumidAirU(temperature: Measured(value: Double(1.0), stdDev: Double(0.1)), vapourFraction: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_speed_of_sound_humid_air_propagate":
            _ = try Acoustics.speedOfSoundHumidAirPropagate(values: [Double(1.0), Double(2.0)], stdDevs: [Double(1.0), Double(2.0)])
            return true
        case "rm_acoustics_speed_of_sound_humid_air_f32_u":
            _ = try Acoustics.speedOfSoundHumidAirU(temperature: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), vapourFraction: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_speed_of_sound_humid_air_f32_propagate":
            _ = try Acoustics.speedOfSoundHumidAirPropagate(values: [Float(1.0), Float(2.0)], stdDevs: [Float(1.0), Float(2.0)])
            return true
        case "rm_acoustics_wavelength_u":
            _ = try Acoustics.wavelengthU(speed: Measured(value: Double(1.0), stdDev: Double(0.1)), frequency: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_wavelength_propagate":
            _ = try Acoustics.wavelengthPropagate(values: [Double(1.0), Double(2.0)], stdDevs: [Double(1.0), Double(2.0)])
            return true
        case "rm_acoustics_wavelength_f32_u":
            _ = try Acoustics.wavelengthU(speed: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), frequency: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_wavelength_f32_propagate":
            _ = try Acoustics.wavelengthPropagate(values: [Float(1.0), Float(2.0)], stdDevs: [Float(1.0), Float(2.0)])
            return true
        case "rm_acoustics_amplitude_ratio_from_db_u":
            _ = try Acoustics.amplitudeRatioFromDbU(level: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_amplitude_ratio_from_db_propagate":
            _ = try Acoustics.amplitudeRatioFromDbPropagate(values: [Double(1.0)], stdDevs: [Double(1.0)])
            return true
        case "rm_acoustics_amplitude_ratio_from_db_f32_u":
            _ = try Acoustics.amplitudeRatioFromDbU(level: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_amplitude_ratio_from_db_f32_propagate":
            _ = try Acoustics.amplitudeRatioFromDbPropagate(values: [Float(1.0)], stdDevs: [Float(1.0)])
            return true
        case "rm_acoustics_db_difference_u":
            _ = try Acoustics.dbDifferenceU(total: Measured(value: Double(1.0), stdDev: Double(0.1)), background: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_db_difference_propagate":
            _ = try Acoustics.dbDifferencePropagate(values: [Double(1.0), Double(2.0)], stdDevs: [Double(1.0), Double(2.0)])
            return true
        case "rm_acoustics_db_difference_f32_u":
            _ = try Acoustics.dbDifferenceU(total: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), background: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_db_difference_f32_propagate":
            _ = try Acoustics.dbDifferencePropagate(values: [Float(1.0), Float(2.0)], stdDevs: [Float(1.0), Float(2.0)])
            return true
        case "rm_acoustics_db_from_amplitude_ratio_u":
            _ = try Acoustics.dbFromAmplitudeRatioU(ratio: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_db_from_amplitude_ratio_propagate":
            _ = try Acoustics.dbFromAmplitudeRatioPropagate(values: [Double(1.0)], stdDevs: [Double(1.0)])
            return true
        case "rm_acoustics_db_from_amplitude_ratio_f32_u":
            _ = try Acoustics.dbFromAmplitudeRatioU(ratio: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_db_from_amplitude_ratio_f32_propagate":
            _ = try Acoustics.dbFromAmplitudeRatioPropagate(values: [Float(1.0)], stdDevs: [Float(1.0)])
            return true
        case "rm_acoustics_db_from_power_ratio_u":
            _ = try Acoustics.dbFromPowerRatioU(ratio: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_db_from_power_ratio_propagate":
            _ = try Acoustics.dbFromPowerRatioPropagate(values: [Double(1.0)], stdDevs: [Double(1.0)])
            return true
        case "rm_acoustics_db_from_power_ratio_f32_u":
            _ = try Acoustics.dbFromPowerRatioU(ratio: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_db_from_power_ratio_f32_propagate":
            _ = try Acoustics.dbFromPowerRatioPropagate(values: [Float(1.0)], stdDevs: [Float(1.0)])
            return true
        case "rm_acoustics_power_ratio_from_db_u":
            _ = try Acoustics.powerRatioFromDbU(level: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_power_ratio_from_db_propagate":
            _ = try Acoustics.powerRatioFromDbPropagate(values: [Double(1.0)], stdDevs: [Double(1.0)])
            return true
        case "rm_acoustics_power_ratio_from_db_f32_u":
            _ = try Acoustics.powerRatioFromDbU(level: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_power_ratio_from_db_f32_propagate":
            _ = try Acoustics.powerRatioFromDbPropagate(values: [Float(1.0)], stdDevs: [Float(1.0)])
            return true
        case "rm_acoustics_allowed_duration_u":
            _ = try Acoustics.allowedDurationU(level: Measured(value: Double(1.0), stdDev: Double(0.1)), criterionLevel: Measured(value: Double(1.0), stdDev: Double(0.1)), criterionDuration: Measured(value: Double(1.0), stdDev: Double(0.1)), exchangeRate: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_allowed_duration_propagate":
            _ = try Acoustics.allowedDurationPropagate(values: [Double(1.0), Double(2.0), Double(3.0), Double(4.0)], stdDevs: [Double(1.0), Double(2.0), Double(3.0), Double(4.0)])
            return true
        case "rm_acoustics_allowed_duration_f32_u":
            _ = try Acoustics.allowedDurationU(level: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), criterionLevel: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), criterionDuration: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), exchangeRate: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_allowed_duration_f32_propagate":
            _ = try Acoustics.allowedDurationPropagate(values: [Float(1.0), Float(2.0), Float(3.0), Float(4.0)], stdDevs: [Float(1.0), Float(2.0), Float(3.0), Float(4.0)])
            return true
        case "rm_acoustics_dose_to_twa_u":
            _ = try Acoustics.doseToTwaU(dose: Measured(value: Double(1.0), stdDev: Double(0.1)), criterionLevel: Measured(value: Double(1.0), stdDev: Double(0.1)), exchangeRate: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_dose_to_twa_propagate":
            _ = try Acoustics.doseToTwaPropagate(values: [Double(1.0), Double(2.0), Double(3.0)], stdDevs: [Double(1.0), Double(2.0), Double(3.0)])
            return true
        case "rm_acoustics_dose_to_twa_f32_u":
            _ = try Acoustics.doseToTwaU(dose: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), criterionLevel: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), exchangeRate: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_dose_to_twa_f32_propagate":
            _ = try Acoustics.doseToTwaPropagate(values: [Float(1.0), Float(2.0), Float(3.0)], stdDevs: [Float(1.0), Float(2.0), Float(3.0)])
            return true
        case "rm_acoustics_exposure_level_from_leq_u":
            _ = try Acoustics.exposureLevelFromLeqU(leq: Measured(value: Double(1.0), stdDev: Double(0.1)), duration: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_exposure_level_from_leq_propagate":
            _ = try Acoustics.exposureLevelFromLeqPropagate(values: [Double(1.0), Double(2.0)], stdDevs: [Double(1.0), Double(2.0)])
            return true
        case "rm_acoustics_exposure_level_from_leq_f32_u":
            _ = try Acoustics.exposureLevelFromLeqU(leq: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), duration: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_exposure_level_from_leq_f32_propagate":
            _ = try Acoustics.exposureLevelFromLeqPropagate(values: [Float(1.0), Float(2.0)], stdDevs: [Float(1.0), Float(2.0)])
            return true
        case "rm_acoustics_critical_frequency_u":
            _ = try Acoustics.criticalFrequencyU(speed: Measured(value: Double(1.0), stdDev: Double(0.1)), thickness: Measured(value: Double(1.0), stdDev: Double(0.1)), youngModulus: Measured(value: Double(1.0), stdDev: Double(0.1)), density: Measured(value: Double(1.0), stdDev: Double(0.1)), poissonRatio: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_critical_frequency_propagate":
            _ = try Acoustics.criticalFrequencyPropagate(values: [Double(1.0), Double(2.0), Double(3.0), Double(4.0), Double(5.0)], stdDevs: [Double(1.0), Double(2.0), Double(3.0), Double(4.0), Double(5.0)])
            return true
        case "rm_acoustics_critical_frequency_f32_u":
            _ = try Acoustics.criticalFrequencyU(speed: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), thickness: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), youngModulus: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), density: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), poissonRatio: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_critical_frequency_f32_propagate":
            _ = try Acoustics.criticalFrequencyPropagate(values: [Float(1.0), Float(2.0), Float(3.0), Float(4.0), Float(5.0)], stdDevs: [Float(1.0), Float(2.0), Float(3.0), Float(4.0), Float(5.0)])
            return true
        case "rm_acoustics_mass_law_diffuse_u":
            _ = try Acoustics.massLawDiffuseU(surfaceMass: Measured(value: Double(1.0), stdDev: Double(0.1)), frequency: Measured(value: Double(1.0), stdDev: Double(0.1)), impedance: Measured(value: Double(1.0), stdDev: Double(0.1)), limitAngle: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_mass_law_diffuse_propagate":
            _ = try Acoustics.massLawDiffusePropagate(values: [Double(1.0), Double(2.0), Double(3.0), Double(4.0)], stdDevs: [Double(1.0), Double(2.0), Double(3.0), Double(4.0)])
            return true
        case "rm_acoustics_mass_law_diffuse_f32_u":
            _ = try Acoustics.massLawDiffuseU(surfaceMass: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), frequency: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), impedance: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), limitAngle: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_mass_law_diffuse_f32_propagate":
            _ = try Acoustics.massLawDiffusePropagate(values: [Float(1.0), Float(2.0), Float(3.0), Float(4.0)], stdDevs: [Float(1.0), Float(2.0), Float(3.0), Float(4.0)])
            return true
        case "rm_acoustics_mass_law_normal_u":
            _ = try Acoustics.massLawNormalU(surfaceMass: Measured(value: Double(1.0), stdDev: Double(0.1)), frequency: Measured(value: Double(1.0), stdDev: Double(0.1)), impedance: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_mass_law_normal_propagate":
            _ = try Acoustics.massLawNormalPropagate(values: [Double(1.0), Double(2.0), Double(3.0)], stdDevs: [Double(1.0), Double(2.0), Double(3.0)])
            return true
        case "rm_acoustics_mass_law_normal_f32_u":
            _ = try Acoustics.massLawNormalU(surfaceMass: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), frequency: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), impedance: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_mass_law_normal_f32_propagate":
            _ = try Acoustics.massLawNormalPropagate(values: [Float(1.0), Float(2.0), Float(3.0)], stdDevs: [Float(1.0), Float(2.0), Float(3.0)])
            return true
        case "rm_acoustics_critical_distance_u":
            _ = try Acoustics.criticalDistanceU(directivity: Measured(value: Double(1.0), stdDev: Double(0.1)), roomConstant: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_critical_distance_propagate":
            _ = try Acoustics.criticalDistancePropagate(values: [Double(1.0), Double(2.0)], stdDevs: [Double(1.0), Double(2.0)])
            return true
        case "rm_acoustics_critical_distance_f32_u":
            _ = try Acoustics.criticalDistanceU(directivity: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), roomConstant: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_critical_distance_f32_propagate":
            _ = try Acoustics.criticalDistancePropagate(values: [Float(1.0), Float(2.0)], stdDevs: [Float(1.0), Float(2.0)])
            return true
        case "rm_acoustics_direct_reverberant_level_u":
            _ = try Acoustics.directReverberantLevelU(powerLevel: Measured(value: Double(1.0), stdDev: Double(0.1)), directivity: Measured(value: Double(1.0), stdDev: Double(0.1)), distance: Measured(value: Double(1.0), stdDev: Double(0.1)), roomConstant: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_direct_reverberant_level_propagate":
            _ = try Acoustics.directReverberantLevelPropagate(values: [Double(1.0), Double(2.0), Double(3.0), Double(4.0)], stdDevs: [Double(1.0), Double(2.0), Double(3.0), Double(4.0)])
            return true
        case "rm_acoustics_direct_reverberant_level_f32_u":
            _ = try Acoustics.directReverberantLevelU(powerLevel: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), directivity: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), distance: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), roomConstant: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_direct_reverberant_level_f32_propagate":
            _ = try Acoustics.directReverberantLevelPropagate(values: [Float(1.0), Float(2.0), Float(3.0), Float(4.0)], stdDevs: [Float(1.0), Float(2.0), Float(3.0), Float(4.0)])
            return true
        case "rm_acoustics_eyring_mean_coefficient_u":
            _ = try Acoustics.eyringMeanCoefficientU(volume: Measured(value: Double(1.0), stdDev: Double(0.1)), surfaceArea: Measured(value: Double(1.0), stdDev: Double(0.1)), reverberationTime: Measured(value: Double(1.0), stdDev: Double(0.1)), speed: Measured(value: Double(1.0), stdDev: Double(0.1)), attenuation: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_eyring_mean_coefficient_propagate":
            _ = try Acoustics.eyringMeanCoefficientPropagate(values: [Double(1.0), Double(2.0), Double(3.0), Double(4.0), Double(5.0)], stdDevs: [Double(1.0), Double(2.0), Double(3.0), Double(4.0), Double(5.0)])
            return true
        case "rm_acoustics_eyring_mean_coefficient_f32_u":
            _ = try Acoustics.eyringMeanCoefficientU(volume: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), surfaceArea: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), reverberationTime: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), speed: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), attenuation: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_eyring_mean_coefficient_f32_propagate":
            _ = try Acoustics.eyringMeanCoefficientPropagate(values: [Float(1.0), Float(2.0), Float(3.0), Float(4.0), Float(5.0)], stdDevs: [Float(1.0), Float(2.0), Float(3.0), Float(4.0), Float(5.0)])
            return true
        case "rm_acoustics_eyring_reverberation_time_u":
            _ = try Acoustics.eyringReverberationTimeU(volume: Measured(value: Double(1.0), stdDev: Double(0.1)), surfaceArea: Measured(value: Double(1.0), stdDev: Double(0.1)), meanCoefficient: Measured(value: Double(1.0), stdDev: Double(0.1)), speed: Measured(value: Double(1.0), stdDev: Double(0.1)), attenuation: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_eyring_reverberation_time_propagate":
            _ = try Acoustics.eyringReverberationTimePropagate(values: [Double(1.0), Double(2.0), Double(3.0), Double(4.0), Double(5.0)], stdDevs: [Double(1.0), Double(2.0), Double(3.0), Double(4.0), Double(5.0)])
            return true
        case "rm_acoustics_eyring_reverberation_time_f32_u":
            _ = try Acoustics.eyringReverberationTimeU(volume: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), surfaceArea: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), meanCoefficient: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), speed: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), attenuation: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_eyring_reverberation_time_f32_propagate":
            _ = try Acoustics.eyringReverberationTimePropagate(values: [Float(1.0), Float(2.0), Float(3.0), Float(4.0), Float(5.0)], stdDevs: [Float(1.0), Float(2.0), Float(3.0), Float(4.0), Float(5.0)])
            return true
        case "rm_acoustics_mean_free_path_u":
            _ = try Acoustics.meanFreePathU(volume: Measured(value: Double(1.0), stdDev: Double(0.1)), area: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_mean_free_path_propagate":
            _ = try Acoustics.meanFreePathPropagate(values: [Double(1.0), Double(2.0)], stdDevs: [Double(1.0), Double(2.0)])
            return true
        case "rm_acoustics_mean_free_path_f32_u":
            _ = try Acoustics.meanFreePathU(volume: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), area: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_mean_free_path_f32_propagate":
            _ = try Acoustics.meanFreePathPropagate(values: [Float(1.0), Float(2.0)], stdDevs: [Float(1.0), Float(2.0)])
            return true
        case "rm_acoustics_modal_density_u":
            _ = try Acoustics.modalDensityU(volume: Measured(value: Double(1.0), stdDev: Double(0.1)), area: Measured(value: Double(1.0), stdDev: Double(0.1)), edgeLength: Measured(value: Double(1.0), stdDev: Double(0.1)), frequency: Measured(value: Double(1.0), stdDev: Double(0.1)), speed: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_modal_density_propagate":
            _ = try Acoustics.modalDensityPropagate(values: [Double(1.0), Double(2.0), Double(3.0), Double(4.0), Double(5.0)], stdDevs: [Double(1.0), Double(2.0), Double(3.0), Double(4.0), Double(5.0)])
            return true
        case "rm_acoustics_modal_density_f32_u":
            _ = try Acoustics.modalDensityU(volume: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), area: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), edgeLength: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), frequency: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), speed: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_modal_density_f32_propagate":
            _ = try Acoustics.modalDensityPropagate(values: [Float(1.0), Float(2.0), Float(3.0), Float(4.0), Float(5.0)], stdDevs: [Float(1.0), Float(2.0), Float(3.0), Float(4.0), Float(5.0)])
            return true
        case "rm_acoustics_mode_count_u":
            _ = try Acoustics.modeCountU(volume: Measured(value: Double(1.0), stdDev: Double(0.1)), area: Measured(value: Double(1.0), stdDev: Double(0.1)), edgeLength: Measured(value: Double(1.0), stdDev: Double(0.1)), frequency: Measured(value: Double(1.0), stdDev: Double(0.1)), speed: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_mode_count_propagate":
            _ = try Acoustics.modeCountPropagate(values: [Double(1.0), Double(2.0), Double(3.0), Double(4.0), Double(5.0)], stdDevs: [Double(1.0), Double(2.0), Double(3.0), Double(4.0), Double(5.0)])
            return true
        case "rm_acoustics_mode_count_f32_u":
            _ = try Acoustics.modeCountU(volume: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), area: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), edgeLength: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), frequency: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), speed: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_mode_count_f32_propagate":
            _ = try Acoustics.modeCountPropagate(values: [Float(1.0), Float(2.0), Float(3.0), Float(4.0), Float(5.0)], stdDevs: [Float(1.0), Float(2.0), Float(3.0), Float(4.0), Float(5.0)])
            return true
        case "rm_acoustics_room_constant_u":
            _ = try Acoustics.roomConstantU(absorptionArea: Measured(value: Double(1.0), stdDev: Double(0.1)), meanCoefficient: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_room_constant_propagate":
            _ = try Acoustics.roomConstantPropagate(values: [Double(1.0), Double(2.0)], stdDevs: [Double(1.0), Double(2.0)])
            return true
        case "rm_acoustics_room_constant_f32_u":
            _ = try Acoustics.roomConstantU(absorptionArea: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), meanCoefficient: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_room_constant_f32_propagate":
            _ = try Acoustics.roomConstantPropagate(values: [Float(1.0), Float(2.0)], stdDevs: [Float(1.0), Float(2.0)])
            return true
        case "rm_acoustics_sabine_absorption_area_u":
            _ = try Acoustics.sabineAbsorptionAreaU(volume: Measured(value: Double(1.0), stdDev: Double(0.1)), reverberationTime: Measured(value: Double(1.0), stdDev: Double(0.1)), speed: Measured(value: Double(1.0), stdDev: Double(0.1)), attenuation: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_sabine_absorption_area_propagate":
            _ = try Acoustics.sabineAbsorptionAreaPropagate(values: [Double(1.0), Double(2.0), Double(3.0), Double(4.0)], stdDevs: [Double(1.0), Double(2.0), Double(3.0), Double(4.0)])
            return true
        case "rm_acoustics_sabine_absorption_area_f32_u":
            _ = try Acoustics.sabineAbsorptionAreaU(volume: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), reverberationTime: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), speed: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), attenuation: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_sabine_absorption_area_f32_propagate":
            _ = try Acoustics.sabineAbsorptionAreaPropagate(values: [Float(1.0), Float(2.0), Float(3.0), Float(4.0)], stdDevs: [Float(1.0), Float(2.0), Float(3.0), Float(4.0)])
            return true
        case "rm_acoustics_sabine_reverberation_time_u":
            _ = try Acoustics.sabineReverberationTimeU(volume: Measured(value: Double(1.0), stdDev: Double(0.1)), absorptionArea: Measured(value: Double(1.0), stdDev: Double(0.1)), speed: Measured(value: Double(1.0), stdDev: Double(0.1)), attenuation: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_sabine_reverberation_time_propagate":
            _ = try Acoustics.sabineReverberationTimePropagate(values: [Double(1.0), Double(2.0), Double(3.0), Double(4.0)], stdDevs: [Double(1.0), Double(2.0), Double(3.0), Double(4.0)])
            return true
        case "rm_acoustics_sabine_reverberation_time_f32_u":
            _ = try Acoustics.sabineReverberationTimeU(volume: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), absorptionArea: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), speed: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), attenuation: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_sabine_reverberation_time_f32_propagate":
            _ = try Acoustics.sabineReverberationTimePropagate(values: [Float(1.0), Float(2.0), Float(3.0), Float(4.0)], stdDevs: [Float(1.0), Float(2.0), Float(3.0), Float(4.0)])
            return true
        case "rm_acoustics_schroeder_frequency_u":
            _ = try Acoustics.schroederFrequencyU(reverberationTime: Measured(value: Double(1.0), stdDev: Double(0.1)), volume: Measured(value: Double(1.0), stdDev: Double(0.1)), speed: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_schroeder_frequency_propagate":
            _ = try Acoustics.schroederFrequencyPropagate(values: [Double(1.0), Double(2.0), Double(3.0)], stdDevs: [Double(1.0), Double(2.0), Double(3.0)])
            return true
        case "rm_acoustics_schroeder_frequency_f32_u":
            _ = try Acoustics.schroederFrequencyU(reverberationTime: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), volume: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)), speed: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_schroeder_frequency_f32_propagate":
            _ = try Acoustics.schroederFrequencyPropagate(values: [Float(1.0), Float(2.0), Float(3.0)], stdDevs: [Float(1.0), Float(2.0), Float(3.0)])
            return true
        case "rm_acoustics_a_weighting_u":
            _ = try Acoustics.aWeightingU(frequency: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_a_weighting_propagate":
            _ = try Acoustics.aWeightingPropagate(values: [Double(1.0)], stdDevs: [Double(1.0)])
            return true
        case "rm_acoustics_a_weighting_f32_u":
            _ = try Acoustics.aWeightingU(frequency: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_a_weighting_f32_propagate":
            _ = try Acoustics.aWeightingPropagate(values: [Float(1.0)], stdDevs: [Float(1.0)])
            return true
        case "rm_acoustics_c_weighting_u":
            _ = try Acoustics.cWeightingU(frequency: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_c_weighting_propagate":
            _ = try Acoustics.cWeightingPropagate(values: [Double(1.0)], stdDevs: [Double(1.0)])
            return true
        case "rm_acoustics_c_weighting_f32_u":
            _ = try Acoustics.cWeightingU(frequency: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_c_weighting_f32_propagate":
            _ = try Acoustics.cWeightingPropagate(values: [Float(1.0)], stdDevs: [Float(1.0)])
            return true
        case "rm_acoustics_frequency_weighting_u":
            _ = try Acoustics.frequencyWeightingU(weighting: Int32(1), frequency: Measured(value: Double(1.0), stdDev: Double(0.1)))
            return true
        case "rm_acoustics_frequency_weighting_propagate":
            _ = try Acoustics.frequencyWeightingPropagate(weighting: Int32(1), values: [Double(1.0)], stdDevs: [Double(1.0)])
            return true
        case "rm_acoustics_frequency_weighting_f32_u":
            _ = try Acoustics.frequencyWeightingU(weighting: Int32(1), frequency: MeasuredFloat(value: Float(1.0), stdDev: Float(0.1)))
            return true
        case "rm_acoustics_frequency_weighting_f32_propagate":
            _ = try Acoustics.frequencyWeightingPropagate(weighting: Int32(1), values: [Float(1.0)], stdDevs: [Float(1.0)])
            return true
        case "rm_acoustics_note_text":
            _ = Acoustics.noteText(note: Int32(1))
            return true
        default:
            return false
        }
    }
}
