//! The pyo3 module `pyrmathacoustics._native_pyo3`: the exception classes of the ctypes layer
//! (`python/pyrmathacoustics/_errors.py`) and the map from a Rust error to those classes.
//!
//! The classes have the same names, bases, fields and status numbers as the ctypes classes. A
//! Rust error raises the class that the ctypes layer raises for the C status of that error.

mod functions;
mod keep;

use pyo3::prelude::*;
use ricemath_acoustics::Error;

/// The exception classes. Python code, so that a class can have two bases (for example
/// `AcousticsError` and `ValueError`), as in the ctypes layer.
const ERRORS: &core::ffi::CStr = cr#"
_POSITION_FLAG = 1 << 8
_SET_FIELDS = ("expected", "found", "index", "expected_value", "found_value")
_KIND_NAMES = {
    0: "ok",
    1: "invalid_input",
    2: "no_value",
    3: "null_pointer",
    4: "panic",
    5: "unknown_error",
}


class AcousticsError(Exception):
    """A call of the library failed; the attributes come from the status and the detail."""

    def __init__(self, status, field="", reason="", **values):
        """Keep the status and the fields of the detail; a field that is not given is None."""
        self.status = status
        self.kind = status & 255
        self.kind_name = _KIND_NAMES.get(self.kind, "unknown")
        self.name = field
        self.reason = reason
        self.position = (status >> 8) - 1 if status >= _POSITION_FLAG else None
        for name in _SET_FIELDS:
            setattr(self, name, values.get(name))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(AcousticsError, ValueError):
    """Kind 1: an input is invalid."""


class NoValueError(AcousticsError, ArithmeticError):
    """Kind 2: the numeric result does not exist."""


class NullPointerError(AcousticsError, ValueError):
    """Kind 3: a pointer was null."""


class PanicError(AcousticsError, RuntimeError):
    """Kind 4: the library caught a panic."""


class UnknownError(AcousticsError):
    """Kind 5, or a kind that this package does not know."""


KINDS = {1: InvalidInputError, 2: NoValueError, 3: NullPointerError, 4: PanicError}


@__import__("dataclasses").dataclass(frozen=True, slots=True)
class Band:
    """Lower edge, centre and upper edge of a band, in Hz."""

    lower: float
    centre: float
    upper: float
"#;

/// C status of an invalid input (`RM_ACOUSTICS_INVALID_INPUT`).
const INVALID_INPUT: i32 = 1;
/// C status of a missing value (`RM_ACOUSTICS_NO_VALUE`).
const NO_VALUE: i32 = 2;
/// C status of an error that has no other kind (`RM_ACOUSTICS_UNKNOWN_ERROR`).
const UNKNOWN_ERROR: i32 = 5;

/// The C status, field and reason of a Rust error, as the C library encodes them (no
/// parameter position: the module has no C parameter list).
pub(crate) fn status_of(error: &Error) -> (i32, &'static str, &'static str) {
    match *error {
        Error::InvalidInput { name, reason } => (INVALID_INPUT, name, reason),
        Error::NoValue { reason } => (NO_VALUE, "", reason),
        _ => (UNKNOWN_ERROR, "", ""),
    }
}

/// The exception for a C status: the class of `KINDS` for the kind of `status`, else
/// `UnknownError`, as in the ctypes function `check`.
pub(crate) fn status_error(
    module: &Bound<'_, PyModule>,
    status: i32,
    field: &str,
    reason: &str,
) -> PyErr {
    let kind = status & 255;
    let made = module
        .getattr("KINDS")
        .and_then(|kinds| kinds.call_method1("get", (kind,)))
        .and_then(|class| {
            if class.is_none() {
                module.getattr("UnknownError")
            } else {
                Ok(class)
            }
        })
        .and_then(|class| class.call1((status, field, reason)));
    match made {
        Ok(value) => PyErr::from_value(value),
        Err(error) => error,
    }
}

/// The exception for a Rust error: the class that the ctypes layer raises for its C status.
fn rust_error(module: &Bound<'_, PyModule>, error: &Error) -> PyErr {
    let (status, field, reason) = status_of(error);
    status_error(module, status, field, reason)
}

/// Raise the exception for the C status `status` (a test hook).
#[pyfunction(pass_module)]
#[pyo3(name = "_raise_status")]
fn raise_status(
    module: &Bound<'_, PyModule>,
    status: i32,
    field: &str,
    reason: &str,
) -> PyResult<()> {
    Err(status_error(module, status, field, reason))
}

/// Raise the exception for the Rust error that the core gives for `ratio` in
/// `db_from_power_ratio` (a test hook: -1 gives an invalid input, 0 gives no value).
#[pyfunction(pass_module)]
#[pyo3(name = "_raise_core_error")]
fn raise_core_error(module: &Bound<'_, PyModule>, ratio: f64) -> PyResult<f64> {
    ricemath_acoustics::db_from_power_ratio(ratio).map_err(|error| rust_error(module, &error))
}

/// The module `pyrmathacoustics._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.py().run(ERRORS, Some(&module.dict()), None)?;
    module.add_function(wrap_pyfunction!(raise_status, module)?)?;
    module.add_function(wrap_pyfunction!(raise_core_error, module)?)?;
    functions::add(module)?;
    module.add("__version__", env!("CARGO_PKG_VERSION"))?;
    Ok(())
}
