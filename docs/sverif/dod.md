SVERIF definitions of done, written from the inputs only, 2026-12-06, base d18e8c0

## Input limits

Read: PLAN.md (scope, design points C1 to C11, routes O, S, X, P), all 18 files of spec/ (fields name, status,
functions, signatures, formula, range_note), PROVENANCE.md, the `pub use` lines of src/lib.rs, the names in
the C header capi/include/ricemath_acoustics.h, the exported names of go/*.go, wasm/js/ and wasm/src/lib.rs,
and python/ricemath_acoustics/. Not read: function bodies, tests, oracle code, fixture values.

- SKIPPED: upstream source of the package `acoustics` 0.2.6. PROVENANCE.md forbids reading it and no copy was
  fetched. The upstream public function list is therefore not available. D1.20 to D1.22 name the upstream
  modules from PROVENANCE.md and PLAN.md only; SVERIF-2 must list the upstream public functions with the
  installed package (`dir()` of the module, called, not read) and put each in scope or in the PLAN.md "not in
  0.1" list.
- SKIPPED: the text of IEC 61260-1, IEC 61672-1, ISO 3382-1 and Schroeder (1965). The specs cite them with
  `read: none`; the statements use the spec formulas, not the standards.
- Open point found while reading (not a statement): PLAN.md "Scope of release 0.1" lists 35 functions and says
  band filters, time weighting and similar items are later, while spec/ holds 18 files that say
  `status: implemented` (also band_filters, humid_air, noise_dose, room_field, room_inverse, room_modes,
  time_weighting, weighted_bands, weighting_filters), and the C header, Go and Python expose about 64 names.
  src/lib.rs on the base declares 9 modules. D1.4 to D1.6 make SVERIF-2 settle this.
- Binding rows may still be open (pyo3, SIMD, Go). Per the owner (2026-12-06) a binding absent from the base,
  or a function an open row will add, is not a finding.

Check routes: O = fresh mpmath oracle point (crate oracle, not in tests/fixtures/); X = package `acoustics`
0.2.6 called, where available; P = property run; R = read of a file with a line filter; C = command.
Gate: `mkdir -p target/sverif-tmp target/sverif-cache && TMPDIR="$PWD/target/sverif-tmp"
XDG_CACHE_HOME="$PWD/target/sverif-cache" bash tools/gate.sh` ends with `GATE GREEN`.

## D1 Scope complete

| id | statement | input | check |
|---|---|---|---|
| D1.1 | The 35 scope functions exist as `pub fn` generic over `Float` and are re-exported at the crate root: `db_from_power_ratio`, `db_from_amplitude_ratio`, `power_ratio_from_db`, `amplitude_ratio_from_db`, `db_sum`, `db_mean`, `db_difference` | PLAN.md l.10-14; spec/db.yaml functions | R: `grep -n 'pub use' src/lib.rs`; C: `cargo doc` lists each |
| D1.2 | Likewise the air, band, weighting and level functions: `speed_of_sound_air`, `air_density`, `characteristic_impedance_air`, `wavelength`, `exact_centre_frequency`, `band_edges`, `band_index`, `a_weighting`, `c_weighting`, `frequency_weighting`, `equivalent_level`, `exposure_level`, `exposure_level_from_leq`, `exceedance_level` | PLAN.md l.14-19; spec/air, bands, weighting, levels | R: root re-exports; C: a test file that names each at the root compiles |
| D1.3 | Likewise the room, decay, clarity and partition functions: `absorption_area`, `mean_absorption_coefficient`, `sabine_reverberation_time`, `eyring_reverberation_time`, `millington_reverberation_time`, `schroeder_decay`, `decay_time`, `decay_time_between`, `clarity`, `definition`, `centre_time`, `mass_law_normal`, `mass_law_diffuse`, `critical_frequency` | PLAN.md l.20-25; spec/room, decay, clarity, partition | R, C as D1.2 |
| D1.4 | Every spec file with `status: implemented` has its functions in a module of src/ that is declared in src/lib.rs. Expected to fail for the 9 specs without a module (band_filters, humid_air, noise_dose, room_field, room_inverse, room_modes, time_weighting, weighted_bands, weighting_filters) unless an open row adds them; SVERIF-2 reports which | spec/*.yaml status, functions | R: `grep -n '^functions\|^status' spec/*.yaml` against `grep -n 'pub mod' src/lib.rs` |
| D1.5 | No public function of src/ is missing from the spec `functions` lists, and no spec function is missing from src/ | spec/*.yaml functions | R: two sorted name lists, diff is empty |
| D1.6 | PLAN.md and the specs do not disagree: a function that PLAN.md puts in "Later, not in 0.1" and that exists in src/ is a doc finding, not a code finding | PLAN.md l.58-62 | R |
| D1.7 | `Error` is `#[non_exhaustive]`, has `InvalidInput { name, reason }` and `NoValue { reason }`, implements `Display` and `core::error::Error` | PLAN.md C3 | R: `grep -n 'enum Error\|impl.*for Error' src/error.rs`; C: a test that uses both traits |
| D1.8 | `Weighting { A, C, Z }` and `DecayRange { EarlyDecay, T20, T30 }` are `#[non_exhaustive]` enums; `Band<T> { lower, centre, upper }` is a public struct | PLAN.md C5 | R: `grep -n 'enum\|struct' src/types.rs` |
| D1.9 | `Float` is sealed, implemented for `f32` and `f64` only, and has the 14 constants named in C1 | PLAN.md C1 | R: `grep -n 'const' src/float.rs`; C: a downstream crate cannot implement it (compile fail) |
| D1.10 | The operations named in C1 exist in `Float`; all of them except `abs`, `min`, `max` and the conversions call `libm` | PLAN.md C1; owner rule "all transcendental math through libm" | R: `grep -n 'libm::' src/float.rs` against the list |
| D1.11 | Every function takes slices and allocates nothing: `no_std` build passes, no `alloc`, no `Vec`, no `Box` in src/ | PLAN.md C6; owner rules | C: `cargo build --no-default-features`; R: `grep -rn 'Vec\|Box\|alloc' src/` |
| D1.12 | No `unsafe` in src/ | owner rules, PLAN.md l.29 | R: `grep -rn 'unsafe' src/` finds only `forbid(unsafe_code)` |
| D1.13 | No `todo!`, `unimplemented!`, `unreachable!` used as a stub, and no stub doc in src/ | task text D1 | R: `grep -rn 'todo!\|unimplemented!\|stub' src/` |
| D1.14 | No spec file has `status: planned` | task text D1 | R: `grep -n '^status' spec/*.yaml` |
| D1.15 | The 35 functions exist for both `f32` and `f64` (one generic function), and the fixture files cover all 35 | PLAN.md C10 | C: `cut -f1 tests/fixtures/values.tsv \| sort -u \| wc -l` is 35; same for values_f32.tsv |
| D1.16 | Cargo.toml: package `ricemath-acoustics`, license `MIT OR Apache-2.0`, `publish = false`, the dependency `libm` only, no dev-dependency, MSRV 1.85, default feature `std` | PLAN.md l.27-30 | R: `grep -n '' Cargo.toml` with a line filter |
| D1.17 | `docs/validation-report.json` and `docs/release-checklist-0.1.md` exist and the report names every function of D1.1 to D1.3 | PLAN.md rows 120-121 | R: `grep -c` per function name |
| D1.18 | The C library has the stateless codes OK 0, INVALID_INPUT 1, NO_VALUE 2, NULL_POINTER 3, PANIC 4, UNKNOWN_ERROR 5 | capi header l.30-35 | R: `grep -n 'define RM_ACOUSTICS_' capi/include/ricemath_acoustics.h` |
| D1.19 | `exact_centre_frequency`, `band_edges`, `band_index` agree with each other: the same band is found for a frequency inside the edges of `band_edges(b, x)` | PLAN.md C8 | P: see D4.9 |
| D1.20 | Upstream module `acoustics.decibel`: each public function is in scope or in the PLAN.md "not in 0.1" list; any in neither is named by SVERIF-2 | PROVENANCE.md l.9; upstream list SKIPPED | C: `python -I -c` with `dir(acoustics.decibel)` in the oracle environment (called, source not read) |
| D1.21 | Same for `acoustics.standards.iec_61260_1_2014` and `acoustics.standards.iec_61672_1_2013` (filter design and weighting are in the specs as band_filters and weighting_filters) | PROVENANCE.md l.9; PLAN.md adjustment 1 | C: `dir()` as D1.20 |
| D1.22 | Same for `acoustics.room` (reverberation times, mass law, critical frequency); `acoustics.room` names with no counterpart (for example STC and Rw) are listed as excluded with PLAN.md adjustment 2 | PROVENANCE.md l.9; PLAN.md adj. 2 | C: `dir()` as D1.20 |
| D1.23 | The excluded items of PLAN.md l.58-62 (nominal bands, STC/Rw, start detection, Lundeby, humidity, double walls, unit types) are absent from the public API, or present and then named a PLAN.md doc finding | PLAN.md l.58-62 | R: `grep -rn 'pub fn' src/` against the list |

## D2 Formula correct (O and X new points, not in tests/fixtures/)

| id | statement | input | check |
|---|---|---|---|
| D2.1 | `db_from_power_ratio(r) = 10 log10 r` and `db_from_amplitude_ratio(r) = 20 log10 r` at 20 fresh points, f64 and f32, within the stated bound `k eps scale` | spec/db.yaml formula; PLAN.md C9 | O: fresh oracle points |
| D2.2 | `power_ratio_from_db` and `amplitude_ratio_from_db` equal `10^(L/10)` and `10^(L/20)` at 20 fresh points | spec/db.yaml | O |
| D2.3 | `db_sum` equals the oracle `10 log10(sum 10^(L_i/10))` for 20 fresh slices of length 1 to 50, including levels 300 apart | spec/db.yaml; PLAN.md C7 | O (pairwise sum, route S) |
| D2.4 | `db_mean` equals `10 log10(mean 10^(L_i/10))` for 20 fresh slices, including levels near 0 dB | spec/db.yaml | O |
| D2.5 | `db_difference(total, background) = 10 log10(10^(T/10) - 10^(B/10))` at 20 fresh pairs, including a gap of 1e-6 dB | spec/db.yaml | O |
| D2.6 | `speed_of_sound_air = sqrt(1.4 R T / 0.0289645)` with R = 8.314462618, at 10 fresh temperatures; 20 degC gives about 343.2 m/s | spec/air.yaml | O; X is not available (no air function upstream) |
| D2.7 | `air_density = p M/(R T)`, `characteristic_impedance_air = p sqrt(gamma M/(R T))`, `wavelength = c/f` at 10 fresh points each | spec/air.yaml | O |
| D2.8 | `exact_centre_frequency(b, x)` follows `1000 G^(x/b)` for odd b and `1000 G^((2x+1)/(2b))` for even b, `G = 10^(3/10)`, for b in 1, 2, 3, 6, 12, 24 and 10 fresh x each | spec/bands.yaml; PLAN.md scope | O; X for the package centre frequency where it applies |
| D2.9 | `band_edges(b, x)` returns `fm G^(-1/(2b))` and `fm G^(1/(2b))` and the centre of D2.8 | spec/bands.yaml | O |
| D2.10 | `band_index(b, f)` returns x with `lower(x) <= f < lower(x+1)` at 50 fresh frequencies | spec/bands.yaml | O: search over edges (route S) |
| D2.11 | `a_weighting` and `c_weighting` equal the spec formula with `A1000 = -2.000`, `C1000 = -0.062` at 20 fresh frequencies from 1e-3 to 1e6 Hz | spec/weighting.yaml; PLAN.md adj. 4 | O; X within 2e-3 dB |
| D2.12 | `frequency_weighting(Z, f) = 0` for every f; with A and C it equals `a_weighting` and `c_weighting` | spec/weighting.yaml | O; P |
| D2.13 | `equivalent_level = 10 log10(mean p^2 / pref^2)` for 20 fresh sample sets | spec/levels.yaml | O |
| D2.14 | `exposure_level = 10 log10(sum p^2 / fs / (pref^2 T0))`, T0 = 1 s | spec/levels.yaml | O |
| D2.15 | `exposure_level_from_leq(leq, d) = leq + 10 log10(d / T0)` at 10 fresh points | spec/levels.yaml | O |
| D2.16 | `exceedance_level` returns the level at rank `max(1, ceil(percent n/100))` of the levels sorted large to small, for 20 fresh sets, percent 0 to 100 | spec/levels.yaml | O (exact, no tolerance) |
| D2.17 | `absorption_area = sum S alpha`; `mean_absorption_coefficient = A / sum S` | spec/room.yaml | O |
| D2.18 | `sabine_reverberation_time = 24 ln10 V / (c (A + 4 m V))` at 20 fresh points | spec/room.yaml | O; X with attenuation 0 |
| D2.19 | `eyring_reverberation_time` uses `A = -S ln(1 - alpha_mean)`; `millington_reverberation_time` uses `A = sum -S_i ln(1 - alpha_i)`; 20 fresh points each | spec/room.yaml | O; X with attenuation 0 |
| D2.20 | `schroeder_decay` gives `10 log10(sum_{j>=i} h_j^2 / sum h_j^2)` for 10 fresh impulse responses of length 10 to 5000 | spec/decay.yaml | O (backward sum, route S) |
| D2.21 | `decay_time(EarlyDecay)` fits 0 to -10 dB, `T20` -5 to -25 dB, `T30` -5 to -35 dB, `T = -60 / slope`; 10 fresh responses incl. a two-slope response | spec/decay.yaml | O: exact least-squares fit |
| D2.22 | `decay_time_between(start, end)` equals `decay_time` for the same range, and gives the oracle value for 10 fresh ranges | spec/decay.yaml | O |
| D2.23 | `clarity(te)` with te 0.05 s and 0.08 s, `definition`, `centre_time` follow the spec formulas on 10 fresh responses; early sample i has `i + 1/2 < te fs` | spec/clarity.yaml | O |
| D2.24 | `mass_law_normal = 10 log10(1 + a^2)` with `a = pi f m / Z`, 20 fresh points | spec/partition.yaml | O |
| D2.25 | `mass_law_diffuse` equals the oracle `-10 log10(tau)` with the closed form and with the quadrature of the angle average, limit angle 1 to pi/2 | spec/partition.yaml; PLAN.md adj. 8 | O and S |
| D2.26 | `critical_frequency = (c^2/(2 pi h)) sqrt(12 rho (1 - nu^2) / E)` at 10 fresh points | spec/partition.yaml | O |
| D2.27 | Every result above is within the bound of PLAN.md C9: `|y - o| <= k eps scale` with `eps` 2^-52 or 2^-23 and the `k` of the fixture row for the same function; for a fresh point SVERIF-2 takes the largest `k` of the function | PLAN.md C9 | O: error in units of the bound is at most 1 |
| D2.28 | Spec functions without a module on the base (D1.4) are checked against their spec formula (humid_air, noise_dose, room_field, room_inverse, room_modes, time_weighting, weighted_bands, band_filters, weighting_filters) once a module exists: 5 fresh points each | spec/*.yaml formula | O |
| D2.29 | `a_weighting(1000)` is 0.000344 dB (not 0) as PLAN.md adj. 4 says | PLAN.md adj. 4 | O |

## D3 Edges

| id | statement | input | check |
|---|---|---|---|
| D3.1 | Each of the 35 functions returns `InvalidInput` with the argument name for a NaN in each float argument, in argument order | PLAN.md C3 | P: one call per argument, check the name |
| D3.2 | Same for +inf and -inf, where the range note does not allow them (all float inputs of the specs are "finite") | spec range_note | P |
| D3.3 | A 0 or negative value is `InvalidInput` where the range note says "> 0", and valid where it says ">= 0" (areas, attenuation, absorption_area, frequency for modes) | spec range_note | P: table from the range notes |
| D3.4 | The ratio functions: ratio 0 gives `NoValue`, ratio negative gives `InvalidInput` | spec/db.yaml range_note | P |
| D3.5 | `db_sum`, `db_mean`, `equivalent_level` and the other slice functions return `InvalidInput` for an empty slice and for a slice with one NaN or infinity; the name is the slice argument | spec range_note | P |
| D3.6 | `db_difference` with total <= background is `NoValue`; total just above background (1e-6 dB, 1 ulp) gives a finite result in agreement with the oracle | spec/db.yaml | O |
| D3.7 | Levels of 380 dB (f32) and 3500 dB (f64) in `db_sum` and `db_mean` give a finite level, no overflow of the power ratio | PLAN.md hard cases; C7 | O |
| D3.8 | `power_ratio_from_db` of a level whose ratio is above the type maximum is `NoValue` (f32 at 400 dB, f64 at 3200 dB), not infinity | spec/db.yaml range_note | P |
| D3.9 | `db_mean` for levels near 0 dB keeps all digits (relative to scale, within the bound) | PLAN.md hard cases | O |
| D3.10 | `band_edges`, `exact_centre_frequency` with fraction 0 give `InvalidInput` name `fraction`; frequency 0 or negative in `band_index` gives `InvalidInput` name `frequency` | spec/bands.yaml | P |
| D3.11 | Band index near `i32::MIN` and `i32::MAX`: `exact_centre_frequency` is `NoValue` for a result not finite or below the smallest normal value (f32 and f64) | spec/bands.yaml | P |
| D3.12 | Branch switch odd to even `b`: b = 1, 2, 3, 4 give the right formula at x = -2..2 | spec/bands.yaml formula | O |
| D3.13 | `band_index` at the exact edge `band_edges(b, x).lower` returns x (a band holds its lower edge), and one ulp below returns x-1, within the 1024 eps rule of the range note | PLAN.md C8; spec/bands.yaml | P |
| D3.14 | Weightings for f = 1e-30, 1e-300 (f64), 1e30, 1e300, `f32::MIN_POSITIVE`, subnormal f32, `f32::MAX`: finite or `NoValue`, never NaN, and equal to the oracle | spec/weighting.yaml; PLAN.md C7 | O |
| D3.15 | The weighting branch at `x = 1` in `10 log10(1 + x^2)` (stable form) is continuous: values at `x` = 1 -/+ 1 ulp agree within the bound | PLAN.md C7 | O; P |
| D3.16 | `a_weighting` and `c_weighting` return `InvalidInput` for f = 0 and f < 0 with name `frequency` | spec/weighting.yaml | P |
| D3.17 | Levels: pressures all 0 give `NoValue`; pressures 1e20 and 1e-25 in f32 give the oracle level (scaling by the largest sample) | spec/levels.yaml; PLAN.md hard cases | O |
| D3.18 | `exceedance_level`: percent 0 and 100, n = 1, equal levels, and percent outside [0, 100] (`InvalidInput`) | spec/levels.yaml range_note | P |
| D3.19 | `exceedance_level` sorts the slice in place and the result is the same for any input order | PLAN.md C6 | P |
| D3.20 | Room: no absorption (A = 0 and m = 0) is `NoValue`; sum of areas 0 is `NoValue`; coefficient 1 gives time 0 for Sabine and `NoValue` or the documented value for Eyring and Millington | spec/room.yaml range_note | P: table from the spec |
| D3.21 | Room: coefficient outside [0, 1], coefficient slice of another length, negative area, volume <= 0, speed <= 0 are `InvalidInput` with the right name | spec/room.yaml | P |
| D3.22 | Eyring and Millington at alpha = 1e-9 equal the oracle (use of `ln_1p`) | PLAN.md C7, hard cases | O |
| D3.23 | Decay: empty impulse, `out` or `scratch` shorter than the impulse, sample_rate <= 0, `start_db > 0`, `end_db >= start_db` are `InvalidInput` | spec/decay.yaml | P |
| D3.24 | Decay: all-zero impulse, a response too short for T30 (fewer than 2 points), and a curve that does not reach `end_db` are `NoValue` | spec/decay.yaml; PLAN.md hard cases | P |
| D3.25 | Decay: impulse of length 1 and 2; samples of 1e-30 and 1e30 (scaling by the largest sample) give finite curves | PLAN.md C7 | P |
| D3.26 | Clarity: `early_time` so small that no sample is early (Ee = 0) or so large that none is late (El = 0): `clarity` is `NoValue`, `definition` is 0 or 1 | spec/clarity.yaml | P |
| D3.27 | `centre_time` of an impulse of one sample is 0 (or `NoValue` for all zeros), checked against the oracle | spec/clarity.yaml | O |
| D3.28 | Partition: limit angle 0 and above pi/2 are `InvalidInput`; pi/2 is valid; poisson ratio 1 and -0.1 are `InvalidInput`, 0 is valid | spec/partition.yaml | P |
| D3.29 | `mass_law_diffuse` with `a` of 1e-11 (tiny parameter) equals the oracle (no cancellation) | PLAN.md hard cases | O |
| D3.30 | Air: temperature 0, negative, NaN, infinity: `InvalidInput` with the name; a result that is not finite: `NoValue` | spec/air.yaml | P |
| D3.31 | f32 against f64: for each function, a point where f64 is finite and f32 overflows gives `NoValue` and not infinity or NaN | PLAN.md C3 | P |
| D3.32 | Inputs are checked in argument order: with two bad arguments the first one is named | PLAN.md C3 | P |
| D3.33 | Each error variant (`InvalidInput`, `NoValue`) is reachable from a public call; `Display` gives a non-empty text that holds the argument name or the reason | PLAN.md C3 | P |
| D3.34 | The edge rules for the 9 spec functions without a module (D1.4) hold once a module exists: each range_note end, NaN, infinity, 0, negative, subnormal, largest finite | spec/*.yaml range_note | P |

## D4 Properties

| id | statement | input | check |
|---|---|---|---|
| D4.1 | Round trips: `db_from_power_ratio(power_ratio_from_db(L)) = L` and the amplitude pair, for 100 random L in [-300, 300] (f64), within 4 eps scale | spec/db.yaml | P |
| D4.2 | `db_from_amplitude_ratio(r) = 2 db_from_power_ratio(r)` | spec/db.yaml | P |
| D4.3 | `db_sum` is at least the largest level, at most the largest plus `10 log10 n`, and is the same for any order of the slice | spec/db.yaml | P |
| D4.4 | `db_sum([L, L]) = L + 3.0103` dB; `db_mean([L, L, L]) = L` | spec/db.yaml | P |
| D4.5 | `db_mean` lies between the smallest and the largest level, and `db_mean = db_sum - 10 log10 n` | spec/db.yaml | P |
| D4.6 | `db_difference(db_sum([a, b]), b) = a` within the bound | spec/db.yaml | P |
| D4.7 | Air: `speed_of_sound_air` rises with temperature; `air_density` rises with pressure and falls with temperature; `characteristic_impedance_air = air_density * speed_of_sound_air` | spec/air.yaml | P |
| D4.8 | `wavelength(c, f) f = c`; wavelength falls as f rises | spec/air.yaml | P |
| D4.9 | Bands join: `band_edges(b, x).upper = band_edges(b, x+1).lower`; `centre^2 = lower upper`; `upper / lower = G^(1/b)`; `b` bands of fraction b make one octave ratio 2.0 within 0.5 percent per spec G | spec/bands.yaml | P |
| D4.10 | `band_index(b, exact_centre_frequency(b, x)) = x` for b = 1 to 24 and x in -50..50 | spec/bands.yaml | P |
| D4.11 | `band_index` is non-decreasing in f | spec/bands.yaml | P |
| D4.12 | Weightings: near 0 dB at 1000 Hz (A within 0.001 dB, C within 0.001 dB); A falls below -50 dB at 20 Hz and C is within 1 dB of 0 dB between 100 Hz and 3 kHz; A and C are 0 dB or above... no: A is at most about 1.3 dB over all f; C at most 0.1 dB; stated limits are checked with the oracle and the maxima are stated | spec/weighting.yaml; PLAN.md P | P: scan 1e-3 to 1e6 Hz |
| D4.13 | `a_weighting` rises monotonically from 1e-3 Hz to about 2500 Hz; `c_weighting` is zero in the limit of the middle band and falls to the sides | spec/weighting.yaml | P |
| D4.14 | Weightings: slope at low frequency is +40 dB per decade (A: +80 dB per decade? SVERIF-2 derives it from the formula: A has `f^4` in the numerator, C has `f^2`) and the high-frequency slope is -20 dB per decade for C and about -20 dB per decade for A in the stated formula; SVERIF-2 checks the slope from the formula limits | spec/weighting.yaml formula | O: limits of the formula |
| D4.15 | `equivalent_level` of a constant p is `20 log10(p/pref)`; scaling all samples by k adds `20 log10 k` | spec/levels.yaml | P |
| D4.16 | `exposure_level_from_leq(equivalent_level(p), n/fs) = exposure_level(p, fs)` | spec/levels.yaml | P |
| D4.17 | SEL grows by 3.0103 dB when the duration doubles; Leq does not change when the same signal is repeated | spec/levels.yaml | P |
| D4.18 | `exceedance_level(p)` is non-increasing in percent; percent 0 gives the maximum and percent 100 the minimum | spec/levels.yaml | P |
| D4.19 | `Eyring` and `Millington` approach `Sabine` as the coefficients go to 0 (for 1e-6, within 1e-5 relative) | PLAN.md P | P |
| D4.20 | Reverberation time: Sabine >= Eyring (for the same mean coefficient) and Eyring >= Millington for unequal coefficients; all fall as absorption rises; all are proportional to volume at fixed A | spec/room.yaml | P |
| D4.21 | `mean_absorption_coefficient` lies in [0, 1] when the coefficients do, and equals the coefficient when all are equal | spec/room.yaml | P |
| D4.22 | The decay curve starts at 0 dB (`EDC_0 = 0`), does not rise, and ends at `10 log10(h_last^2 / sum h^2)` | spec/decay.yaml | P |
| D4.23 | For a pure exponential response `h_i = 10^(-3 i / (T fs))`, `decay_time` gives T for EDT, T20 and T30 (within the sampling error of the oracle) | spec/decay.yaml | O |
| D4.24 | `decay_time_between(0, -10)` equals the EDT range of `decay_time`; T = -60/slope is positive | spec/decay.yaml | P |
| D4.25 | `clarity = 10 log10(D / (1 - D))` for `definition = D` (PLAN.md P); D is in (0, 1); C rises with early time | spec/clarity.yaml; PLAN.md P | P |
| D4.26 | `centre_time` is in [0, n/fs]; a delay of k samples adds `k / fs`; scaling the impulse does not change the clarity, definition or centre time | spec/clarity.yaml | P |
| D4.27 | Mass law: `mass_law_normal` rises 6 dB per doubling of f or of m for a >> 1 (4 digits); for a << 1 it goes to 0 | spec/partition.yaml; PLAN.md P | P |
| D4.28 | `mass_law_diffuse` is below `mass_law_normal` for the same a, and rises with the limit angle's complement; at 90 degrees it is the field-incidence integral | spec/partition.yaml | P; O (quadrature) |
| D4.29 | `critical_frequency` is proportional to `1/h` and to `c^2`, and falls as E rises | spec/partition.yaml | P |
| D4.30 | Conservation: `db_sum` of the band levels of equal-width energy bands equals the broadband level; `exposure_level` of a signal equals `db_sum` of the SEL of its two halves | spec/db.yaml, levels.yaml | P |
| D4.31 | Same input, same output: every function is deterministic and its f32 result equals the f64 result rounded within the bound of D2.27 | PLAN.md C9 | P |

## D5 Bindings agree (only surfaces present on the base)

| id | statement | input | check |
|---|---|---|---|
| D5.1 | C (capi/): the header declares for each function of the base both an f64 and an `_f32` entry (`rm_acoustics_<name>` and `rm_acoustics_<name>_f32`), 68 f64 names including type names; every function of D1.1 to D1.3 is declared | capi header | C: `grep -o 'rm_acoustics_[a-z0-9_]*' capi/include/ricemath_acoustics.h \| sort -u` against D1 |
| D5.2 | C maps the error: `RM_ACOUSTICS_INVALID_INPUT` and `RM_ACOUSTICS_NO_VALUE` for the two variants; the detail flags EXPECTED, FOUND, INDEX, EXPECTED_VALUE, FOUND_VALUE exist; NULL_POINTER for a null pointer, PANIC for a panic, UNKNOWN_ERROR for an unknown kind | capi header l.30-40 | C: capi smoke run through the gate; P: a null pointer call |
| D5.3 | C enums: `Weighting` A 0, C 1, Z 2 and `DecayRange` EarlyDecay 0 (and T20, T30 next) match src/types.rs | capi header l.41-44 | R |
| D5.4 | C replays the fixtures of values.tsv and values_f32.tsv within the route tolerances | PLAN.md row C-LIBRARY | C: capi replay in the gate |
| D5.5 | wasm (wasm/): the module exports `rm_acoustics_wasm_<name>` for each function of the base; `wasm/js/acoustics.js` has `load`, `STATUS` (OK 0, INVALID_INPUT 1, NO_VALUE 2, ...) and `AcousticsError`; `f32` and `f64` objects | wasm/js, wasm/src/lib.rs | R: `grep -n 'export\|rm_acoustics_wasm_' wasm/js/acoustics.js wasm/src/lib.rs`; the Node example in the gate |
| D5.6 | wasm maps each error variant to an `AcousticsError` with the status, the argument name and the reason; the TypeScript types in `acoustics.d.ts` name every function | wasm/js/acoustics.d.ts | R; C: the Node type check in the gate |
| D5.7 | wasm replays the fixtures bit for bit against the native results of the C library, and within the route tolerances against the oracle | PLAN.md row WASM | C: the wasm replay step |
| D5.8 | Go pure (go/): an exported generic function (`[T Float]`) for each function of the base; the list from `grep -n '^func [A-Z]' go/*.go` contains every function of D1.1 to D1.3 (CamelCase names); the check reports the extra names (about 64 on the base) against D1.4 | go/*.go | R |
| D5.9 | Go errors: `ErrInvalidInput`, `ErrNoValue`, `*InvalidInputError{Name, Reason}`, `*NoValueError{Reason}`; `errors.Is` works for both | go/errors.go | C: `go test ./...` in go/ (run by SVERIF-2 only); P: errors.Is |
| D5.10 | Go replays the fixtures within the route tolerances for f32 and f64 | go/replay_test.go (name only) | C: `go test -run Replay` |
| D5.11 | Go cgo (go/cgo/): the package exposes the same functions as Go pure, calls the C library, and gives the same results as Go pure (bit for bit where both use libm-equivalent code, else within the bound) | go/cgo/acousticscgo.go | R; C: the cgo test |
| D5.12 | Go cgo maps all six C status codes to Go errors, and a null or empty slice does not crash | go/cgo | P |
| D5.13 | Python ctypes (python/ricemath_acoustics/): `__all__` lists every function, each with an `_f32` variant, `Band`, `DecayRange`, `Weighting`; the stub file `__init__.pyi` has a signature for each | python/ricemath_acoustics/__init__.py, `__init__.pyi` | R: `grep -n '"' python/ricemath_acoustics/__init__.py` against D1 |
| D5.14 | Python maps errors: `InvalidInputError` (a `ValueError`), `NoValueError` (an `ArithmeticError`), `NullPointerError`, `PanicError`, and a base `AcousticsError(status, detail)` for an unknown code | python/ricemath_acoustics/_errors.py | R; P: one call per error |
| D5.15 | Python replays the fixtures within the route tolerances | PLAN.md owner decision (plans 13, 41) | C: the Python replay step, if present on the base |
| D5.16 | All binding surfaces give the same results as the Rust crate at 20 fresh points per function (route O), and the same error kind and argument name for 5 fresh bad inputs per function | D5.1 to D5.15 | O, P |
| D5.17 | pyo3 and SIMD surfaces: not on the base (no directory); absent, so not a finding | task text D5 | R: `ls` |

## D6 Docs

| id | statement | input | check |
|---|---|---|---|
| D6.1 | Each public function has a doc comment that states units, valid range, citation and the f32 rule | task text D6; owner decision D45 | R: `cargo doc` with `#![warn(missing_docs)]`; a read of each doc comment |
| D6.2 | Each public function has at least one doc example that compiles and runs | task text D6 | C: `cargo test --doc` |
| D6.3 | The f32 rule is stated per function: formulas with published f64 coefficients (air, weightings, the band constant G, the gas constants) compute in f64 and round once; general algorithms (levels, room sums, decay, clarity) use the caller's type | owner decision D45 | R: the doc of each function |
| D6.4 | Each citation names the standard or source that the spec names (IEC 61260-1, IEC 61672-1, ISO 3382-1, Schroeder 1965) and does not give a page or clause that was not read | AGENTS.md citation rule; PROVENANCE.md | R: `grep -n 'read:' spec/*.yaml` |
| D6.5 | README.md has a table of all functions of the crate; CHANGELOG.md has 0.1.0 | PLAN.md row RELEASE | R |
| D6.6 | PLAN.md is consistent with the base (D1.6): outdated sentences (for example "Later: band filters") are a doc finding with file and line | PLAN.md vs specs | R |
| D6.7 | docs/c-api.md, docs/wasm.md, docs/go.md name each function, error code and ABI rule of the surface; docs/perl.md is a surface that is not in the done bar (named, not checked) | docs/*.md | R: `grep -c` per function name |
| D6.8 | Docs, comments and code name no machine, no development branch and no absolute path | task text limits | C: `grep -rn '/home/' .` finds nothing in tracked files |

## D7 Tests mean what they say

| id | statement | input | check |
|---|---|---|---|
| D7.1 | Every fixture row in tests/fixtures/ comes from tools/oracle (column `o` from mpmath, `x` from `acoustics` or numpy), never from the crate | PLAN.md C10, routes | C: `python -I tools/check_fixtures.py` (MANIFEST sha256 match); R: generator imports |
| D7.2 | The fixture files hold 35 functions and 1072 (f64) and 1063 (f32) rows as the MANIFEST says | tests/fixtures/MANIFEST | C: `wc -l` and the check script |
| D7.3 | No test tolerance is wider than the bound in the fixture row (`k eps scale`); no test uses an own constant larger than `k` of the row | PLAN.md C9 | R: `grep -rn 'tol\|eps\|1e-' tests/*.rs` against the bound |
| D7.4 | No test is `#[ignore]` without a reason string | task text D7 | R: `grep -rn '#\[ignore' tests/ src/` |
| D7.5 | The textbook forms fail the bounds in the hard cases (`tests/replay_guard.rs`): a test that replaces the method by the textbook form fails | PLAN.md C9 | C: the guard test passes; SVERIF-2 mutates one function and sees a failure |
| D7.6 | The mutation run is at the bar stated by the gate (docs/mutants/) and no survivor is in a function that D2 checks | docs/mutants/ | R |
| D7.7 | Each test proves one of D2 to D4: the test names map to functions; a function with no test file is named | tests/ names only | R: `ls tests/`, `grep -c 'fn '` per file (names, not bodies) |
| D7.8 | The `tests/common/mod.rs` helpers are all used (one test names each) and no `#[allow(dead_code)]` hides an unused helper | PLAN.md C11 | R: `grep -rn 'allow(dead_code)' tests/` |
| D7.9 | Lint tables and `tools/lint/` are not weaker than lint standard v1; the gate passes with `GATE GREEN` as its last line | AGENTS.md; task text | C: the gate command at the top |
| D7.10 | Tests run under 1 minute each; the whole `cargo test` run is under the gate time budget | standing rules | C: `cargo test` timing |
