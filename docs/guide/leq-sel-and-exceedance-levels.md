# Compute Leq, SEL and exceedance levels

Equivalent continuous sound level (Leq), sound exposure level (SEL) and exceedance level (Ln) describe sampled sound pressures or levels in decibels.

## Compute Leq and SEL, then find an exceedance level

```rust
use ricemath_acoustics::{Error, equivalent_level, exposure_level};
use ricemath_acoustics::{exceedance_level, exposure_level_from_leq};
let pressures = [0.02_f64; 8]; // Pa, equally spaced samples
let reference = 0.000_02; // Pa
let leq = equivalent_level(&pressures, reference)?;
let sel = exposure_level(&pressures, 4.0, reference)?;
let from_leq = exposure_level_from_leq(leq, 2.0)?;
assert!((sel - from_leq).abs() < 1e-10);
let mut levels = [60.0_f64, 80.0, 70.0]; // dB, same reference
let l10 = exceedance_level(&mut levels, 10.0)?;
assert!((l10 - 80.0).abs() < 1e-10);
assert!(equivalent_level(&[0.0_f64; 8], reference).is_err());
Ok::<(), Error>(())
```

## Inputs, units and valid ranges

Pressure samples must be finite and nonempty; negative samples are allowed. The reference uses the same unit (for example Pa) and must be finite and positive.
Sample rate (Hz) and duration (s) must be finite and positive. Leq and levels (dB) must be finite; levels must be nonempty. Exceedance percent lies in [0, 100].

## Handle errors

`Error::InvalidInput { name, reason }` identifies the first input outside these ranges.
`Error::NoValue` means all pressure samples are zero or a result is not finite.

## Accuracy of the level functions

The [validation report](../validation-report.json) gives per-function f64 and f32 fixture errors.
Rows use `|result - oracle| <= 16 * eps * scale`; these checks do not guarantee accuracy for every input.

## Pitfalls

- Pass linear pressure samples to Leq and SEL, not decibels. The reference sets the reported level.
- SEL uses a one-second reference duration. `SEL = Leq + 10 log10(duration / 1 s)`.
- `exceedance_level` sorts the caller's slice largest first. Copy it first if order matters.
- Ln uses rank `max(1, ceil(percent * count / 100))`, not interpolated percentiles. L0 is the maximum; L100 is the minimum.
- These batch functions do not apply frequency weighting or Fast/Slow time weighting.

## Related

[Source](../../src/levels.rs) and [specification](../../spec/levels.yaml). [Combine decibel levels](combine-decibel-levels.md): energy mean of levels already in dB. [A, C and Z corrections](a-c-z-frequency-weightings.md): frequency-domain corrections. [Guide index](index.md).
