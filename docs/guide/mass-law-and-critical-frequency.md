# Estimate partition transmission loss and critical frequency

Mass-law transmission loss (dB) estimates sound insulation of a single limp wall; critical or coincidence frequency (Hz) describes a thin plate's bending-wave relation.

## Compare normal and diffuse incidence for a partition

```rust
use ricemath_acoustics::{Error, characteristic_impedance_air, critical_frequency};
use ricemath_acoustics::{mass_law_diffuse, mass_law_normal, speed_of_sound_air};
let speed = speed_of_sound_air(293.15)?; // m/s
let impedance = characteristic_impedance_air(293.15, 101_325.0)?; // rayl
let surface_mass = 10.0_f64; // kg/m^2
let normal = mass_law_normal(surface_mass, 1000.0, impedance)?; // dB
let angle = core::f64::consts::FRAC_PI_2; // rad
let diffuse = mass_law_diffuse(surface_mass, 1000.0, impedance, angle)?;
let coincidence = critical_frequency(speed, 0.01, 2.0e11, 7800.0, 0.3)?;
// thickness in m, Young's modulus in Pa, density in kg/m^3, Poisson ratio
assert!(diffuse < normal);
assert!(coincidence > 0.0);
assert!(mass_law_diffuse(surface_mass, 1000.0, impedance, 0.0).is_err());
Ok::<(), Error>(())
```

The example inputs illustrate the API; they do not specify a tested construction material.

## Inputs, units and valid ranges

Surface mass (kg/m²), frequency (Hz), impedance (rayl), sound speed (m/s), thickness (m), Young modulus (Pa) and density (kg/m³) must be finite and positive.
The limit angle (rad) must be finite and in (0, π/2]; Poisson ratio must be finite and in [0, 1).

## Handle errors

`Error::InvalidInput { name, reason }` identifies the first input outside these ranges.
`Error::NoValue` means a required intermediate or the result is not finite in the selected float type.

## Accuracy of the partition functions

The [validation report](../validation-report.json) gives per-function f64 and f32 fixture errors.
Rows use `|result - oracle| <= 16 * eps * scale`; these checks do not guarantee accuracy for every input.
These are formula checks, not errors against measurements.

## Pitfalls

- Surface mass is mass per area, not the total wall mass. Fluid impedance is not density alone.
- The diffuse law averages transmission over angles up to the limit angle; pass radians, not degrees.
- The mass-law formulas omit plate coincidence. `critical_frequency` estimates its frequency; it does not correct the loss curve.
- This is a single-partition model. STC, Rw contours, double walls and orthotropic plates are outside the release scope in PLAN.md.

## Related

[Source](../../src/partition.rs) and [specification](../../spec/partition.yaml). [Dry-air speed and impedance](sound-speed-in-dry-air.md). [Release scope](../../PLAN.md). [Guide index](index.md).
