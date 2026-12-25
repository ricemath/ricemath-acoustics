//! Fractional-octave bands with the base-10 octave ratio: exact mid-band frequencies, band
//! edges, and the band that holds a frequency.
//!
//! Row `FRACTIONAL-OCTAVE-BANDS`; spec `spec/bands.yaml`; tests `tests/bands.rs`.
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
//! `Float::floor_to_i32` (`None` gives `Error::NoValue`); then the edges of bands `x0` and
//! `x0 + 1` by the method above: `frequency < lower(x0)` gives `x0 - 1`,
//! `frequency >= lower(x0 + 1)` gives `x0 + 1`, else `x0` (an overflow of the `i32`, or no
//! value for the edges of either band, gives `Error::NoValue`). A band holds its own lower
//! edge; the upper edge is not used, because the rounded upper edge of a band and the rounded
//! lower edge of the next band can overlap or leave a gap.

use crate::error::{Error, check_positive, invalid, value};
use crate::{Band, Float};

fn check_fraction(fraction: u32) -> Result<(), Error> {
    if fraction == 0 {
        Err(invalid("fraction", "must be at least 1"))
    } else {
        Ok(())
    }
}

fn exponent<T: Float>(fraction: u32, index: i32) -> T {
    let bf = T::from_u32(fraction);
    let xf = T::from_i32(index);
    let three = T::from_u32(3);
    if fraction % 2 == 1 {
        (three * xf) / (T::TEN * bf)
    } else {
        (three * (T::TWO * xf + T::ONE)) / (T::from_u32(20) * bf)
    }
}

/// A double-length number `hi + lo` with `|lo|` at most half an ulp of `hi`.
type Dd<T> = (T, T);

fn two_sum<T: Float>(a: T, b: T) -> Dd<T> {
    let s = a + b;
    let bb = s - a;
    (s, (a - (s - bb)) + (b - bb))
}

fn split<T: Float>(a: T) -> Dd<T> {
    let shift = T::MANTISSA_DIGITS.div_ceil(2);
    let factor = T::from_u32(1_u32 << shift) + T::ONE;
    let t = factor * a;
    let hi = t - (t - a);
    (hi, a - hi)
}

fn two_prod<T: Float>(a: T, b: T) -> Dd<T> {
    let p = a * b;
    let (ah, al) = split(a);
    let (bh, bl) = split(b);
    (p, ((ah * bh - p) + ah * bl + al * bh) + al * bl)
}

fn dd_add<T: Float>(a: Dd<T>, b: Dd<T>) -> Dd<T> {
    let (s, e) = two_sum(a.0, b.0);
    two_sum(s, e + a.1 + b.1)
}

fn dd_mul<T: Float>(a: Dd<T>, b: Dd<T>) -> Dd<T> {
    let (p, e) = two_prod(a.0, b.0);
    two_sum(p, e + (a.0 * b.1 + a.1 * b.0))
}

fn dd_div<T: Float>(a: Dd<T>, d: T) -> Dd<T> {
    let q = a.0 / d;
    let (p, e) = two_prod(q, d);
    two_sum(q, (((a.0 - p) - e) + a.1) / d)
}

/// `v` as a double-length number (exact while `v` fits the double length).
fn dd_from_u64<T: Float>(v: u64) -> Dd<T> {
    let high = u32::try_from(v >> 32).unwrap_or(u32::MAX);
    let low = u32::try_from(v & 0xFFFF_FFFF).unwrap_or(0);
    let shift = T::from_u32(1 << 16) * T::from_u32(1 << 16);
    two_sum(T::from_u32(high) * shift, T::from_u32(low))
}

/// `exp(r)` by its Taylor series in double length; `|r|` is at most about 2.4.
fn dd_exp_series<T: Float>(r: Dd<T>) -> Dd<T> {
    let mut sum = (T::ONE, T::ZERO);
    let mut term = (T::ONE, T::ZERO);
    for k in 1..=40 {
        term = dd_div(dd_mul(term, r), T::from_u32(k));
        sum = dd_add(sum, term);
    }
    sum
}

/// `ln(c)` in double length from the nearest `T` value `hi` of it: one Newton step
/// `lo = (c - exp(hi)) / c`.
fn dd_log_constant<T: Float>(hi: T, c: T) -> Dd<T> {
    let v = dd_exp_series((hi, T::ZERO));
    let d = dd_add((c, T::ZERO), (-v.0, -v.1));
    two_sum(hi, (d.0 + d.1) / c)
}

fn scale_by_power_of_two<T: Float>(mut v: T, k: i32) -> T {
    let (up, down) = (T::from_u32(1 << 16), T::ONE / T::from_u32(1 << 16));
    let mut k = k;
    while k >= 16 {
        v = v * up;
        k -= 16;
    }
    while k <= -16 {
        v = v * down;
        k += 16;
    }
    while k > 0 {
        v = v * T::TWO;
        k -= 1;
    }
    while k < 0 {
        v = v * T::HALF;
        k += 1;
    }
    v
}

/// `10^(numerator / denominator)` as `2^k (hi + lo)` with `hi + lo` near 1, evaluated in
/// double length so that the rounding of the exponent and of `exp10` does not move the
/// result by an ulp; `None` when the power is far outside the range of every type.
fn power_of_ten<T: Float>(numerator: i64, denominator: i64) -> Option<(i32, Dd<T>)> {
    let n = numerator.div_euclid(denominator);
    let m = numerator.rem_euclid(denominator);
    let n = i32::try_from(n).ok().filter(|n| n.unsigned_abs() <= 400)?;
    let ln10 = dd_log_constant(T::LN_10, T::TEN);
    let ln2 = dd_log_constant(T::from_f64(core::f64::consts::LN_2), T::TWO);
    let denominator = dd_from_u64::<T>(denominator.unsigned_abs());
    let fraction = dd_div(dd_from_u64(m.unsigned_abs()), denominator.0 + denominator.1);
    let z = dd_mul(dd_add((T::from_i32(n), T::ZERO), fraction), ln10);
    let k = (z.0 / ln2.0 + T::HALF).floor_to_i32()?;
    let kl = dd_mul((T::from_i32(k), T::ZERO), ln2);
    let r = dd_add(z, (-kl.0, -kl.1));
    Some((k, dd_exp_series(r)))
}

/// The exponent `numerator / (20 fraction)` of `1000 G^(...)` for the centre (`edge` false)
/// or the lower edge (`edge` true) of band `index`, with the 1000 folded in.
fn exponent_ratio(fraction: u32, index: i32, edge: bool) -> (i64, i64) {
    let b = i64::from(fraction);
    let x = i64::from(index);
    let odd = i64::from(fraction % 2 == 1);
    let centre = 6 * x + 3 * (1 - odd);
    let numerator = if edge { centre - 3 } else { centre };
    (numerator + 60 * b, 20 * b)
}

/// True when `frequency` is below the exact lower edge of band `index`.
fn below_lower_edge<T: Float>(fraction: u32, index: i32, frequency: T) -> Option<bool> {
    let (numerator, denominator) = exponent_ratio(fraction, index, true);
    let (k, y) = power_of_ten::<T>(numerator, denominator)?;
    let g = scale_by_power_of_two(frequency, -k);
    Some((g - y.0) - y.1 < T::ZERO)
}

fn normal_frequency<T: Float>(frequency: T) -> Result<T, Error> {
    let frequency = value(frequency)?;
    if frequency < T::MIN_POSITIVE {
        Err(Error::NoValue {
            reason: "the frequency is below the smallest normal value of the type",
        })
    } else {
        Ok(frequency)
    }
}

/// Withdrawn: no free source was found for the band rule with an even fraction and for the rule that a band holds its lower edge. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).
///
/// Tells you the exact middle frequency of one octave or fractional-octave band. Use it to label
/// the bands of a spectrum.
///
/// The exact mid-band frequency in hertz of band `index` of a `1/fraction` octave.
///
/// # Usage
///
/// Use this for an exact band centre in Hz; use [`band_edges`] for all three frequencies.
/// `fraction` is at least 1 (1 for octaves, 3 for third octaves); `index` is any `i32`.
/// The base-10 octave ratio is `G = 10^(3/10)`, with a 1000 Hz reference.
/// Odd fractions use `1000 G^(index/fraction)`; even fractions use
/// `1000 G^((2 index + 1)/(2 fraction))`, so index 0 is not always 1000 Hz.
/// These are exact centres, not nominal preferred frequencies; `f32` has a smaller normal range
/// than `f64`, so use `f64` when extreme indices exceed the `f32` range.
///
/// # Errors
///
/// [`Error::InvalidInput`] for zero `fraction`. [`Error::NoValue`] if the frequency is
/// nonfinite or below the smallest normal value of `T`.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::exact_centre_frequency;
/// let f = exact_centre_frequency::<f64>(3, 0).unwrap();
/// assert_eq!(f.to_bits(), 1000.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// [`band_edges`] returns this value together with the two edges. [`band_index`] finds the band of
/// a measured frequency. See [octave band](https://en.wikipedia.org/wiki/Octave_band).
///
/// # See also
///
/// - [`band_edges`]: lower edge, centre and upper edge together.
/// - [`band_index`]: find the index from a frequency.
///
/// Citation: `spec/bands.yaml` (IEC 61260-1; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
pub fn exact_centre_frequency<T: Float>(fraction: u32, index: i32) -> Result<T, Error> {
    if true { return Err(Error::NoValue { reason: "withdrawn" }); } // TEMP-PROOF
    // Closed by the owner's decision of 2026-12-25. Do not work on this. See docs/WITHDRAWN.md.
    check_fraction(fraction)?;
    let (numerator, denominator) = exponent_ratio(fraction, index, false);
    match power_of_ten::<T>(numerator, denominator) {
        Some((k, y)) => normal_frequency(scale_by_power_of_two(y.0 + y.1, k)),
        None if numerator > 0 => normal_frequency(T::INFINITY),
        None => normal_frequency(T::ZERO),
    }
}

/// Withdrawn: no free source was found for the band rule with an even fraction and for the rule that a band holds its lower edge. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).
///
/// Tells you the lowest, the middle and the highest frequency of one octave or fractional-octave
/// band. Use it to know which sounds the band covers.
///
/// The lower edge, centre and upper edge in hertz of a `1/fraction`-octave band.
///
/// # Usage
///
/// Use this for the lower edge, centre and upper edge in Hz; use [`exact_centre_frequency`]
/// when you only need the centre. `fraction` is at least 1; `index` is any `i32`.
/// For centre exponent `p` and `h = 3/(20 fraction)`, the fields are
/// `1000 exp10(p - h)`, `1000 exp10(p)` and `1000 exp10(p + h)`.
/// These are base-10 bands, not base-2 bands or nominal preferred frequencies.
/// Use [`band_index`] for membership: a rounded upper edge may differ from the next lower edge.
/// Use `f64` if a field falls outside the finite normal range of `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for zero `fraction`. [`Error::NoValue`] if any field is
/// nonfinite or below the smallest normal value of `T`.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::band_edges;
/// let band = band_edges::<f64>(3, 0).unwrap();
/// assert!(band.lower < band.centre && band.centre < band.upper);
/// assert_eq!(band.centre.to_bits(), 1000.0_f64.to_bits());
/// ```
///
/// # How it fits
///
/// Find the band number with [`band_index`]. [`exact_centre_frequency`] gives only the middle.
/// [`band_filter`] designs a filter for the same band. See [octave
/// band](https://en.wikipedia.org/wiki/Octave_band).
///
/// # See also
///
/// - [`exact_centre_frequency`]: just the exact mid-band frequency.
/// - [`band_index`]: determine membership using adjacent lower edges.
///
/// Citation: `spec/bands.yaml` (IEC 61260-1; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
pub fn band_edges<T: Float>(fraction: u32, index: i32) -> Result<Band<T>, Error> {
    if true { return Err(Error::NoValue { reason: "withdrawn" }); } // TEMP-PROOF
    // Closed by the owner's decision of 2026-12-25. Do not work on this. See docs/WITHDRAWN.md.
    check_fraction(fraction)?;
    let p = exponent::<T>(fraction, index);
    let h = T::from_u32(3) / (T::from_u32(20) * T::from_u32(fraction));
    let reference = T::from_u32(1000);
    Ok(Band {
        lower: normal_frequency(reference * (p - h).exp10())?,
        centre: normal_frequency(reference * p.exp10())?,
        upper: normal_frequency(reference * (p + h).exp10())?,
    })
}

/// Withdrawn: no free source was found for the band rule with an even fraction and for the rule that a band holds its lower edge. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).
///
/// Tells you which octave or fractional-octave band holds a frequency. Use it to sort measured
/// frequencies into bands.
///
/// The index of the `1/fraction`-octave band holding `frequency` in hertz.
///
/// # Usage
///
/// Use this to find the base-10 band containing a frequency; use [`band_edges`] for its limits.
/// `fraction` is at least 1; `frequency` is in Hz, finite and strictly positive.
/// Band `x` holds `lower(x) <= frequency < lower(x + 1)`, using [`band_edges`].
/// A shared lower boundary belongs to the higher band; do not classify using rounded upper edges.
/// The logarithmic estimate is corrected once against adjacent lower edges.
/// Use `f64` when needed edges fall outside the finite normal range of `f32`;
/// values close to a boundary can select different bands after rounding to `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for zero `fraction` or a nonfinite or nonpositive `frequency`.
/// [`Error::NoValue`] if the estimate or a corrected index is outside `i32`, or any field
/// of either band needed for correction is nonfinite or below the smallest normal value of `T`.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::band_index;
/// let index = band_index(3, 1000.0_f64).unwrap();
/// assert_eq!(index, 0);
/// ```
///
/// # How it fits
///
/// Pass the result to [`band_edges`] or [`exact_centre_frequency`]. It is their inverse. See
/// [octave band](https://en.wikipedia.org/wiki/Octave_band).
///
/// # See also
///
/// - [`band_edges`]: frequencies of the selected band.
/// - [`exact_centre_frequency`]: centre frequency from an index.
///
/// Citation: `spec/bands.yaml` (IEC 61260-1; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
pub fn band_index<T: Float>(fraction: u32, frequency: T) -> Result<i32, Error> {
    if true { return Err(Error::NoValue { reason: "withdrawn" }); } // TEMP-PROOF
    // Closed by the owner's decision of 2026-12-25. Do not work on this. See docs/WITHDRAWN.md.
    check_fraction(fraction)?;
    check_positive("frequency", frequency)?;
    let t = ((T::TEN * T::from_u32(fraction)) / T::from_u32(3))
        * (frequency / T::from_u32(1000)).log10();
    let estimate = if fraction % 2 == 1 { t + T::HALF } else { t };
    let out_of_range = Error::NoValue {
        reason: "the band index is outside the range of i32",
    };
    let index = estimate.floor_to_i32().ok_or(out_of_range)?;
    let above = index.checked_add(1).ok_or(out_of_range)?;
    // The rounded edges only check that both bands have values; the comparison uses the
    // exact edges, so a frequency 1 ulp from a rounded edge is not put in the neighbour band.
    band_edges::<T>(fraction, index)?;
    band_edges::<T>(fraction, above)?;
    let below = below_lower_edge(fraction, index, frequency).ok_or(out_of_range)?;
    let above_next = !below_lower_edge(fraction, above, frequency).ok_or(out_of_range)?;
    if below {
        index.checked_sub(1).ok_or(out_of_range)
    } else if above_next {
        Ok(above)
    } else {
        Ok(index)
    }
}

type Cx<T> = (T, T);

fn cmul<T: Float>(a: Cx<T>, b: Cx<T>) -> Cx<T> {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

fn cdiv<T: Float>(a: Cx<T>, b: Cx<T>) -> Cx<T> {
    let d = b.0 * b.0 + b.1 * b.1;
    ((a.0 * b.0 + a.1 * b.1) / d, (a.1 * b.0 - a.0 * b.1) / d)
}

/// One square root of `a`; the other root is its negative.
fn csqrt<T: Float>(a: Cx<T>) -> Cx<T> {
    let m = (a.0 * a.0 + a.1 * a.1).sqrt();
    if m <= T::ZERO {
        (T::ZERO, T::ZERO)
    } else if a.0 >= T::ZERO {
        let r = ((m + a.0) * T::HALF).sqrt();
        (r, a.1 / (T::TWO * r))
    } else {
        let i = ((m - a.0) * T::HALF).sqrt();
        (a.1 / (T::TWO * i), i)
    }
}

/// Withdrawn: depends on the withdrawn band functions. See [docs/WITHDRAWN.md](../docs/WITHDRAWN.md).
///
/// Designs a band-pass filter for one octave or fractional-octave band. Use it to cut one band out
/// of a sampled signal.
///
/// Designs a Butterworth band-pass filter of a fractional-octave band as second-order sections.
///
/// # Usage
///
/// Use this to filter a sampled signal in one `1/fraction`-octave band; the band is given
/// as for [`band_edges`]. The filter is a bilinear transform of a Butterworth low-pass of
/// `order` (1 to 4) with prewarped band edges, so the response is -10 log10(2) dB at both
/// edges and 0 dB at the bilinear image of the geometric centre. The result has `order`
/// sections `[b0, b1, b2, 1, a1, a2]` with `b = g[1, 0, -1]`; `g` is in section 0 only. The
/// rows go to [`crate::weighting::sos_response_db`] and [`crate::weighting::sos_filter`].
/// Output slots after the first `order` rows stay as they are.
///
/// # Errors
///
/// [`Error::InvalidInput`] in this order: `"fraction"` (zero), `"order"` (not in 1 to 4),
/// `"sample_rate"` (not finite and positive, or at most twice the upper band edge), `"sos"`
/// (shorter than `order`). [`Error::NoValue`] if a band edge or a coefficient is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::bands::band_filter;
/// let mut sos = [[0.0_f64; 6]; 2];
/// let n = band_filter(3, 0, 2, 48000.0, &mut sos).unwrap();
/// assert_eq!(n, 2);
/// assert!(sos[0][5] < 1.0);
/// ```
///
/// # How it fits
///
/// The band edges are the ones of [`band_edges`]. Check the design with
/// [`crate::weighting::sos_response_db`] and apply it with [`crate::weighting::sos_filter`]. The
/// method is a [Butterworth filter](https://en.wikipedia.org/wiki/Butterworth_filter) with the
/// [bilinear transform](https://en.wikipedia.org/wiki/Bilinear_transform).
///
/// # See also
///
/// - [`band_edges`]: the edges of the band.
/// - [`crate::weighting::sos_response_db`]: the magnitude response of the rows.
///
/// Citation: `spec/band_filters.yaml` (Butterworth bilinear; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
pub fn band_filter<T: Float>(
    fraction: u32,
    index: i32,
    order: u32,
    sample_rate: T,
    sos: &mut [[T; 6]],
) -> Result<usize, Error> {
    if true { return Err(Error::NoValue { reason: "withdrawn" }); } // TEMP-PROOF
    // Closed by the owner's decision of 2026-12-25. Do not work on this. See docs/WITHDRAWN.md.
    check_fraction(fraction)?;
    if !(1..=4).contains(&order) {
        return Err(invalid("order", "must be 1 to 4"));
    }
    check_positive("sample_rate", sample_rate)?;
    let band = band_edges::<T>(fraction, index)?;
    if band.upper >= sample_rate * T::HALF {
        return Err(invalid(
            "sample_rate",
            "must exceed twice the upper band edge",
        ));
    }
    let n = usize::try_from(order).map_err(|_| invalid("order", "must be 1 to 4"))?;
    let rows = sos
        .get_mut(..n)
        .ok_or_else(|| invalid("sos", "must hold order sections"))?;
    let two_fs = T::TWO * sample_rate;
    let warp = |f: T| {
        let x = T::PI * (f / sample_rate);
        two_fs * x.sin() / x.cos()
    };
    let (w1, w2) = (warp(band.lower), warp(band.upper));
    let w0 = (w1 * w2).sqrt();
    let half_bw = (w2 - w1) * T::HALF;
    let nf = T::from_u32(order);
    // Image of w0 on the unit circle: tan(omega/2) = w0 / (2 fs).
    let t = w0 / two_fs;
    let (c, s) = (
        (T::ONE - t * t) / (T::ONE + t * t),
        T::TWO * t / (T::ONE + t * t),
    );
    let mut gain = T::ONE;
    for (k, row) in (1..=order).zip(rows.iter_mut()) {
        let angle = T::PI * T::from_u32(2 * k + order - 1) / (T::TWO * nf);
        let q = (angle.cos() * half_bw, angle.sin() * half_bw);
        let r = csqrt::<T>({
            let d = cmul(q, q);
            (d.0 - w0 * w0, d.1)
        });
        let (s1, s2) = ((q.0 + r.0, q.1 + r.1), (q.0 - r.0, q.1 - r.1));
        let pole = if s1.1 > s2.1 { s1 } else { s2 };
        let z = cdiv((two_fs + pole.0, pole.1), (two_fs - pole.0, -pole.1));
        let (a1, a2) = (-T::TWO * z.0, z.0 * z.0 + z.1 * z.1);
        let (re, im) = ((T::ONE + a2) * c + a1, (T::ONE - a2) * s);
        gain = gain * (re * re + im * im).sqrt() / (T::TWO * s);
        *row = [T::ONE, T::ZERO, -T::ONE, T::ONE, a1, a2];
    }
    if let Some(first) = rows.first_mut() {
        first[0] = gain;
        first[2] = -gain;
    }
    for row in rows.iter() {
        for &v in row {
            value(v)?;
        }
    }
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::{
        below_lower_edge, exact_centre_frequency, normal_frequency, power_of_ten,
        scale_by_power_of_two, two_prod,
    };

    #[test]
    fn two_prod_of_f32_values_is_the_exact_f64_product() {
        // Given f32 factors, when two_prod forms p + e, then p + e is the product, which is
        // exact in f64 (24 + 24 significand bits fit in 53).
        let mut state = 0x1234_5678_u32;
        for _ in 0..2000 {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let a = f32::from_bits(0x3f80_0000 | (state >> 9));
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let b = f32::from_bits(0x4000_0000 | (state >> 9));
            let (p, e) = two_prod(a, b);
            assert_eq!(
                f64::from(p) + f64::from(e),
                f64::from(a) * f64::from(b),
                "{a} {b}"
            );
        }
        // 1 + 2^-12 squared is 1 + 2^-11 + 2^-24: the last bit is only in the low part.
        let a = 1.0_f32 + 1.0 / 4096.0;
        assert_eq!(two_prod(a, a), (1.0 + 1.0 / 2048.0, 1.0 / 16_777_216.0));
    }

    #[test]
    fn scale_by_zero_keeps_the_largest_value() {
        // Given k = 0, when the largest finite value is scaled, then it is returned as is.
        assert_eq!(
            scale_by_power_of_two(f64::MAX, 0).to_bits(),
            f64::MAX.to_bits()
        );
        assert_eq!(
            scale_by_power_of_two(f32::MAX, 0).to_bits(),
            f32::MAX.to_bits()
        );
    }

    #[test]
    fn power_of_ten_rounds_the_binary_exponent_to_nearest() {
        // Given 10^1 = 2^3 * 1.25, when it is split, then k is 3 and y is 1.25.
        let (k, y) = power_of_ten::<f64>(1, 1).unwrap();
        assert_eq!(k, 3);
        assert!((y.0 + y.1 - 1.25).abs() < 1e-15);
        // Given 10^3 = 2^10 * 0.9765625, then k is 10.
        assert_eq!(power_of_ten::<f64>(3, 1).unwrap().0, 10);
    }

    #[test]
    fn an_exact_lower_edge_is_not_below_itself() {
        // Given the half-octave band 0, whose lower edge is 10^3 Hz exactly, when 1000 Hz is
        // tested, then it is not below the edge; the f64 value below it is.
        assert_eq!(below_lower_edge::<f64>(2, 0, 1000.0), Some(false));
        let below = f64::from_bits(1000.0_f64.to_bits() - 1);
        assert_eq!(below_lower_edge::<f64>(2, 0, below), Some(true));
    }

    #[test]
    fn centre_far_outside_the_range_overflows_up_and_underflows_down() {
        // Given an index far above and far below the range, when the centre is asked for,
        // then the high one reports overflow and the low one reports underflow.
        let high = exact_centre_frequency::<f64>(1, i32::MAX).unwrap_err();
        let low = exact_centre_frequency::<f64>(1, i32::MIN).unwrap_err();
        assert_eq!(high, normal_frequency(f64::INFINITY).unwrap_err());
        assert_eq!(low, normal_frequency(0.0_f64).unwrap_err());
        assert_ne!(high, low);
    }

    #[test]
    fn smallest_normal_value_is_accepted_and_the_value_below_it_is_not() {
        let at = normal_frequency(f64::MIN_POSITIVE).unwrap();
        assert_eq!(at.to_bits(), f64::MIN_POSITIVE.to_bits());
        let below = f64::from_bits(f64::MIN_POSITIVE.to_bits() - 1);
        assert!(normal_frequency(below).is_err());
    }
}
