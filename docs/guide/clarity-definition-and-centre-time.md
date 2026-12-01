# Compute C50, C80, D50 and centre time

Clarity C50 and C80 (dB), definition D50 (fraction) and centre time (seconds) describe early and late energy in a room impulse response, as cited for ISO 3382-1.
Use `clarity`, `definition` and `centre_time` with the direct sound at sample zero.

## Split early and late energy at 50 or 80 milliseconds

```rust
use ricemath_acoustics::{Error, centre_time, clarity, definition};
let impulse = [1.0_f64; 100]; // synthetic response starting at direct sound
let sample_rate = 1000.0; // Hz
let c50 = clarity(&impulse, sample_rate, 0.05)?; // dB
let c80 = clarity(&impulse, sample_rate, 0.08)?; // dB
let d50 = definition(&impulse, sample_rate, 0.05)?; // fraction
let seconds = centre_time(&impulse, sample_rate)?;
assert!(c80 > c50);
assert!((d50 - 0.5).abs() < 1e-10);
assert!(seconds > 0.0);
assert!(matches!(
    clarity(&impulse, sample_rate, 1.0),
    Err(Error::NoValue { .. })
)); // no late energy
Ok::<(), Error>(())
```

## Inputs, units and valid ranges

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `impulse` | Relative amplitude | Nonempty, finite | `InvalidInput` |
| `sample_rate` | Hz | Finite, above 0 | `InvalidInput` |
| `early_time` | s | Finite, above 0 | `InvalidInput` |

## Handle errors

`Error::InvalidInput { name, reason }` identifies the first invalid argument.
`Error::NoValue` means an all-zero impulse or a nonfinite result.
Clarity also needs both early and late energy; either being zero gives `NoValue`.
Definition can return an endpoint of [0, 1] when only one part has energy.

## Accuracy of the energy metrics

From the [validation report](../validation-report.json). A value row passes when
`|result - oracle| <= k * eps * scale`. Worst errors below use `eps * scale` units on fixture rows only.
An independent mpmath route S replaces the unavailable package comparison.

| Function | Bound k | Worst f64 | Worst f32 |
|---|---|---|---|
| `clarity` | 16 | 0.405 | 0.342 |
| `definition` | 16 | 0.986 | 0.476 |
| `centre_time` | 16 | 0.512 | 0.745 |

## Pitfalls

- Pass 0.05 s for C50 or D50 and 0.08 s for C80, not 50 or 80 seconds.
- A sample is early when `index + 0.5 < early_time * sample_rate`. Centre time instead uses `index / sample_rate`.
- D50 is a fraction, not a percentage. Clarity is `10 log10(D / (1 - D))` for the same split.
- Remove the pre-delay before direct sound. Scaling the whole impulse does not change these metrics.
- These energy metrics do not perform start detection or noise compensation. ISO 3382-1 was not read; no conformance is claimed.

## Related

- [Source](../../src/clarity.rs) and [specification](../../spec/clarity.yaml).
- [Schroeder decay and reverberation time](schroeder-decay-and-reverberation-time.md).
- [Guide index](index.md).
