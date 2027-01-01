# Exact numbers in Rust

An exact number contains no measurement: integers, integer fractions in formulas,
values defined by a standard, and mathematical constants such as pi and ln 10.
Round an exact number to the float type once. Measured, fitted and chosen values
retain the digits of their cited source.

The arithmetic rule has these parts:

- **a. Fractions:** write two integers and one division in the float type,
  such as `1.0 / 3.0`, rather than `0.3333333333333333`.
- **b. Combined factors:** reduce exact factors before rounding. For example,
  `(2/3) * (9/4)` becomes the single fraction `3/2`.
- **c. Fewest roundings:** for `1/q`, divide by the integer (`x / 3.0`);
  otherwise multiply by one constant.
- **d. Exponents:** use products or `powi` for an integer exponent, `sqrt` for
  `1/2`, `cbrt` for `1/3`, and `pow` with one constant for another fixed `p/q`.
- **e. Mathematical constants:** use `core::f64::consts` or `core::f32::consts`;
  otherwise use one constant with 17 significant digits and its exact formula in
  a comment. A standard-defined number retains all its defined digits.
- **f. Powers of ten:** write `1eN` with nonnegative `N`. Divide for a negative
  power: `x / 1e7`.
- **g. Other values:** measured, fitted and chosen numbers use the source's
  printed digits and a `cited` mark.

## Gate check and marks

Run `python3 -I tools/check_exact_numbers.py --self-test` to exercise the checker
in memory, and `python3 -I tools/check_exact_numbers.py` to check the scope.
The gate part `tools/gate.d/15-exact-numbers.sh` runs both commands in that order.
The tool uses only the Python standard library.

`tools/exact_scope.txt` contains one repository-relative path per line. Empty
lines are ignored; a missing file fails the check. The checker examines code
before a line containing only `#[cfg(test)]` (apart from whitespace). It skips
comments, including nested block comments, strings, raw strings and character
literals. Lifetimes remain code. Integer tokens, base-prefixed integers, tuple
fields, ranges and integer method calls are not decimal literals.

A decimal token has a point, an exponent or a float suffix. Underscores and the
suffix do not affect its value. The value is parsed as an exact rational: an
integer or a rational whose reduced denominator is a power of two passes.
Other decimal literals need one of these marks in an actual `//` comment:

| Mark | Permitted use |
|---|---|
| `// cited: <source>` | Measured, fitted or chosen values on this line; cite their documentation. |
| `// cited-begin: <source>` through `// cited-end` | A region of those source values. |
| `// exact-ok: <reason>` | An algorithm tolerance or limit on this line; never a formula number. |
| `// exact-ok-begin: <reason>` through `// exact-ok-end` | Only a table of mathematical constants; give the exact formula or generator. |

Each opening or single-line mark needs nonempty text after its colon. The mark
must start the comment: `// note: cited: x` does not exempt a number. Marks in
strings or block comments have no effect. The reason and source are reviewed by
people; the token check does not establish the meaning or provenance of a mark.
The arithmetic rules about reducing factors and choosing operations also remain
review requirements.

A refused token produces
`<file>:<line>: literal <literal> is not exact; use a fraction or mark` and exit
code 1. A successful scope run prints `check_exact_numbers: ok`.

## Initial scope and deferred files

The scope contains **15 hand-written Rust files**. It is sorted and includes every
tracked hand-written `src/**/*.rs` file that passes unchanged. Generated folders
and files identified as tool-written by their first comment are excluded.
A task that adds a source file with new functions adds its path to the scope.

The remaining **8 source files** contain **47 refused literals** before their test
sections. They stay outside the scope for a later task; this change edits no
library source or existing number.

| Source file outside the scope | Refused literals |
|---|---:|
| `src/air.rs` | 7 |
| `src/loudness.rs` | 18 |
| `src/partition.rs` | 1 |
| `src/room.rs` | 4 |
| `src/simd/aarch64.rs` | 3 |
| `src/simd/x86_64.rs` | 3 |
| `src/uncertain.rs` | 4 |
| `src/weighting.rs` | 7 |
