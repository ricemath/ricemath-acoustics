//! The shared types of the function modules: a fractional-octave band, a frequency weighting
//! and a range of a decay curve.
//!
//! Design point C5 (`PLAN.md`). The seed defines them, so that the function rows and the
//! crate root share one definition.

/// A fractional-octave band: its lower band edge, its exact mid-band (centre) frequency and
/// its upper band edge, in hertz (or in the frequency unit of the reference frequency 1000).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Band<T> {
    /// The lower band edge.
    pub lower: T,
    /// The exact mid-band frequency.
    pub centre: T,
    /// The upper band edge.
    pub upper: T,
}

/// A frequency weighting of a sound level meter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Weighting {
    /// The A weighting.
    A,
    /// The C weighting.
    C,
    /// The Z (zero) weighting: 0 dB at every frequency.
    Z,
}

/// The evaluation range of a decay curve, for a reverberation time from an impulse response.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DecayRange {
    /// The early decay time (EDT): the curve from 0 dB to -10 dB.
    EarlyDecay,
    /// T20: the curve from -5 dB to -25 dB.
    T20,
    /// T30: the curve from -5 dB to -35 dB.
    T30,
}

impl DecayRange {
    /// Tells you the start level and the end level in dB of a standard decay range (EDT, T20 or
    /// T30). Use it to see which part of the decay curve a range fits.
    ///
    /// The start and the end level of the range in decibels (for example `(-5.0, -35.0)` for
    /// [`DecayRange::T30`]).
    ///
    /// # Usage
    ///
    /// Use to inspect the inclusive fit bounds of a standard decay range in dB:
    /// EDT is `(0, -10)`, T20 `(-5, -25)` and T30 `(-5, -35)`.
    /// The returned pair is `(start, end)`, with `end < start <= 0`, as `f64` values.
    /// Use [`crate::decay_time`] to fit a standard range directly, or
    /// [`crate::decay_time_between`] for custom bounds. Do not reverse the endpoints;
    /// T20 and T30 are extrapolated to a 60 dB decay, not returned as 20 or 30 dB times.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_acoustics::DecayRange;
    /// let (start, end) = DecayRange::T30.levels_db();
    /// assert_eq!(start.to_bits(), (-5.0_f64).to_bits());
    /// assert_eq!(end.to_bits(), (-35.0_f64).to_bits());
    /// ```
    ///
    /// # How it fits
    ///
    /// [`crate::decay_time`] fits a standard range with these levels.
    /// [`crate::decay_time_between`] takes levels of your own. See
    /// [reverberation](https://en.wikipedia.org/wiki/Reverberation).
    ///
    /// # See also
    ///
    /// [`crate::decay_time`] fits a standard range;
    /// [`crate::decay_time_between`] accepts arbitrary valid dB bounds.
    ///
    /// # References
    ///
    /// - definition: the equation is in the method section.
    /// - Method: `docs/methods/types.md#decayrange::levels_db`.
    #[must_use]
    pub fn levels_db(self) -> (f64, f64) {
        match self {
            Self::EarlyDecay => (0.0, -10.0),
            Self::T20 => (-5.0, -25.0),
            Self::T30 => (-5.0, -35.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Band, DecayRange, Weighting};

    #[test]
    fn decay_ranges() {
        let (s, e) = DecayRange::T30.levels_db();
        assert!(s.to_bits() == (-5.0_f64).to_bits() && e.to_bits() == (-35.0_f64).to_bits());
        let (s, e) = DecayRange::EarlyDecay.levels_db();
        assert!(s.to_bits() == 0.0_f64.to_bits() && e.to_bits() == (-10.0_f64).to_bits());
        let (s, e) = DecayRange::T20.levels_db();
        assert!(s.to_bits() == (-5.0_f64).to_bits() && e.to_bits() == (-25.0_f64).to_bits());
        assert_ne!(Weighting::A, Weighting::Z);
        let b = Band {
            lower: 1.0_f32,
            centre: 2.0,
            upper: 3.0,
        };
        assert!(b.lower < b.centre && b.centre < b.upper);
    }
}
