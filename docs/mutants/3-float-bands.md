Previously uncaught: 16; killed by this row: 8; equivalent: 8.

The regression tests are in `tests/mutants_3_float_bands.rs`; production code is unchanged.
Locations below use the original source line numbers.

| Location | Mutation | Observable distinction or equivalence reason |
|---|---|---|
| `bands.rs:189:32`, `band_index` | `%` → `+` | At fraction `u32::MAX`, adding two in the parity expression overflows instead of accepting the lowest band lower edge. |
| `bands.rs:189:32`, `band_index` | `%` → `/` | Fraction `u32::MAX` loses the odd half-step and rejects the lowest band's lower edge. |
| `bands.rs:189:36`, `band_index` | `==` → `!=` | The inverted parity rejects the lowest odd band's lower edge and prematurely overflows the even penultimate band. |
| `bands.rs:310:28`, `band_filter` | `>` → `<` | Selecting the opposite roots reverses the two sections' resonance order, visible in their `a1` coefficients. |
| `bands.rs:310:28`, `band_filter` | `>` → `>=` | Equivalent: when the imaginary parts tie, the selected roots give the same real section coefficients. |
| `float.rs:259:17`, `from_f64` | `\|` → `^` | Equivalent: the exponent mask occupies bits 23–30 while the payload occupies only bits 0–22. |
| `float.rs:262:38`, `from_f64` | `\|` → `^` | An already quiet NaN must retain its quiet bit and high payload, rather than toggle the quiet bit. |
| `float.rs:273:37`, `from_f64` | `<` → `<=` | Equivalent: at exponent 897 both branches choose shift 29 because `926 - 897 = 29`. |
| `float.rs:274:45`, `from_f64` | `\|` → `^` | Equivalent: fraction has no bit 52, so adding the hidden bit by OR or XOR gives the same significand. |
| `float.rs:282:25`, `from_f64` | `<` → `<=` | Equivalent: at exponent 897 the other branch adds `(897 - 897) << 23`, which is zero. |
| `float.rs:289:46`, `from_f64` | `\|` → `^` | Equivalent: sign occupies bit 31 alone and rounded magnitude never sets bit 31. |
| `levels.rs:487:35`, `log_sum` | `>` → `>=` | A zero-duration interval with an overflowing exponent introduces NaN if admitted, turning an exact 100 percent dose into an error. |
| `room.rs:567:18`, `rectangular_mode_frequency` | `>` → `>=` | Equivalent: an order-zero component either multiplies to positive zero or falls back to `exp(-infinity)`, also positive zero. |
| `room.rs:571:47`, `rectangular_mode_frequency` | `+` → `-` | An underflowed speed/length ratio with order `2^31` must recover frequency `2^-1045`, rather than divide by the order. |
| `room.rs:685:60`, `fitzroy_reverberation_time` | `+` → `-` | With all coefficients one, the result must be positive zero; negating the total changes it to negative zero because the skipped sum stays positive zero. |
| `room.rs:688:18`, `fitzroy_reverberation_time` | `<` → `<=` | Equivalent: alpha one adds `(area / total) / +infinity`, which is positive zero. |

## Timeout audit

`floor_i32` has no explicit iteration cap; the original bisection terminates because
`lo < hi` and its upper midpoint strictly shrink the integer interval (at most 32 iterations).
The following changes can destroy that invariant; tests are stopped by the mutation
runner timeout, not by a loop counter in the library.

| Location | Mutation | Iteration limit and possible nontermination |
|---|---|---|
| `float.rs:128:14` | `<` → `<=` | No cap; at `lo == hi` the midpoint equals `lo`, so an accepted comparison repeats forever. |
| `float.rs:129:28` | `-` → `+` | No cap; with `lo = -1`, `hi = 0`, midpoint is `-1` and an accepted comparison cannot advance `lo`. |
| `float.rs:129:28` | `-` → `/` | No cap; the quotient no longer bisects the interval and can leave an endpoint unchanged. |
| `float.rs:129:33` | `+` → `*` | No cap; at adjacent endpoints the lower midpoint can equal `lo`, preventing progress. |
| `float.rs:129:33` | `+` → `-` | No cap; at adjacent endpoints the lower midpoint can equal `lo`, preventing progress. |
| `float.rs:129:38` | `/` → `%` | No cap; an even midpoint numerator has remainder zero, leaving `lo` unchanged. |
| `float.rs:133:22` | `-` → `+` | No cap; rejecting a midpoint can increase or preserve `hi` instead of shrinking the interval. |
| `float.rs:133:22` | `-` → `/` | No cap; when `mid = 1`, rejection sets `hi = 1`, allowing the same rejected midpoint forever. |

## Verification

Cargo-mutants 27.1.0, filtered to exactly the 16 original missed mutations and
running the complete Rust test suite, finished with **8 caught and 8 missed**;
the eight survivors are the equivalent entries above. The regression file has
eight new tests plus the shared helper check; all nine passed in 0.09 seconds.
The unfiltered four-file command discovers 745 mutations; its initial run was
interrupted after 21 outcomes (17 caught, four timeouts), since its measured pace
would exceed the session limit. The complete unfiltered scans remain unverified.
No production correctness defect was found; the unbounded-loop locations are
`float.rs:128`, `float.rs:129`, and `float.rs:133` as detailed above.

`tools/gate.sh` exited 0 and ended with `GATE GREEN`. The environment required
system `/usr/bin/find` instead of its truncating wrapper and a writable
`XDG_CACHE_HOME` under `target/`; no repository gate or configuration was edited.
