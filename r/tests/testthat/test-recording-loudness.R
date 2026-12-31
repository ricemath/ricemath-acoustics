test_that("recording and loudness functions are exported", {
  required <- c("highest_band_index", "calibration_factor", "band_bank_design",
                "band_bank_accumulate", "band_bank_levels", "recording_band_levels",
                "weighted_energy_accumulate", "recording_total_level", "recording_level_series",
                "channel_weights", "k_weighting_design", "segment_length", "segment_powers",
                "loudness_from_power", "loudness_from_power_u", "windowed_loudness",
                "momentary_loudness_series", "short_term_loudness_series", "integrated_loudness",
                "programme_loudness", "level_sum_and_distance")
  expect_true(all(required %in% getNamespaceExports("ricemathacoustics")))
})
