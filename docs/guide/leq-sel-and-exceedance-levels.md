# Compute Leq, SEL and exceedance levels

Equivalent continuous sound level (Leq), sound exposure level (SEL) and exceedance level (Ln) describe sampled sound pressures or levels in decibels.
Use `equivalent_level` for average energy, `exposure_level` for total exposure and `exceedance_level` for nearest-rank statistics.

## Compute Leq and SEL, then find an exceedance level

```rust
use ricemath_acoustics::{Error, equivalent_level, exposure_level};
use ricemath_acoustics::{exceedance_level, exposure_level_from_leq};
let pressures = [0.02_f64; 8]; // Pa, equally spaced samples
let reference = 0.000_02; // Pa
let sample_rate = 4.0; // Hz; this example spans 2 seconds
let leq = equivalent_level(&pressures, reference)?;
let sel = exposure_level(&pressures, sample_rate, reference)?;
let from_leq = exposure_level_from_leq(leq, 2.0)?;
assert!((sel - from_leq).abs() < 1e-10);
let mut levels = [60.0_f64, 80.0, 70.0]; // dB, same reference
let l10 = exceedance_level(&mut levels, 10.0)?;
assert!((l10 - 80.0).abs() < 1e-10);
assert!(equivalent_level(&[0.0_f64; 8], reference).is_err());
Ok::<(), Error>(())
```

## Inputs, units and valid ranges

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `pressures` | Pa, or reference pressure unit | Nonempty, finite; negative samples allowed | `InvalidInput` |
| `reference` | Same as pressures | Finite, above 0 | `InvalidInput` |
| `sample_rate`, `duration` | Hz, s | Finite, above 0 | `InvalidInput` |
| `leq`, `levels` | dB, same reference | Finite; levels nonempty | `InvalidInput` |
| `percent` | % | Finite, in [0, 100] | `InvalidInput` |

## Handle errors

`Error::InvalidInput { name, reason }` identifies the first invalid argument.
`Error::NoValue` means all pressure samples are zero or a result is not finite.

## Accuracy of the level functions

From the [validation report](../validation-report.json). A value row passes when
`|result - oracle| <= k * eps * scale`. Worst errors below use `eps * scale` units on fixture rows only.

| Function | Bound k | Worst f64 | Worst f32 |
|---|---|---|---|
| `equivalent_level` | 16 | 0.343 | 0.492 |
| `exposure_level` | 16 | 0.448 | 0.911 |
| `exposure_level_from_leq` | 16 | 0.000 | 0.060 |
| `exceedance_level` | 16 | 0.000 | 0.000 |

## Pitfalls

- Pass linear pressure samples to Leq and SEL, not decibels. The reference sets the reported level.
- SEL uses a one-second reference duration. `SEL = Leq + 10 log10(duration / 1 s)`.
- `exceedance_level` sorts the caller's slice largest first. Copy it first if order matters.
- Ln uses rank `max(1, ceil(percent * count / 100))`, not interpolated percentiles. L0 is the maximum; L100 is the minimum.
- These batch functions do not apply frequency weighting or Fast/Slow time weighting.

## Related

- [Source](../../src/levels.rs) and [specification](../../spec/levels.yaml).
- [Combine decibel levels](combine-decibel-levels.md): energy mean of levels already in dB.
- [A, C and Z corrections](a-c-z-frequency-weightings.md): frequency-domain corrections.
- [Guide index](index.md).
