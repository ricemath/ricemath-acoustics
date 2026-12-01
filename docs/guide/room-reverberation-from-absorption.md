# Estimate room reverberation from absorption

Sabine, Eyring and Millington reverberation times estimate a room's 60 dB decay time in seconds from volume, surface absorption and air attenuation.
Use `absorption_area` and `mean_absorption_coefficient` to combine surfaces before choosing a formula.

## Compare Sabine, Eyring and Millington for the same room

```rust
use ricemath_acoustics::{Error, absorption_area, mean_absorption_coefficient};
use ricemath_acoustics::{eyring_reverberation_time, millington_reverberation_time};
use ricemath_acoustics::{sabine_reverberation_time, speed_of_sound_air};
let areas = [80.0_f64, 120.0]; // m^2
let coefficients = [0.2, 0.2]; // fractions
let volume = 100.0; // m^3
let speed = speed_of_sound_air(293.15)?; // m/s
let attenuation = 0.0; // 1/m, omit air absorption
let area = absorption_area(&areas, &coefficients)?;
let mean = mean_absorption_coefficient(&areas, &coefficients)?;
let sabine = sabine_reverberation_time(volume, area, speed, attenuation)?;
let eyring = eyring_reverberation_time(volume, 200.0, mean, speed, attenuation)?;
let millington =
    millington_reverberation_time(volume, &areas, &coefficients, speed, attenuation)?;
assert!(eyring < sabine);
assert!((eyring - millington).abs() < 1e-10);
assert!(absorption_area(&areas, &[20.0, 20.0]).is_err());
Ok::<(), Error>(())
```

## Inputs, units and valid ranges

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `areas`, `coefficients` | m², fraction | Nonempty, equal lengths; finite areas ≥ 0; coefficients in [0, 1] | `InvalidInput` |
| `volume`, `surface_area`, `speed` | m³, m², m/s | Finite, above 0 | `InvalidInput` |
| `absorption_area`, `attenuation` | m², m⁻¹ | Finite, at least 0 | `InvalidInput` |
| `mean_coefficient` | Fraction | Finite, in [0, 1] | `InvalidInput` |

## Handle errors

`Error::InvalidInput { name, reason }` identifies the first invalid argument.
`Error::NoValue` means zero total surface area for the mean, no absorption for a finite decay time, or a nonfinite result.
Complete absorption gives zero time in Eyring and Millington, rather than an error.

## Accuracy of the room formulas

From the [validation report](../validation-report.json). A value row passes when
`|result - oracle| <= k * eps * scale`. Worst errors below use `eps * scale` units on fixture rows only.
These measure arithmetic against the formulas, not agreement with a measured room.

| Function | Bound k | Worst f64 | Worst f32 |
|---|---|---|---|
| `absorption_area` | 16 | 0.000 | 0.065 |
| `mean_absorption_coefficient` | 16 | 0.274 | 0.098 |
| `sabine_reverberation_time` | 16 | 0.217 | 0.244 |
| `eyring_reverberation_time` | 16 | 0.265 | 0.216 |
| `millington_reverberation_time` | 16 | 0.171 | 0.176 |

## Pitfalls

- Use coefficients as fractions, not percentages. The mean coefficient is weighted by surface area.
- Sabine uses `sum(area * coefficient)`; Eyring uses `-surface_area * ln(1 - mean)`; Millington sums the individual logarithmic areas.
- Eyring and Millington approach Sabine for small coefficients. They need not agree for unequal coefficients.
- Air attenuation is a power attenuation coefficient in m⁻¹, not dB/m. The denominator contains `4 * attenuation * volume`.
- Keep units consistent. A measured impulse response needs a decay fit instead.

## Related

- [Source](../../src/room.rs) and [specification](../../spec/room.yaml).
- [Dry-air sound speed](sound-speed-in-dry-air.md).
- [Schroeder decay and measured reverberation](schroeder-decay-and-reverberation-time.md).
- [Guide index](index.md).
