# Estimate partition transmission loss and critical frequency

Mass-law transmission loss (dB) estimates sound insulation of a single limp wall; critical or coincidence frequency (Hz) describes a thin plate's bending-wave relation.
Use `mass_law_normal`, `mass_law_diffuse` and `critical_frequency` for these separate quantities.

## Compare normal and diffuse incidence for a partition

```rust
use ricemath_acoustics::{Error, characteristic_impedance_air, critical_frequency};
use ricemath_acoustics::{mass_law_diffuse, mass_law_normal, speed_of_sound_air};
let speed = speed_of_sound_air(293.15)?; // m/s
let impedance = characteristic_impedance_air(293.15, 101_325.0)?; // rayl
let surface_mass = 10.0_f64; // kg/m^2
let normal = mass_law_normal(surface_mass, 1000.0, impedance)?; // dB
let diffuse = mass_law_diffuse(
    surface_mass,
    1000.0,
    impedance,
    core::f64::consts::FRAC_PI_2,
)?;
let coincidence = critical_frequency(speed, 0.01, 2.0e11, 7800.0, 0.3)?;
// thickness in m, Young's modulus in Pa, density in kg/m^3, Poisson ratio
assert!(diffuse < normal);
assert!(coincidence > 0.0);
assert!(mass_law_diffuse(surface_mass, 1000.0, impedance, 0.0).is_err());
Ok::<(), Error>(())
```

The example inputs illustrate the API; they do not specify a tested construction material.

## Inputs, units and valid ranges

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `surface_mass`, `frequency`, `impedance` | kg/m², Hz, rayl | Finite, above 0 | `InvalidInput` |
| `limit_angle` | rad | Finite, in (0, π/2] | `InvalidInput` |
| `speed`, `thickness`, `young_modulus`, `density` | m/s, m, Pa, kg/m³ | Finite, above 0 | `InvalidInput` |
| `poisson_ratio` | Dimensionless | Finite, in [0, 1) | `InvalidInput` |

## Handle errors

`Error::InvalidInput { name, reason }` identifies the first invalid argument.
`Error::NoValue` means a required intermediate or the result is not finite in the selected float type.

## Accuracy of the partition functions

From the [validation report](../validation-report.json). A value row passes when
`|result - oracle| <= k * eps * scale`. Worst errors below use `eps * scale` units on fixture rows only.
The diffuse law uses independent mpmath route S in place of a package comparison.
These are formula checks, not measured transmission-loss errors for a real wall.

| Function | Bound k | Worst f64 | Worst f32 |
|---|---|---|---|
| `mass_law_normal` | 16 | 0.503 | 0.301 |
| `mass_law_diffuse` | 16 | 0.753 | 0.443 |
| `critical_frequency` | 16 | 0.153 | 0.140 |

## Pitfalls

- Surface mass is mass per area, not the total wall mass. Fluid impedance is not density alone.
- The diffuse law averages transmission over angles up to the limit angle; pass radians, not degrees.
- The mass-law formulas omit plate coincidence. `critical_frequency` estimates its frequency; it does not correct the loss curve.
- This is a single-partition model. STC, Rw contours, double walls and orthotropic plates are outside the release scope in PLAN.md.

## Related

- [Source](../../src/partition.rs) and [specification](../../spec/partition.yaml).
- [Dry-air speed and impedance](sound-speed-in-dry-air.md).
- [Release scope](../../PLAN.md).
- [Guide index](index.md).
