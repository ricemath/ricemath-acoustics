# Fit decay times from an impulse response

Schroeder backward integration turns a room impulse response into an energy decay curve in dB; a least-squares fit between two levels that you give returns a reverberation time in seconds.
`decay_time` is withdrawn (the fixed ranges are a choice of a standard); it returns `Error::NoValue`. Use `decay_time_between` and give the range. See [docs/WITHDRAWN.md](../WITHDRAWN.md).

## Fit decay times and inspect the energy decay curve

```rust
use ricemath_acoustics::{DecayRange, Error, decay_time, decay_time_between, schroeder_decay};
let mut impulse = [0.0_f64; 128]; // synthetic response, starting at direct sound
impulse[0] = 1.0;
for index in 1..impulse.len() {
    impulse[index] = impulse[index - 1] * 0.9;
}
let sample_rate = 1000.0; // Hz
let mut scratch = [0.0; 128]; // caller-owned storage
schroeder_decay(&impulse, &mut scratch)?;
assert!(scratch.windows(2).all(|pair| pair[1] <= pair[0]));
assert!(decay_time(&impulse, sample_rate, DecayRange::T30, &mut scratch).is_err());
assert!(decay_time_between(&impulse, sample_rate, -5.0, -25.0, &mut scratch)? > 0.0);
assert!(schroeder_decay(&impulse, &mut []).is_err());
Ok::<(), Error>(())
```

## Inputs, units and valid ranges

Impulse samples (relative amplitude) must be finite and nonempty. Sample rate (Hz) must be finite and positive.
Output and scratch buffers must be at least as long as the impulse. Custom fit endpoints (dB) must be finite with end < start ≤ 0; you choose them.

## Handle errors

`Error::InvalidInput { name, reason }` identifies the first input outside these ranges. `Error::NoValue` covers an all-zero impulse, a curve that does not reach the fit end, fewer than two fit points, a nonnegative slope or a nonfinite fit result. A trailing zero-energy tail produces negative infinity in the decay curve.

## Accuracy of the decay functions

The [validation report](../validation-report.json) gives per-function f64 and f32 fixture errors; [README](../../README.md#accuracy-and-validation) explains their bounds and limits.
Independent mpmath route S replaces the unavailable package comparison.

## Pitfalls

- The caller gives the fit range. The fit extrapolates the slope to a 60 dB decay.
- Buffers are overwritten; slots beyond the impulse length stay unchanged.
- There is no noise compensation (Lundeby) or truncation correction. Inspect the decay curve before choosing a fit range.
- Schroeder's method and ISO 3382-1 are cited with `read: none`; no standards conformance is claimed.

## Related

[Specification](../../spec/decay.yaml). [Room formulas from absorption](room-reverberation-from-absorption.md). [Clarity, definition and centre time](clarity-definition-and-centre-time.md). [Guide index](index.md).
