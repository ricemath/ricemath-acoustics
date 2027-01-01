//! Programme loudness in LKFS (the same unit as LUFS): the K-weighting filter, momentary (400 ms)
//! and short-term (3 s) loudness, gated integrated loudness, channel weights for mono, stereo and
//! 5.1, and a stream form with a fixed memory ([`LoudnessMeter`]).
//!
//! The specification is in `spec/loudness.yaml` and the tests are in `tests/loudness.rs`.
//!
//! ```text
//! pub fn channel_weights<T: Float>(layout: Layout, weights: &mut [T]) -> Result<usize, Error>
//! pub fn k_weighting_design<T: Float>(sample_rate: T) -> Result<[[T; 6]; 2], Error>
//! pub fn segment_length<T: Float>(sample_rate: T) -> Result<usize, Error>
//! pub fn segment_powers<T: Float>(channels: &[&[T]], weights: &[T], sample_rate: T, state: &mut [[[T; 2]; 2]], out: &mut [T]) -> Result<usize, Error>
//! pub fn loudness_from_power<T: Float>(power: T) -> Result<T, Error>
//! pub fn loudness_from_power_u<T: Float>(power: T, power_u: T) -> Result<T, Error>
//! pub fn windowed_loudness<T: Float>(segments: &[T], window: usize, out: &mut [T]) -> Result<usize, Error>
//! pub fn momentary_loudness_series<T: Float>(segments: &[T], out: &mut [T]) -> Result<usize, Error>
//! pub fn short_term_loudness_series<T: Float>(segments: &[T], out: &mut [T]) -> Result<usize, Error>
//! pub fn integrated_loudness<T: Float>(segments: &[T]) -> Result<T, Error>
//! pub fn programme_loudness<T: Float>(channels: &[&[T]], layout: Layout, sample_rate: T, segments: &mut [T]) -> Result<T, Error>
//! ```
//!
//! Method (the facts of Recommendation ITU-R BS.1770-6, Annex 1, in our words; no text of it is
//! copied). Each channel goes through two filter stages (a high-shelf and a high-pass), the
//! K-weighting. The loudness of a block is `-0.691 + 10 log10(sum_c G_c m_c)` in LKFS, with
//! `m_c` the mean square of the filtered channel and `G_c` its weight: 1 for left, right and
//! centre, 1.41 for the two surround channels, and the low-frequency channel is left out.
//! Gating blocks have 400 ms and 75 percent overlap; an incomplete block at the end is not used.
//! A block at or below -70 LKFS is dropped; then a block at or below the loudness of the kept
//! blocks minus 10 is dropped; the powers (not the levels) of the rest are averaged.
//!
//! Our design: the signal is cut into segments of 100 ms (see [`segment_length`]); a segment holds
//! the weighted mean power of its samples, and a block is the mean of 4 successive segments, so
//! the hop of 100 ms gives the 75 percent overlap. The short-term loudness (3 s) is the mean of
//! 30 segments. The standard fixes the filter for 48 kHz; at another sample rate the filter gives
//! the same response as at 48 kHz. The poles are exact (they keep their time response) and the
//! numerator is a three-point fit. The largest error is 0.025 dB at 8000 Hz and 0.24 dB at
//! 4000 Hz. Below 4000 Hz the filter is less exact; below about 100 Hz it is not usable, because
//! the high-pass is near half the rate. This is our choice; the standard text was not read for
//! it. This library is not certified for any standard.
//!
//! Not in this module: the true-peak level and the loudness range (later rows).
//!
//! Units: samples are in any unit that is the same for all channels (full scale 1 is usual);
//! `sample_rate` in hertz; powers are mean squares of that unit; loudness in LKFS.
use crate::error::{Error, check_non_negative, check_positive, check_slice, invalid, value};
use crate::float::Float;

/// Number of segments in a gating block (400 ms).
const BLOCK: usize = 4;
/// Number of segments in the short-term window (3 s).
const SHORT: usize = 30;
/// Number of 0.1 LU bins of the stream form: from -70 to +40 LKFS.
const BINS: usize = 1100;
/// Most channels of a layout (5.1).
const MAX_CHANNELS: usize = 6;
/// Weights of left, right, centre, low frequency, left surround, right surround.
const WEIGHTS: [f64; MAX_CHANNELS] = [1.0, 1.0, 1.0, 0.0, 1.41, 1.41];
/// The 48 kHz stage 1 (high shelf): numerator then denominator.
const SHELF: [f64; 6] = [
    1.535_124_859_586_97,
    -2.691_696_189_406_38,
    1.198_392_810_852_85,
    1.0,
    -1.690_659_293_182_41,
    0.732_480_774_215_85,
];
/// The 48 kHz stage 2 (high-pass): numerator then denominator.
const HIGH_PASS: [f64; 6] = [
    1.0,
    -2.0,
    1.0,
    1.0,
    -1.990_047_454_833_98,
    0.990_072_250_366_21,
];

/// The channel layout of a programme; the order of the channels is the order of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    /// One channel: centre.
    Mono,
    /// Two channels: left, right.
    Stereo,
    /// Six channels: left, right, centre, low frequency, left surround, right surround.
    Surround51,
}

impl Layout {
    /// The number of channels of the layout (1, 2 or 6).
    ///
    /// # Usage
    /// Use it to size the `channels` slice of [`programme_loudness`].
    ///
    /// # See also
    /// [`channel_weights`].
    ///
    /// # Examples
    /// ```
    /// use ricemath_acoustics::loudness::Layout;
    /// assert_eq!(Layout::Surround51.channels(), 6);
    /// ```
    ///
    /// # References
    ///
    /// - definition: the equation is in the method section.
    /// - Method: `docs/methods/loudness.md#layout::channels`.
    #[must_use]
    pub const fn channels(self) -> usize {
        match self {
            Self::Mono => 1,
            Self::Stereo => 2,
            Self::Surround51 => 6,
        }
    }
}

/// A count as a float.
fn count_of<T: Float>(n: usize) -> T {
    T::from_u32(u32::try_from(n).unwrap_or(u32::MAX))
}

/// Writes the channel weights `G` of `layout` to the start of `weights`; returns how many.
///
/// Mono and stereo give 1 for each channel; 5.1 gives 1, 1, 1, 0, 1.41, 1.41 (the low-frequency
/// channel has weight 0, so it is left out).
///
/// # Usage
/// Pass the first `n` values as `weights` of [`segment_powers`].
///
/// # Errors
/// `InvalidInput`: `weights` is shorter than the number of channels.
///
/// # See also
/// [`programme_loudness`].
///
/// # Examples
/// ```
/// use ricemath_acoustics::loudness::{channel_weights, Layout};
/// let mut w = [0.0_f64; 6];
/// assert_eq!(channel_weights(Layout::Surround51, &mut w).unwrap(), 6);
/// assert!((w[4] - 1.41).abs() < 1e-15);
/// ```
///
/// Citation: `spec/loudness.yaml` (channel weights; read: direct, locator: Annex 1).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - ITU-R 2026, Annex 1, tables 1 to 3, equations 2 to 7 (constants; read: direct).
/// - Method: `docs/methods/loudness.md#channel_weights`.
pub fn channel_weights<T: Float>(layout: Layout, weights: &mut [T]) -> Result<usize, Error> {
    let n = layout.channels();
    if weights.len() < n {
        return Err(invalid("weights", "shorter than the number of channels"));
    }
    let table: [f64; MAX_CHANNELS] = match layout {
        Layout::Mono => [1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        Layout::Stereo => [1.0, 1.0, 0.0, 0.0, 0.0, 0.0],
        Layout::Surround51 => WEIGHTS,
    };
    for (dest, &g) in weights.iter_mut().zip(table.iter()).take(n) {
        *dest = T::from_f64(g);
    }
    Ok(n)
}

/// The pole angle of the 48 kHz shelf: `acos(-a1 / (2 sqrt(a2)))` (mpmath, 17 digits).
const SHELF_THETA: f64 = 0.156_962_436_773_335_45;
/// The pole angle of the 48 kHz high-pass: `acos(-a1 / (2 sqrt(a2)))` (mpmath, 17 digits).
const HIGH_PASS_THETA: f64 = 0.000_180_462_528_568_749_42;

/// The squared size `|d0 + d1 z + d2 z^2|^2` for `s = sin^2(pi f / fs)`.
fn poly_size<T: Float>(d: [T; 3], s: T) -> T {
    let (p, q) = (d[0] + d[1] + d[2], d[0] - d[1] + d[2]);
    p * p * (T::ONE - s) + q * q * s - T::from_f64(16.0) * d[0] * d[2] * s * (T::ONE - s)
}

/// One stage at the rate `fs` (not 48000), as a section `[b0, b1, b2, 1, a1, a2]`, in type `T`.
///
/// The poles of the 48 kHz section go to radius `a2^(k/2)` and angle `k theta` with
/// `k = 48000 / fs`; the numerator is fitted to the 48 kHz response (three points for the
/// shelf, one for the high-pass).
fn stage<T: Float>(table: [f64; 6], theta: f64, fs: T, shelf: bool) -> [T; 6] {
    let [b0, b1, b2, _, a1, a2] = table.map(T::from_f64);
    let k = T::from_f64(48_000.0) / fs;
    let a_new = [
        T::ONE,
        -T::TWO * a2.powf(k / T::TWO) * (k * T::from_f64(theta)).cos(),
        a2.powf(k),
    ];
    let m = fs.min(T::from_f64(48_000.0));
    let s_of = |f: T| {
        let x = (T::PI * f / fs).sin();
        x * x
    };
    let y_of = |f: T| {
        let x = (T::PI * f / T::from_f64(48_000.0)).sin();
        let big = x * x;
        poly_size([b0, b1, b2], big) / poly_size([T::ONE, a1, a2], big) * poly_size(a_new, s_of(f))
    };
    let f_hi = T::from_f64(0.45) * m;
    if !shelf {
        let g = y_of(f_hi).sqrt() / (T::from_f64(4.0) * s_of(f_hi));
        return [g, -T::TWO * g, g, T::ONE, a_new[1], a_new[2]];
    }
    let f_lo = T::from_f64(0.15) * m;
    let (y0, ya, yb) = (y_of(T::ZERO), y_of(f_lo), y_of(f_hi));
    let (sa, sb) = (s_of(f_lo), s_of(f_hi));
    let ra = (ya - y0 * (T::ONE - sa)) / sa;
    let rb = (yb - y0 * (T::ONE - sb)) / sb;
    let c2 = (ra - rb) / (T::from_f64(4.0) * (sb - sa));
    let c1 = (ra - T::from_f64(4.0) * c2 * (T::ONE - sa)).max(T::ZERO);
    let w = (y0.sqrt() + c1.sqrt()) / T::TWO;
    let n0 = (w + (w * w + c2).max(T::ZERO).sqrt()) / T::TWO;
    let n1 = (y0.sqrt() - c1.sqrt()) / T::TWO;
    let n2 = -c2 / (T::from_f64(4.0) * n0);
    [n0, n1, n2, T::ONE, a_new[1], a_new[2]]
}

/// The two K-weighting sections for `sample_rate`: the shelf, then the high-pass.
///
/// Each section is `[b0, b1, b2, 1, a1, a2]` for the transposed direct form II of
/// [`crate::weighting::sos_filter`]. At exactly 48000 Hz the result is the table of the
/// standard (the digits of its tables 1 and 2). At another rate each 48 kHz section is changed to
/// the new rate: the poles keep their time response (radius `a2^(k/2)`, angle `k theta`, with
/// `k = 48000 / fs`) and the numerator is fitted so that the response equals the 48 kHz response
/// at three frequencies (shelf) or one (high-pass). The work is in `f64`, rounded once to `T`.
///
/// # Usage
/// Call it once for a sample rate; the two sections together have a gain of 0.691 dB at 997 Hz
/// and 48 kHz.
///
/// # Errors
/// `InvalidInput`: `sample_rate` not finite and positive.
/// `NoValue`: a coefficient is not finite.
///
/// # See also
/// [`crate::weighting::sos_response_db`], [`programme_loudness`].
///
/// # Examples
/// ```
/// use ricemath_acoustics::loudness::k_weighting_design;
/// let sos = k_weighting_design(48000.0_f64).unwrap();
/// assert!((sos[1][4] + 1.99004745483398).abs() < 1e-14);
/// ```
///
/// Above 48 kHz: for a sample rate above 48 kHz the library uses K-weighting sections for that rate and no low-pass filter; if the recording can have content above 24 kHz, change it to 48 kHz first.
///
/// Citation: `spec/loudness.yaml` (filter tables; read: direct, locator: Annex 1, tables 1 and 2).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - ITU-R 2026, Annex 1, tables 1 to 3, equations 2 to 7 (constants; read: direct).
/// - Method: `docs/methods/loudness.md#k_weighting_design`.
pub fn k_weighting_design<T: Float>(sample_rate: T) -> Result<[[T; 6]; 2], Error> {
    check_positive("sample_rate", sample_rate)?;
    let at_reference = (sample_rate - T::from_f64(48_000.0)).abs() <= T::ZERO;
    let fs = sample_rate.to_f64();
    let make = |table: [f64; 6], theta: f64, shelf: bool| -> Result<[T; 6], Error> {
        let s = if at_reference {
            table.map(T::from_f64)
        } else {
            stage(table, theta, fs, shelf).map(T::from_f64)
        };
        for v in s {
            value(v)?;
        }
        Ok(s)
    };
    Ok([
        make(SHELF, SHELF_THETA, true)?,
        make(HIGH_PASS, HIGH_PASS_THETA, false)?,
    ])
}

/// The number of samples in a segment of 100 ms: `round(0.1 sample_rate)`.
///
/// # Usage
/// A block of 400 ms has 4 segments. The count of segments is the length of the input divided
/// by this number, rounded down.
///
/// # Errors
/// `InvalidInput`: `sample_rate` not finite and positive, or below 5 Hz (the segment would have no
/// sample), or above 2e9.
///
/// # See also
/// [`segment_powers`].
///
/// # Examples
/// ```
/// use ricemath_acoustics::loudness::segment_length;
/// assert_eq!(segment_length(48000.0_f64).unwrap(), 4800);
/// ```
///
/// Citation: `spec/loudness.yaml` (our segment design; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - definition: the equation is in the method section.
/// - Method: `docs/methods/loudness.md#segment_length`.
pub fn segment_length<T: Float>(sample_rate: T) -> Result<usize, Error> {
    check_positive("sample_rate", sample_rate)?;
    let r = (sample_rate * T::from_f64(0.1) + T::HALF).floor();
    let n = r
        .floor_to_i32()
        .and_then(|v| usize::try_from(v).ok())
        .filter(|&v| v >= 1);
    n.ok_or(invalid("sample_rate", "must be from 5 Hz to 2e9 Hz"))
}

/// One filter step of the two sections for one sample.
fn k_step<T: Float>(sos: &[[T; 6]; 2], st: &mut [[T; 2]; 2], x: T) -> T {
    let mut v = x;
    for (r, s) in sos.iter().zip(st.iter_mut()) {
        let y = r[0] * v + s[0];
        s[0] = r[1] * v - r[4] * y + s[1];
        s[1] = r[2] * v - r[5] * y;
        v = y;
    }
    v
}

/// The weighted mean power of each whole segment of 100 ms of a programme.
///
/// Segment `k` is `sum_c G_c mean(y_c^2)` over its samples, with `y_c` the K-weighted channel.
/// Returns the number of segments written to `out`; samples after the last whole segment are not
/// used. The first sample starts the first segment.
///
/// # Usage
/// `channels` holds one slice per channel, all of the same length; `weights` one weight per
/// channel (see [`channel_weights`]; weight 0 skips a channel). `state` holds the filter memory
/// of each channel; start it with zeros. Pass `out` with at least `len / segment_length` entries.
///
/// # Errors
/// `InvalidInput`: no channels, `weights` or `state` of the wrong length, a weight not finite and
/// at least 0, channels of different length or with a nonfinite sample, `out` too short, a bad
/// `sample_rate`.
/// `NoValue`: fewer samples than one segment, or an overflow.
///
/// # See also
/// [`integrated_loudness`], [`momentary_loudness_series`], [`programme_loudness`].
///
/// # Examples
/// ```
/// use ricemath_acoustics::loudness::segment_powers;
/// let x = [0.0_f64; 9600];
/// let mut state = [[[0.0_f64; 2]; 2]; 1];
/// let mut out = [0.0_f64; 2];
/// let n = segment_powers(&[&x[..]], &[1.0], 48000.0, &mut state, &mut out).unwrap();
/// assert_eq!(n, 2);
/// ```
///
/// Above 48 kHz: for a sample rate above 48 kHz the library uses K-weighting sections for that rate and no low-pass filter; if the recording can have content above 24 kHz, change it to 48 kHz first.
///
/// Citation: `spec/loudness.yaml` (equation of the block loudness; read: direct, locator: Annex 1).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - ITU-R 2026, Annex 1, tables 1 to 3, equations 2 to 7 (formula; read: direct).
/// - Method: `docs/methods/loudness.md#segment_powers`.
pub fn segment_powers<T: Float>(
    channels: &[&[T]],
    weights: &[T],
    sample_rate: T,
    state: &mut [[[T; 2]; 2]],
    out: &mut [T],
) -> Result<usize, Error> {
    let first = channels
        .first()
        .ok_or(invalid("channels", "must not be empty"))?;
    if weights.len() != channels.len() || state.len() < channels.len() {
        return Err(invalid("weights", "one weight and one state per channel"));
    }
    for &w in weights {
        check_non_negative("weights", w)?;
    }
    for ch in channels {
        check_slice("channels", ch)?;
        if ch.len() != first.len() {
            return Err(invalid("channels", "all channels need the same length"));
        }
    }
    if state.iter().flatten().flatten().any(|v| !v.is_finite()) {
        return Err(invalid("state", "must be finite"));
    }
    let seg = segment_length(sample_rate)?;
    let n = first.len() / seg;
    if n == 0 {
        return Err(Error::NoValue {
            reason: "fewer samples than one segment of 100 ms",
        });
    }
    if out.len() < n {
        return Err(invalid("out", "too short"));
    }
    let sos = k_weighting_design(sample_rate)?;
    let seg_f = count_of::<T>(seg);
    let mut acc = T::ZERO;
    let mut k = 0;
    for i in 0..n * seg {
        for ((ch, &w), st) in channels.iter().zip(weights).zip(state.iter_mut()) {
            if w > T::ZERO {
                let y = k_step(&sos, st, ch.get(i).copied().unwrap_or(T::ZERO));
                acc = acc + w * y * y;
            }
        }
        if (i + 1) % seg == 0 {
            if let Some(dest) = out.get_mut(k) {
                *dest = value(acc / seg_f)?;
            }
            acc = T::ZERO;
            k += 1;
        }
    }
    Ok(n)
}

/// The loudness in LKFS of a mean power: `-0.691 + 10 log10(power)`.
///
/// # Usage
/// `power` is the weighted sum of the mean squares of the K-weighted channels.
///
/// # Errors
/// `InvalidInput`: `power` not finite or negative.
/// `NoValue`: `power` is 0 (silence has no loudness).
///
/// # See also
/// [`loudness_from_power_u`], [`integrated_loudness`].
///
/// # Examples
/// ```
/// use ricemath_acoustics::loudness::loudness_from_power;
/// // A full-scale sine in one front channel has power 0.5 (before the filter gain).
/// let l = loudness_from_power(0.5_f64).unwrap();
/// assert!((l + 3.701).abs() < 1e-3);
/// ```
///
/// Citation: `spec/loudness.yaml` (loudness equation; read: direct, locator: Annex 1).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - ITU-R 2026, Annex 1, tables 1 to 3, equations 2 to 7 (formula; read: direct).
/// - Method: `docs/methods/loudness.md#loudness_from_power`.
pub fn loudness_from_power<T: Float>(power: T) -> Result<T, Error> {
    check_non_negative("power", power)?;
    if power <= T::ZERO {
        return Err(Error::NoValue {
            reason: "silence has no loudness",
        });
    }
    value(T::from_f64(-0.691) + T::TEN * power.log10())
}

/// The standard uncertainty in LKFS of a loudness that comes from the uncertainty of the power:
/// `u_L = (10 / ln 10) u_P / P` (first order).
///
/// # Usage
/// Add it in quadrature to other uncertainties of the same loudness.
///
/// # Errors
/// `InvalidInput`: `power` not finite and positive, or `power_u` not finite and at least 0.
///
/// # See also
/// [`loudness_from_power`].
///
/// # Examples
/// ```
/// use ricemath_acoustics::loudness::loudness_from_power_u;
/// let u = loudness_from_power_u(1.0_f64, 0.1).unwrap();
/// assert!((u - 0.434294).abs() < 1e-6);
/// ```
///
/// Citation: `spec/loudness.yaml` (first-order propagation; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// Same as [`loudness_from_power`]: see the references there.
pub fn loudness_from_power_u<T: Float>(power: T, power_u: T) -> Result<T, Error> {
    check_positive("power", power)?;
    check_non_negative("power_u", power_u)?;
    value(T::TEN / T::LN_10 * (power_u / power))
}

/// The loudness of each window of `window` successive segments, in steps of one segment.
///
/// Returns the number of values written (`segments.len() - window + 1`). A window with power 0
/// gives negative infinity (silence).
///
/// # Usage
/// Use 4 segments for the momentary loudness (400 ms) and 30 for the short-term loudness (3 s);
/// see [`momentary_loudness_series`] and [`short_term_loudness_series`].
///
/// # Errors
/// `InvalidInput`: `window` is 0, a segment power not finite and at least 0, `out` too short.
/// `NoValue`: fewer segments than `window`.
///
/// # See also
/// [`segment_powers`].
///
/// # Examples
/// ```
/// use ricemath_acoustics::loudness::windowed_loudness;
/// let mut out = [0.0_f64; 3];
/// assert_eq!(windowed_loudness(&[1.0_f64, 1.0, 1.0, 1.0], 2, &mut out).unwrap(), 3);
/// assert!((out[0] + 0.691).abs() < 1e-12);
/// ```
///
/// Citation: `spec/loudness.yaml` (our window design; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - ITU-R 2026, Annex 1, tables 1 to 3, equations 2 to 7 (algorithm; read: direct).
/// - Method: `docs/methods/loudness.md#windowed_loudness`.
pub fn windowed_loudness<T: Float>(
    segments: &[T],
    window: usize,
    out: &mut [T],
) -> Result<usize, Error> {
    if window == 0 {
        return Err(invalid("window", "must be at least 1"));
    }
    for &s in segments {
        check_non_negative("segments", s)?;
    }
    if segments.len() < window {
        return Err(Error::NoValue {
            reason: "fewer segments than the window",
        });
    }
    let n = segments.len() - window + 1;
    if out.len() < n {
        return Err(invalid("out", "too short"));
    }
    for (w, dest) in segments.windows(window).zip(out.iter_mut()) {
        let p = w.iter().fold(T::ZERO, |a, &s| a + s) / count_of::<T>(window);
        *dest = if p <= T::ZERO {
            T::NEG_INFINITY
        } else {
            loudness_from_power(p)?
        };
    }
    Ok(n)
}

/// The momentary loudness (400 ms, 4 segments) at each segment from the fourth on.
///
/// # Usage
/// Pass the segment powers of [`segment_powers`]. Returns the number of values written.
///
/// # Errors
/// As [`windowed_loudness`] with a window of 4.
///
/// # See also
/// [`short_term_loudness_series`], [`LoudnessMeter::momentary`].
///
/// # Examples
/// ```
/// use ricemath_acoustics::loudness::momentary_loudness_series;
/// let mut out = [0.0_f64; 1];
/// assert_eq!(momentary_loudness_series(&[1.0_f64; 4], &mut out).unwrap(), 1);
/// ```
///
/// Citation: `spec/loudness.yaml` (momentary window; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - ITU-R 2026, Annex 1, tables 1 to 3, equations 2 to 7 (algorithm; read: direct).
/// - Method: `docs/methods/loudness.md#momentary_loudness_series`.
pub fn momentary_loudness_series<T: Float>(segments: &[T], out: &mut [T]) -> Result<usize, Error> {
    windowed_loudness(segments, BLOCK, out)
}

/// The short-term loudness (3 s, 30 segments) at each segment from the thirtieth on.
///
/// # Usage
/// Pass the segment powers of [`segment_powers`]. Returns the number of values written.
///
/// # Errors
/// As [`windowed_loudness`] with a window of 30.
///
/// # See also
/// [`momentary_loudness_series`], [`LoudnessMeter::short_term`].
///
/// # Examples
/// ```
/// use ricemath_acoustics::loudness::short_term_loudness_series;
/// let mut out = [0.0_f64; 1];
/// assert_eq!(short_term_loudness_series(&[1.0_f64; 30], &mut out).unwrap(), 1);
/// ```
///
/// Citation: `spec/loudness.yaml` (short-term window; read: none, locator: missing).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - ITU-R 2026, Annex 1, tables 1 to 3, equations 2 to 7 (algorithm; read: direct).
/// - Method: `docs/methods/loudness.md#short_term_loudness_series`.
pub fn short_term_loudness_series<T: Float>(segments: &[T], out: &mut [T]) -> Result<usize, Error> {
    windowed_loudness(segments, SHORT, out)
}

/// The mean power of the block that starts at segment `j`.
fn block_power<T: Float>(segments: &[T], j: usize) -> Option<T> {
    let w = segments.get(j..j + BLOCK)?;
    Some(w.iter().fold(T::ZERO, |a, &s| a + s) / count_of::<T>(BLOCK))
}

/// The power that a loudness of -70 LKFS has.
fn absolute_gate<T: Float>() -> T {
    T::from_f64(-6.9309).exp10()
}

/// The gated integrated loudness of a programme from its segment powers.
///
/// Blocks of 4 segments (400 ms, 75 percent overlap) are formed; a block at or below -70 LKFS is
/// dropped; then a block at or below the loudness of the kept blocks minus 10 LU is dropped; the
/// powers of the rest are averaged. Segments that do not fill a block are not used.
///
/// # Usage
/// Pass the first `n` values of [`segment_powers`]. For the whole chain in one call see
/// [`programme_loudness`].
///
/// # Errors
/// `InvalidInput`: a segment power not finite or negative.
/// `NoValue`: fewer than 4 segments, or no block above -70 LKFS.
///
/// # See also
/// [`LoudnessMeter::integrated`], [`loudness_from_power`].
///
/// # Examples
/// ```
/// use ricemath_acoustics::loudness::integrated_loudness;
/// // Six equal segments: the loudness of that power.
/// let l = integrated_loudness(&[0.01_f64; 6]).unwrap();
/// assert!((l + 20.691).abs() < 1e-12);
/// ```
///
/// Citation: `spec/loudness.yaml` (gating; read: direct, locator: Annex 1).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - ITU-R 2026, Annex 1, tables 1 to 3, equations 2 to 7 (algorithm; read: direct).
/// - Method: `docs/methods/loudness.md#integrated_loudness`.
pub fn integrated_loudness<T: Float>(segments: &[T]) -> Result<T, Error> {
    for &s in segments {
        check_non_negative("segments", s)?;
    }
    if segments.len() < BLOCK {
        return Err(Error::NoValue {
            reason: "fewer than 4 segments (400 ms)",
        });
    }
    let n = segments.len() - BLOCK + 1;
    let gate = absolute_gate::<T>();
    let (mut sum, mut count) = (T::ZERO, 0_usize);
    for j in 0..n {
        if let Some(z) = block_power(segments, j).filter(|&z| z > gate) {
            sum = sum + z;
            count += 1;
        }
    }
    if count == 0 {
        return Err(Error::NoValue {
            reason: "no block above -70 LKFS",
        });
    }
    let relative = sum / count_of::<T>(count) / T::TEN;
    let (mut sum, mut count) = (T::ZERO, 0_usize);
    for j in 0..n {
        if let Some(z) = block_power(segments, j).filter(|&z| z > gate && z > relative) {
            sum = sum + z;
            count += 1;
        }
    }
    loudness_from_power(value(sum / count_of::<T>(count))?)
}

/// The integrated loudness of a programme in one call.
///
/// Filters the channels, forms the segments in `segments` and gates them (see
/// [`segment_powers`] and [`integrated_loudness`]). `layout` gives the channel weights.
///
/// # Usage
/// `segments` is your work memory: `len / segment_length(sample_rate)` entries at least (for a
/// 3-minute programme at 48 kHz, 1800). `channels` holds one slice per channel of `layout`, in
/// the order of the layout. For a stream with fixed memory use [`LoudnessMeter`].
///
/// # Errors
/// `InvalidInput`: the number of channels differs from the layout, plus the errors of
/// [`segment_powers`].
/// `NoValue`: as [`integrated_loudness`].
///
/// # See also
/// [`LoudnessMeter`], [`channel_weights`].
///
/// # Examples
/// ```
/// use ricemath_acoustics::loudness::{programme_loudness, Layout};
/// // A 997 Hz sine of full scale in one front channel: -3.01 LKFS.
/// let x: Vec<f64> = (0..96000)
///     .map(|i| (2.0 * std::f64::consts::PI * 997.0 * f64::from(i) / 48000.0).sin())
///     .collect();
/// let mut work = [0.0_f64; 32];
/// let l = programme_loudness(&[&x[..]], Layout::Mono, 48000.0, &mut work).unwrap();
/// assert!((l + 3.01).abs() < 0.01);
/// ```
///
/// Above 48 kHz: for a sample rate above 48 kHz the library uses K-weighting sections for that rate and no low-pass filter; if the recording can have content above 24 kHz, change it to 48 kHz first.
///
/// Citation: `spec/loudness.yaml` (whole chain; read: direct, locator: Annex 1).
/// Float policy (D45): evaluates in the caller's type `T` through `Float` and `libm`.
///
/// # References
///
/// - ITU-R 2026, Annex 1, tables 1 to 3, equations 2 to 7 (algorithm; read: direct).
/// - Method: `docs/methods/loudness.md#programme_loudness`.
pub fn programme_loudness<T: Float>(
    channels: &[&[T]],
    layout: Layout,
    sample_rate: T,
    segments: &mut [T],
) -> Result<T, Error> {
    if channels.len() != layout.channels() {
        return Err(invalid("channels", "the count differs from the layout"));
    }
    let mut weights = [T::ZERO; MAX_CHANNELS];
    let count = channel_weights(layout, &mut weights)?;
    let mut state = [[[T::ZERO; 2]; 2]; MAX_CHANNELS];
    let used = weights.get(..count).unwrap_or(&[]);
    let n = segment_powers(channels, used, sample_rate, &mut state, segments)?;
    integrated_loudness(segments.get(..n).unwrap_or(&[]))
}

/// A loudness meter with a fixed memory: it takes a programme in pieces of any length.
///
/// The memory is about 13 kB for `f64` and does not grow. The momentary and short-term loudness
/// are the same bits as [`momentary_loudness_series`] and [`short_term_loudness_series`] give at
/// the last segment. The integrated loudness keeps the gating blocks in a histogram of 0.1 LU
/// bins from -70 to +40 LKFS (power sums are exact in each bin); a block counts in the relative
/// gate by the centre of its bin, so the result differs from [`integrated_loudness`] by a small
/// amount (see `docs/expansion/programme-loudness-rs.md` for the measured value). Blocks above
/// +40 LKFS count in the top bin.
#[derive(Clone, Debug)]
pub struct LoudnessMeter<T> {
    sos: [[T; 6]; 2],
    weights: [T; MAX_CHANNELS],
    channels: usize,
    seg_len: usize,
    state: [[[T; 2]; 2]; MAX_CHANNELS],
    in_segment: usize,
    acc: T,
    ring: [T; SHORT],
    head: usize,
    seen: usize,
    bin_count: [u64; BINS],
    bin_power: [T; BINS],
}

impl<T: Float> LoudnessMeter<T> {
    /// Makes a meter for `layout` at `sample_rate` (hertz).
    ///
    /// # Usage
    /// Make one meter for each programme; it keeps its state between calls of `process`.
    ///
    /// # Errors
    /// `InvalidInput`: `sample_rate` not finite and positive, or outside 5 Hz to 2e9 Hz.
    ///
    /// # See also
    /// [`LoudnessMeter::process`], [`programme_loudness`].
    ///
    /// # Examples
    /// ```
    /// use ricemath_acoustics::loudness::{Layout, LoudnessMeter};
    /// let mut meter = LoudnessMeter::new(Layout::Stereo, 48000.0_f64).unwrap();
    /// let silence = [0.0_f64; 4800];
    /// meter.process(&[&silence[..], &silence[..]]).unwrap();
    /// assert!(meter.momentary().is_err()); // fewer than 400 ms so far
    /// ```
    ///
    /// # References
    ///
    /// - algorithm: the equation is in the method section.
    /// - Method: `docs/methods/loudness.md#loudnessmeter::new`.
    /// - Gap: the stream form is our own design; the standard gives the gating, not this meter.
    pub fn new(layout: Layout, sample_rate: T) -> Result<Self, Error> {
        let seg_len = segment_length(sample_rate)?;
        let mut weights = [T::ZERO; MAX_CHANNELS];
        let channels = channel_weights(layout, &mut weights)?;
        Ok(Self {
            sos: k_weighting_design(sample_rate)?,
            weights,
            channels,
            seg_len,
            state: [[[T::ZERO; 2]; 2]; MAX_CHANNELS],
            in_segment: 0,
            acc: T::ZERO,
            ring: [T::ZERO; SHORT],
            head: 0,
            seen: 0,
            bin_count: [0; BINS],
            bin_power: [T::ZERO; BINS],
        })
    }

    /// Takes the next piece of the programme: one slice per channel, all of the same length.
    ///
    /// The pieces may have any length (also 0); the result does not depend on the split.
    ///
    /// # Usage
    /// Call it for each piece of the programme, in order; any piece length gives the same result.
    ///
    /// # Errors
    /// `InvalidInput`: the number of channels differs from the layout, channels of different
    /// length, or a nonfinite sample. The meter does not change on an error.
    /// `NoValue`: an overflow (the meter is then not usable; make a new one).
    ///
    /// # See also
    /// [`LoudnessMeter::momentary`], [`LoudnessMeter::integrated`].
    ///
    /// # Examples
    /// ```
    /// use ricemath_acoustics::loudness::{Layout, LoudnessMeter};
    /// let mut meter = LoudnessMeter::new(Layout::Mono, 48000.0_f64).unwrap();
    /// meter.process(&[&[0.5_f64; 100][..]]).unwrap();
    /// ```
    ///
    /// # References
    ///
    /// - algorithm: the equation is in the method section.
    /// - Method: `docs/methods/loudness.md#loudnessmeter::process`.
    /// - Gap: the stream form is our own design; the standard gives the gating, not this meter.
    pub fn process(&mut self, channels: &[&[T]]) -> Result<(), Error> {
        if channels.len() != self.channels {
            return Err(invalid("channels", "the count differs from the layout"));
        }
        let len = channels.first().map_or(0, |c| c.len());
        for ch in channels {
            if ch.len() != len {
                return Err(invalid("channels", "all channels need the same length"));
            }
            if ch.iter().any(|v| !v.is_finite()) {
                return Err(invalid("channels", "each value must be finite"));
            }
        }
        for i in 0..len {
            for ((ch, &w), st) in channels.iter().zip(&self.weights).zip(&mut self.state) {
                if w > T::ZERO {
                    let y = k_step(&self.sos, st, ch.get(i).copied().unwrap_or(T::ZERO));
                    self.acc = self.acc + w * y * y;
                }
            }
            self.in_segment += 1;
            if self.in_segment == self.seg_len {
                let power = value(self.acc / count_of::<T>(self.seg_len))?;
                self.in_segment = 0;
                self.acc = T::ZERO;
                self.finish_segment(power);
            }
        }
        Ok(())
    }

    /// The mean power of the last `n` segments, oldest first.
    fn recent(&self, n: usize) -> T {
        let mut sum = T::ZERO;
        for k in (0..n).rev() {
            let idx = (self.head + SHORT - 1 - k) % SHORT;
            sum = sum + self.ring.get(idx).copied().unwrap_or(T::ZERO);
        }
        sum / count_of::<T>(n)
    }

    /// Stores a finished segment and counts the block that it completes.
    fn finish_segment(&mut self, power: T) {
        if let Some(slot) = self.ring.get_mut(self.head) {
            *slot = power;
        }
        self.head = (self.head + 1) % SHORT;
        self.seen = self.seen.saturating_add(1);
        if self.seen >= BLOCK {
            let z = self.recent(BLOCK);
            if z > absolute_gate::<T>() {
                let l = T::from_f64(-0.691) + T::TEN * z.log10();
                let idx = ((l + T::from_f64(70.0)) * T::TEN)
                    .floor_to_i32()
                    .and_then(|v| usize::try_from(v).ok())
                    .map_or(0, |v| v.min(BINS - 1));
                if let Some(c) = self.bin_count.get_mut(idx) {
                    *c = c.saturating_add(1);
                }
                if let Some(p) = self.bin_power.get_mut(idx) {
                    *p = *p + z;
                }
            }
        }
    }

    /// The loudness of the last `window` segments, or `NoValue` when fewer have come.
    fn window_loudness(&self, window: usize) -> Result<T, Error> {
        if self.seen < window {
            return Err(Error::NoValue {
                reason: "not enough segments yet",
            });
        }
        let p = self.recent(window);
        if p <= T::ZERO {
            Ok(T::NEG_INFINITY)
        } else {
            loudness_from_power(p)
        }
    }

    /// The momentary loudness (the last 400 ms) in LKFS; negative infinity for silence.
    ///
    /// # Usage
    /// Read it at any time after `process`; it needs 400 ms of programme.
    ///
    /// # Errors
    /// `NoValue`: fewer than 4 whole segments (400 ms) have come.
    ///
    /// # See also
    /// [`momentary_loudness_series`], [`LoudnessMeter::short_term`].
    ///
    /// # Examples
    /// ```
    /// use ricemath_acoustics::loudness::{Layout, LoudnessMeter};
    /// let mut meter = LoudnessMeter::new(Layout::Mono, 48000.0_f64).unwrap();
    /// meter.process(&[&[0.0_f64; 19200][..]]).unwrap();
    /// assert!(meter.momentary().unwrap().is_infinite());
    /// ```
    ///
    /// # References
    ///
    /// - algorithm: the equation is in the method section.
    /// - Method: `docs/methods/loudness.md#loudnessmeter::momentary`.
    /// - Gap: the stream form is our own design; the standard gives the gating, not this meter.
    pub fn momentary(&self) -> Result<T, Error> {
        self.window_loudness(BLOCK)
    }

    /// The short-term loudness (the last 3 s) in LKFS; negative infinity for silence.
    ///
    /// # Usage
    /// Read it at any time after `process`; it needs 3 s of programme.
    ///
    /// # Errors
    /// `NoValue`: fewer than 30 whole segments (3 s) have come.
    ///
    /// # See also
    /// [`short_term_loudness_series`], [`LoudnessMeter::momentary`].
    ///
    /// # Examples
    /// ```
    /// use ricemath_acoustics::loudness::{Layout, LoudnessMeter};
    /// let meter = LoudnessMeter::new(Layout::Mono, 48000.0_f64).unwrap();
    /// assert!(meter.short_term().is_err());
    /// ```
    ///
    /// # References
    ///
    /// - algorithm: the equation is in the method section.
    /// - Method: `docs/methods/loudness.md#loudnessmeter::short_term`.
    /// - Gap: the stream form is our own design; the standard gives the gating, not this meter.
    pub fn short_term(&self) -> Result<T, Error> {
        self.window_loudness(SHORT)
    }

    /// The gated integrated loudness in LKFS of all that the meter has taken (see the type doc
    /// for the bin rule).
    ///
    /// # Usage
    /// Read it at the end of the programme, or at any time for the loudness so far.
    ///
    /// # Errors
    /// `NoValue`: no block above -70 LKFS yet.
    ///
    /// # See also
    /// [`integrated_loudness`], [`programme_loudness`].
    ///
    /// # Examples
    /// ```
    /// use ricemath_acoustics::loudness::{Layout, LoudnessMeter};
    /// let mut meter = LoudnessMeter::new(Layout::Mono, 48000.0_f64).unwrap();
    /// meter.process(&[&[0.1_f64; 48000][..]]).unwrap();
    /// assert!(meter.integrated().is_ok());
    /// ```
    ///
    /// # References
    ///
    /// - algorithm: the equation is in the method section.
    /// - Method: `docs/methods/loudness.md#loudnessmeter::integrated`.
    /// - Gap: the stream form is our own design; the standard gives the gating, not this meter.
    pub fn integrated(&self) -> Result<T, Error> {
        let totals = |floor: Option<T>| -> (T, u64) {
            let mut sum = T::ZERO;
            let mut count = 0_u64;
            for (k, (&c, &p)) in self.bin_count.iter().zip(&self.bin_power).enumerate() {
                let centre = T::from_f64(-70.0) + T::from_f64(0.1) * (count_of::<T>(k) + T::HALF);
                if floor.is_none_or(|f| centre > f) {
                    sum = sum + p;
                    count += c;
                }
            }
            (sum, count)
        };
        let (sum, count) = totals(None);
        if count == 0 {
            return Err(Error::NoValue {
                reason: "no block above -70 LKFS",
            });
        }
        let relative = loudness_from_power(sum / count_from_u64::<T>(count))? - T::TEN;
        let (sum, count) = totals(Some(relative));
        if count == 0 {
            return Err(Error::NoValue {
                reason: "no block above the relative gate",
            });
        }
        loudness_from_power(value(sum / count_from_u64::<T>(count))?)
    }
}

/// A block count as a float.
fn count_from_u64<T: Float>(n: u64) -> T {
    let hi = u32::try_from(n >> 32).unwrap_or(u32::MAX);
    let lo = u32::try_from(n & 0xffff_ffff).unwrap_or(u32::MAX);
    T::from_u32(hi) * T::from_f64(4_294_967_296.0) + T::from_u32(lo)
}

#[rustfmt::skip]
#[path = "generated/loudness.rs"]
mod forms;
pub use forms::*;
