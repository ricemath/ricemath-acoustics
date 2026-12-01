# Compute sound speed, density and wavelength in dry air

The speed of sound in dry air (m/s) follows from temperature (K) by the ideal-gas relation `c = sqrt(gamma R T / M)`.
This page also computes air density (kg/m³), characteristic acoustic impedance (rayl = Pa s/m) and wavelength (m).

## Compute air properties and wavelength from Celsius temperature

```rust
use ricemath_acoustics::{Error, air_density, characteristic_impedance_air};
use ricemath_acoustics::{speed_of_sound_air, wavelength};
let temperature = 20.0_f64 + 273.15; // K
let pressure = 101_325.0; // Pa, absolute
let speed = speed_of_sound_air(temperature)?; // m/s
let density = air_density(temperature, pressure)?; // kg/m^3
let impedance = characteristic_impedance_air(temperature, pressure)?; // rayl
let lambda = wavelength(speed, 1000.0)?; // m, at 1000 Hz
println!("c {speed:.1} m/s, rho {density:.3} kg/m^3");
println!("Z {impedance:.1} rayl, wavelength {lambda:.4} m");
assert!((impedance - density * speed).abs() < 1e-9);
assert!(speed_of_sound_air(0.0_f64).is_err());
Ok::<(), Error>(())
```

Prints:

```text
c 343.2 m/s, rho 1.204 kg/m^3
Z 413.3 rayl, wavelength 0.3432 m
```

## Inputs, units and valid ranges

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `temperature` | K | Finite, above 0 | `InvalidInput` |
| `pressure` | Pa (absolute) | Finite, above 0 | `InvalidInput` |
| `speed` (`wavelength`) | m/s | Finite, above 0 | `InvalidInput` |
| `frequency` (`wavelength`) | Hz | Finite, above 0 | `InvalidInput` |

## Handle errors

`Error::InvalidInput { name, reason }` names the first bad argument, in signature order.
`Error::NoValue { reason }` means the result is not finite, for example after overflow.

## Accuracy of the air functions

From the [validation report](../validation-report.json). A value row passes when
`|result - oracle| <= k * eps * scale`. The worst errors are in `eps * scale` units, on the fixture rows only.
This is the accuracy of the arithmetic, not of the dry ideal-gas model against real air.

| Function | Bound k | Worst f64 | Worst f32 |
|---|---|---|---|
| `speed_of_sound_air` | 16 | 0.000 | 0.296 |
| `air_density` | 16 | 0.321 | 0.134 |
| `characteristic_impedance_air` | 16 | 0.362 | 0.250 |
| `wavelength` | 16 | 0.000 | 0.140 |

## Pitfalls

- Convert Celsius to kelvin. A positive Celsius value passed as kelvin gives no error.
- Use absolute pressure, not gauge pressure. Use Pa, not hPa or kPa.
- The model uses `gamma = 1.4` and molar mass 0.0289645 kg/mol. It has no humidity and no dispersion.
- `frequency` is in Hz, not angular frequency in rad/s.
- `wavelength` also accepts other consistent units of speed and length.

## Related

- [Source](../../src/air.rs) and [specification](../../spec/air.yaml).
- Humid air: `air::speed_of_sound_humid_air` and `air::humid_air_density` take a water vapour mole fraction
  ([source](../../src/air.rs)). The validation report does not list them.
- [Fractional-octave band frequencies](fractional-octave-band-frequencies.md): frequencies for wavelengths.
