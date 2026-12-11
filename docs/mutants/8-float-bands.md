Mutants not caught before this row: 9; killed by this row: 0; listed as equivalent: 9.

## Equivalent mutants

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| src/bands.rs 241 (`exact_centre_frequency`) | `numerator > 0` to `>=` | `power_of_ten` returns `None` only when `abs(n) > 400` or the floor fails, so `numerator == 0` (n = 0) always gives `Some` and never reaches this arm. |
| src/bands.rs 457 (`band_filter`) | `s1.1 > s2.1` to `>=` | The two imaginary parts are equal only when `r.1 == 0`, which needs `d` real and non-negative; for bands of fraction 1 or more the prewarped half bandwidth is below `w0`, so `d` has a negative real part when `q.1 == 0`, and `q.1 == 0` only for order 1, k = 0. |
| src/float.rs 259 (`f32::from_f64`) | `0x7f80_0000 \| if ...` to `^` | The right side is 0 or below `0x0080_0000`, so no bit overlaps `0x7f80_0000` and `\|` equals `^`. |
| src/float.rs 273 | `exponent < 897` to `<=` | At exponent 897 the shift is `926 - 897 = 29`, the same as the other branch. |
| src/float.rs 274 | `(1_u64 << 52) \| fraction` to `^` | `fraction` has only the low 52 bits, so it never overlaps bit 52. |
| src/float.rs 282 | `exponent < 897` to `<=` | At exponent 897 the other branch adds `(897 - 897) << 23 = 0` to `significand`, which is the same value. |
| src/float.rs 289 | `sign \| rounded` to `^` | `sign` is only bit 31 and `rounded` is below `0x8000_0000`, so no bit overlaps. |
| src/room.rs 603 (`rectangular_mode_frequency`) | `order > 0` to `>=` | For order 0 the code yields 0 either by `(speed/length)*0` or by the `exp(-inf)` fallback, and 0 is the value the component already has. |
| src/room.rs 736 (`fitzroy_reverberation_time`) | `alpha < 1` to `<=` | At alpha = 1 the term is `(area/total) / inf = +0`, so adding it leaves `sum` unchanged. |

## Timeouts (11)

None of these loops has an iteration limit. The code is not changed in this row.

- src/float.rs 128 (`floor_i32`): `while lo < hi` to `<=` makes `lo == hi` loop forever (no progress).
- src/float.rs 129 and 133 (`floor_i32`): a wrong `mid` or `hi = mid - 1` can stop the interval from shrinking, so the `while lo < hi` loop has no bound.
- src/bands.rs 147 and 151 (`scale_by_power_of_two`): `k -= 1` to `/=` and `k += 1` to `*=` leave `k` unchanged or never reach 0, so the loop runs forever.
- src/bands.rs 131 (`dd_log_constant`): a wrong `lo` moves `k` in `power_of_ten`, so the scaling loops run many iterations. They are bounded by the size of `k` (an `i32`), not by a limit.
