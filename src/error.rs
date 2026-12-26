//! The error type of every function, and the shared input and result checks.
//!
//! Design point C3 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments, and computes nothing before they pass. The first
//! input that fails is the name in the error.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: NaN, infinite, or outside its domain (for example a negative
    /// power ratio, an empty slice of levels, or a band fraction of 0).
    InvalidInput {
        /// The name of the argument, as in the signature of the function.
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the quantity has no finite value there (for example the
    /// level of a power ratio of 0, a total level at or below its background level, or a
    /// result above the largest value of the type).
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The error [`Error::InvalidInput`] of the argument `name`.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Checks that `v` is finite.
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// Checks that `v` is finite and at least 0.
pub(crate) fn check_non_negative<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v >= T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and at least 0"))
    }
}

/// Checks that `v` is finite and greater than 0.
pub(crate) fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and greater than 0"))
    }
}

/// Checks that a slice is not empty and that each of its values is finite.
pub(crate) fn check_slice<T: Float>(name: &'static str, values: &[T]) -> Result<(), Error> {
    if values.is_empty() {
        return Err(invalid(name, "must not be empty"));
    }
    if values.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(invalid(name, "each value must be finite"))
    }
}

/// The error of a withdrawn function (owner decision of 2026-12-25; see `docs/WITHDRAWN.md`).
pub(crate) fn withdrawn<R>() -> Result<R, Error> {
    Err(Error::NoValue {
        reason: "withdrawn: no clear free source, see docs/WITHDRAWN.md",
    })
}

/// Returns `v` when it is finite, else [`Error::NoValue`] (design point C3: a result that is
/// infinite, for example above the largest value of the type, or NaN).
pub(crate) fn value<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::NoValue {
            reason: "the result is not a finite value of the type",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, check_finite, check_non_negative, check_positive, check_slice, value};

    #[test]
    fn checks() {
        assert_eq!(check_finite("level", -1e300_f64), Ok(()));
        assert!(matches!(
            check_finite("level", f32::NAN),
            Err(Error::InvalidInput { name: "level", .. })
        ));
        assert_eq!(check_non_negative("ratio", 0.0_f64), Ok(()));
        assert_eq!(check_non_negative("ratio", -0.0_f32), Ok(()));
        for bad in [-1e-300, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                check_non_negative("ratio", bad),
                Err(Error::InvalidInput { name: "ratio", .. })
            ));
        }
        assert_eq!(check_positive("volume", 1e-30_f32), Ok(()));
        assert!(matches!(
            check_positive("volume", 0.0_f64),
            Err(Error::InvalidInput { name: "volume", .. })
        ));
        assert_eq!(check_slice("levels", &[1.0_f64, -2.0]), Ok(()));
        assert!(check_slice::<f64>("levels", &[]).is_err());
        assert!(matches!(
            check_slice("levels", &[1.0_f32, f32::INFINITY]),
            Err(Error::InvalidInput { name: "levels", .. })
        ));
        assert_eq!(value(0.5_f64), Ok(0.5));
        assert!(matches!(value(f64::INFINITY), Err(Error::NoValue { .. })));
        assert!(value(f32::NAN).is_err());
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        let e = Error::InvalidInput {
            name: "ratio",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input ratio: x");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
