Not caught before this row: 13; killed by this row: 0; listed as equivalent: 13.

# Mutants of src/bands.rs, src/float.rs and src/room.rs (second pass)

The list comes from cargo-mutants 27.1.0 at commit 6742c18067. Line and column numbers are those of
the mutation report. The 13 mutants are the same 13 that `docs/mutants/5-bands-float.md` lists as
equivalent. This row checked each reason again in the code. It also applied all 13 changes at the same
time by hand and ran `cargo test --offline`: every test passed. No test can kill these mutants, so this
row adds no test.

## Equivalent (13)

| Location | Mutation | Why no test can see it |
| --- | --- | --- |
| src/bands.rs:131:22 (dd_log_constant) | `+` to `-` | `d` is a normalized pair from `dd_add`, so `\|d.1\|` is at most half an ulp of `d.0`; `d.0 + d.1` and `d.0 - d.1` both round to `d.0` (the only other case is a tie just above a power of two; the inputs are the four fixed pairs `(LN_10, 10)` and `(LN_2, 2)` in `f32` and `f64`, which every band uses, and all tests pass with the change). |
| src/bands.rs:166:72 (power_of_ten) | `+` to `-` | `denominator` is the `two_sum` pair of `dd_from_u64(20 b)`, so `\|denominator.1\|` is at most half an ulp of `denominator.0` and `±` round alike unless the sum is a tie above a power of two, `20 b = 2^(k-24) (2^24 + 1)` in `f32` (in `f64`, `20 b < 2^37` is exact and `denominator.1` is 0); `2^24 + 1` is 2 mod 5, so no `b` gives that tie. |
| src/bands.rs:190:26 (below_lower_edge) | `<` to `<=` | `y.1` of `dd_exp_series` is not 0 for any band edge, and `g` is a single `T` value, so `(g - y.0) - y.1` is never exactly 0 (the test `an_exact_lower_edge_is_not_below_itself` passes with both operators). |
| src/bands.rs:240:68 (exact_centre_frequency) | `+` to `-` | `y` is a normalized pair from `dd_exp_series`, so `y.0 + y.1` and `y.0 - y.1` both round to `y.0`. |
| src/bands.rs:241:27 (exact_centre_frequency) | `>` to `>=` | `power_of_ten` gives `None` only when `\|numerator / denominator\| > 400`, so `numerator` is never 0 in the `None` arm. |
| src/bands.rs:457:28 (band_filter) | `>` to `>=` | `s1.1 - s2.1 = 2 r.1`, and `r = csqrt(q^2 - w0^2)` has a real part below 0 because `half_bw < w0`, so `r.1 > 0` and the two imaginary parts are never equal. |
| src/float.rs:259:17 (from_f64) | `\|` to `^` | `0x7f80_0000` and the NaN payload `(fraction >> 29) \| 0x0040_0000` (at most `0x007f_ffff`) have no common bit. |
| src/float.rs:273:37 (from_f64) | `<` to `<=` | At `exponent == 897` the first arm gives `926 - 897 = 29`, the value of the other arm. |
| src/float.rs:274:45 (from_f64) | `\|` to `^` | `fraction` is below `1 << 52`, so it has no common bit with the hidden bit. |
| src/float.rs:282:25 (from_f64) | `<` to `<=` | At `exponent == 897` the other arm adds `(897 - 897) << 23 = 0` to the same significand. |
| src/float.rs:289:46 (from_f64) | `\|` to `^` | `rounded` is at most `0x7fc0_0000 \| 0x007f_ffff`, so bit 31 is clear, and `sign` is only bit 31. |
| src/room.rs:603:18 (rectangular_mode_frequency) | `>` to `>=` | For order 0 the component is `0` (or NaN when `speed / length` overflows), and the fallback `exp(... + ln 0 - ...)` is `exp(-inf) = +0`, the value that the real code keeps. |
| src/room.rs:736:18 (fitzroy_reverberation_time) | `<` to `<=` | For `alpha == 1` the added term is `(area / total) / -ln_1p(-1) = x / +inf = +0`, and `sum + 0` is `sum`. |

## Mutants with a test run over 120 seconds (10)

No loop below has an iteration count limit. The table says what stops the changed loop.

| Location | Mutation | Iteration limit |
| --- | --- | --- |
| src/bands.rs:147:11 (scale_by_power_of_two) | `-=` to `/=` | No count limit; `k / 16 < k` for `k >= 16`, so the loop ends; only the scale is wrong. |
| src/bands.rs:151:11 (scale_by_power_of_two) | `+=` to `*=` | No count limit; `k * 16` overflows `i32` within 7 steps and panics in a test build (a wrapping build reaches 0 within 8 steps). |
| src/float.rs:128:14 (floor_i32) | `<` to `<=` | No limit: with `lo == hi`, `mid == lo <= v`, so `lo = mid` repeats for ever. |
| src/float.rs:129:28 (floor_i32) | `-` to `+` | No count limit; the changed `mid` can stay the same, and the only other exit is the `?` on `i32::try_from(mid)`. |
| src/float.rs:129:28 (floor_i32) | `-` to `/` | No count limit; the changed `mid` can equal `lo`, so `lo` does not move. |
| src/float.rs:129:33 (floor_i32) | `+` to `*` | No count limit; with `hi - lo == 1`, `mid == lo`, so the loop does not end. |
| src/float.rs:129:33 (floor_i32) | `+` to `-` | No count limit; `(hi - lo - 1) / 2` is 0 when `hi - lo == 1`, so `mid == lo` and the loop does not end. |
| src/float.rs:129:38 (floor_i32) | `/` to `%` | No count limit; `mid` is `lo` or `lo + 1`, so the loop takes up to 2^32 steps. |
| src/float.rs:133:22 (floor_i32) | `-` to `+` | No count limit; `hi` grows, and the only exit is the `?` on `i32::try_from(mid)` when `mid` leaves `i32`. |
| src/float.rs:133:22 (floor_i32) | `-` to `/` | No count limit; `hi = mid / 1 = mid` does not move when `mid == hi`, so the loop does not end. |

The loops of `floor_i32` and `scale_by_power_of_two` have no iteration limit of their own. They stop
only because the real arithmetic makes the range or `k` smaller at each step.
