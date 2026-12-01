# ricemath-acoustics

Acoustics in Rust for `f32` and `f64`: decibel arithmetic (levels from ratios and back, energy sum, mean
and difference); fractional-octave bands with the base-10 octave ratio (exact mid-band frequencies, band
edges, the band of a frequency); the A, C and Z frequency weightings; the equivalent continuous level, the
sound exposure level and the exceedance level; the reverberation time by Sabine, Eyring and Millington;
the Schroeder decay curve with EDT, T20 and T30, and the clarity, definition and centre time of an impulse
response; the speed of sound, density and impedance of air; the mass law and the critical frequency of a
partition. `no_std`, no allocation, no unsafe code, results bit-identical on every platform (all
transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API, the decibel and air functions, the oracle fixtures of every
planned function and the gate. The SkyBuild factory writes the other functions row by row (`PLAN.md`).
Nothing is on crates.io; the crate has `publish = false`.

Every function is checked against an mpmath oracle at 60 digits (two independent calculations that must
agree), against the Python package acoustics or numpy in float64, and by properties. Each tolerance is
measured for the stated method and is tight enough that the textbook forms fail where they overflow or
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

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
