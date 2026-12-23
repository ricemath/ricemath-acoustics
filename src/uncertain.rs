//! Numbers with an uncertainty: the types of the `_u` and `_propagate` forms of the functions.
//!
//! A [`Measured`] number holds a value and a standard deviation. A `_u` function takes one
//! [`Measured`] for each real input of its plain function and gives an [`Uncertain`] result whose
//! value has the same bits as the plain result. The plain functions do not change.
//!
//! Output variance = sum over i and j of `g[i] g[j] u[i] u[j] r[i][j]`: `g` the partial
//! derivatives, `u` the standard deviations, `r` the correlation matrix (identity when none is
//! given). A standard deviation of 0 is an exact input. The `std_dev` has the unit of its input.
//!
//! The module needs no allocation and no dependency beyond `libm`.
#![expect(
    clippy::indexing_slicing,
    clippy::float_cmp,
    reason = "fixed-size arrays indexed by loops over their const length; exact matrix checks"
)]

use crate::error::Error;
use crate::float::Float;
use core::fmt;

/// A number with a standard deviation. The fields are private: build it with [`Measured::new`] or
/// [`Measured::exact`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// Makes a measured number from a value and its standard deviation.
    ///
    /// # Usage
    ///
    /// `std_dev` must be finite and not negative. The value is not checked here: the function that
    /// receives it checks the range, as the plain call does. The unit of `std_dev` is the unit of
    /// the value; for a temperature it is a difference.
    ///
    /// # Errors
    ///
    /// [`UncertainError::BadStdDev`] when `std_dev` is negative, infinite or NaN.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_acoustics::uncertain::Measured;
    /// let t = Measured::new(293.15_f64, 0.5).unwrap();
    /// assert_eq!(t.value(), 293.15);
    /// assert!(Measured::new(293.15_f64, -1.0).is_err());
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::exact`]: a value with no uncertainty.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if std_dev.is_finite() && std_dev >= T::ZERO {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    /// Makes a measured number with standard deviation 0.
    ///
    /// # Usage
    ///
    /// Use it for an input that you know exactly.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_acoustics::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::new`]: a value with a standard deviation.
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }

    /// The value.
    ///
    /// # Usage
    ///
    /// Gives the number that the plain function receives.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_acoustics::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).value(), 2.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::std_dev`]: the standard deviation.
    #[must_use]
    pub fn value(&self) -> T {
        self.value
    }

    /// The standard deviation.
    ///
    /// # Usage
    ///
    /// Always finite and not negative.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_acoustics::uncertain::Measured;
    /// assert_eq!(Measured::new(1.0_f64, 0.25).unwrap().std_dev(), 0.25);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::value`]: the value.
    #[must_use]
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// The kind of a warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The nominal value plus or minus 2 standard deviations of an input leaves its range.
    NearLimit,
}

/// A warning on a result. The result is complete; the warning names the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind of the warning.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            WarningKind::NearLimit => write!(f, "near_limit: {}", self.input),
        }
    }
}

/// A result with its standard deviation and an optional warning.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Uncertain<T> {
    /// The value; the same bits as the plain result.
    pub value: T,
    /// The standard deviation of the value.
    pub std_dev: T,
    /// A warning, or `None`.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        match &self.warning {
            Some(w) => write!(f, " (warning: {w})"),
            None => Ok(()),
        }
    }
}

/// An output that has no correct standard deviation, with the reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// Why the output is unavailable.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

/// The error of an uncertain call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or NaN.
    BadStdDev {
        /// The input, or an empty text when not known.
        input: &'static str,
    },
    /// The correlation matrix is not valid.
    BadCorrelation {
        /// What is wrong.
        reason: &'static str,
    },
    /// The output has no correct standard deviation.
    Unavailable(Unavailable),
    /// The plain function gave an error.
    Plain(Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => write!(f, "{u}"),
            Self::Plain(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for UncertainError {}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` form with one output: the output and the full gradient.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// The output with its standard deviation.
    pub output: Uncertain<T>,
    /// The partial derivative of the output for each input, also for an exact input.
    pub gradient: [T; N],
}

/// The range of one input: the name and the bounds, `None` when there is no bound.
#[derive(Clone, Copy)]
pub(crate) struct Limit {
    pub(crate) name: &'static str,
    pub(crate) lo: Option<f64>,
    pub(crate) hi: Option<f64>,
}

impl Limit {
    pub(crate) const fn new(name: &'static str, lo: Option<f64>, hi: Option<f64>) -> Self {
        Self { name, lo, hi }
    }
}

/// Checks that the matrix is symmetric, has a diagonal of 1 and is positive semidefinite.
fn check_correlation<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    for i in 0..N {
        if !r[i].iter().all(|v| v.is_finite()) {
            return bad("has a value that is not finite");
        }
        if r[i][i] != 1.0 {
            return bad("has a diagonal other than 1");
        }
        for j in 0..i {
            if r[i][j] != r[j][i] {
                return bad("is not symmetric");
            }
        }
    }
    let mut l = [[0.0_f64; N]; N];
    for i in 0..N {
        for j in 0..=i {
            let mut s = r[i][j];
            for k in 0..j {
                s -= l[i][k] * l[j][k];
            }
            if i == j {
                if s < -1e-10 {
                    return bad("is not positive semidefinite");
                }
                l[i][i] = if s > 0.0 { libm::sqrt(s) } else { 0.0 };
            } else if l[j][j] > 1e-8 {
                l[i][j] = s / l[j][j];
            } else if libm::fabs(s) > 1e-8 {
                return bad("is not positive semidefinite");
            }
        }
    }
    Ok(())
}

/// The standard deviation of a linear combination, or `None` when it is not a finite number.
pub(crate) fn combine<const N: usize>(
    gradient: &[f64; N],
    std_devs: &[f64; N],
    r: Option<&[[f64; N]; N]>,
) -> Option<f64> {
    let mut var = 0.0_f64;
    for i in 0..N {
        for j in 0..N {
            let rij = match r {
                Some(m) => m[i][j],
                None if i == j => 1.0,
                None => 0.0,
            };
            if rij != 0.0 {
                var += gradient[i] * gradient[j] * std_devs[i] * std_devs[j] * rij;
            }
        }
    }
    let sd = libm::sqrt(if var < 0.0 { 0.0 } else { var });
    sd.is_finite().then_some(sd)
}

/// Builds the result of a `_propagate` form: validates the standard deviations and the matrix,
/// combines the gradient, and adds the `near_limit` warning. `value` is the plain result.
/// `extra` is a warning that the function found itself.
pub(crate) fn finish<T: Float, const N: usize>(
    value: T,
    values: [T; N],
    std_devs: [T; N],
    correlation: Option<&[[T; N]; N]>,
    limits: [Limit; N],
    gradient: [f64; N],
    extra: Option<Warning>,
) -> Result<Propagated<T, N>, UncertainError> {
    let mut u = [0.0_f64; N];
    for i in 0..N {
        let s = std_devs[i];
        if !(s.is_finite() && s >= T::ZERO) {
            return Err(UncertainError::BadStdDev {
                input: limits[i].name,
            });
        }
        u[i] = s.to_f64();
    }
    let mut r = [[0.0_f64; N]; N];
    if let Some(m) = correlation {
        for i in 0..N {
            for j in 0..N {
                r[i][j] = m[i][j].to_f64();
            }
        }
        check_correlation(&r)?;
    }
    if !gradient.iter().all(|g| g.is_finite()) {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the derivative is not finite at this point",
        }));
    }
    let sd = combine(&gradient, &u, correlation.map(|_| &r)).ok_or(UncertainError::Unavailable(
        Unavailable {
            reason: "the standard deviation is not finite at this point",
        },
    ))?;
    let mut warning = extra;
    for i in 0..N {
        let v = values[i].to_f64();
        let low = limits[i].lo.is_some_and(|lo| v - 2.0 * u[i] < lo);
        let high = limits[i].hi.is_some_and(|hi| v + 2.0 * u[i] > hi);
        if u[i] > 0.0 && (low || high) && warning.is_none() {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: limits[i].name,
            });
        }
    }
    Ok(Propagated {
        output: Uncertain {
            value,
            std_dev: T::from_f64(sd),
            warning,
        },
        gradient: gradient.map(T::from_f64),
    })
}
