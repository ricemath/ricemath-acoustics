Mutants not caught before this row: 10; killed by this row: 0 (none could be told apart by a test); listed as equivalent: 10.

| Location | Mutation | Why it is equal |
|---|---|---|
| src/bands.rs `dd_log_constant`, `(d.0 + d.1) / c` | `+` to `-` | `d.1` is about 5e-32 for ln 10 in f64, so the changed low part moves by about 1e-32, less than half an ulp of the low part, and the result bits do not change. |
| src/bands.rs `exact_centre_frequency`, `numerator > 0` | `>` to `>=` | `numerator == 0` gives `n == 0`, so `power_of_ten` never returns `None` for it and the `None` arm is not reached. |
| src/bands.rs `band_filter`, `s1.1 > s2.1` | `>` to `>=` | Equal imaginary parts need a real root pair, which needs `half_bw > w0`; the band width ratio is under 2, so `d.0 - w0*w0` is negative and the two roots always differ in the imaginary part. |
| src/float.rs `f32::from_f64`, `0x7f80_0000 \| ...` | `\|` to `^` | The payload `(fraction >> 29) \| 0x0040_0000` has no bit in common with `0x7f80_0000`, so OR and XOR give the same value. |
| src/float.rs `f32::from_f64`, `exponent < 897` in `shift` | `<` to `<=` | At `exponent == 897` the two branches both give shift 29 (`926 - 897`). |
| src/float.rs `f32::from_f64`, `(1_u64 << 52) \| fraction` | `\|` to `^` | `fraction` has only the low 52 bits, so it shares no bit with bit 52. |
| src/float.rs `f32::from_f64`, `if exponent < 897` on the result | `<` to `<=` | At `exponent == 897` the term `(exponent - 897) << 23` is 0, so both branches return `significand`. |
| src/float.rs `f32::from_f64`, `sign \| rounded` | `\|` to `^` | `sign` is only bit 31 and `rounded` is at most `0x7f80_0000`, so they share no bit. |
| src/room.rs `rectangular_mode_frequency`, `order > 0` | `>` to `>=` | With order 0 the component is `x * 0 = 0`, or, when that is not finite, the log fallback gives `exp(-inf) = 0`; this is the value the array already holds. |
| src/room.rs `fitzroy_reverberation_time`, `alpha < T::ONE` | `<` to `<=` | With `alpha == 1` the term is `(area / total) / +inf = 0`, so the sum does not change (a test was tried and it passed with the mutant). |

The test `f32_from_f64_matches_the_native_cast_at_boundaries` in `tests/mutants_9_float_bands.rs` checks the f32 conversion bits at the boundaries, but it cannot tell these mutants from the real code.

## Timeouts

- src/float.rs `floor_i32` lines 128, 129, 133: the `while lo < hi` loop has no iteration limit. A changed `mid` or `hi = mid - 1` can leave `lo` and `hi` unchanged, and the loop then never stops. Location reported for the owner; the code is not changed in this row.
- src/bands.rs `scale_by_power_of_two` line 151 (`k += 16` to `k *= 16`): `k` moves away from 0, so the loop `while k <= -16` has no limit. Reported for the owner.
- src/bands.rs `scale_by_power_of_two` line 147 (`k -= 16` to `k /= 16`): `k` shrinks each pass, so the loop ends; the long run is the many passes for a large `k`.

The cargo-mutants command was not run again after the row (time limit of the session).
