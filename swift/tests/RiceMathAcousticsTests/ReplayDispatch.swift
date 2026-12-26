// DO NOT EDIT. Made by tools/gen_swift.py from the C headers.
// Run python3 -I tools/gen_swift.py to make this file again.

import RiceMathAcoustics

/// One replay call of each plain function. Name: the C name without `rm_acoustics_`.
enum ReplayDispatch {
    static func run(_ name: String, _ a: ReplayArgs) throws -> [Double]? {
        switch name {
        case "db_from_power_ratio":
            let r = try Acoustics.dbFromPowerRatio(ratio: a.d("ratio"))
            return Replay.nums(r)
        case "db_from_power_ratio_f32":
            let r = try Acoustics.dbFromPowerRatio(ratio: a.f("ratio"))
            return Replay.nums(r)
        case "db_from_amplitude_ratio":
            let r = try Acoustics.dbFromAmplitudeRatio(ratio: a.d("ratio"))
            return Replay.nums(r)
        case "db_from_amplitude_ratio_f32":
            let r = try Acoustics.dbFromAmplitudeRatio(ratio: a.f("ratio"))
            return Replay.nums(r)
        case "power_ratio_from_db":
            let r = try Acoustics.powerRatioFromDb(level: a.d("level"))
            return Replay.nums(r)
        case "power_ratio_from_db_f32":
            let r = try Acoustics.powerRatioFromDb(level: a.f("level"))
            return Replay.nums(r)
        case "amplitude_ratio_from_db":
            let r = try Acoustics.amplitudeRatioFromDb(level: a.d("level"))
            return Replay.nums(r)
        case "amplitude_ratio_from_db_f32":
            let r = try Acoustics.amplitudeRatioFromDb(level: a.f("level"))
            return Replay.nums(r)
        case "db_sum":
            let r = try Acoustics.dbSum(levels: a.dl("levels"))
            return Replay.nums(r)
        case "db_sum_f32":
            let r = try Acoustics.dbSum(levels: a.fl("levels"))
            return Replay.nums(r)
        case "db_mean":
            let r = try Acoustics.dbMean(levels: a.dl("levels"))
            return Replay.nums(r)
        case "db_mean_f32":
            let r = try Acoustics.dbMean(levels: a.fl("levels"))
            return Replay.nums(r)
        case "db_difference":
            let r = try Acoustics.dbDifference(total: a.d("total"), background: a.d("background"))
            return Replay.nums(r)
        case "db_difference_f32":
            let r = try Acoustics.dbDifference(total: a.f("total"), background: a.f("background"))
            return Replay.nums(r)
        case "speed_of_sound_air":
            let r = try Acoustics.speedOfSoundAir(temperature: a.d("temperature"))
            return Replay.nums(r)
        case "speed_of_sound_air_f32":
            let r = try Acoustics.speedOfSoundAir(temperature: a.f("temperature"))
            return Replay.nums(r)
        case "air_density":
            let r = try Acoustics.airDensity(temperature: a.d("temperature"), pressure: a.d("pressure"))
            return Replay.nums(r)
        case "air_density_f32":
            let r = try Acoustics.airDensity(temperature: a.f("temperature"), pressure: a.f("pressure"))
            return Replay.nums(r)
        case "characteristic_impedance_air":
            let r = try Acoustics.characteristicImpedanceAir(temperature: a.d("temperature"), pressure: a.d("pressure"))
            return Replay.nums(r)
        case "characteristic_impedance_air_f32":
            let r = try Acoustics.characteristicImpedanceAir(temperature: a.f("temperature"), pressure: a.f("pressure"))
            return Replay.nums(r)
        case "wavelength":
            let r = try Acoustics.wavelength(speed: a.d("speed"), frequency: a.d("frequency"))
            return Replay.nums(r)
        case "wavelength_f32":
            let r = try Acoustics.wavelength(speed: a.f("speed"), frequency: a.f("frequency"))
            return Replay.nums(r)
        case "mass_law_normal":
            let r = try Acoustics.massLawNormal(surfaceMass: a.d("surface_mass"), frequency: a.d("frequency"), impedance: a.d("impedance"))
            return Replay.nums(r)
        case "mass_law_normal_f32":
            let r = try Acoustics.massLawNormal(surfaceMass: a.f("surface_mass"), frequency: a.f("frequency"), impedance: a.f("impedance"))
            return Replay.nums(r)
        case "mass_law_diffuse":
            let r = try Acoustics.massLawDiffuse(surfaceMass: a.d("surface_mass"), frequency: a.d("frequency"), impedance: a.d("impedance"), limitAngle: a.d("limit_angle"))
            return Replay.nums(r)
        case "mass_law_diffuse_f32":
            let r = try Acoustics.massLawDiffuse(surfaceMass: a.f("surface_mass"), frequency: a.f("frequency"), impedance: a.f("impedance"), limitAngle: a.f("limit_angle"))
            return Replay.nums(r)
        case "critical_frequency":
            let r = try Acoustics.criticalFrequency(speed: a.d("speed"), thickness: a.d("thickness"), youngModulus: a.d("young_modulus"), density: a.d("density"), poissonRatio: a.d("poisson_ratio"))
            return Replay.nums(r)
        case "critical_frequency_f32":
            let r = try Acoustics.criticalFrequency(speed: a.f("speed"), thickness: a.f("thickness"), youngModulus: a.f("young_modulus"), density: a.f("density"), poissonRatio: a.f("poisson_ratio"))
            return Replay.nums(r)
        case "exact_centre_frequency":
            let r = try Acoustics.exactCentreFrequency(fraction: a.u32("fraction"), index: a.i32("index"))
            return Replay.nums(r)
        case "exact_centre_frequency_f32":
            let r = try Acoustics.exactCentreFrequencyF32(fraction: a.u32("fraction"), index: a.i32("index"))
            return Replay.nums(r)
        case "band_edges":
            let r = try Acoustics.bandEdges(fraction: a.u32("fraction"), index: a.i32("index"))
            return Replay.nums(r)
        case "band_edges_f32":
            let r = try Acoustics.bandEdgesF32(fraction: a.u32("fraction"), index: a.i32("index"))
            return Replay.nums(r)
        case "band_index":
            let r = try Acoustics.bandIndex(fraction: a.u32("fraction"), frequency: a.d("frequency"))
            return Replay.nums(r)
        case "band_index_f32":
            let r = try Acoustics.bandIndex(fraction: a.u32("fraction"), frequency: a.f("frequency"))
            return Replay.nums(r)
        case "a_weighting":
            let r = try Acoustics.aWeighting(frequency: a.d("frequency"))
            return Replay.nums(r)
        case "a_weighting_f32":
            let r = try Acoustics.aWeighting(frequency: a.f("frequency"))
            return Replay.nums(r)
        case "c_weighting":
            let r = try Acoustics.cWeighting(frequency: a.d("frequency"))
            return Replay.nums(r)
        case "c_weighting_f32":
            let r = try Acoustics.cWeighting(frequency: a.f("frequency"))
            return Replay.nums(r)
        case "frequency_weighting":
            let r = try Acoustics.frequencyWeighting(weighting: a.i32("weighting"), frequency: a.d("frequency"))
            return Replay.nums(r)
        case "frequency_weighting_f32":
            let r = try Acoustics.frequencyWeighting(weighting: a.i32("weighting"), frequency: a.f("frequency"))
            return Replay.nums(r)
        case "equivalent_level":
            let r = try Acoustics.equivalentLevel(pressures: a.dl("pressures"), reference: a.d("reference"))
            return Replay.nums(r)
        case "equivalent_level_f32":
            let r = try Acoustics.equivalentLevel(pressures: a.fl("pressures"), reference: a.f("reference"))
            return Replay.nums(r)
        case "exposure_level":
            let r = try Acoustics.exposureLevel(pressures: a.dl("pressures"), sampleRate: a.d("sample_rate"), reference: a.d("reference"))
            return Replay.nums(r)
        case "exposure_level_f32":
            let r = try Acoustics.exposureLevel(pressures: a.fl("pressures"), sampleRate: a.f("sample_rate"), reference: a.f("reference"))
            return Replay.nums(r)
        case "exposure_level_from_leq":
            let r = try Acoustics.exposureLevelFromLeq(leq: a.d("leq"), duration: a.d("duration"))
            return Replay.nums(r)
        case "exposure_level_from_leq_f32":
            let r = try Acoustics.exposureLevelFromLeq(leq: a.f("leq"), duration: a.f("duration"))
            return Replay.nums(r)
        case "exceedance_level":
            var levels = try a.dl("levels")
            let r = try Acoustics.exceedanceLevel(levels: &levels, percent: a.d("percent"))
            return Replay.nums(r)
        case "exceedance_level_f32":
            var levels = try a.fl("levels")
            let r = try Acoustics.exceedanceLevel(levels: &levels, percent: a.f("percent"))
            return Replay.nums(r)
        case "absorption_area":
            let r = try Acoustics.absorptionArea(areas: a.dl("areas"), coefficients: a.dl("coefficients"))
            return Replay.nums(r)
        case "absorption_area_f32":
            let r = try Acoustics.absorptionArea(areas: a.fl("areas"), coefficients: a.fl("coefficients"))
            return Replay.nums(r)
        case "mean_absorption_coefficient":
            let r = try Acoustics.meanAbsorptionCoefficient(areas: a.dl("areas"), coefficients: a.dl("coefficients"))
            return Replay.nums(r)
        case "mean_absorption_coefficient_f32":
            let r = try Acoustics.meanAbsorptionCoefficient(areas: a.fl("areas"), coefficients: a.fl("coefficients"))
            return Replay.nums(r)
        case "sabine_reverberation_time":
            let r = try Acoustics.sabineReverberationTime(volume: a.d("volume"), absorptionArea: a.d("absorption_area"), speed: a.d("speed"), attenuation: a.d("attenuation"))
            return Replay.nums(r)
        case "sabine_reverberation_time_f32":
            let r = try Acoustics.sabineReverberationTime(volume: a.f("volume"), absorptionArea: a.f("absorption_area"), speed: a.f("speed"), attenuation: a.f("attenuation"))
            return Replay.nums(r)
        case "eyring_reverberation_time":
            let r = try Acoustics.eyringReverberationTime(volume: a.d("volume"), surfaceArea: a.d("surface_area"), meanCoefficient: a.d("mean_coefficient"), speed: a.d("speed"), attenuation: a.d("attenuation"))
            return Replay.nums(r)
        case "eyring_reverberation_time_f32":
            let r = try Acoustics.eyringReverberationTime(volume: a.f("volume"), surfaceArea: a.f("surface_area"), meanCoefficient: a.f("mean_coefficient"), speed: a.f("speed"), attenuation: a.f("attenuation"))
            return Replay.nums(r)
        case "millington_reverberation_time":
            let r = try Acoustics.millingtonReverberationTime(volume: a.d("volume"), areas: a.dl("areas"), coefficients: a.dl("coefficients"), speed: a.d("speed"), attenuation: a.d("attenuation"))
            return Replay.nums(r)
        case "millington_reverberation_time_f32":
            let r = try Acoustics.millingtonReverberationTime(volume: a.f("volume"), areas: a.fl("areas"), coefficients: a.fl("coefficients"), speed: a.f("speed"), attenuation: a.f("attenuation"))
            return Replay.nums(r)
        case "schroeder_decay":
            let r = try Acoustics.schroederDecay(impulse: a.dl("impulse"), outLen: a.outLen)
            return Replay.nums(r)
        case "schroeder_decay_f32":
            let r = try Acoustics.schroederDecay(impulse: a.fl("impulse"), outLen: a.outLen)
            return Replay.nums(r)
        case "decay_time":
            let r = try Acoustics.decayTime(impulse: a.dl("impulse"), sampleRate: a.d("sample_rate"), range: a.i32("range"))
            return Replay.nums(r)
        case "decay_time_f32":
            let r = try Acoustics.decayTime(impulse: a.fl("impulse"), sampleRate: a.f("sample_rate"), range: a.i32("range"))
            return Replay.nums(r)
        case "decay_time_between":
            let r = try Acoustics.decayTimeBetween(impulse: a.dl("impulse"), sampleRate: a.d("sample_rate"), startDb: a.d("start_db"), endDb: a.d("end_db"))
            return Replay.nums(r)
        case "decay_time_between_f32":
            let r = try Acoustics.decayTimeBetween(impulse: a.fl("impulse"), sampleRate: a.f("sample_rate"), startDb: a.f("start_db"), endDb: a.f("end_db"))
            return Replay.nums(r)
        case "clarity":
            let r = try Acoustics.clarity(impulse: a.dl("impulse"), sampleRate: a.d("sample_rate"), earlyTime: a.d("early_time"))
            return Replay.nums(r)
        case "clarity_f32":
            let r = try Acoustics.clarity(impulse: a.fl("impulse"), sampleRate: a.f("sample_rate"), earlyTime: a.f("early_time"))
            return Replay.nums(r)
        case "definition":
            let r = try Acoustics.definition(impulse: a.dl("impulse"), sampleRate: a.d("sample_rate"), earlyTime: a.d("early_time"))
            return Replay.nums(r)
        case "definition_f32":
            let r = try Acoustics.definition(impulse: a.fl("impulse"), sampleRate: a.f("sample_rate"), earlyTime: a.f("early_time"))
            return Replay.nums(r)
        case "centre_time":
            let r = try Acoustics.centreTime(impulse: a.dl("impulse"), sampleRate: a.d("sample_rate"))
            return Replay.nums(r)
        case "centre_time_f32":
            let r = try Acoustics.centreTime(impulse: a.fl("impulse"), sampleRate: a.f("sample_rate"))
            return Replay.nums(r)
        case "molar_mass_humid_air":
            let r = try Acoustics.molarMassHumidAir(vapourFraction: a.d("vapour_fraction"))
            return Replay.nums(r)
        case "molar_mass_humid_air_f32":
            let r = try Acoustics.molarMassHumidAir(vapourFraction: a.f("vapour_fraction"))
            return Replay.nums(r)
        case "heat_capacity_ratio_humid_air":
            let r = try Acoustics.heatCapacityRatioHumidAir(vapourFraction: a.d("vapour_fraction"))
            return Replay.nums(r)
        case "heat_capacity_ratio_humid_air_f32":
            let r = try Acoustics.heatCapacityRatioHumidAir(vapourFraction: a.f("vapour_fraction"))
            return Replay.nums(r)
        case "speed_of_sound_humid_air":
            let r = try Acoustics.speedOfSoundHumidAir(temperature: a.d("temperature"), vapourFraction: a.d("vapour_fraction"))
            return Replay.nums(r)
        case "speed_of_sound_humid_air_f32":
            let r = try Acoustics.speedOfSoundHumidAir(temperature: a.f("temperature"), vapourFraction: a.f("vapour_fraction"))
            return Replay.nums(r)
        case "humid_air_density":
            let r = try Acoustics.humidAirDensity(temperature: a.d("temperature"), pressure: a.d("pressure"), vapourFraction: a.d("vapour_fraction"))
            return Replay.nums(r)
        case "humid_air_density_f32":
            let r = try Acoustics.humidAirDensity(temperature: a.f("temperature"), pressure: a.f("pressure"), vapourFraction: a.f("vapour_fraction"))
            return Replay.nums(r)
        case "band_filter":
            var sos = try a.dl("sos")
            let r = try Acoustics.bandFilter(fraction: a.u32("fraction"), index: a.i32("index"), order: a.u32("order"), sampleRate: a.d("sample_rate"), sos: &sos)
            return sos.prefix(r * 6).map { Double($0) }
        case "band_filter_f32":
            var sos = try a.fl("sos")
            let r = try Acoustics.bandFilter(fraction: a.u32("fraction"), index: a.i32("index"), order: a.u32("order"), sampleRate: a.f("sample_rate"), sos: &sos)
            return sos.prefix(r * 6).map { Double($0) }
        case "exponential_mean_squares":
            let r = try Acoustics.exponentialMeanSquares(pressures: a.dl("pressures"), sampleRate: a.d("sample_rate"), timeConstant: a.d("time_constant"), outLen: a.outLen)
            return Replay.nums(r)
        case "exponential_mean_squares_f32":
            let r = try Acoustics.exponentialMeanSquares(pressures: a.fl("pressures"), sampleRate: a.f("sample_rate"), timeConstant: a.f("time_constant"), outLen: a.outLen)
            return Replay.nums(r)
        case "max_time_weighted_level":
            let r = try Acoustics.maxTimeWeightedLevel(pressures: a.dl("pressures"), sampleRate: a.d("sample_rate"), timeConstant: a.d("time_constant"), reference: a.d("reference"))
            return Replay.nums(r)
        case "max_time_weighted_level_f32":
            let r = try Acoustics.maxTimeWeightedLevel(pressures: a.fl("pressures"), sampleRate: a.f("sample_rate"), timeConstant: a.f("time_constant"), reference: a.f("reference"))
            return Replay.nums(r)
        case "peak_level":
            let r = try Acoustics.peakLevel(pressures: a.dl("pressures"), reference: a.d("reference"))
            return Replay.nums(r)
        case "peak_level_f32":
            let r = try Acoustics.peakLevel(pressures: a.fl("pressures"), reference: a.f("reference"))
            return Replay.nums(r)
        case "daily_exposure_level":
            let r = try Acoustics.dailyExposureLevel(levels: a.dl("levels"), durations: a.dl("durations"), referenceDuration: a.d("reference_duration"))
            return Replay.nums(r)
        case "daily_exposure_level_f32":
            let r = try Acoustics.dailyExposureLevel(levels: a.fl("levels"), durations: a.fl("durations"), referenceDuration: a.f("reference_duration"))
            return Replay.nums(r)
        case "noise_dose":
            let r = try Acoustics.noiseDose(levels: a.dl("levels"), durations: a.dl("durations"), criterionLevel: a.d("criterion_level"), criterionDuration: a.d("criterion_duration"), exchangeRate: a.d("exchange_rate"), threshold: a.d("threshold"))
            return Replay.nums(r)
        case "noise_dose_f32":
            let r = try Acoustics.noiseDose(levels: a.fl("levels"), durations: a.fl("durations"), criterionLevel: a.f("criterion_level"), criterionDuration: a.f("criterion_duration"), exchangeRate: a.f("exchange_rate"), threshold: a.f("threshold"))
            return Replay.nums(r)
        case "allowed_duration":
            let r = try Acoustics.allowedDuration(level: a.d("level"), criterionLevel: a.d("criterion_level"), criterionDuration: a.d("criterion_duration"), exchangeRate: a.d("exchange_rate"))
            return Replay.nums(r)
        case "allowed_duration_f32":
            let r = try Acoustics.allowedDuration(level: a.f("level"), criterionLevel: a.f("criterion_level"), criterionDuration: a.f("criterion_duration"), exchangeRate: a.f("exchange_rate"))
            return Replay.nums(r)
        case "dose_to_twa":
            let r = try Acoustics.doseToTwa(dose: a.d("dose"), criterionLevel: a.d("criterion_level"), exchangeRate: a.d("exchange_rate"))
            return Replay.nums(r)
        case "dose_to_twa_f32":
            let r = try Acoustics.doseToTwa(dose: a.f("dose"), criterionLevel: a.f("criterion_level"), exchangeRate: a.f("exchange_rate"))
            return Replay.nums(r)
        case "sabine_absorption_area":
            let r = try Acoustics.sabineAbsorptionArea(volume: a.d("volume"), reverberationTime: a.d("reverberation_time"), speed: a.d("speed"), attenuation: a.d("attenuation"))
            return Replay.nums(r)
        case "sabine_absorption_area_f32":
            let r = try Acoustics.sabineAbsorptionArea(volume: a.f("volume"), reverberationTime: a.f("reverberation_time"), speed: a.f("speed"), attenuation: a.f("attenuation"))
            return Replay.nums(r)
        case "eyring_mean_coefficient":
            let r = try Acoustics.eyringMeanCoefficient(volume: a.d("volume"), surfaceArea: a.d("surface_area"), reverberationTime: a.d("reverberation_time"), speed: a.d("speed"), attenuation: a.d("attenuation"))
            return Replay.nums(r)
        case "eyring_mean_coefficient_f32":
            let r = try Acoustics.eyringMeanCoefficient(volume: a.f("volume"), surfaceArea: a.f("surface_area"), reverberationTime: a.f("reverberation_time"), speed: a.f("speed"), attenuation: a.f("attenuation"))
            return Replay.nums(r)
        case "room_constant":
            let r = try Acoustics.roomConstant(absorptionArea: a.d("absorption_area"), meanCoefficient: a.d("mean_coefficient"))
            return Replay.nums(r)
        case "room_constant_f32":
            let r = try Acoustics.roomConstant(absorptionArea: a.f("absorption_area"), meanCoefficient: a.f("mean_coefficient"))
            return Replay.nums(r)
        case "critical_distance":
            let r = try Acoustics.criticalDistance(directivity: a.d("directivity"), roomConstant: a.d("room_constant"))
            return Replay.nums(r)
        case "critical_distance_f32":
            let r = try Acoustics.criticalDistance(directivity: a.f("directivity"), roomConstant: a.f("room_constant"))
            return Replay.nums(r)
        case "direct_reverberant_level":
            let r = try Acoustics.directReverberantLevel(powerLevel: a.d("power_level"), directivity: a.d("directivity"), distance: a.d("distance"), roomConstant: a.d("room_constant"))
            return Replay.nums(r)
        case "direct_reverberant_level_f32":
            let r = try Acoustics.directReverberantLevel(powerLevel: a.f("power_level"), directivity: a.f("directivity"), distance: a.f("distance"), roomConstant: a.f("room_constant"))
            return Replay.nums(r)
        case "schroeder_frequency":
            let r = try Acoustics.schroederFrequency(reverberationTime: a.d("reverberation_time"), volume: a.d("volume"), speed: a.d("speed"))
            return Replay.nums(r)
        case "schroeder_frequency_f32":
            let r = try Acoustics.schroederFrequency(reverberationTime: a.f("reverberation_time"), volume: a.f("volume"), speed: a.f("speed"))
            return Replay.nums(r)
        case "rectangular_mode_frequency":
            let r = try Acoustics.rectangularModeFrequency(lengths: a.dl("lengths"), orders: a.u32l("orders"), speed: a.d("speed"))
            return Replay.nums(r)
        case "rectangular_mode_frequency_f32":
            let r = try Acoustics.rectangularModeFrequency(lengths: a.fl("lengths"), orders: a.u32l("orders"), speed: a.f("speed"))
            return Replay.nums(r)
        case "mode_count":
            let r = try Acoustics.modeCount(volume: a.d("volume"), area: a.d("area"), edgeLength: a.d("edge_length"), frequency: a.d("frequency"), speed: a.d("speed"))
            return Replay.nums(r)
        case "mode_count_f32":
            let r = try Acoustics.modeCount(volume: a.f("volume"), area: a.f("area"), edgeLength: a.f("edge_length"), frequency: a.f("frequency"), speed: a.f("speed"))
            return Replay.nums(r)
        case "modal_density":
            let r = try Acoustics.modalDensity(volume: a.d("volume"), area: a.d("area"), edgeLength: a.d("edge_length"), frequency: a.d("frequency"), speed: a.d("speed"))
            return Replay.nums(r)
        case "modal_density_f32":
            let r = try Acoustics.modalDensity(volume: a.f("volume"), area: a.f("area"), edgeLength: a.f("edge_length"), frequency: a.f("frequency"), speed: a.f("speed"))
            return Replay.nums(r)
        case "mean_free_path":
            let r = try Acoustics.meanFreePath(volume: a.d("volume"), area: a.d("area"))
            return Replay.nums(r)
        case "mean_free_path_f32":
            let r = try Acoustics.meanFreePath(volume: a.f("volume"), area: a.f("area"))
            return Replay.nums(r)
        case "fitzroy_reverberation_time":
            let r = try Acoustics.fitzroyReverberationTime(volume: a.d("volume"), areas: a.dl("areas"), coefficients: a.dl("coefficients"), speed: a.d("speed"))
            return Replay.nums(r)
        case "fitzroy_reverberation_time_f32":
            let r = try Acoustics.fitzroyReverberationTime(volume: a.f("volume"), areas: a.fl("areas"), coefficients: a.fl("coefficients"), speed: a.f("speed"))
            return Replay.nums(r)
        case "weighting_filter":
            var sos = try a.dl("sos")
            let r = try Acoustics.weightingFilter(weighting: a.i32("weighting"), sampleRate: a.d("sample_rate"), sos: &sos)
            return sos.prefix(r * 6).map { Double($0) }
        case "weighting_filter_f32":
            var sos = try a.fl("sos")
            let r = try Acoustics.weightingFilter(weighting: a.i32("weighting"), sampleRate: a.f("sample_rate"), sos: &sos)
            return sos.prefix(r * 6).map { Double($0) }
        case "sos_response_db":
            let r = try Acoustics.sosResponseDb(sos: a.dl("sos"), frequency: a.d("frequency"), sampleRate: a.d("sample_rate"))
            return Replay.nums(r)
        case "sos_response_db_f32":
            let r = try Acoustics.sosResponseDb(sos: a.fl("sos"), frequency: a.f("frequency"), sampleRate: a.f("sample_rate"))
            return Replay.nums(r)
        case "sos_filter":
            var state = try a.dl("state")
            let r = try Acoustics.sosFilter(sos: a.dl("sos"), state: &state, input: a.dl("input"), outLen: a.outLen)
            return Replay.nums(r) + Replay.nums(state)
        case "sos_filter_f32":
            var state = try a.fl("state")
            let r = try Acoustics.sosFilter(sos: a.fl("sos"), state: &state, input: a.fl("input"), outLen: a.outLen)
            return Replay.nums(r) + Replay.nums(state)
        case "weighted_band_levels":
            let r = try Acoustics.weightedBandLevels(weighting: a.i32("weighting"), fraction: a.u32("fraction"), firstIndex: a.i32("first_index"), bandLevels: a.dl("band_levels"), outLen: a.outLen)
            return Replay.nums(r)
        case "weighted_band_levels_f32":
            let r = try Acoustics.weightedBandLevels(weighting: a.i32("weighting"), fraction: a.u32("fraction"), firstIndex: a.i32("first_index"), bandLevels: a.fl("band_levels"), outLen: a.outLen)
            return Replay.nums(r)
        case "weighted_total_level":
            let r = try Acoustics.weightedTotalLevel(weighting: a.i32("weighting"), fraction: a.u32("fraction"), firstIndex: a.i32("first_index"), bandLevels: a.dl("band_levels"))
            return Replay.nums(r)
        case "weighted_total_level_f32":
            let r = try Acoustics.weightedTotalLevel(weighting: a.i32("weighting"), fraction: a.u32("fraction"), firstIndex: a.i32("first_index"), bandLevels: a.fl("band_levels"))
            return Replay.nums(r)
        case "highest_band_index":
            let r = try Acoustics.highestBandIndex(fraction: a.u32("fraction"), sampleRate: a.d("sample_rate"))
            return Replay.nums(r)
        case "highest_band_index_f32":
            let r = try Acoustics.highestBandIndex(fraction: a.u32("fraction"), sampleRate: a.f("sample_rate"))
            return Replay.nums(r)
        case "calibration_factor":
            let r = try Acoustics.calibrationFactor(samples: a.dl("samples"), knownRms: a.d("known_rms"))
            return Replay.nums(r)
        case "calibration_factor_f32":
            let r = try Acoustics.calibrationFactor(samples: a.fl("samples"), knownRms: a.f("known_rms"))
            return Replay.nums(r)
        case "band_bank_design":
            var sos = try a.dl("sos")
            let r = try Acoustics.bandBankDesign(fraction: a.u32("fraction"), firstIndex: a.i32("first_index"), order: a.u32("order"), sampleRate: a.d("sample_rate"), sos: &sos)
            return Replay.nums(r)
        case "band_bank_design_f32":
            var sos = try a.fl("sos")
            let r = try Acoustics.bandBankDesign(fraction: a.u32("fraction"), firstIndex: a.i32("first_index"), order: a.u32("order"), sampleRate: a.f("sample_rate"), sos: &sos)
            return Replay.nums(r)
        case "band_bank_accumulate":
            var state = try a.dl("state")
            var energy = try a.dl("energy")
            try Acoustics.bandBankAccumulate(order: a.u32("order"), sos: a.dl("sos"), state: &state, samples: a.dl("samples"), calibration: a.d("calibration"), energy: &energy)
            return []
        case "band_bank_accumulate_f32":
            var state = try a.fl("state")
            var energy = try a.fl("energy")
            try Acoustics.bandBankAccumulate(order: a.u32("order"), sos: a.fl("sos"), state: &state, samples: a.fl("samples"), calibration: a.f("calibration"), energy: &energy)
            return []
        case "band_bank_levels":
            let r = try Acoustics.bandBankLevels(energy: a.dl("energy"), count: a.int("count"), reference: a.d("reference"), outLen: a.outLen)
            return Replay.nums(r)
        case "band_bank_levels_f32":
            let r = try Acoustics.bandBankLevels(energy: a.fl("energy"), count: a.int("count"), reference: a.f("reference"), outLen: a.outLen)
            return Replay.nums(r)
        case "recording_band_levels":
            var sos = try a.dl("sos")
            var state = try a.dl("state")
            let r = try Acoustics.recordingBandLevels(fraction: a.u32("fraction"), firstIndex: a.i32("first_index"), order: a.u32("order"), samples: a.dl("samples"), sampleRate: a.d("sample_rate"), calibration: a.d("calibration"), reference: a.d("reference"), sos: &sos, state: &state, outLen: a.outLen)
            return Replay.nums(r)
        case "recording_band_levels_f32":
            var sos = try a.fl("sos")
            var state = try a.fl("state")
            let r = try Acoustics.recordingBandLevels(fraction: a.u32("fraction"), firstIndex: a.i32("first_index"), order: a.u32("order"), samples: a.fl("samples"), sampleRate: a.f("sample_rate"), calibration: a.f("calibration"), reference: a.f("reference"), sos: &sos, state: &state, outLen: a.outLen)
            return Replay.nums(r)
        case "weighted_energy_accumulate":
            var state = try a.dl("state")
            var energy = try a.d("energy")
            try Acoustics.weightedEnergyAccumulate(sos: a.dl("sos"), state: &state, samples: a.dl("samples"), calibration: a.d("calibration"), energy: &energy)
            return []
        case "weighted_energy_accumulate_f32":
            var state = try a.fl("state")
            var energy = try a.f("energy")
            try Acoustics.weightedEnergyAccumulate(sos: a.fl("sos"), state: &state, samples: a.fl("samples"), calibration: a.f("calibration"), energy: &energy)
            return []
        case "recording_total_level":
            var sos = try a.dl("sos")
            var state = try a.dl("state")
            let r = try Acoustics.recordingTotalLevel(weighting: a.i32("weighting"), samples: a.dl("samples"), sampleRate: a.d("sample_rate"), calibration: a.d("calibration"), reference: a.d("reference"), sos: &sos, state: &state)
            return Replay.nums(r)
        case "recording_total_level_f32":
            var sos = try a.fl("sos")
            var state = try a.fl("state")
            let r = try Acoustics.recordingTotalLevel(weighting: a.i32("weighting"), samples: a.fl("samples"), sampleRate: a.f("sample_rate"), calibration: a.f("calibration"), reference: a.f("reference"), sos: &sos, state: &state)
            return Replay.nums(r)
        case "recording_level_series":
            var sos = try a.dl("sos")
            var state = try a.dl("state")
            let r = try Acoustics.recordingLevelSeries(weighting: a.i32("weighting"), samples: a.dl("samples"), sampleRate: a.d("sample_rate"), calibration: a.d("calibration"), reference: a.d("reference"), timeConstant: a.d("time_constant"), sos: &sos, state: &state, outLen: a.outLen)
            return Replay.nums(r)
        case "recording_level_series_f32":
            var sos = try a.fl("sos")
            var state = try a.fl("state")
            let r = try Acoustics.recordingLevelSeries(weighting: a.i32("weighting"), samples: a.fl("samples"), sampleRate: a.f("sample_rate"), calibration: a.f("calibration"), reference: a.f("reference"), timeConstant: a.f("time_constant"), sos: &sos, state: &state, outLen: a.outLen)
            return Replay.nums(r)
        case "channel_weights":
            var weights = try a.dl("weights")
            let r = try Acoustics.channelWeights(layout: a.i32("layout"), weights: &weights)
            return Replay.nums(r)
        case "channel_weights_f32":
            var weights = try a.fl("weights")
            let r = try Acoustics.channelWeights(layout: a.i32("layout"), weights: &weights)
            return Replay.nums(r)
        case "k_weighting_design":
            let r = try Acoustics.kWeightingDesign(sampleRate: a.d("sample_rate"), outLen: a.outLen)
            return Replay.nums(r)
        case "k_weighting_design_f32":
            let r = try Acoustics.kWeightingDesign(sampleRate: a.f("sample_rate"), outLen: a.outLen)
            return Replay.nums(r)
        case "segment_length":
            let r = try Acoustics.segmentLength(sampleRate: a.d("sample_rate"))
            return Replay.nums(r)
        case "segment_length_f32":
            let r = try Acoustics.segmentLength(sampleRate: a.f("sample_rate"))
            return Replay.nums(r)
        case "segment_powers":
            var state = try a.dl("state")
            let r = try Acoustics.segmentPowers(samples: a.dl("samples"), frames: a.int("frames"), channelCount: a.int("channel_count"), weights: a.dl("weights"), sampleRate: a.d("sample_rate"), state: &state, outLen: a.outLen)
            return Replay.nums(r.out) + Replay.nums(r.written)
        case "segment_powers_f32":
            var state = try a.fl("state")
            let r = try Acoustics.segmentPowers(samples: a.fl("samples"), frames: a.int("frames"), channelCount: a.int("channel_count"), weights: a.fl("weights"), sampleRate: a.f("sample_rate"), state: &state, outLen: a.outLen)
            return Replay.nums(r.out) + Replay.nums(r.written)
        case "loudness_from_power":
            let r = try Acoustics.loudnessFromPower(power: a.d("power"))
            return Replay.nums(r)
        case "loudness_from_power_f32":
            let r = try Acoustics.loudnessFromPower(power: a.f("power"))
            return Replay.nums(r)
        case "windowed_loudness":
            let r = try Acoustics.windowedLoudness(segments: a.dl("segments"), window: a.int("window"), outLen: a.outLen)
            return Replay.nums(r.out) + Replay.nums(r.written)
        case "windowed_loudness_f32":
            let r = try Acoustics.windowedLoudness(segments: a.fl("segments"), window: a.int("window"), outLen: a.outLen)
            return Replay.nums(r.out) + Replay.nums(r.written)
        case "momentary_loudness_series":
            let r = try Acoustics.momentaryLoudnessSeries(segments: a.dl("segments"), outLen: a.outLen)
            return Replay.nums(r.out) + Replay.nums(r.written)
        case "momentary_loudness_series_f32":
            let r = try Acoustics.momentaryLoudnessSeries(segments: a.fl("segments"), outLen: a.outLen)
            return Replay.nums(r.out) + Replay.nums(r.written)
        case "short_term_loudness_series":
            let r = try Acoustics.shortTermLoudnessSeries(segments: a.dl("segments"), outLen: a.outLen)
            return Replay.nums(r.out) + Replay.nums(r.written)
        case "short_term_loudness_series_f32":
            let r = try Acoustics.shortTermLoudnessSeries(segments: a.fl("segments"), outLen: a.outLen)
            return Replay.nums(r.out) + Replay.nums(r.written)
        case "integrated_loudness":
            let r = try Acoustics.integratedLoudness(segments: a.dl("segments"))
            return Replay.nums(r)
        case "integrated_loudness_f32":
            let r = try Acoustics.integratedLoudness(segments: a.fl("segments"))
            return Replay.nums(r)
        case "programme_loudness":
            var segments = try a.dl("segments")
            let r = try Acoustics.programmeLoudness(layout: a.i32("layout"), samples: a.dl("samples"), frames: a.int("frames"), sampleRate: a.d("sample_rate"), segments: &segments)
            return Replay.nums(r)
        case "programme_loudness_f32":
            var segments = try a.fl("segments")
            let r = try Acoustics.programmeLoudness(layout: a.i32("layout"), samples: a.fl("samples"), frames: a.int("frames"), sampleRate: a.f("sample_rate"), segments: &segments)
            return Replay.nums(r)
        default:
            return nil
        }
    }
}
