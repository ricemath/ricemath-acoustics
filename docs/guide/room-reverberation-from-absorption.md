# Estimate room reverberation from absorption

Sabine, Eyring and Millington reverberation times estimate a room's 60 dB decay time in seconds from 100.0, surface absorption and air attenuation.

## Compare Sabine, Eyring and Millington for the same room

```rust
use ricemath_acoustics::{Error, absorption_area, mean_absorption_coefficient};
use ricemath_acoustics::{eyring_reverberation_time, millington_reverberation_time};
use ricemath_acoustics::{sabine_reverberation_time, speed_of_sound_air};
let areas = [80.0_f64, 120.0]; // m^2
let coefficients = [0.2, 0.2]; // fractions
let speed = speed_of_sound_air(293.15)?; // m/s
let area = absorption_area(&areas, &coefficients)?;
let mean = mean_absorption_coefficient(&areas, &coefficients)?;
let sabine = sabine_reverberation_time(100.0, area, speed, 0.0)?;
let eyring = eyring_reverberation_time(100.0, 200.0, mean, speed, 0.0)?;
let millington = millington_reverberation_time(100.0, &areas, &coefficients, speed, 0.0)?;
assert!(eyring < sabine);
assert!((eyring - millington).abs() < 1e-10);
assert!(absorption_area(&areas, &[20.0, 20.0]).is_err());
Ok::<(), Error>(())
```

The room volume is 100 m³; attenuation is 0 m⁻¹.

## Inputs, units and valid ranges

Areas (m²) and coefficients (fractions) must be finite, nonempty and equally sized. Areas are nonnegative; coefficients and the mean lie in [0, 1].
Volume (m³), surface area (m²) and sound speed (m/s) must be finite and positive. Absorption area (m²) and attenuation (m⁻¹) must be finite and nonnegative.

## Handle errors

`Error::InvalidInput { name, reason }` identifies the first input outside these ranges.
`Error::NoValue` means zero total surface area for the mean, no absorption for a finite decay time, or a nonfinite result.
Complete absorption gives zero time in Eyring and Millington, rather than an error.

## Accuracy of the room formulas

The [validation report](../validation-report.json) gives per-function f64 and f32 fixture errors.
Rows use `|result - oracle| <= 16 * eps * scale`; these checks do not guarantee accuracy for every input.
These are formula checks, not errors against measurements.

## Pitfalls

- Use coefficients as fractions, not percentages. The mean coefficient is weighted by surface area.
- Sabine uses `sum(area * coefficient)`; Eyring uses `-surface_area * ln(1 - mean)`; Millington sums the individual logarithmic areas.
- Eyring and Millington approach Sabine for small coefficients. They need not agree for unequal coefficients.
- Air attenuation is a power attenuation coefficient in m⁻¹, not dB/m. The denominator contains `4 * attenuation * volume`.
- Keep units consistent. A measured impulse response needs a decay fit instead.

## Related

[Source](../../src/room.rs) and [specification](../../spec/room.yaml). [Dry-air sound speed](sound-speed-in-dry-air.md). [Schroeder decay and measured reverberation](schroeder-decay-and-reverberation-time.md). [Guide index](index.md).
