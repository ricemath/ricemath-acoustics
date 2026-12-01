# Combine decibel levels and remove background noise

To add sound levels in decibels (dB), take their energy sum (logarithmic sum) with `db_sum`.
To remove background noise from a measured total, use `db_difference`.
The energy mean (logarithmic average) of levels is `db_mean`.

## Add two sources, average them and subtract the background

```rust
use ricemath_acoustics::{Error, db_difference, db_mean, db_sum};
let levels = [90.0_f64, 84.0]; // dB, same reference
let total = db_sum(&levels)?;
let mean = db_mean(&levels)?;
let source = db_difference(total, levels[1])?; // levels[1] is the background
println!("total {total:.2} dB, mean {mean:.2} dB, source {source:.2} dB");
assert!((source - levels[0]).abs() < 1e-11);
assert!(matches!(
    db_difference(80.0_f64, 80.0),
    Err(Error::NoValue { .. })
));
Ok::<(), Error>(())
```

Prints:

```text
total 90.97 dB, mean 87.96 dB, source 90.00 dB
```

## Inputs, units and valid ranges

| Input (function) | Unit | Valid range | Outside the range |
|---|---|---|---|
| `levels` (`db_sum`, `db_mean`) | dB | Not empty, all finite; negative is valid | `InvalidInput` |
| `total`, `background` (`db_difference`) | dB | Finite, `total > background` | `InvalidInput` if not finite; else `NoValue` |
| `ratio` (`db_from_power_ratio`, `db_from_amplitude_ratio`) | none | Finite, above 0 | 0: `NoValue`; negative or not finite: `InvalidInput` |
| `level` (`power_ratio_from_db`, `amplitude_ratio_from_db`) | dB | Finite | `InvalidInput`; overflow of the ratio: `NoValue` |

## Handle errors

`Error::InvalidInput { name, reason }` names the first bad argument. Fix the data.
`Error::NoValue { reason }` means that valid inputs have no finite result.
For background subtraction, it means the source cannot be separated from the background.

## Accuracy of the decibel functions

From the [validation report](../validation-report.json). A value row passes when
`|result - oracle| <= k * eps * scale`. The worst errors are in `eps * scale` units, on the fixture rows only.

| Function | Bound k | Worst f64 | Worst f32 |
|---|---|---|---|
| `db_sum` | 16 | 0.208 | 0.565 |
| `db_mean` | 16 | 0.080 | 0.356 |
| `db_difference` | 16 | 0.000 | 0.139 |
| `db_from_power_ratio`, `db_from_amplitude_ratio` | 16 | 0.000 | 0.719 |
| `power_ratio_from_db` | 16 | 0.590 | 0.280 |
| `amplitude_ratio_from_db` | 16 | 0.526 | 0.493 |

## Pitfalls

- Do not add or average dB numbers arithmetically.
- Use 10 log10 for power ratios and 20 log10 for pressure or voltage ratios.
- `db_sum` is for incoherent sources, not for coherent pressure amplitudes.
- `db_mean` gives every level equal weight. Use it for equal durations.
- In `f32`, `power_ratio_from_db(400.0)` overflows. `db_sum` and `db_mean` do not form that ratio.
- A difference between `total` and `background` that `f32` rounds away is lost. Use `f64`.

## Related

- [Source](../../src/db.rs) and [specification](../../spec/db.yaml) of all seven functions.
- [A, C and Z frequency weightings](a-c-z-frequency-weightings.md): weight band levels before the sum.
- [Fractional-octave band frequencies](fractional-octave-band-frequencies.md).
