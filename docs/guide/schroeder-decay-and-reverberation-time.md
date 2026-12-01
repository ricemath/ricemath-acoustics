# Measure EDT, T20 and T30 from an impulse response

Schroeder backward integration turns a room impulse response into an energy decay curve in dB; least-squares fits give EDT, T20 and T30 reverberation times in seconds.
The fit ranges are those cited for ISO 3382-1 in the crate specification.

## Fit decay times and inspect the energy decay curve

```rust
use ricemath_acoustics::{DecayRange, Error, decay_time, decay_time_between, schroeder_decay};
let mut impulse = [0.0_f64; 128]; // synthetic response, starting at direct sound
let mut amplitude = 1.0;
for sample in &mut impulse {
    *sample = amplitude;
    amplitude *= 0.9;
}
let sample_rate = 1000.0; // Hz
let mut scratch = [0.0; 128]; // caller-owned storage
schroeder_decay(&impulse, &mut scratch)?;
assert!(scratch.windows(2).all(|pair| pair[1] <= pair[0]));
for range in [DecayRange::EarlyDecay, DecayRange::T20, DecayRange::T30] {
    let seconds = decay_time(&impulse, sample_rate, range, &mut scratch)?;
    assert!(seconds > 0.0);
}
let custom = decay_time_between(&impulse, sample_rate, -5.0, -25.0, &mut scratch)?;
let t20 = decay_time(&impulse, sample_rate, DecayRange::T20, &mut scratch)?;
assert!((custom - t20).abs() < 1e-10);
assert!(schroeder_decay(&impulse, &mut []).is_err());
Ok::<(), Error>(())
```

## Inputs, units and valid ranges

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `impulse` | Relative amplitude | Nonempty, finite | `InvalidInput` |
| `sample_rate` | Hz | Finite, above 0 | `InvalidInput` |
| `out`, `scratch` | Output dB | At least as long as impulse | `InvalidInput` |
| `start_db`, `end_db` | dB | Finite, end < start ≤ 0 | `InvalidInput` |
| `range` | `DecayRange` | `EarlyDecay`, `T20`, `T30` | Selected by enum |

## Handle errors

`Error::InvalidInput { name, reason }` identifies the first invalid argument.
`Error::NoValue` covers an all-zero impulse, a curve that does not reach the fit end, fewer than two fit points, a nonnegative slope or a nonfinite fit result.
A trailing zero-energy tail produces negative infinity in the decay curve.

## Accuracy of the decay functions

From the [validation report](../validation-report.json). A value row passes when
`|result - oracle| <= k * eps * scale`. Worst errors below use `eps * scale` units on fixture rows only.
An independent mpmath route S replaces the unavailable package comparison.

| Function | Bound k | Worst f64 | Worst f32 |
|---|---|---|---|
| `schroeder_decay` | 16 | 0.722 | 0.420 |
| `decay_time` | 16 | 0.682 | 1.025 |
| `decay_time_between` | 16 | 0.757 | 0.886 |

## Pitfalls

- Remove samples before direct sound. Sample zero defines time zero.
- EDT fits 0 to −10 dB; T20 fits −5 to −25 dB; T30 fits −5 to −35 dB. Each extrapolates to a 60 dB decay.
- Buffers are overwritten; slots beyond the impulse length stay unchanged.
- There is no noise compensation (Lundeby) or truncation correction. Inspect the decay curve before choosing a fit range.
- Schroeder's method and ISO 3382-1 are cited with `read: none`; no standards conformance is claimed.

## Related

- [Source](../../src/decay.rs) and [specification](../../spec/decay.yaml).
- [Room formulas from absorption](room-reverberation-from-absorption.md).
- [Clarity, definition and centre time](clarity-definition-and-centre-time.md).
- [Guide index](index.md).
