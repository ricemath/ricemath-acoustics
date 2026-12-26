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
    ///
    /// # References
    ///
    /// - definition: the equation is in the method section.
    /// - Method: `docs/methods/uncertain.md#measured::new`.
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
    ///
    /// # References
    ///
    /// - definition: the equation is in the method section.
    /// - Method: `docs/methods/uncertain.md#measured::exact`.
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
    ///
    /// # References
    ///
    /// - definition: the equation is in the method section.
    /// - Method: `docs/methods/uncertain.md#measured::value`.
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
    ///
    /// # References
    ///
    /// - definition: the equation is in the method section.
    /// - Method: `docs/methods/uncertain.md#measured::std_dev`.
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

/// The element `[i][j]` of a square matrix, or NaN when an index is out of range (never so here).
fn at<const N: usize>(m: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    m.get(i)
        .and_then(|row| row.get(j))
        .copied()
        .unwrap_or(f64::NAN)
}

/// The element `[i]` of a vector, or NaN when the index is out of range (never so here).
fn at1<const N: usize>(v: &[f64; N], i: usize) -> f64 {
    v.get(i).copied().unwrap_or(f64::NAN)
}

/// Sets the element `[i][j]`; an index out of range (never so here) changes nothing.
fn put<const N: usize>(m: &mut [[f64; N]; N], i: usize, j: usize, x: f64) {
    if let Some(c) = m.get_mut(i).and_then(|row| row.get_mut(j)) {
        *c = x;
    }
}

/// Exact equality of two numbers, with the meaning of `==`.
fn same(a: f64, b: f64) -> bool {
    a.partial_cmp(&b) == Some(core::cmp::Ordering::Equal)
}

/// Checks that the matrix is symmetric, has a diagonal of 1 and is positive semidefinite.
fn check_correlation<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    for (i, row) in r.iter().enumerate() {
        if !row.iter().all(|v| v.is_finite()) {
            return bad("has a value that is not finite");
        }
        if !same(at(r, i, i), 1.0) {
            return bad("has a diagonal other than 1");
        }
        for j in 0..i {
            if !same(at(r, i, j), at(r, j, i)) {
                return bad("is not symmetric");
            }
        }
    }
    let mut l = [[0.0_f64; N]; N];
    for i in 0..N {
        for j in 0..=i {
            let mut s = at(r, i, j);
            for k in 0..j {
                s -= at(&l, i, k) * at(&l, j, k);
            }
            if i == j {
                if s < -1e-10 {
                    return bad("is not positive semidefinite");
                }
                put(&mut l, i, i, if s > 0.0 { libm::sqrt(s) } else { 0.0 });
            } else if at(&l, j, j) > 1e-8 {
                let q = s / at(&l, j, j);
                put(&mut l, i, j, q);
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
                Some(m) => at(m, i, j),
                None if i == j => 1.0,
                None => 0.0,
            };
            if !same(rij, 0.0) {
                var +=
                    at1(gradient, i) * at1(gradient, j) * at1(std_devs, i) * at1(std_devs, j) * rij;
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
    for ((s, lim), out) in std_devs.iter().zip(limits.iter()).zip(u.iter_mut()) {
        if !(s.is_finite() && *s >= T::ZERO) {
            return Err(UncertainError::BadStdDev { input: lim.name });
        }
        *out = s.to_f64();
    }
    let mut r = [[0.0_f64; N]; N];
    if let Some(m) = correlation {
        for (rrow, mrow) in r.iter_mut().zip(m.iter()) {
            for (x, y) in rrow.iter_mut().zip(mrow.iter()) {
                *x = y.to_f64();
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
    for ((value_i, lim), &ui) in values.iter().zip(limits.iter()).zip(u.iter()) {
        let v = value_i.to_f64();
        let low = lim.lo.is_some_and(|lo| v - 2.0 * ui < lo);
        let high = lim.hi.is_some_and(|hi| v + 2.0 * ui > hi);
        if ui > 0.0 && (low || high) && warning.is_none() {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: lim.name,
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

/// Applies the corner or jump rule of a seam to a result that was built with the gradient of the
/// side that gives the largest standard deviation `u`. `step` is the step of the output value
/// across the seam. A corner (`step` at most 0.01 `u`) gives `u + step` with the gradient scaled
/// by `(u + step) / u` and the `near_limit` warning naming `input`; a jump gives an error.
pub(crate) fn corner_or_jump<T: Float, const N: usize>(
    mut p: Propagated<T, N>,
    step: f64,
    input: &'static str,
    reason: &'static str,
) -> Result<Propagated<T, N>, UncertainError> {
    let u = p.output.std_dev.to_f64();
    if step > 0.01 * u {
        return Err(UncertainError::Unavailable(Unavailable { reason }));
    }
    let total = u + step;
    if u > 0.0 {
        let scale = total / u;
        p.gradient = p.gradient.map(|g| T::from_f64(g.to_f64() * scale));
    }
    p.output.std_dev = T::from_f64(total);
    if p.output.warning.is_none() {
        p.output.warning = Some(Warning {
            kind: WarningKind::NearLimit,
            input,
        });
    }
    Ok(p)
}

/// Writes the `_u` and `_propagate` forms of a function with real inputs only. `$core` is the
/// private function that gives the full result and the gradient.
macro_rules! u_forms {
    (
        $module:literal, $plain:ident, $u:ident, $p:ident, $core:ident, $n:literal,
        [$($arg:ident),+], $what:literal, $ex_u:literal, $ex_plain:literal,
        $ex_vals:literal, $ex_sds:literal
    ) => {
        #[doc = concat!($what, " with its uncertainty.")]
        ///
        /// # Usage
        ///
        #[doc = concat!("Takes one [`Measured`] for each real input of [`", stringify!($plain), "`], in the same order. The value has the")]
        /// same bits as the plain result. Inputs are independent; use the `_propagate` form for linked
        /// inputs. A warning `near_limit` names an input whose value plus or minus 2 standard deviations
        /// leaves its range, or a corner of the formula that is within 2 standard deviations.
        ///
        /// # Errors
        ///
        #[doc = concat!("[`UncertainError::Plain`] when [`", stringify!($plain), "`] fails; [`UncertainError::Unavailable`] when the")]
        /// derivative or the standard deviation is not finite, or when a jump of the formula is within
        /// 2 standard deviations.
        ///
        /// # Examples
        ///
        /// ```
        /// use ricemath_acoustics::uncertain::Measured;
        #[doc = concat!("use ricemath_acoustics::", $module, "::{", stringify!($plain), ", ", stringify!($u), "};")]
        #[doc = concat!("let r = ", stringify!($u), "(", $ex_u, ").unwrap();")]
        #[doc = concat!("assert_eq!(r.value.to_bits(), ", stringify!($plain), "(", $ex_plain, ").unwrap().to_bits());")]
        /// assert!(r.std_dev > 0.0);
        /// ```
        ///
        /// # See also
        ///
        #[doc = concat!("- [`", stringify!($plain), "`]: the plain function.")]
        #[doc = concat!("- [`", stringify!($p), "`]: arrays and a correlation matrix.")]
        ///
        #[doc = concat!("Citation: `spec/", $module, ".yaml` (derivatives of the formula of the plain function; read: none, locator: missing).")]
        /// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
        #[inline] pub fn $u<T: Float>($($arg: Measured<T>),+) -> Result<Uncertain<T>, UncertainError> {
            $core([$($arg.value()),+], [$($arg.std_dev()),+], None).map(|p| p.output)
        }

        #[doc = concat!($what, " with its uncertainty. Arrays form, with the full gradient and an optional correlation matrix.")]
        ///
        /// # Usage
        ///
        #[doc = concat!("`values` and `std_devs` are in the order of the arguments of [`", stringify!($plain), "`]. `correlation` is")]
        /// symmetric with a diagonal of 1 and positive semidefinite; `None` means independent inputs. The
        /// gradient holds the partial derivative of every input, also of an exact input.
        ///
        /// # Errors
        ///
        #[doc = concat!("[`UncertainError::Plain`] when [`", stringify!($plain), "`] fails; [`UncertainError::BadStdDev`] for a negative,")]
        /// infinite or NaN standard deviation; [`UncertainError::BadCorrelation`] for a matrix that is not
        /// valid; [`UncertainError::Unavailable`] when a derivative is not finite or a jump is near.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!("use ricemath_acoustics::", $module, "::", stringify!($p), ";")]
        #[doc = concat!("let p = ", stringify!($p), "(", $ex_vals, ", ", $ex_sds, ", None).unwrap();")]
        /// assert!(p.output.std_dev > 0.0);
        /// assert!(p.gradient.iter().all(|g| g.is_finite()));
        /// ```
        ///
        /// # See also
        ///
        #[doc = concat!("- [`", stringify!($u), "`]: one measured number for each input.")]
        #[doc = concat!("- [`", stringify!($plain), "`]: the plain function.")]
        ///
        #[doc = concat!("Citation: `spec/", $module, ".yaml` (derivatives of the formula of the plain function; read: none, locator: missing).")]
        /// Float policy (D45): the derivatives are evaluated in `f64` and rounded once.
        #[inline] pub fn $p<T: Float>(
            values: [T; $n],
            std_devs: [T; $n],
            correlation: Option<&[[T; $n]; $n]>,
        ) -> Result<Propagated<T, $n>, UncertainError> {
            $core(values, std_devs, correlation)
        }
    };
}
pub(crate) use u_forms;
