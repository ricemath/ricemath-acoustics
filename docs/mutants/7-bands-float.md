Mutants not caught before this row: 13; killed by this row: 3; listed as equivalent: 10.

# Mutants of src/bands.rs, src/float.rs and src/room.rs (third pass)

The list is from cargo-mutants 27.1.0 at commit 084376ad48. This row did not run the tool again: the
run was not permitted in its session. The three kills were checked by making each change by hand and
running `tests/mutants_7_bands_float.rs`. Line and column numbers are those of the list.

`docs/mutants/5-bands-float.md` and `docs/mutants/6-bands-float.md` list the three killed mutants as
equivalent. That is wrong: the table below names an input that tells each one from the real code.

## Killed (3)

| Location | Mutation | Reason | Test |
| --- | --- | --- | --- |
| src/bands.rs:166:72 (power_of_ten) | `+` to `-` | In `f32`, `20 b = 2^32 + 144` is the pair `(2^32, 144)`, and `2^32 - 144` rounds to `2^32 - 256`, not to `2^32`. | `centre_of_a_very_large_fraction_uses_the_whole_denominator` |
| src/bands.rs:190:26 (below_lower_edge) | `<` to `<=` | A lower edge of exactly 1 Hz has `y = (1, 0)`, so at 1 Hz the difference is exactly 0. | `one_hertz_on_an_exact_lower_edge_belongs_to_the_higher_band` |
| src/bands.rs:240:68 (exact_centre_frequency) | `+` to `-` | When `y.0` is 1 and `y.1` is more than a quarter of `f32::EPSILON`, `y.0 - y.1` rounds to the value below 1. | `centre_just_above_a_power_of_two_rounds_to_it` |

## Equivalent (10)

| Location | Mutation | Why no test can see it |
| --- | --- | --- |
| src/bands.rs:131:22 (dd_log_constant) | `+` to `-` | The function gets only the fixed pairs `(LN_10, 10)` and `(LN_2, 2)` in `f32` and `f64`, and for these `d.0 + d.1` and `d.0 - d.1` give the same result (the four returned pairs are the same with and without the change). |
| src/bands.rs:241:27 (exact_centre_frequency) | `>` to `>=` | `power_of_ten` gives `None` only for a large exponent, so `numerator` is never 0 in the `None` arm. |
| src/bands.rs:457:28 (band_filter) | `>` to `>=` | `r.1` is not smaller in size than `q.1`, so `q.1 ± r.1` tie only if `r.1` is 0, and then `csqrt` has returned `(0, 0)` by underflow, so `s1` equals `s2`. |
| src/float.rs:259:17 (from_f64) | `\|` to `^` | The two operands use bits 23 to 30 and bits 0 to 22, which do not overlap. |
| src/float.rs:273:37 (from_f64) | `<` to `<=` | At `exponent == 897`, `926 - exponent` is 29, the value of the other branch. |
| src/float.rs:274:45 (from_f64) | `\|` to `^` | `fraction` is masked to bits 0 to 51, so it does not have bit 52. |
| src/float.rs:282:25 (from_f64) | `<` to `<=` | At `exponent == 897`, `((exponent - 897) << 23) + significand` is `significand`. |
| src/float.rs:289:46 (from_f64) | `\|` to `^` | `sign` is bit 31 only and `rounded` never has bit 31. |
| src/room.rs:603:18 (rectangular_mode_frequency) | `>` to `>=` | For order 0 the product is 0 or NaN, and the fallback `exp(-infinity)` is also +0, the initial value of the component. |
| src/room.rs:736:18 (fitzroy_reverberation_time) | `<` to `<=` | For `alpha == 1` the added term is a finite value divided by infinity, which is +0. |

## Timeout mutants (10)

None of these loops has an iteration limit. With the changed line, the loop can run with no end.

| Location | Mutation | Iteration limit |
| --- | --- | --- |
| src/bands.rs:147:11 (scale_by_power_of_two) | `-=` to `/=` | No: `k /= 1` keeps `k > 0`. |
| src/bands.rs:151:11 (scale_by_power_of_two) | `+=` to `*=` | No: `k *= 1` keeps `k < 0`. |
| src/float.rs:128:14 (floor_i32) | `<` to `<=` | No: at `lo == hi` the bounds can stay the same. |
| src/float.rs:129:28 (floor_i32) | `-` to `+` | No: `while lo < hi` stops only when the bounds meet. |
| src/float.rs:129:28 (floor_i32) | `-` to `/` | No: the same loop. |
| src/float.rs:129:33 (floor_i32) | `+` to `*` | No: the same loop. |
| src/float.rs:129:33 (floor_i32) | `+` to `-` | No: the same loop. |
| src/float.rs:129:38 (floor_i32) | `/` to `%` | No: the same loop. |
| src/float.rs:133:22 (floor_i32) | `-` to `+` | No: the same loop. |
| src/float.rs:133:22 (floor_i32) | `-` to `/` | No: the same loop. |
