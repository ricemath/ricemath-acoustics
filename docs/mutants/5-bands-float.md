Not caught before this row: 21; killed by this row: 8; listed as equivalent: 13.

# Mutants of src/bands.rs, src/float.rs and src/room.rs

The mutants come from cargo-mutants 27.1.0. Line and column numbers are those of the
mutation report. The new tests are in the `#[cfg(test)]` module of `src/bands.rs`.

## Killed by this row (8)

| Location | Mutation | Test |
| --- | --- | --- |
| src/bands.rs:78:46 (split) | `+` to `*` | `two_prod_of_f32_values_is_the_exact_f64_product` |
| src/bands.rs:78:46 (split) | `+` to `-` | `two_prod_of_f32_values_is_the_exact_f64_product` |
| src/bands.rs:145:13 (scale_by_power_of_two) | `>` to `>=` | `scale_by_zero_keeps_the_largest_value` |
| src/bands.rs:168:26 (power_of_ten) | `+` to `-` | `power_of_ten_rounds_the_binary_exponent_to_nearest` |
| src/bands.rs:241:17 (exact_centre_frequency) | guard to `false` | `centre_far_outside_the_range_overflows_up_and_underflows_down` |
| src/bands.rs:241:17 (exact_centre_frequency) | guard to `true` | `centre_far_outside_the_range_overflows_up_and_underflows_down` |
| src/bands.rs:241:27 (exact_centre_frequency) | `>` to `<` | `centre_far_outside_the_range_overflows_up_and_underflows_down` |
| src/bands.rs:241:27 (exact_centre_frequency) | `>` to `==` | `centre_far_outside_the_range_overflows_up_and_underflows_down` |

## Equivalent (13)

| Location | Mutation | Why no test can see it |
| --- | --- | --- |
| src/bands.rs:131:22 (dd_log_constant) | `+` to `-` | `d` is the output pair of `two_sum`, so `\|d.1\|` is at most half an ulp of `d.0` and both `d.0 + d.1` and `d.0 - d.1` round to `d.0`. |
| src/bands.rs:166:72 (power_of_ten) | `+` to `-` | `denominator` is the output pair of `two_sum` in `dd_from_u64`, so `denominator.0 ± denominator.1` both round to `denominator.0`. |
| src/bands.rs:240:68 (exact_centre_frequency) | `+` to `-` | `y` is the output pair of `two_sum` in `dd_exp_series`, so `y.0 + y.1` and `y.0 - y.1` both round to `y.0`. |
| src/bands.rs:190:26 (below_lower_edge) | `<` to `<=` | `g - y.0` is a whole number of half ulps of `y.0` and `y.1` from `dd_exp_series` is not 0 for any edge (even the edge 10^3 Hz of half-octave band 0 is not exact in double length; test `an_exact_lower_edge_is_not_below_itself` passes with both), so the difference is never exactly 0. |
| src/bands.rs:241:27 (exact_centre_frequency) | `>` to `>=` | `power_of_ten` gives `None` only when `\|numerator / denominator\| > 400`, so `numerator` is never 0 in the `None` arm. |
| src/bands.rs:457:28 (band_filter) | `>` to `>=` | `s1.1 - s2.1 = 2 r.1` and `r = sqrt(q^2 - w0^2)` has a non-zero imaginary part because `half_bw < w0` for every band ratio below 3 + 2 sqrt 2, so the two imaginary parts are never equal. |
| src/float.rs:259:17 (from_f64) | `\|` to `^` | `0x7f80_0000` and the NaN payload `(fraction >> 29) \| 0x0040_0000` (at most `0x007f_ffff`) have no common bit. |
| src/float.rs:273:37 (from_f64) | `<` to `<=` | At `exponent == 897` the shift is `926 - 897 = 29`, the same as the other arm. |
| src/float.rs:274:45 (from_f64) | `\|` to `^` | `fraction` is below `1 << 52`, so it has no common bit with the hidden bit. |
| src/float.rs:282:25 (from_f64) | `<` to `<=` | At `exponent == 897` the other arm adds `(897 - 897) << 23 = 0` to the same significand. |
| src/float.rs:289:46 (from_f64) | `\|` to `^` | `rounded` is at most `0x7f80_0000` (bit 31 is clear) and `sign` is only bit 31. |
| src/room.rs:603:18 (rectangular_mode_frequency) | `>` to `>=` | For order 0 the component is `0`, and the fallback `exp(... + ln 0 - ...)` is `exp(-inf) = 0`, the value the real code keeps. |
| src/room.rs:736:18 (fitzroy_reverberation_time) | `<` to `<=` | For `alpha == 1` the added term is `(area / total) / -ln_1p(-1) = x / inf = +0`, and `sum + 0` is `sum`. |

The mutation run with a 60 s test timeout also reported 131:22, 166:72, 190:26 and 241:27 (`>=`) as TIMEOUT; these
mutants do not change a result, so the time comes from the length of the whole test run on a loaded machine.

## Mutants with a test run over 120 seconds (10)

| Location | Mutation | Iteration limit |
| --- | --- | --- |
| src/bands.rs:147:11 (scale_by_power_of_two) | `-=` to `/=` | No count limit; `k` falls to `k / 16` so the loop ends, the slow run comes from the changed scale. |
| src/bands.rs:151:11 (scale_by_power_of_two) | `+=` to `*=` | No count limit: `k` stays at or below -16 and grows in size until `i32` overflow panics in a debug build; in a release build the loop can run without end. |
| src/float.rs:128:14 (floor_i32) | `<` to `<=` | No limit: when `lo == hi`, `mid == lo` and the loop body sets `lo = mid` again for ever. |
| src/float.rs:129:28 (floor_i32) | `-` to `+` | No count limit; the bisection bound is the only stop and the changed `mid` can repeat. |
| src/float.rs:129:28 (floor_i32) | `-` to `/` | No count limit; the changed `mid` can equal `lo`, so `lo` does not move. |
| src/float.rs:129:33 (floor_i32) | `+` to `*` | No count limit; `mid` can equal `lo` when `hi - lo == 1`, so the loop does not end. |
| src/float.rs:129:33 (floor_i32) | `+` to `-` | No count limit; `mid` can equal `lo`, so the loop does not end. |
| src/float.rs:129:38 (floor_i32) | `/` to `%` | No count limit; `mid` is `lo` or `lo + 1` only, so the loop takes up to 2^32 steps. |
| src/float.rs:133:22 (floor_i32) | `-` to `+` | No count limit; `hi` grows, so the range does not get smaller. |
| src/float.rs:133:22 (floor_i32) | `-` to `/` | No count limit; `hi` can stay the same, so the loop does not end. |

The loops of `floor_i32` and `scale_by_power_of_two` have no iteration limit of their own: they
stop only because the real arithmetic makes the range or `k` smaller on each step.
