Mutants not caught before this row: 8; killed by this row: 0; listed as equivalent: 8.

# Mutants of `src/float.rs`, `src/room.rs` and `src/bands.rs`

Source of the list: cargo-mutants 27.1.0 at commit d837665625. Each mutant was applied by hand
to the code of this row, the whole `cargo test --offline` was run, and the change was undone. Every
mutant below passed all tests. The analysis below shows that no input can tell it from the real code.
`tests/mutants_4_float_room.rs` pins the boundary values at each place (exact values from exact
mathematics), so a future change of the behaviour at these limits is seen.

## Equivalent mutants

| Location (function) | Mutation | Why it is equivalent |
|---|---|---|
| `src/bands.rs` `band_filter`, `let pole = if s1.1 > s2.1` (line 322 at the commit, col 28) | `>` to `>=` | A tie `s1.1 == s2.1` needs `r.1 == 0`, which `csqrt` gives only when `a.1` underflows to zero; any input that small also underflows `a.0 * a.0 + a.1 * a.1` to zero, so `csqrt` returns `(0, 0)` and `s1 == s2` (a NaN makes both comparisons false). |
| `src/float.rs` `<impl Float for f32>::from_f64`, line 259 col 17 | `\|` to `^` | `(fraction >> 29) \| 0x0040_0000` has only bits 0 to 22 set, and `0x7f80_0000` only bits 23 to 30, so OR and XOR give the same bits. |
| `src/float.rs` `from_f64`, line 273 col 37 | `<` to `<=` | At `exponent == 897` the subnormal shift `926 - exponent` is 29, the same as the normal shift. |
| `src/float.rs` `from_f64`, line 274 col 45 | `\|` to `^` | `fraction` is masked to bits 0 to 51, so it shares no bit with `1 << 52`. |
| `src/float.rs` `from_f64`, line 282 col 25 | `<` to `<=` | At `exponent == 897` the normal result `((exponent - 897) << 23) + significand` is `significand`, the subnormal result. |
| `src/float.rs` `from_f64`, line 289 col 46 | `\|` to `^` | `sign` is bit 31 only and `rounded` is at most `0x7f80_0000` (bits 0 to 30), so OR and XOR give the same bits. |
| `src/room.rs` `rectangular_mode_frequency`, line 603 col 18 | `>` to `>=` | For `order == 0` the component is `(speed / length) * 0`, which is `0` or NaN; the fallback gives `exp(... + ln 0) = exp(-inf) = 0`, the initial value. |
| `src/room.rs` `fitzroy_reverberation_time`, line 736 col 18 | `<` to `<=` | For `alpha == 1` the term is `(area / total) / -ln(0) = (area / total) / inf = +0`, and adding `+0` to the sum (which starts at `+0`) changes no bit. |

## Mutants with a test run over 120 seconds (TIMEOUT)

All 8 are in `floor_i32` (`src/float.rs` lines 128 to 134), the bisection behind
`Float::floor_to_i32`. The loop `while lo < hi` has **no iteration limit**: it stops only because
each step makes `[lo, hi]` smaller. Each mutant below breaks that, so the loop can run with no limit.

| Location | Mutation | Does the loop stop? |
|---|---|---|
| line 128 col 14 | `<` to `<=` | No: at `lo == hi`, `mid == lo` and `f(mid) <= v` sets `lo = mid` again, forever. |
| line 129 col 28 | `-` to `+` | No: at the start `hi + lo + 1 == 0`, so `mid == lo` and `lo` does not move. |
| line 129 col 28 | `-` to `/` | No: `hi / lo + 1` is 0 or 1 at the start, so `(…) / 2 == 0`, `mid == lo`, `lo` does not move. |
| line 129 col 33 | `+` to `*` | No: when `hi == lo + 1`, `mid == lo` and `lo` does not move. |
| line 129 col 33 | `+` to `-` | No: when `hi == lo + 1`, `mid == lo` and `lo` does not move. |
| line 129 col 38 | `/` to `%` | No limit: `mid` is `lo` (no progress) or `lo + 1` (a scan of up to 2^32 steps). |
| line 133 col 22 | `-` to `+` | No limit: `hi = mid + 1` can keep `hi` from going down; it ends only if `mid` leaves `i32` (`None`). |
| line 133 col 22 | `-` to `/` | No: `hi = mid` with `mid == hi` (at `hi == lo + 1`) does not make the interval smaller. |

The code of this row is tests only, so `floor_i32` is not changed here.
