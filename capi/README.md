# C library

See [the C API page](../docs/c-api.md) for installation and function details.

## Number types

`double` is the 64-bit binary floating-point type. The `_f32` ending takes and gives
`float`. For example, `rm_acoustics_wavelength_f32(340.0f, 1000.0f, &out, NULL)` gives
`0.34f`. Use a `float out` for this call.

The `_ratio` ending takes `rm_ratio { int64_t num; int64_t den; }` for each real
input. The denominator must be nonzero. Exact forms return a reduced `rm_ratio`;
a numerator or denominator outside `int64_t` gives an error. Rounded forms return
the plain result type, usually `double`, and round a fractional input once to
`double`. An integer that `double` cannot hold exactly gives an error.

For example, with `rm_ratio out`,
`rm_acoustics_wavelength_ratio((rm_ratio){340, 1}, (rm_ratio){1000, 1}, &out, NULL)`
gives `{17, 50}`. With `double out`,
`rm_acoustics_db_from_power_ratio_ratio((rm_ratio){100, 1}, &out, NULL)` gives `20`.

The `_i64` ending accepts `int64_t` for each real input and returns the same type
as `_ratio`. For example, with `rm_ratio out`,
`rm_acoustics_wavelength_i64(340, 1000, &out, NULL)` gives `{17, 50}`.
This form is necessary because C converts `int64_t` to `double` without a message,
even above 2^53. An `int32_t` enters `_i64` without loss. The integer 2^53 + 1 is
preserved by exact forms and rejected by rounded forms, including when it is
passed as a ratio with denominator 1.

All forms use the existing status codes and optional detail struct. A scalar
output changes only on success. No call allocates storage. Counts and enum codes
retain their existing types. Existing `f32` calls remain available for lists and
records. Integer and ratio list forms need conversion scratch space that their
present C signatures do not carry. The [complete C availability list](../docs/c-number-forms.tsv)
is generated from [the shared index](../docs/number-forms.tsv). Its reasons also cover
functions with no present C binding. The excluded functions are:

- `exact_centre_frequency`, `band_edges`: no real parameter.
- `band_filter`, `clarity`, `definition`, `centre_time`, `db_sum`, `db_mean`, `equivalent_level`, `exposure_level`, `max_time_weighted_level`, `peak_level`, `daily_exposure_level`, `noise_dose`, `k_weighting_design`, `integrated_loudness`, `calibration_factor`, `band_bank_design`, `weighted_energy_accumulate`, `recording_total_level`, `absorption_area`, `mean_absorption_coefficient`, `millington_reverberation_time`, `rectangular_mode_frequency`, `fitzroy_reverberation_time`, `weighting_filter`, `sos_response_db`, `weighted_total_level`, `level_sum_and_distance`: the present C binding has no ratio scratch storage for lists, arrays or records.
- `batch_kernel`, `speed_of_sound_air_batch`, `air_density_batch`, `characteristic_impedance_air_batch`, `wavelength_batch`, `force_scalar_for_current_thread`: the present C binding has no plain function.
- `schroeder_decay`, `exponential_mean_squares`, `segment_powers`, `windowed_loudness`, `momentary_loudness_series`, `short_term_loudness_series`, `band_bank_accumulate`, `band_bank_levels`, `recording_band_levels`, `recording_level_series`, `sos_filter`, `weighted_band_levels`: uncertain: to do; ratio: generated test has unused mutable f32 output storage and fails warning-as-error compilation.
- `decay_time`: ratio: withdrawn; no clear free source; uncertain: withdrawn.
- `decay_time_between`, `exceedance_level`, `programme_loudness`: uncertain: list input, use Monte Carlo of the caller; ratio: generated test has unused mutable f32 output storage and fails warning-as-error compilation.
- `channel_weights`: no real number.
