# Perl binding

## Status

`Math::RiceMath::Acoustics` version 0.1.0 is not on CPAN. The source distribution
is in [`perl/`](../perl/). Nothing is published by the gate.

## Why this route

FFI::Platypus calls the shared [C library](c-api.md), which calls the Rust core.
There is no second implementation of the acoustics formulas. The binding exposes
63 functions with double precision and 63 `_f32` twins. The fixture replay checks
the result bits and structured error details against the Rust core.
FFI::Platypus 2.00 or later is the only runtime dependency; tests use Test2::V0.
The Rust core allocates nothing; the Perl wrapper creates per-call buffers.

## Setup

Use Perl 5.20 or later. Install FFI::Platypus 2.00 or later and Test2::V0 using your
Perl package manager. From the repository root, build the shared C library and run:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-acoustics-capi
perl -I perl/lib perl/examples/example.pl
```

The repository loader searches `target/release/libricemath_acoustics_capi.so`
(`.dylib` on macOS). To select another shared library, set
`RICEMATH_ACOUSTICS_LIB` to its absolute path **before loading** the module:

```sh
RICEMATH_ACOUSTICS_LIB=/absolute/path/libricemath_acoustics_capi.so perl -I perl/lib perl/examples/example.pl
```

To install the Perl files locally, run `perl Makefile.PL`, `make`, and
`make install` from `perl/`, with your usual local installation options.
The distribution does not bundle or build the C library. An installed module
needs `RICEMATH_ACOUSTICS_LIB` pointing to a separately built shared library.
No functions are imported by default; request names with
`use Math::RiceMath::Acoustics qw(db_sum);`.

## API

Arguments below are positional, in Perl order. Every row lists both export names;
they take the same arguments. `_f32` rounds floating inputs and outputs to single
precision; the unsuffixed name uses double precision. Both return Perl numbers.
Array arguments are array references; separate C lengths and output pointers are
supplied internally. `band_edges` returns a hash reference. Scalar functions
return a number; buffer functions return `undef`, except filter constructors,
which return the number of sections written.

Units are SI: temperature K, pressure Pa, speed m/s, frequency and sample rate Hz,
time/duration s, length m, area m², volume m³, surface mass kg/m², density kg/m³,
Young modulus Pa, impedance Pa s/m, attenuation m⁻¹ and angles radians.
Levels and weighting corrections are dB. Pressure samples and their reference
must share units. Impulse amplitudes have arbitrary common units. Ratios,
coefficients, vapour fractions, directivity, band fractions, indices and mode
orders are dimensionless; dose and exceedance are percentages.

`weighting` is A=0, C=1 or Z=2. Decay `range` is EarlyDecay=0, T20=1 or T30=2;
returned decay times extrapolate to 60 dB. `fraction` is the denominator of a
1/b-octave band, with reference 1000 Hz. Only exact band frequencies are returned.

| Functions | Arguments | Result |
|---|---|---|
| `speed_of_sound_air`, `speed_of_sound_air_f32` | `temperature` | Speed (m/s) |
| `air_density`, `air_density_f32` | `temperature, pressure` | Density (kg/m³) |
| `molar_mass_humid_air`, `molar_mass_humid_air_f32` | `vapour_fraction` | Molar mass (kg/mol) |
| `heat_capacity_ratio_humid_air`, `heat_capacity_ratio_humid_air_f32` | `vapour_fraction` | Heat capacity ratio |
| `speed_of_sound_humid_air`, `speed_of_sound_humid_air_f32` | `temperature, vapour_fraction` | Sound speed (m/s) |
| `humid_air_density`, `humid_air_density_f32` | `temperature, pressure, vapour_fraction` | Density (kg/m³) |
| `characteristic_impedance_air`, `characteristic_impedance_air_f32` | `temperature, pressure` | Impedance (Pa s/m) |
| `wavelength`, `wavelength_f32` | `speed, frequency` | Wavelength (m) |
| `exact_centre_frequency`, `exact_centre_frequency_f32` | `fraction, index` | Centre (Hz) |
| `band_edges`, `band_edges_f32` | `fraction, index` | Hash reference: `lower`, `centre`, `upper` (Hz) |
| `band_index`, `band_index_f32` | `fraction, frequency` | Index (1) |
| `band_filter`, `band_filter_f32` | `fraction, index, order, sample_rate, sos` | Section count; writes `sos` |
| `clarity`, `clarity_f32` | `impulse, sample_rate, early_time` | Clarity (dB) |
| `definition`, `definition_f32` | `impulse, sample_rate, early_time` | Early energy fraction (1) |
| `centre_time`, `centre_time_f32` | `impulse, sample_rate` | Centre time (s) |
| `db_from_power_ratio`, `db_from_power_ratio_f32` | `ratio` | Level (dB) |
| `db_from_amplitude_ratio`, `db_from_amplitude_ratio_f32` | `ratio` | Level (dB) |
| `power_ratio_from_db`, `power_ratio_from_db_f32` | `level` | Power ratio (1) |
| `amplitude_ratio_from_db`, `amplitude_ratio_from_db_f32` | `level` | Amplitude ratio (1) |
| `db_sum`, `db_sum_f32` | `levels` | Energy sum (dB) |
| `db_mean`, `db_mean_f32` | `levels` | Energy mean (dB) |
| `db_difference`, `db_difference_f32` | `total, background` | Source level (dB) |
| `schroeder_decay`, `schroeder_decay_f32` | `impulse, out` | `undef`; writes decay (dB) to `out` |
| `decay_time`, `decay_time_f32` | `impulse, sample_rate, range, scratch` | Time (s) |
| `decay_time_between`, `decay_time_between_f32` | `impulse, sample_rate, start_db, end_db, scratch` | Time (s) |
| `equivalent_level`, `equivalent_level_f32` | `pressures, reference` | Leq (dB re reference) |
| `exposure_level`, `exposure_level_f32` | `pressures, sample_rate, reference` | SEL (dB re reference² × 1 s) |
| `exposure_level_from_leq`, `exposure_level_from_leq_f32` | `leq, duration` | SEL (dB re reference² × 1 s) |
| `exceedance_level`, `exceedance_level_f32` | `levels, percent` | Ln (dB) |
| `exponential_mean_squares`, `exponential_mean_squares_f32` | `pressures, sample_rate, time_constant, out` | `undef`; writes mean-square pressures to `out` |
| `max_time_weighted_level`, `max_time_weighted_level_f32` | `pressures, sample_rate, time_constant, reference` | Maximum time-weighted level (dB re reference) |
| `peak_level`, `peak_level_f32` | `pressures, reference` | Peak level (dB re reference) |
| `daily_exposure_level`, `daily_exposure_level_f32` | `levels, durations, reference_duration` | Daily exposure level (dB) |
| `noise_dose`, `noise_dose_f32` | `levels, durations, criterion_level, criterion_duration, exchange_rate, threshold` | Dose (%) |
| `allowed_duration`, `allowed_duration_f32` | `level, criterion_level, criterion_duration, exchange_rate` | Duration (s) |
| `dose_to_twa`, `dose_to_twa_f32` | `dose, criterion_level, exchange_rate` | Time-weighted average (dB) |
| `mass_law_normal`, `mass_law_normal_f32` | `surface_mass, frequency, impedance` | Loss (dB) |
| `mass_law_diffuse`, `mass_law_diffuse_f32` | `surface_mass, frequency, impedance, limit_angle` | Loss (dB) |
| `critical_frequency`, `critical_frequency_f32` | `speed, thickness, young_modulus, density, poisson_ratio` | Frequency (Hz) |
| `absorption_area`, `absorption_area_f32` | `areas, coefficients` | Area (m²) |
| `mean_absorption_coefficient`, `mean_absorption_coefficient_f32` | `areas, coefficients` | Mean coefficient (1) |
| `sabine_reverberation_time`, `sabine_reverberation_time_f32` | `volume, absorption_area, speed, attenuation` | Time (s) |
| `eyring_reverberation_time`, `eyring_reverberation_time_f32` | `volume, surface_area, mean_coefficient, speed, attenuation` | Time (s) |
| `sabine_absorption_area`, `sabine_absorption_area_f32` | `volume, reverberation_time, speed, attenuation` | Absorption area (m²) |
| `eyring_mean_coefficient`, `eyring_mean_coefficient_f32` | `volume, surface_area, reverberation_time, speed, attenuation` | Mean absorption coefficient |
| `millington_reverberation_time`, `millington_reverberation_time_f32` | `volume, areas, coefficients, speed, attenuation` | Time (s) |
| `room_constant`, `room_constant_f32` | `absorption_area, mean_coefficient` | Room constant (m²) |
| `critical_distance`, `critical_distance_f32` | `directivity, room_constant` | Distance (m) |
| `direct_reverberant_level`, `direct_reverberant_level_f32` | `power_level, directivity, distance, room_constant` | Level (dB) |
| `schroeder_frequency`, `schroeder_frequency_f32` | `reverberation_time, volume, speed` | Frequency (Hz) |
| `rectangular_mode_frequency`, `rectangular_mode_frequency_f32` | `lengths, orders, speed` | Frequency (Hz) |
| `mode_count`, `mode_count_f32` | `volume, area, edge_length, frequency, speed` | Mode count |
| `modal_density`, `modal_density_f32` | `volume, area, edge_length, frequency, speed` | Modes per Hz |
| `mean_free_path`, `mean_free_path_f32` | `volume, area` | Path length (m) |
| `fitzroy_reverberation_time`, `fitzroy_reverberation_time_f32` | `volume, areas, coefficients, speed` | Reverberation time (s) |
| `a_weighting`, `a_weighting_f32` | `frequency` | Correction (dB) |
| `c_weighting`, `c_weighting_f32` | `frequency` | Correction (dB) |
| `frequency_weighting`, `frequency_weighting_f32` | `weighting, frequency` | Correction (dB) |
| `weighting_filter`, `weighting_filter_f32` | `weighting, sample_rate, sos` | Section count; writes `sos` |
| `sos_response_db`, `sos_response_db_f32` | `sos, frequency, sample_rate` | Response (dB) |
| `sos_filter`, `sos_filter_f32` | `sos, state, input, out` | `undef`; writes `out` and updates `state` |
| `weighted_band_levels`, `weighted_band_levels_f32` | `weighting, fraction, first_index, band_levels, out` | `undef`; writes weighted levels (dB) to `out` |
| `weighted_total_level`, `weighted_total_level_f32` | `weighting, fraction, first_index, band_levels` | Total weighted level (dB) |

`areas`, `coefficients`, `pressures`, `levels`, `durations`, `impulse`, `input`,
`band_levels`, `out` and `scratch` are flat array references. `lengths` and
`orders` each hold three values, one per rectangular-room axis. `orders` are
nonnegative integers. `sos` holds six-element rows `[b0, b1, b2, a0, a1, a2]`;
`state` holds two-element rows, one per section. Preallocate output buffers:
`out` and decay `scratch` need at least as many entries as the input samples;
weighted-band `out` needs at least as many entries as `band_levels`.
`band_filter` needs `order` rows in `sos`; `weighting_filter` needs three for A,
two for C and zero for Z (an empty array reference is sufficient). Initialize `state` with zeros for a new stream.

Mutable arrays (`out`, `scratch`, `sos`, `state`, and `exceedance_level`'s
`levels`) are copied back into the caller's array reference. Exceedance sorts
levels largest first; scratch may change on error. Do not assume mutable data
is preserved after an exception. Impulse responses start at the direct sound;
remove any earlier samples before calling. Input rules and formulas are in
[the specifications](../spec/); the [C guide](c-api.md) describes buffer and
error conventions. `threshold` in `noise_dose` is a dB level, not an optional
Perl value. `criterion_duration` and `reference_duration` use seconds.

## Errors

A nonzero C status throws a subclass of `Math::RiceMath::Acoustics::Error`:
`InvalidInput`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`.
Catch with `eval`, save `$@` immediately, and use `->isa` to select the class,
as in the example. The object stringifies to a message with kind, field and
reason. Missing shared libraries throw `LibraryNotFound` on a function call;
its message names the environment override and repository fallback path.
Perl argument-count, array-reference and row-width errors are plain exceptions,
so check `ref` before using an error object's methods.

C error objects provide `status`, `kind`, `kind_name`, `field`, `reason` and
`position`. The position is a zero-based **C** parameter index, including length
and output parameters, and can be `undef` when no parameter applies.
Optional numeric accessors `expected`, `found`, `index`, `expected_value` and
`found_value` return `undef` when absent. LibraryNotFound only supplies a message.
Errors are per-call objects; the library stores no global error state.

## Lint and tests

Run `nice -n 10 tools/gate.sh` from the repository root. It must finish with
`GATE GREEN`. Its Perl steps are:

- `perl -Iperl/lib -c` on modules, tests, scripts and Makefile.PL, plus
  `podchecker -warnings -warnings` on modules (POD warnings fail).
- `perlcritic --profile perl/.perlcriticrc` at severity 3 and an independent
  check of exception syntax. An exception uses
  `## no critic (Policy::Name) -- reason` on the smallest necessary scope.
- `perltidy --profile=perl/.perltidyrc -st` compared with each original file.
- Build the C library, generate native Rust fixture results, and run
  `prove -I perl/lib -r perl/t` with library and results paths in the environment.

The gate reports skips for unavailable optional Perl tooling or test dependencies.
It includes `$HOME/perl5/lib/perl5` in `PERL5LIB` and `$HOME/perl5/bin` in `PATH`.
To run the Perl tests directly after building the shared library:

```sh
mkdir -p target/perl
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-acoustics-wasm --example fixture_results > target/perl/fixture_results.tsv
prove -I perl/lib -r perl/t
```

`RICEMATH_ACOUSTICS_RESULTS` can override the default native results path.
`t/20-docs.t` runs the example, compares each output line with this document,
checks that its Perl block equals the script, and checks every exported name.
`t/21-dist.t` copies `perl/` into an automatically cleaned temporary directory
outside the checkout, checks manifest completeness, then runs `perl Makefile.PL`,
`make distcheck` and `make dist`. It skips with a reason when make is unavailable.
No distribution artifact is written into the checkout. Tests use the source
checkout's documentation, Cargo version and fixtures; `make dist` checks packaging
without running that checkout test suite from the archive. No upload occurs.

## Example

Run [`perl/examples/example.pl`](../perl/examples/example.pl) from the repository
root with `perl -I perl/lib perl/examples/example.pl`:

```perl
package main;
use 5.020;
use strict;
use warnings;
use Carp                      qw(croak);
use Math::RiceMath::Acoustics qw(
    db_sum speed_of_sound_air band_edges a_weighting absorption_area
    db_from_power_ratio
);

printf "Combined level: %.3f dB\n", db_sum( [ 60, 60 ] );
printf "Dry-air speed: %.3f m/s\n", speed_of_sound_air(293.15);
my $band = band_edges( 3, 0 );
printf "Third-octave band: %.3f / %.3f / %.3f Hz\n", @{$band}{qw(lower centre upper)};
printf "A weighting at 1000 Hz: %.6f dB\n",          a_weighting(1000);
printf "Absorption area: %.3f m2\n",                 absorption_area( [ 10, 20 ], [ 0.2, 0.5 ] );

my $error;
{
    local $@ = q{};
    eval { db_from_power_ratio(-1); 1 } or $error = $@;
}
if ( ref $error && $error->isa('Math::RiceMath::Acoustics::Error::InvalidInput') ) {
    printf "Caught error: %s (%s)\n", $error->kind_name, $error->field;
}
else {
    croak $error // 'Expected InvalidInput';
}

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
Combined level: 63.010 dB
Dry-air speed: 343.236 m/s
Third-octave band: 891.251 / 1000.000 / 1122.018 Hz
A weighting at 1000 Hz: 0.000344 dB
Absorption area: 12.000 m2
Caught error: invalid_input (ratio)
```
