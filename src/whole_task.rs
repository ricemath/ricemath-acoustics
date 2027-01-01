//! Whole-task functions: one call gives the complete answer as one record.
//!
//! Row: whole-level-sum-and-distance (Rust). Spec: `spec/whole_task.yaml`. Method:
//! `docs/methods/whole_task.md`.
//!
//! ```text
//! level_sum_and_distance: level_sum = db_sum(levels);  attenuation = db_from_amplitude_ratio(distance / reference_distance);
//!                         level = level_sum - attenuation;  loudest = first index of the largest level;
//!                         above_loudest = level_sum - levels[loudest]
//! ```
//!
//! The module calls the public functions of the crate and holds no second copy of a formula.
//! It is not re-exported at the crate root: call `ricemath_acoustics::whole_task::level_sum_and_distance`.

use crate::db::{db_from_amplitude_ratio, db_sum};
use crate::error::{Error, check_positive, check_slice, value};
use crate::float::Float;
use crate::uncertain::{Measured, Uncertain, UncertainError};

/// The answer of [`level_sum_and_distance`].
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LevelAtDistance<T> {
    /// The level of all sources together at the reference distance, in dB.
    pub level_sum: T,
    /// The fall of the level from the reference distance to the distance, in dB.
    /// Below 0 when the distance is shorter than the reference distance.
    pub attenuation: T,
    /// The level of all sources together at the distance, in dB.
    pub level: T,
    /// The index of the largest level; the first one when several are equal.
    pub loudest: usize,
    /// How much `level_sum` is above the largest single level, in dB.
    pub above_loudest: T,
}

/// Gives the level of several close sources together, at a distance, in one call.
///
/// The energy of incoherent sources adds, and a point source in a free field spreads over a
/// sphere, so the level falls by `10 log10((r / r0)^2)`.
///
/// # Usage
///
/// - `levels`: sound pressure levels in dB, each one measured alone at `reference_distance`.
///   At least 1 finite value.
/// - `reference_distance`: distance in m of the measurement; finite and above 0.
/// - `distance`: distance in m where you want the level; finite and above 0.
///
/// The result is not correct near a large source (closer than some times its size), in a room
/// (use [`crate::room::direct_reverberant_level`]), with a reflecting ground, a wall, wind, or
/// air absorption over long distances, and for equal tones that are coherent. An `attenuation`
/// below 0 means that `distance` is shorter than `reference_distance`.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `levels`, `reference_distance` or `distance`.
/// [`Error::NoValue`] when a result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::whole_task::level_sum_and_distance;
/// let r = level_sum_and_distance(&[85.0_f64, 88.0, 80.0], 1.0, 10.0).unwrap();
/// assert!((r.level - 70.2002345853).abs() < 1e-8); // dB
/// assert_eq!(r.loudest, 1);
/// ```
///
/// # See also
///
/// - [`crate::db::db_sum`]: the sum of levels.
/// - [`crate::db::db_from_amplitude_ratio`]: the attenuation.
///
/// # References
///
/// - derived: the equation is in the method section.
/// - Method: `docs/methods/whole_task.md#level_sum_and_distance`.
pub fn level_sum_and_distance<T: Float>(
    levels: &[T],
    reference_distance: T,
    distance: T,
) -> Result<LevelAtDistance<T>, Error> {
    check_slice("levels", levels)?;
    check_positive("reference_distance", reference_distance)?;
    check_positive("distance", distance)?;
    let level_sum = db_sum(levels)?;
    let ratio = value(distance / reference_distance)?;
    let attenuation = db_from_amplitude_ratio(ratio)?;
    let level = value(level_sum - attenuation)?;
    let loudest = loudest_index(levels);
    let above_loudest = value(level_sum - levels.get(loudest).copied().unwrap_or(level_sum))?;
    Ok(LevelAtDistance {
        level_sum,
        attenuation,
        level,
        loudest,
        above_loudest,
    })
}

/// The index of the largest level; the first one when several are equal.
fn loudest_index<T: Float>(levels: &[T]) -> usize {
    let mut best = 0;
    let mut top = T::NEG_INFINITY;
    for (i, &l) in levels.iter().enumerate() {
        if l > top {
            top = l;
            best = i;
        }
    }
    best
}

/// The answer of [`level_sum_and_distance_u`]: each level with its standard deviation.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LevelAtDistanceU<T> {
    /// The level of all sources together at the reference distance, in dB.
    pub level_sum: Uncertain<T>,
    /// The fall of the level, in dB.
    pub attenuation: Uncertain<T>,
    /// The level at the distance, in dB.
    pub level: Uncertain<T>,
    /// The index of the largest level.
    pub loudest: usize,
    /// How much `level_sum` is above the largest single level, in dB.
    pub above_loudest: Uncertain<T>,
}

/// [`level_sum_and_distance`] with uncertain inputs. All inputs are independent.
///
/// # Usage
///
/// Takes one [`Measured`] for each real input, in the order of the plain function. The values
/// have the same bits as the plain result. The derivative of the sum to level `i` is
/// `w_i = 10^(L_i / 10) / sum of 10^(L_j / 10)`; of the attenuation to `distance`
/// `20 / (ln 10 distance)`, to `reference_distance` `-20 / (ln 10 reference_distance)`.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain function fails; [`UncertainError::BadStdDev`] for a
/// negative, infinite or NaN standard deviation; [`UncertainError::Unavailable`] when a
/// standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_acoustics::uncertain::Measured;
/// use ricemath_acoustics::whole_task::level_sum_and_distance_u;
/// let l = [Measured::new(70.0_f64, 1.0).unwrap(), Measured::exact(70.0)];
/// let r = level_sum_and_distance_u(&l, Measured::exact(2.0), Measured::exact(1.0)).unwrap();
/// assert!(r.level.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`level_sum_and_distance`]: the plain form.
///
/// # References
///
/// Same as [`level_sum_and_distance`]: see the references there.
pub fn level_sum_and_distance_u<T: Float>(
    levels: &[Measured<T>],
    reference_distance: Measured<T>,
    distance: Measured<T>,
) -> Result<LevelAtDistanceU<T>, UncertainError> {
    let mut sd_levels_ok = true;
    for m in levels {
        sd_levels_ok &= m.std_dev().is_finite() && m.std_dev() >= T::ZERO;
    }
    let plain = plain_of(levels, reference_distance.value(), distance.value())?;
    if !sd_levels_ok {
        return Err(UncertainError::BadStdDev { input: "levels" });
    }
    for (name, m) in [
        ("reference_distance", reference_distance),
        ("distance", distance),
    ] {
        if !(m.std_dev().is_finite() && m.std_dev() >= T::ZERO) {
            return Err(UncertainError::BadStdDev { input: name });
        }
    }
    let ln10 = core::f64::consts::LN_10;
    let top = plain.level_sum.to_f64();
    let mut var_sum = 0.0_f64;
    let mut var_above = 0.0_f64;
    for (i, m) in levels.iter().enumerate() {
        let w = Float::exp((m.value().to_f64() - top) / 10.0 * ln10);
        let s = m.std_dev().to_f64();
        var_sum += (w * s) * (w * s);
        let d = if i == plain.loudest { w - 1.0 } else { w };
        var_above += (d * s) * (d * s);
    }
    let d_dist = 20.0 / (ln10 * distance.value().to_f64()) * distance.std_dev().to_f64();
    let d_ref =
        20.0 / (ln10 * reference_distance.value().to_f64()) * reference_distance.std_dev().to_f64();
    let var_att = d_dist * d_dist + d_ref * d_ref;
    let make = |v: T, var: f64| -> Result<Uncertain<T>, UncertainError> {
        let sd = Float::sqrt(var);
        if sd.is_finite() {
            Ok(Uncertain {
                value: v,
                std_dev: T::from_f64(sd),
                warning: None,
            })
        } else {
            Err(UncertainError::Unavailable(crate::uncertain::Unavailable {
                reason: "the standard deviation is not finite at this point",
            }))
        }
    };
    Ok(LevelAtDistanceU {
        level_sum: make(plain.level_sum, var_sum)?,
        attenuation: make(plain.attenuation, var_att)?,
        level: make(plain.level, var_sum + var_att)?,
        loudest: plain.loudest,
        above_loudest: make(plain.above_loudest, var_above)?,
    })
}

/// The plain result of the values of measured levels, without an allocation.
fn plain_of<T: Float>(
    levels: &[Measured<T>],
    reference_distance: T,
    distance: T,
) -> Result<LevelAtDistance<T>, Error> {
    if levels.is_empty() {
        return Err(crate::error::invalid("levels", "must not be empty"));
    }
    // The sum is formed with the same steps as `db_sum`, on the values, in slice order.
    let mut m = T::NEG_INFINITY;
    for l in levels {
        if !l.value().is_finite() {
            return Err(crate::error::invalid("levels", "each value must be finite"));
        }
        m = m.max(l.value());
    }
    check_positive("reference_distance", reference_distance)?;
    check_positive("distance", distance)?;
    let level_sum = db_sum_measured(levels, m)?;
    let attenuation = db_from_amplitude_ratio(value(distance / reference_distance)?)?;
    let level = value(level_sum - attenuation)?;
    let mut loudest = 0;
    let mut top = T::NEG_INFINITY;
    for (i, l) in levels.iter().enumerate() {
        if l.value() > top {
            top = l.value();
            loudest = i;
        }
    }
    Ok(LevelAtDistance {
        level_sum,
        attenuation,
        level,
        loudest,
        above_loudest: value(level_sum - top)?,
    })
}

/// `db_sum` of the values of `levels`, whose largest value is `m`.
fn db_sum_measured<T: Float>(levels: &[Measured<T>], m: T) -> Result<T, Error> {
    let s = levels
        .iter()
        .fold(T::ZERO, |s, l| s + ((l.value() - m) / T::TEN).exp10());
    value(m + T::TEN * s.log10())
}

#[rustfmt::skip]
#[path = "generated/whole_task.rs"]
mod forms;
pub use forms::*;
