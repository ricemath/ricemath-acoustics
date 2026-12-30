# Release notes

## Unreleased
<!-- parts -->
- Docs: the reference parts of `decay_time` in `README.md`, `docs/ada.md`, `docs/c-api.md` and `docs/excel.md` no longer show an example call or its result; each says it is withdrawn (`docs/WITHDRAWN.md`). The guide `docs/guide/schroeder-decay-and-reverberation-time.md` calls only `decay_time_between`. `tools/check_withdrawn_examples.py` (in the gate, with a self-test) finds a code block that calls a function of `docs/withdrawn.txt` unless its part says it is withdrawn. `decay_time_between` and the other functions are unchanged.
- Feature `simd` (AVX2): the batch kernels load the slices directly and check a group of four lanes with one mask, so each is now faster than the plain loop. Results keep the scalar bits.
- Tests: the gate and `release-ci.yml` (native, Alpine, emulated) run the tests of the unpacked crate package, as a user gets it. `include` in `Cargo.toml` leaves out the tests that read files outside the package or start another program; the gate still runs them.
- C library: the shared library names itself (`libricemath_acoustics_capi.so` on Linux, `@rpath/libricemath_acoustics_capi.dylib` on macOS) and not a folder of the build machine, so a program finds it where it is installed. The release archives are checked for this name and run from a folder with no build folder.
- MATLAB and Octave: the 9 recording and loudness functions `band_bank_design`, `band_bank_accumulate`, `recording_band_levels`, `weighted_energy_accumulate`, `recording_total_level`, `recording_level_series`, `channel_weights`, `segment_powers` and `programme_loudness` are in the package, with a call for each in `docs/matlab.md`.
- Docs: for `band_bank_design`, `band_bank_accumulate` and `recording_band_levels`, `order` is the filter order (the number of sections for each band), not the number of bands (`docs/perl.md`, `python/README.md`).
- Licences: `NOTICE` ends with the licence texts of the crates that the compiled packages contain (`tools/third_party_notices.py --write`; the gate runs `--check`). `libm` is listed as MIT only, as its Cargo.toml says. The wheel carries `NOTICE` with `LICENSE-MIT` and `LICENSE-APACHE` (`license-files`); the gate checks the wheel and the npm and C copies of `NOTICE`.
- ARM64 QEMU gate tests use optimization level 2 with debug checks retained, reducing emulated test time.
- C tests: `capi/tests/doc_page.rs` and `capi/tests/uncertain_release.rs` build the C library themselves with `cargo build --offline --locked --release -p ricemath-acoustics-capi --target-dir target/capi-tests` (helper `capi/tests/capi_build/mod.rs`, `CARGO_BUILD_TARGET` removed) and no longer look for it in `target/release`, so they pass whatever `CARGO_TARGET_DIR` is set.
- Weighting filters: matched poles and a three-point fitted last numerator follow the A and C curves more closely. A and C levels from recordings change, most at high frequencies. No class of IEC 61672-1 is claimed.
- C, WebAssembly and Python: `level_sum_and_distance` (`rm_acoustics_level_sum_and_distance` and its `_f32` twin with the record `rm_acoustics_level_at_distance`, `levelSumAndDistance` and `level_sum_and_distance` with the frozen record `LevelAtDistance`): the level of several sources together and at a distance, in one call. Kotlin and PHP name the reason in `docs/language-coverage.md`.
- CI: the job `emulated` of `.github/workflows/release-ci.yml` sets `CROSS_CONFIG` to `.github/cross.toml`, so every `cross test` step reads that file; s390x and powerpc64le run natively there (the QEMU 5.1.0 of the cross images computes these wrongly). `tools/check_cross_settings.py` runs in the gate and fails when a step has no settings or a target has no native runner. The workflow itself was not run here (no network); the next platform run is the proof.
- Ada gate: gnatcheck runs when installed in `$HOME/.local/opt/gnatcheck/gate-bin`, prints its findings and fails on them; a missing AUnit now fails the gate; two subprograms were split to meet the complexity limit (no result changes).
- Loudness: the records name edition 6 (12/2026) of ITU-R BS.1770 (edition 5 (11/2023) is the earlier edition with the same method); above 48 kHz there is no low-pass filter, and a test checks the 96 kHz sections. No result changes.
- Swift: package `RiceMathAcoustics` (Swift 6, Linux) over the C library (made by `tools/gen_swift.py`), a user page `swift/README.md`, tests in the gate; Swift is no longer under construction.
- Visual Basic: examples and tests over the C# assembly in `vb/`, a user page `vb/README.md`, a gate step; Visual Basic is no longer under construction.
- Loudness: the K-weighting filter at a rate other than 48000 Hz follows the 48 kHz response (exact poles, three-point fit of the numerator). Results at rates other than 48000 Hz change, by at most 1.808 dB (the largest error of the old method, at 4000 Hz). Results at 48000 Hz do not change.
- Rust library: module `whole_task` (not re-exported at the crate root) with `level_sum_and_distance`: the level of several close incoherent sources together at a distance, in one record (sum at the reference distance, attenuation, level, loudest source, excess over the loudest), and `level_sum_and_distance_u` for measured inputs. Tests replay `tests/data/whole_task.tsv`, made by `tools/oracle/gen_whole_task.py`. The other languages do not have it yet.

- Rust API change (for release 0.2.0; the package version is unchanged): `ricemath_acoustics::uncertain::{Measured, Warning, WarningKind, Uncertain, Unavailable}` are the shared types of `ricemath-core` (`ricemath_core::measured`), exported again at the same paths, with `Fraction` so that `Measured::from_fraction` works. `Measured::new` now returns the shared error; `From<ricemath_core::measured::UncertainError>` for the local `UncertainError` keeps the `?` form. `WarningKind` has one more variant (`OutsideCalibration`). No result, warning or error text changes. `tools/check_core_snapshot.py` checks the vendored copy in the gate.
- COBOL: `cobol/README.md` has a section for each of the 28 functions of the C header that it lacked (`band_filter`, `weighting_filter`, `sos_filter`, `sos_response_db`, `weighted_band_levels`, `weighted_total_level`, `noise_dose`, `daily_exposure_level`, `exponential_mean_squares`, `fitzroy_reverberation_time`, `rectangular_mode_frequency`, `peak_level`, the room and humid air functions and others). COBOL calls the C library directly, so no wrapper was written; `cobol/test/replay.mjs` already calls each of them with a valid and an invalid input. The new test `tests/cobol_coverage.rs` reads the C header and fails when a function has no section. `calibration_level` has no plain C function: the C name is `calibration_level_u`, and the page has it.
- PHP: package `ricemath/acoustics` (namespace `RiceMath\Acoustics`) over the C library with `ext-ffi` (made by `tools/gen_php.py`), a user page `php/README.md`, tests in the gate; PHP is no longer under construction.
- Excel XLL: the 19 recording and loudness functions of the C header (`ACOUSTICS.BAND_BANK_DESIGN`, `ACOUSTICS.PROGRAMME_LOUDNESS` and the others), `ACOUSTICS.LOUDNESS_FROM_POWER_U`, `ACOUSTICS.CALIBRATION_LEVEL_U` and `ACOUSTICS.RECORDING_BAND_LEVELS`; the coverage test reads the C header and checks each XLL export. See `docs/excel-xll.md`.
- Fortran: all 21 recording and loudness functions of the C header (`highest_band_index`, `calibration_factor`, `calibration_level_u`, the band bank, the recording levels, `programme_loudness` and the loudness series), in `f64` and `_f32` forms, with a replay test of `tests/data/loudness.tsv` and `tests/data/recording.tsv` and a coverage test `tests/fortran_coverage.rs` that reads the C header. MATLAB and Octave: 12 of them (`highest_band_index`, `calibration_factor`, `calibration_level_u`, `band_bank_levels`, `loudness_from_power`, `loudness_from_power_u`, `k_weighting_design`, `segment_length`, `windowed_loudness`, `momentary_loudness_series`, `short_term_loudness_series`, `integrated_loudness`); the 9 that need filter state or work memory are named on `docs/matlab.md`.
- Python and Perl: the 21 recording and loudness functions of the C header that these languages lacked (`highest_band_index`, `calibration_factor`, `calibration_level_u`, `band_bank_design`, `band_bank_accumulate`, `band_bank_levels`, `recording_band_levels`, `weighted_energy_accumulate`, `recording_total_level`, `recording_level_series`, `channel_weights`, `k_weighting_design`, `segment_length`, `segment_powers`, `loudness_from_power`, `loudness_from_power_u`, `windowed_loudness`, `momentary_loudness_series`, `short_term_loudness_series`, `integrated_loudness`, `programme_loudness`), each with an `_f32` form, a test against `tests/data/loudness.tsv` and `tests/data/recording.tsv`, and a coverage test that reads the C header. `calibration_level` has no plain C function: the C name is `calibration_level_u`, and both languages have it under that name.
- CI: the `gate` workflow runs on pushes to `main`, `dev-*`, `release/**` and tags, and on pull requests, not on each `task/...` branch push; a newer run cancels an older one except for tags and release branches.
- Withdrawn function: only `decay_time` is withdrawn (it returns an error; use `decay_time_between`). The 17 other functions withdrawn on 2026-12-25 came back on 2026-12-26 with free sources. See [docs/WITHDRAWN.md](docs/WITHDRAWN.md).
- Kotlin: package `com.ricemath.acoustics.kotlin` over the Java package (made by `tools/gen_kotlin.py`), a user page `kotlin/README.md`, tests in the gate, and `docs/language-coverage.md`.
- WebAssembly (JavaScript) and Excel: the 17 part functions of the recording levels and the programme loudness (`highestBandIndex`, `calibrationFactor`, `calibrationLevelU`, `bandBankDesign`, `bandBankAccumulate`, `bandBankLevels`, `weightedEnergyAccumulate`, `channelWeights`, `kWeightingDesign`, `segmentLength`, `segmentPowers`, `loudnessFromPower`, `loudnessFromPowerU`, `windowedLoudness`, `momentaryLoudnessSeries`, `shortTermLoudnessSeries`, `integratedLoudness`; Excel `HIGHEST_BAND_INDEX` and so on). Tests replay `tests/data/recording.tsv` and `tests/data/loudness.tsv`, and a coverage test reads the C header.
- Tests: `cargo test` passes on a computer that has only Rust. A test that starts `cc`, `bash`, `python3`, `cobc` or `gfortran` prints a SKIP line when the program is missing. With `RICEMATH_REPO_TESTS=1` (the gate exports it before the first `cargo test`) a missing program is an error.
- WebAssembly (JavaScript) and Excel: `recordingBandLevels`, `recordingTotalLevel`, `recordingLevelSeries` and `programmeLoudness` (Excel: `RECORDING_BAND_LEVELS`, `RECORDING_TOTAL_LEVEL`, `RECORDING_LEVEL_SERIES`, `PROGRAMME_LOUDNESS`). The stream forms and the steps are not in them. Present results do not change.
- Go and Ada: the recording level functions (`recording_total_level`, `recording_band_levels`, `recording_level_series` and the stream forms) and the programme loudness functions (`programme_loudness`, `integrated_loudness` and the others), with the meter object. Present results do not change.
- Ada: the gate runs `tools/check_ada_coverage.py`. It reads the C headers and fails when a function with a `_u` or `_propagate` form has no same-name overload in `ada/src/` and is not in the short list with a reason (`calibration_level`, `loudness_from_power`). Its self-test removes one form in a temporary copy and checks that the check names it. `docs/ada.md` has a plain call and a call with an uncertainty for each of the 25 new functions.
- Ada: `Measured` overloads of the eight room functions of part A (`Sabine_Reverberation_Time`, `Eyring_Reverberation_Time`, `Sabine_Absorption_Area`, `Eyring_Mean_Coefficient`, `Room_Constant`, `Critical_Distance`, `Schroeder_Frequency`, `Mean_Free_Path`), tested against `tests/data/uncertain_reference.tsv`. Also `Direct_Reverberant_Level`, `Mode_Count` and `Modal_Density`. The remaining part B functions are done too, except `calibration_level` and `loudness_from_power`, which have no plain Ada function (see `docs/uncertainty-scope.md`).
- Ada: `Measured` overloads of `Db_From_Power_Ratio`, `Db_From_Amplitude_Ratio`, `Power_Ratio_From_Db`, `Amplitude_Ratio_From_Db` and `Db_Difference`; the missing functions are listed in `docs/uncertainty-scope.md`.
- C, C#, Java and Python: the band levels of a recording and the programme loudness in LUFS (21 functions, in `f64` and `f32`). The C header, the C# methods, the Java methods, the `ctypes` layer and the pyo3 module have them. Perl, MATLAB and Octave, R, Fortran, COBOL and the Excel XLL do not have them yet. Present functions do not change.
- Python: `wheels.yml` builds a source package and wheels for free-threaded Python 3.14t only (feature `free-threaded`); they are not published. PyO3 does not support free-threaded CPython below 3.14.
- Python: an install from the source package works without a built C library. The pyo3 module `_native_pyo3` holds the `rm_acoustics_*` functions, and `_native.load()` uses the file of that module as its last step.
- Ada: `Decay_Time`, `Decay_Time_Between`, `Clarity`, `Definition` and `Centre_Time` in the package `Decay`, tested against the fixtures in both precisions. `Band_Filter` (the band-pass design) is in the package `Weighting_Curves`, tested against `tests/data/band_filters.tsv`.
- Excel add-in and XLL: a `_U` function beside each of the 33 in-scope functions, for example `ACOUSTICS.SPEED_OF_SOUND_AIR_U(temperature, temperature_std_dev)`. It returns a row of value, std_dev and note. Existing formulas do not change. Functions that Excel does not have today are not in scope. See `docs/excel.md` and `docs/excel-xll.md`.
- Rust library: module `loudness` with the programme loudness in LKFS (K-weighting for any sample rate, momentary and short-term loudness, gated integrated loudness, channel weights for mono, stereo and 5.1) and the stream form `LoudnessMeter` with a fixed memory. Present functions do not change; true peak and loudness range are not in it.
- C library: release archives for Windows on ARM64 (`aarch64-pc-windows-msvc`) and for `x86-64-v3` and `x86-64-v4` on Linux and Windows. The normal archives stay baseline.
- Rust library: module `recording` with the band levels of a recording (octave and 1/b-octave), total A, C and Z levels, Fast and Slow level against time, a calibration factor and a stream form. Present functions do not change.
- MATLAB and Octave: each of the 33 measured functions accepts scalar structs with `value` and `std_dev`, mixed with plain numbers, and returns `value`, `std_dev`, `gradient` and `unavailable`. Plain calls do not change. The code comes from `tools/matlab/gen_mex.py`.
- Java: a `Measured` overload of each of the 33 measured functions, and `Acoustics.propagate` taking arrays and a correlation matrix. Plain calls do not change. The code comes from `tools/gen_java_propagate.py`.
- C#: a `Measured` overload of each of the 33 measured functions, returning `MeasuredResult`, and a method with the ending `Propagate` taking spans and a correlation matrix. Plain calls do not change. The code comes from `tools/gen_csharp_propagate.py`.

- COBOL: the copybooks `ricemath-measured-data.cpy` and `ricemath-measured.cpy` have a `<FUNCTION>-U` paragraph for every in-scope function. Each one passes arrays by reference to the C `_propagate` function, with correlation support, gradients, a note kind, the affected input name and the note text. Plain calls do not change. See `cobol/README.md`.
- Fortran: the module `ricemath_acoustics_measured` has same-name generic interfaces with `measured` inputs, an optional correlation matrix, result gradients and notes for every in-scope procedure (double precision). Plain calls do not change. See `fortran/README.md`.
- C# and .NET: the NuGet package `RiceMath.Acoustics` holds the C library for linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64. The workflow `nuget.yml` builds, tests and publishes it on a `v*` tag. See `csharp/README.md`.
- Go: `U` and `Propagate` forms of the ten functions with a formula seam (`MassLawNormal`, `MassLawDiffuse`, `EyringReverberationTime`, `SabineAbsorptionArea`, `EyringMeanCoefficient`, `DirectReverberantLevel`, `SchroederFrequency`, `AWeighting`, `CWeighting`, `FrequencyWeighting`). Plain calls do not change.
- Rust library: uncertain forms (`_u` and `_propagate`) of the partition, room and weighting functions.
- C library: measured calls `rm_acoustics_<name>_u`, `_f32_u`, `_propagate` and `_f32_propagate` for every scoped function, declared in `ricemath_acoustics_uncertain.h`. The plain header is unchanged.

- Pin plain Rust and C signatures and scalar result bits; add a scalar-call benchmark and the uncertainty scope survey.

- The optional `simd` feature selects AVX2 batch kernels at run time with `std`. On ARM64 it selects NEON kernels with or without `std`. Results keep the scalar bits. Other builds use scalar kernels.

- Rust library: batch functions `speed_of_sound_air_batch`, `air_density_batch`, `characteristic_impedance_air_batch` and `wavelength_batch` in `ricemath_acoustics::batch`. Each lane has the bits of the scalar function. The batch functions are in the Rust library only.
- C library: 35 functions in `f64` and `f32`, a header file, and error codes with details. Build it from a checkout. It is in no package registry. See `docs/c-api.md`.
- Perl module on top of the C library. Build it from a checkout. See `docs/perl.md`.
- Go package. Install it with `go get ricemath.com/acoustics@v0.1.2`. You can also build it from a checkout. See `docs/go.md`.

## Rust and Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- Rust library: batch functions `speed_of_sound_air_batch`, `air_density_batch`, `characteristic_impedance_air_batch` and `wavelength_batch` in `ricemath_acoustics::batch`, and `batch_kernel`. Each lane has the bits of the scalar function. The batch functions are in the Rust library only.
- No change to the other functions or their results.

## JavaScript and TypeScript 0.1.1 (2026-12-11)

First release on npm as `@ricemath/acoustics`.

- All 35 functions, for `f64` and `f32` numbers, in a WebAssembly module with a JavaScript wrapper.
- Errors come back as structured values with the name of the bad input.

## Python 0.1.1 (2026-12-10)

First release on PyPI as `pyrmathacoustics`.

- All 35 functions, for Python numbers and lists.
- Errors come back as Python exceptions.

## Rust 0.1.1 (2026-12-08)

- The same 35 functions as 0.1.0.

## Rust 0.1.0 (2026-12-07)

First release on crates.io as `ricemath-acoustics`.

- Decibel arithmetic: `db_from_power_ratio`, `db_from_amplitude_ratio`, `power_ratio_from_db`, `amplitude_ratio_from_db`, `db_sum`, `db_mean`, `db_difference`.
- Dry air: `speed_of_sound_air`, `air_density`, `characteristic_impedance_air`, `wavelength`.
- Frequency bands: `exact_centre_frequency`, `band_edges`, `band_index`.
- Frequency weighting: `a_weighting`, `c_weighting`, `frequency_weighting` (A, C and Z).
- Sound levels: `equivalent_level`, `exposure_level`, `exposure_level_from_leq`, `exceedance_level`.
- Room reverberation: `absorption_area`, `mean_absorption_coefficient`, `sabine_reverberation_time`, `eyring_reverberation_time`, `millington_reverberation_time`, with air absorption.
- Decay from an impulse response: `schroeder_decay`, `decay_time`, `decay_time_between` (EDT, T20, T30 and your own range).
- Clarity: `clarity`, `definition`, `centre_time`.
- Walls: `mass_law_normal`, `mass_law_diffuse`, `critical_frequency`.
- Every function works with `f32` and `f64` and returns a `Result`.
- The library does not allocate memory and has no unsafe code. It works without the standard library (`no_std`). Its only dependency is `libm`.

- Scoped review gate: `tools/gate.sh` runs only the steps of the languages that a review changed (`SKYBUILD_REVIEW_BASE`), see `tools/gate_scope.py`. The whole gate still runs on merge and when a shorter step fails.
