//! Fractional-octave bands with the base-10 octave ratio: exact mid-band frequencies, band
//! edges, and the band that holds a frequency.
//!
//! Status: planned. Row `FRACTIONAL-OCTAVE-BANDS` writes this module and its test file
//! `tests/bands.rs`, and sets `status: implemented` in `spec/bands.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn exact_centre_frequency<T: Float>(fraction: u32, index: i32) -> Result<T, Error>
//! pub fn band_edges<T: Float>(fraction: u32, index: i32) -> Result<Band<T>, Error>
//! pub fn band_index<T: Float>(fraction: u32, frequency: T) -> Result<i32, Error>
//! ```
//!
//! `fraction` is `b` of a `1/b`-octave band (1 for octaves, 3 for third octaves); `index` is
//! the band number `x`, with band 0 at the reference frequency 1000 (hertz). The octave ratio
//! is `G = 10^(3/10)`. The exact mid-band frequency is `1000 G^(x/b)` for an odd `b` and
//! `1000 G^((2x + 1)/(2b))` for an even `b`; the band edges are the mid-band frequency times
//! `G^(-1/(2b))` and `G^(1/(2b))`. `Band` is `crate::Band` (`src/types.rs`).
//!
//! Inputs, checked first in the order of the arguments: `fraction` at least 1, else
//! `Error::InvalidInput` `"fraction"`; `frequency` finite and greater than 0, else
//! `Error::InvalidInput` `"frequency"` (`crate::error::check_positive`).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). `bf = T::from_u32(fraction)`, `xf = T::from_i32(index)`:
//!
//! ```text
//! odd b:   p = (3 xf) / (10 bf)
//! even b:  p = (3 (2 xf + 1)) / (20 bf)
//! h = 3 / (20 bf)
//! centre = 1000 exp10(p);   lower = 1000 exp10(p - h);   upper = 1000 exp10(p + h)
//! ```
//!
//! A result that is not finite or is below `T::MIN_POSITIVE` gives `Error::NoValue` (for
//! `band_edges`: any of the three fields). `band_index`: `t = ((10 bf) / 3) log10(frequency /
//! 1000)`; `x0 = floor(t + 1/2)` for an odd `b`, `x0 = floor(t)` for an even `b`, with
//! `Float::floor_to_i32` (`None` gives `Error::NoValue`); then the edges of band `x0` by the
//! method above: `frequency < lower` gives `x0 - 1`, `frequency >= upper` gives `x0 + 1`, else
//! `x0` (an overflow of the `i32` gives `Error::NoValue`). A band holds its lower edge and not
//! its upper edge.
