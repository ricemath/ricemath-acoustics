# Changelog

## Unreleased

- Private WebAssembly module and JavaScript wrapper with f64 and f32 calls, structured errors, fixture replay and a gate-checked Node example in `docs/wasm.md` (not published).

- C library `capi/` (35 functions in f64 and f32, with the bits of the Rust result, stateless error codes and error details, generated header `capi/include/ricemath_acoustics.h`, `no_std` static library, not published).

## 0.1.0

First release, prepared for the owner's publish; publication remains disabled in this checkout.

- Shared API: sealed `Float` for f32 and f64, `Error`, `Band`, `Weighting`, `DecayRange`, and `VERSION`.
- `db`: `db_from_power_ratio`, `db_from_amplitude_ratio`, `power_ratio_from_db`,
  `amplitude_ratio_from_db`, `db_sum`, `db_mean`, `db_difference`.
- `air`: `speed_of_sound_air`, `air_density`, `characteristic_impedance_air`, `wavelength`.
- `bands`: `exact_centre_frequency`, `band_edges`, `band_index` (base-10 octave ratio).
- `weighting`: `a_weighting`, `c_weighting`, `frequency_weighting` (A, C and Z).
- `levels`: `equivalent_level`, `exposure_level`, `exposure_level_from_leq`, `exceedance_level`.
- `room`: `absorption_area`, `mean_absorption_coefficient`, `sabine_reverberation_time`,
  `eyring_reverberation_time`, `millington_reverberation_time`, with air attenuation.
- `decay`: `schroeder_decay`, `decay_time`, `decay_time_between` (EDT, T20, T30 and custom ranges).
- `clarity`: `clarity`, `definition`, `centre_time` (C50, C80, D50 and energy centre time).
- `partition`: `mass_law_normal`, `mass_law_diffuse`, `critical_frequency`.
- All 35 functions re-exported at the crate root. No allocation or unsafe code; no_std support;
  transcendental math through libm, the only dependency.
- Generated oracle fixtures for both float types, independent validation routes and property tests;
  validation report and README measurements, specification checks, lint standard v1 and offline gate.
- Release checklist records package contents and verification for the owner's publication steps.
