# ricemath-acoustics

Acoustics in Rust for `f32` and `f64`: decibel arithmetic (levels from ratios and back, energy sum, mean
and difference); fractional-octave bands with the base-10 octave ratio (exact mid-band frequencies, band
edges, the band of a frequency); the A, C and Z frequency weightings; the equivalent continuous level, the
sound exposure level and the exceedance level; the reverberation time by Sabine, Eyring and Millington;
the Schroeder decay curve with EDT, T20 and T30, and the clarity, definition and centre time of an impulse
response; the speed of sound, density and impedance of air; the mass law and the critical frequency of a
partition. `no_std`, no allocation, no unsafe code, results bit-identical on every platform (all
transcendental math through `libm`).

## Status: 0.1.0 ready for the owner's publish

All 35 functions are implemented and re-exported at the crate root. Nothing is published;
`publish = false` remains set. See the [release checklist](docs/release-checklist-0.1.md).

Every function is checked against an mpmath oracle at 60 digits (two independent calculations that must
agree), against the Python package acoustics or numpy in float64 where available, and by properties.
Decay, clarity and diffuse mass law use the independent mpmath route S in place of a package route.
Each tolerance is measured for the stated method and is tight enough that the textbook forms fail where they overflow or
cancel (levels of thousands of decibels, a mean near 0 dB, a small absorption coefficient, a small
mass-law parameter).

```rust
use ricemath_acoustics::{db_difference, db_sum};

let total = db_sum(&[90.0_f64, 90.0]).unwrap(); // 93.0103 dB
let source = db_difference(total, 90.0).unwrap(); // 90.0 dB
```

Units: levels are in decibels; the decibel functions take ratios to a reference that the caller chooses
(for example 20 micropascal). The air functions use SI units (kelvin, pascal). The other functions accept
any consistent set of units, as each module doc says.

## Functions

Measured values below come from [validation-report.json](docs/validation-report.json).
Each numeric cell is `worst_error / bound_k`, in units of `eps × scale`, not absolute error or ULPs.
The row passes when `|result − oracle| ≤ k × eps × scale`; eps is 2^-52 for f64 and 2^-23 for f32.
The report rounds to three decimals: `0.000` need not mean exact agreement. `bound_k` is the
largest k among a function's fixture rows; each row is checked against its own bound.
The fixture header defines scale. Measurements cover the fixtures, not every input in the domain.

Range links give the full specification, including error behavior. Inputs must be finite.
All-zero pressure or impulse arrays give `NoValue`; clarity also needs nonzero early and late energy.
Decay-time fits must reach the end level, include at least two points and have a negative slope.
Room times give `NoValue` for no absorption; Eyring and Millington give zero for coefficient 1.
Band-index fixtures omit frequencies within 1024 eps of an edge.

| Function | What it gives | Stated range (spec) | f64 error / bound | f32 error / bound |
|---|---|---|---|---|
| `speed_of_sound_air` | Dry-air sound speed (m/s) | [Finite temperature > 0 K](spec/air.yaml) | 0.000 / 16.000 | 0.296 / 16.000 |
| `air_density` | Dry-air density (kg/m³) | [Finite temperature > 0 K, pressure > 0 Pa](spec/air.yaml) | 0.321 / 16.000 | 0.134 / 16.000 |
| `characteristic_impedance_air` | Dry-air impedance (rayl) | [Finite temperature > 0 K, pressure > 0 Pa](spec/air.yaml) | 0.362 / 16.000 | 0.250 / 16.000 |
| `wavelength` | Wavelength | [Finite speed, frequency > 0](spec/air.yaml) | 0.000 / 16.000 | 0.140 / 16.000 |
| `exact_centre_frequency` | Exact band centre (Hz) | [Fraction ≥ 1, i32 index; normal finite result](spec/bands.yaml) | 2.494 / 16.000 | 3.742 / 16.000 |
| `band_edges` | Lower, centre, upper band frequencies | [Fraction ≥ 1, i32 index; normal finite results](spec/bands.yaml) | 14.563 / 64.000 | 33.236 / 256.000 |
| `band_index` | Index of band containing frequency | [Fraction ≥ 1; finite frequency > 0; i32 result](spec/bands.yaml) | 0.000 / 16.000 | 0.000 / 16.000 |
| `clarity` | Early/late energy ratio C50 or C80 (dB) | [Nonempty finite impulse; finite sample rate, early time > 0](spec/clarity.yaml) | 0.405 / 16.000 | 0.342 / 16.000 |
| `definition` | Early-energy fraction D50 | [Nonempty finite impulse; finite sample rate, early time > 0](spec/clarity.yaml) | 0.986 / 16.000 | 0.476 / 16.000 |
| `centre_time` | Energy-weighted centre time | [Nonempty finite impulse; finite sample rate > 0](spec/clarity.yaml) | 0.512 / 16.000 | 0.745 / 16.000 |
| `db_from_power_ratio` | Power ratio to dB | [Finite ratio > 0](spec/db.yaml) | 0.000 / 16.000 | 0.719 / 16.000 |
| `db_from_amplitude_ratio` | Amplitude ratio to dB | [Finite ratio > 0](spec/db.yaml) | 0.000 / 16.000 | 0.719 / 16.000 |
| `power_ratio_from_db` | dB to power ratio | [Finite level; result must fit type](spec/db.yaml) | 0.590 / 16.000 | 0.280 / 16.000 |
| `amplitude_ratio_from_db` | dB to amplitude ratio | [Finite level; result must fit type](spec/db.yaml) | 0.526 / 16.000 | 0.493 / 16.000 |
| `db_sum` | Energy sum of levels | [Nonempty finite levels](spec/db.yaml) | 0.208 / 16.000 | 0.565 / 16.000 |
| `db_mean` | Energy mean of levels | [Nonempty finite levels](spec/db.yaml) | 0.080 / 16.000 | 0.356 / 16.000 |
| `db_difference` | Source level without background | [Finite total > finite background](spec/db.yaml) | 0.000 / 16.000 | 0.139 / 16.000 |
| `schroeder_decay` | Schroeder energy decay curve (dB) | [Nonempty finite impulse; output at least as long](spec/decay.yaml) | 0.722 / 16.000 | 0.420 / 16.000 |
| `decay_time` | EDT, T20 or T30 from decay slope | [Nonempty finite impulse; sample rate > 0; scratch at least as long](spec/decay.yaml) | 0.682 / 16.000 | 1.025 / 16.000 |
| `decay_time_between` | Decay time over chosen dB range | [As decay_time; end < start ≤ 0 dB](spec/decay.yaml) | 0.757 / 16.000 | 0.886 / 16.000 |
| `equivalent_level` | Equivalent continuous level Leq | [Nonempty finite pressures; finite reference > 0](spec/levels.yaml) | 0.343 / 16.000 | 0.492 / 16.000 |
| `exposure_level` | Sound exposure level SEL | [Nonempty finite pressures; finite sample rate, reference > 0](spec/levels.yaml) | 0.448 / 16.000 | 0.911 / 16.000 |
| `exposure_level_from_leq` | SEL from Leq and duration | [Finite Leq; finite duration > 0](spec/levels.yaml) | 0.000 / 16.000 | 0.060 / 16.000 |
| `exceedance_level` | Nearest-rank exceedance level Ln | [Nonempty finite levels; finite percent in \[0, 100\]](spec/levels.yaml) | 0.000 / 16.000 | 0.000 / 16.000 |
| `mass_law_normal` | Normal-incidence transmission loss (dB) | [Finite surface mass, frequency, impedance > 0](spec/partition.yaml) | 0.503 / 16.000 | 0.301 / 16.000 |
| `mass_law_diffuse` | Diffuse-field transmission loss (dB) | [As mass_law_normal; limit angle in (0, π/2\]](spec/partition.yaml) | 0.753 / 16.000 | 0.443 / 16.000 |
| `critical_frequency` | Plate critical frequency | [Finite speed, thickness, Young modulus, density > 0; Poisson ratio in \[0, 1)](spec/partition.yaml) | 0.153 / 16.000 | 0.140 / 16.000 |
| `absorption_area` | Equivalent absorption area | [Areas ≥ 0; matching coefficients in \[0, 1\]](spec/room.yaml) | 0.000 / 16.000 | 0.065 / 16.000 |
| `mean_absorption_coefficient` | Area-weighted absorption coefficient | [Areas ≥ 0 with positive sum; matching coefficients in \[0, 1\]](spec/room.yaml) | 0.274 / 16.000 | 0.098 / 16.000 |
| `sabine_reverberation_time` | Sabine reverberation time | [Volume, speed > 0; absorption area, attenuation ≥ 0](spec/room.yaml) | 0.217 / 16.000 | 0.244 / 16.000 |
| `eyring_reverberation_time` | Eyring reverberation time | [Volume, surface area, speed > 0; coefficient in \[0, 1\]; attenuation ≥ 0](spec/room.yaml) | 0.265 / 16.000 | 0.216 / 16.000 |
| `millington_reverberation_time` | Millington reverberation time | [Volume, speed > 0; areas ≥ 0; matching coefficients in \[0, 1\]; attenuation ≥ 0](spec/room.yaml) | 0.171 / 16.000 | 0.176 / 16.000 |
| `a_weighting` | A weighting (dB) | [Finite frequency > 0; fixtures 1e-30–1e30 Hz](spec/weighting.yaml) | 0.848 / 16.000 | 0.585 / 16.000 |
| `c_weighting` | C weighting (dB) | [Finite frequency > 0; fixtures 1e-30–1e30 Hz](spec/weighting.yaml) | 0.948 / 16.000 | 0.613 / 16.000 |
| `frequency_weighting` | A, C or Z weighting (dB) | [Finite frequency > 0; fixtures 1e-30–1e30 Hz](spec/weighting.yaml) | 0.744 / 16.000 | 0.613 / 16.000 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
