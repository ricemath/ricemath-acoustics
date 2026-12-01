# Compute A, C and Z frequency weighting corrections

The A-weighting correction (for dB(A)), C-weighting (dB(C)) and Z-weighting (zero) at a frequency in Hz
come from `a_weighting`, `c_weighting` and `frequency_weighting`. Each returns decibels (dB) to add to a level.
They use the equations cited for IEC 61672-1, the sound level meter standard.

## Apply A-weighting to a band level

```rust
use ricemath_acoustics::{Error, Weighting, a_weighting, c_weighting, frequency_weighting};
let frequency = 100.0_f64; // Hz
let level = 70.0; // dB, unweighted band level
let a = a_weighting(frequency)?;
let c = c_weighting(frequency)?;
let z = frequency_weighting(Weighting::Z, frequency)?;
println!("A {a:.2} dB, C {c:.2} dB, Z {z:.2} dB");
println!("A-weighted level {:.2} dB", level + a);
assert!(a < c);
assert!(a_weighting(0.0_f64).is_err());
Ok::<(), Error>(())
```

Prints:

```text
A -19.14 dB, C -0.30 dB, Z 0.00 dB
A-weighted level 50.86 dB
```

## Inputs, units and valid ranges

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `frequency` | Hz | Finite, above 0 (fixtures cover 1e-30 to 1e30 Hz) | `InvalidInput` |
| `weighting` | `Weighting` | `A`, `C` or `Z` | Not possible: the type limits it |

## Handle errors

`Error::InvalidInput { name: "frequency", .. }` means the frequency is zero, negative or not finite.
`Z` checks the frequency too. `Error::NoValue` means the result is not a finite value of the type.

## Accuracy of the weighting functions

From the [validation report](../validation-report.json). A value row passes when
`|result - oracle| <= k * eps * scale`. The worst errors are in `eps * scale` units, on the fixture rows only.

| Function | Bound k | Worst f64 | Worst f32 |
|---|---|---|---|
| `a_weighting` | 16 | 0.848 | 0.585 |
| `c_weighting` | 16 | 0.948 | 0.613 |
| `frequency_weighting` | 16 | 0.744 | 0.613 |

The comparison with Python `acoustics` agrees within 2e-3 only, because its constants differ.

## Pitfalls

- The result is a correction. Add it to the unweighted level.
- At 1000 Hz, A is 0.000344 dB and C is 0.000098 dB, not exactly 0.
- Weight each band level first, then combine the bands by energy.
- These are frequency-domain values, not a digital filter for a signal.
- Pass Hz, not kHz or a band index.
- IEC 61672-1 was not read for this crate. No conformance or meter class is claimed.

## Related

- [Source](../../src/weighting.rs) and [specification](../../spec/weighting.yaml).
- [Fractional-octave band frequencies](fractional-octave-band-frequencies.md): exact band centres.
- [Combine decibel levels](combine-decibel-levels.md): `db_sum` of weighted band levels.
