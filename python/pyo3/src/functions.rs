//! The public functions of the ctypes layer (`python/pyrmathacoustics/_functions.py`), with the
//! same names, parameter names, order and errors, in an f64 form and an `_f32` form.
//!
//! Each function converts its arguments in C parameter order, as the ctypes layer does: a
//! scalar as a C double or float, an integer through `int()` and a 32-bit mask, an input array
//! through the buffer protocol (or element by element, as a ctypes array is made), and a
//! writable buffer with the checks of `ctypes.Array.from_buffer`. The math runs with the GIL
//! released (`Python::detach`). A core error raises the class of its C status, with the C
//! parameter position that the C library encodes.

use pyo3::IntoPyObjectExt;
use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PySlice};
use ricemath_acoustics::{
    Band, DecayRange, Error, Float, Weighting, air, bands, clarity as cl, db, decay, levels as lv,
    loudness::{self, Layout},
    partition, recording, room, weighting as wt,
};

use crate::status_error;

/// A float type of the library (f64 or f32), with the conversions of a ctypes value.
pub(crate) trait Real: Float + Element + Send + Sync + Copy + Into<f64> + 'static {
    /// Bytes of one value.
    const SIZE: usize;
    /// The value of a Python float, as a ctypes `c_double` or `c_float` keeps it.
    fn of_python(value: &Bound<'_, PyAny>) -> PyResult<Self>;
    /// The value of `SIZE` native-endian bytes (zero if the length is wrong).
    fn from_ne(bytes: &[u8]) -> Self;
    /// Append the native-endian bytes of the value.
    fn put_ne(self, out: &mut Vec<u8>);
}

impl Real for f64 {
    const SIZE: usize = 8;
    fn of_python(value: &Bound<'_, PyAny>) -> PyResult<Self> {
        value.extract::<f64>()
    }
    fn from_ne(bytes: &[u8]) -> Self {
        f64::from_ne_bytes(bytes.try_into().unwrap_or([0; 8]))
    }
    fn put_ne(self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.to_ne_bytes());
    }
}

impl Real for f32 {
    const SIZE: usize = 4;
    fn of_python(value: &Bound<'_, PyAny>) -> PyResult<Self> {
        value.extract::<f32>()
    }
    fn from_ne(bytes: &[u8]) -> Self {
        f32::from_ne_bytes(bytes.try_into().unwrap_or([0; 4]))
    }
    fn put_ne(self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.to_ne_bytes());
    }
}

/// A writable buffer argument: its byte view and the number of bytes that ctypes maps.
struct Buf<'py> {
    /// The caller's object (returned by functions that have no other result).
    object: Bound<'py, PyAny>,
    /// `memoryview(object).cast("B")`.
    bytes: Bound<'py, PyAny>,
    /// `len(object) * SIZE`.
    need: usize,
}

/// Argument conversion in C parameter order; it keeps the C position of each parameter.
struct Call<'a, 'py> {
    /// The module, for the exception classes.
    module: &'a Bound<'py, PyModule>,
    /// The next C parameter position (0-based).
    position: usize,
    /// C parameter names and positions so far.
    params: Vec<(&'static str, usize)>,
}

impl<'a, 'py> Call<'a, 'py> {
    fn new(module: &'a Bound<'py, PyModule>) -> Self {
        Self {
            module,
            position: 0,
            params: Vec::new(),
        }
    }

    fn py(&self) -> Python<'py> {
        self.module.py()
    }

    /// Record a parameter that takes `width` C parameters; return its first position.
    fn param(&mut self, name: &'static str, width: usize) -> usize {
        let at = self.position;
        self.params.push((name, at));
        self.position += width;
        at
    }

    /// A real scalar, as a ctypes `c_double` or `c_float` argument.
    fn real<T: Real>(&mut self, name: &'static str, value: &Bound<'py, PyAny>) -> PyResult<T> {
        let at = self.param(name, 1);
        if let Ok(number) = T::of_python(value) {
            Ok(number)
        } else {
            let class = self.py().import("ctypes")?.getattr("ArgumentError")?;
            let text = format!("argument {}: TypeError: wrong type", at + 1);
            Err(PyErr::from_value(class.call1((text,))?))
        }
    }

    /// `int(value)` with the 32-bit mask of a ctypes integer.
    fn bits(&mut self, name: &'static str, value: &Bound<'py, PyAny>) -> PyResult<u32> {
        self.param(name, 1);
        mask(
            &self
                .py()
                .import("builtins")?
                .getattr("int")?
                .call1((value,))?,
        )
    }

    fn int(&mut self, name: &'static str, value: &Bound<'py, PyAny>) -> PyResult<i32> {
        self.bits(name, value)
            .map(|bits| i32::from_ne_bytes(bits.to_ne_bytes()))
    }

    /// An input array: the buffer protocol when the item type matches, else item by item.
    fn array<T: Real>(
        &mut self,
        name: &'static str,
        value: &Bound<'py, PyAny>,
    ) -> PyResult<Vec<T>> {
        self.param(name, 2);
        if let Ok(buffer) = PyBuffer::<T>::get(value)
            && buffer.is_c_contiguous()
        {
            return buffer.to_vec(self.py());
        }
        let count = value.len()?;
        let mut out = Vec::with_capacity(count);
        for item in value.try_iter()? {
            out.push(T::of_python(&item?)?);
        }
        Ok(out)
    }

    /// An input array of `c_uint32`.
    fn uints(&mut self, name: &'static str, value: &Bound<'py, PyAny>) -> PyResult<Vec<u32>> {
        self.param(name, 2);
        let count = value.len()?;
        let index = self.py().import("operator")?.getattr("index")?;
        let mut out = Vec::with_capacity(count);
        for item in value.try_iter()? {
            // A `c_uint32` item converts with `__index__`, so `operator.index` gives its error.
            let item = item?;
            out.push(mask(&index.call1((item,))?)?);
        }
        Ok(out)
    }

    /// A writable buffer with the checks of `ctypes.Array.from_buffer`; returns its values.
    fn buffer<T: Real>(
        &mut self,
        name: &'static str,
        value: &Bound<'py, PyAny>,
    ) -> PyResult<(Buf<'py>, Vec<T>)> {
        self.param(name, 2);
        let py = self.py();
        let count = value.len()?;
        // `from_buffer` and `memoryview` both get the buffer with `PyObject_GetBuffer`, so
        // the error of `memoryview` is the error (class and message) of the ctypes layer.
        let view = py
            .import("builtins")?
            .getattr("memoryview")?
            .call1((value,))?;
        if !view.getattr("c_contiguous")?.is_truthy()? {
            return Err(PyTypeError::new_err(
                "underlying buffer is not C contiguous",
            ));
        }
        if view.getattr("readonly")?.is_truthy()? {
            return Err(PyTypeError::new_err("underlying buffer is not writable"));
        }
        let have: usize = view.getattr("nbytes")?.extract()?;
        let need = count.saturating_mul(T::SIZE);
        if have < need {
            return Err(PyValueError::new_err(format!(
                "Buffer size too small ({have} instead of at least {need} bytes)"
            )));
        }
        let bytes = view.call_method1("cast", ("B",))?;
        let raw: Vec<u8> = bytes
            .get_item(PySlice::new(py, 0, isize::try_from(need)?, 1))?
            .call_method0("tobytes")?
            .extract()?;
        let data = raw.chunks_exact(T::SIZE).map(T::from_ne).collect();
        Ok((
            Buf {
                object: value.clone(),
                bytes,
                need,
            },
            data,
        ))
    }

    /// Write the values back into the caller's buffer, as the C function writes in place.
    fn store<T: Real>(&self, buf: &Buf<'py>, data: &[T]) -> PyResult<()> {
        let mut raw = Vec::with_capacity(buf.need);
        for value in data {
            value.put_ne(&mut raw);
        }
        let py = self.py();
        buf.bytes.set_item(
            PySlice::new(py, 0, isize::try_from(buf.need)?, 1),
            PyBytes::new(py, &raw),
        )?;
        buf.bytes.call_method0("release")?;
        Ok(())
    }

    /// The output pointer parameter of the C function.
    fn out(&mut self) {
        self.param("out", 1);
    }

    /// The exception for a core error, with the C status that the C library returns.
    fn error(&self, error: &Error) -> PyErr {
        let (kind, field, reason) = crate::status_of(error);
        let position = match error {
            Error::InvalidInput { name, .. } => self
                .params
                .iter()
                .find(|(param, _)| param == name)
                .map(|(_, at)| *at),
            _ => None,
        };
        let status = position
            .and_then(|p| i32::try_from(p).ok())
            .and_then(|p| p.checked_add(1))
            .and_then(|p| p.checked_mul(256))
            .and_then(|p| p.checked_add(kind))
            .unwrap_or(kind);
        status_error(self.module, status, field, reason)
    }

    /// A result as a Python value, or the exception of its error.
    fn done<V, R: IntoPyObject<'py>>(
        &self,
        result: Result<V, Error>,
        convert: impl FnOnce(V) -> R,
    ) -> PyResult<Py<PyAny>> {
        match result {
            Ok(value) => convert(value).into_py_any(self.py()),
            Err(error) => Err(self.error(&error)),
        }
    }

    /// A real result as a Python float.
    fn real_out<T: Real>(&self, result: Result<T, Error>) -> PyResult<Py<PyAny>> {
        self.done(result, Into::<f64>::into)
    }

    /// A band result as the `Band` class of the module.
    fn band_out<T: Real>(&self, result: Result<Band<T>, Error>) -> PyResult<Py<PyAny>> {
        match result {
            Ok(band) => Ok(self
                .module
                .getattr("Band")?
                .call1((band.lower.into(), band.centre.into(), band.upper.into()))?
                .unbind()),
            Err(error) => Err(self.error(&error)),
        }
    }

    /// The caller's buffer object, for a function with no output pointer.
    fn buffer_out(&self, result: Result<(), Error>, buf: &Buf<'py>) -> PyResult<Py<PyAny>> {
        match result {
            Ok(()) => Ok(buf.object.clone().unbind()),
            Err(error) => Err(self.error(&error)),
        }
    }
}

/// `value & 0xFFFFFFFF`, as a ctypes 32-bit integer keeps a Python int.
fn mask(value: &Bound<'_, PyAny>) -> PyResult<u32> {
    value.call_method1("__and__", (0xFFFF_FFFF_u32,))?.extract()
}

/// The weighting of a C code, with the error of the C library.
fn weighting_of(code: i32) -> Result<Weighting, Error> {
    match code {
        0 => Ok(Weighting::A),
        1 => Ok(Weighting::C),
        2 => Ok(Weighting::Z),
        _ => Err(Error::InvalidInput {
            name: "weighting",
            reason: "the code is not 0, 1 or 2",
        }),
    }
}

/// The decay range of a C code, with the error of the C library.
fn decay_range_of(code: i32) -> Result<DecayRange, Error> {
    match code {
        0 => Ok(DecayRange::EarlyDecay),
        1 => Ok(DecayRange::T20),
        2 => Ok(DecayRange::T30),
        _ => Err(Error::InvalidInput {
            name: "range",
            reason: "the code is not 0, 1 or 2",
        }),
    }
}

/// Three values, as the C library checks a fixed triple.
fn triple<T: Copy>(values: &[T], name: &'static str) -> Result<[T; 3], Error> {
    values.try_into().map_err(|_| Error::InvalidInput {
        name,
        reason: "the array must contain exactly three elements",
    })
}

/// Rows of `N` values (the C length is `len / N`; the rest is not passed).
fn rows<T: Copy, const N: usize>(values: &[T]) -> Vec<[T; N]> {
    values
        .chunks_exact(N)
        .filter_map(|chunk| <[T; N]>::try_from(chunk).ok())
        .collect()
}

/// Put rows back over the first values of `values`.
fn unrows<T: Copy, const N: usize>(values: &mut [T], rows: &[[T; N]]) {
    for (slot, value) in values.iter_mut().zip(rows.iter().flatten()) {
        *slot = *value;
    }
}

/// Define one function in an f64 form and an `_f32` form over one generic body.
macro_rules! py_fn {
    ($name:ident, $name_f32:ident, ($($arg:ident),*), |$c:ident| $body:block) => {
        mod $name {
            use super::*;
            pub(super) fn run<'py, T: Real>(
                module: &Bound<'py, PyModule>,
                $($arg: &Bound<'py, PyAny>),*
            ) -> PyResult<Py<PyAny>> {
                let mut $c = Call::new(module);
                $body
            }
            #[doc = concat!("`", stringify!($name), "` in f64.")]
            #[pyfunction(pass_module)]
            #[pyo3(signature = ($($arg),*))]
            pub(super) fn $name<'py>(module: &Bound<'py, PyModule>, $($arg: &Bound<'py, PyAny>),*) -> PyResult<Py<PyAny>> {
                run::<f64>(module, $($arg),*)
            }
            #[doc = concat!("`", stringify!($name), "` in f32.")]
            #[pyfunction(pass_module)]
            #[pyo3(signature = ($($arg),*))]
            pub(super) fn $name_f32<'py>(module: &Bound<'py, PyModule>, $($arg: &Bound<'py, PyAny>),*) -> PyResult<Py<PyAny>> {
                run::<f32>(module, $($arg),*)
            }
        }
    };
}

/// A function of real scalars with one real result.
macro_rules! scalar_fn {
    ($name:ident, $name_f32:ident, $path:path, ($($arg:ident),*)) => {
        py_fn!($name, $name_f32, ($($arg),*), |c| {
            $(let $arg: T = c.real(stringify!($arg), $arg)?;)*
            c.out();
            let result = c.py().detach(move || $path($($arg),*));
            c.real_out(result)
        });
    };
}

scalar_fn!(
    db_from_power_ratio,
    db_from_power_ratio_f32,
    db::db_from_power_ratio,
    (ratio)
);
scalar_fn!(
    db_from_amplitude_ratio,
    db_from_amplitude_ratio_f32,
    db::db_from_amplitude_ratio,
    (ratio)
);
scalar_fn!(
    power_ratio_from_db,
    power_ratio_from_db_f32,
    db::power_ratio_from_db,
    (level)
);
scalar_fn!(
    amplitude_ratio_from_db,
    amplitude_ratio_from_db_f32,
    db::amplitude_ratio_from_db,
    (level)
);
scalar_fn!(
    db_difference,
    db_difference_f32,
    db::db_difference,
    (total, background)
);
scalar_fn!(
    speed_of_sound_air,
    speed_of_sound_air_f32,
    air::speed_of_sound_air,
    (temperature)
);
scalar_fn!(
    air_density,
    air_density_f32,
    air::air_density,
    (temperature, pressure)
);
scalar_fn!(
    characteristic_impedance_air,
    characteristic_impedance_air_f32,
    air::characteristic_impedance_air,
    (temperature, pressure)
);
scalar_fn!(
    wavelength,
    wavelength_f32,
    air::wavelength,
    (speed, frequency)
);
scalar_fn!(
    exposure_level_from_leq,
    exposure_level_from_leq_f32,
    lv::exposure_level_from_leq,
    (leq, duration)
);
scalar_fn!(
    molar_mass_humid_air,
    molar_mass_humid_air_f32,
    air::molar_mass_humid_air,
    (vapour_fraction)
);
scalar_fn!(
    heat_capacity_ratio_humid_air,
    heat_capacity_ratio_humid_air_f32,
    air::heat_capacity_ratio_humid_air,
    (vapour_fraction)
);
scalar_fn!(
    speed_of_sound_humid_air,
    speed_of_sound_humid_air_f32,
    air::speed_of_sound_humid_air,
    (temperature, vapour_fraction)
);
scalar_fn!(
    humid_air_density,
    humid_air_density_f32,
    air::humid_air_density,
    (temperature, pressure, vapour_fraction)
);
scalar_fn!(
    allowed_duration,
    allowed_duration_f32,
    lv::allowed_duration,
    (level, criterion_level, criterion_duration, exchange_rate)
);
scalar_fn!(
    dose_to_twa,
    dose_to_twa_f32,
    lv::dose_to_twa,
    (dose, criterion_level, exchange_rate)
);
scalar_fn!(
    mass_law_normal,
    mass_law_normal_f32,
    partition::mass_law_normal,
    (surface_mass, frequency, impedance)
);
scalar_fn!(
    mass_law_diffuse,
    mass_law_diffuse_f32,
    partition::mass_law_diffuse,
    (surface_mass, frequency, impedance, limit_angle)
);
scalar_fn!(
    critical_frequency,
    critical_frequency_f32,
    partition::critical_frequency,
    (speed, thickness, young_modulus, density, poisson_ratio)
);
scalar_fn!(
    sabine_reverberation_time,
    sabine_reverberation_time_f32,
    room::sabine_reverberation_time,
    (volume, absorption_area, speed, attenuation)
);
scalar_fn!(
    eyring_reverberation_time,
    eyring_reverberation_time_f32,
    room::eyring_reverberation_time,
    (volume, surface_area, mean_coefficient, speed, attenuation)
);
scalar_fn!(
    sabine_absorption_area,
    sabine_absorption_area_f32,
    room::sabine_absorption_area,
    (volume, reverberation_time, speed, attenuation)
);
scalar_fn!(
    eyring_mean_coefficient,
    eyring_mean_coefficient_f32,
    room::eyring_mean_coefficient,
    (volume, surface_area, reverberation_time, speed, attenuation)
);
scalar_fn!(
    room_constant,
    room_constant_f32,
    room::room_constant,
    (absorption_area, mean_coefficient)
);
scalar_fn!(
    critical_distance,
    critical_distance_f32,
    room::critical_distance,
    (directivity, room_constant)
);
scalar_fn!(
    direct_reverberant_level,
    direct_reverberant_level_f32,
    room::direct_reverberant_level,
    (power_level, directivity, distance, room_constant)
);
scalar_fn!(
    schroeder_frequency,
    schroeder_frequency_f32,
    room::schroeder_frequency,
    (reverberation_time, volume, speed)
);
scalar_fn!(
    mode_count,
    mode_count_f32,
    room::mode_count,
    (volume, area, edge_length, frequency, speed)
);
scalar_fn!(
    modal_density,
    modal_density_f32,
    room::modal_density,
    (volume, area, edge_length, frequency, speed)
);
scalar_fn!(
    mean_free_path,
    mean_free_path_f32,
    room::mean_free_path,
    (volume, area)
);
scalar_fn!(a_weighting, a_weighting_f32, wt::a_weighting, (frequency));
scalar_fn!(c_weighting, c_weighting_f32, wt::c_weighting, (frequency));

/// A function of one input array and real scalars with one real result.
macro_rules! array_fn {
    ($name:ident, $name_f32:ident, $path:path, $array:ident, ($($arg:ident),*)) => {
        py_fn!($name, $name_f32, ($array $(, $arg)*), |c| {
            let $array: Vec<T> = c.array(stringify!($array), $array)?;
            $(let $arg: T = c.real(stringify!($arg), $arg)?;)*
            c.out();
            let result = c.py().detach(move || $path(&$array $(, $arg)*));
            c.real_out(result)
        });
    };
}

array_fn!(db_sum, db_sum_f32, db::db_sum, levels, ());
array_fn!(db_mean, db_mean_f32, db::db_mean, levels, ());
array_fn!(
    equivalent_level,
    equivalent_level_f32,
    lv::equivalent_level,
    pressures,
    (reference)
);
array_fn!(
    exposure_level,
    exposure_level_f32,
    lv::exposure_level,
    pressures,
    (sample_rate, reference)
);
array_fn!(
    clarity,
    clarity_f32,
    cl::clarity,
    impulse,
    (sample_rate, early_time)
);
array_fn!(
    definition,
    definition_f32,
    cl::definition,
    impulse,
    (sample_rate, early_time)
);
array_fn!(
    centre_time,
    centre_time_f32,
    cl::centre_time,
    impulse,
    (sample_rate)
);
array_fn!(
    max_time_weighted_level,
    max_time_weighted_level_f32,
    lv::max_time_weighted_level,
    pressures,
    (sample_rate, time_constant, reference)
);
array_fn!(
    peak_level,
    peak_level_f32,
    lv::peak_level,
    pressures,
    (reference)
);

py_fn!(
    exceedance_level,
    exceedance_level_f32,
    (levels, percent),
    |c| {
        let mut levels: Vec<T> = c.array("levels", levels)?;
        let percent: T = c.real("percent", percent)?;
        c.out();
        let result = c
            .py()
            .detach(move || lv::exceedance_level(&mut levels, percent));
        c.real_out(result)
    }
);

/// A function of two input arrays and real scalars with one real result.
macro_rules! pair_fn {
    ($name:ident, $name_f32:ident, $path:path, ($($pre:ident),*), $a:ident, $b:ident, ($($arg:ident),*)) => {
        py_fn!($name, $name_f32, ($($pre, )* $a, $b $(, $arg)*), |c| {
            $(let $pre: T = c.real(stringify!($pre), $pre)?;)*
            let $a: Vec<T> = c.array(stringify!($a), $a)?;
            let $b: Vec<T> = c.array(stringify!($b), $b)?;
            $(let $arg: T = c.real(stringify!($arg), $arg)?;)*
            c.out();
            let result = c.py().detach(move || $path($($pre, )* &$a, &$b $(, $arg)*));
            c.real_out(result)
        });
    };
}

pair_fn!(
    daily_exposure_level,
    daily_exposure_level_f32,
    lv::daily_exposure_level,
    (),
    levels,
    durations,
    (reference_duration)
);
pair_fn!(
    noise_dose,
    noise_dose_f32,
    lv::noise_dose,
    (),
    levels,
    durations,
    (
        criterion_level,
        criterion_duration,
        exchange_rate,
        threshold
    )
);
pair_fn!(
    absorption_area,
    absorption_area_f32,
    room::absorption_area,
    (),
    areas,
    coefficients,
    ()
);
pair_fn!(
    mean_absorption_coefficient,
    mean_absorption_coefficient_f32,
    room::mean_absorption_coefficient,
    (),
    areas,
    coefficients,
    ()
);
pair_fn!(
    millington_reverberation_time,
    millington_reverberation_time_f32,
    room::millington_reverberation_time,
    (volume),
    areas,
    coefficients,
    (speed, attenuation)
);

py_fn!(
    fitzroy_reverberation_time,
    fitzroy_reverberation_time_f32,
    (volume, areas, coefficients, speed),
    |c| {
        let volume: T = c.real("volume", volume)?;
        let areas: Vec<T> = c.array("areas", areas)?;
        let coefficients: Vec<T> = c.array("coefficients", coefficients)?;
        let speed: T = c.real("speed", speed)?;
        c.out();
        let result = c.py().detach(move || {
            room::fitzroy_reverberation_time(
                volume,
                triple(&areas, "areas")?,
                triple(&coefficients, "coefficients")?,
                speed,
            )
        });
        c.real_out(result)
    }
);

py_fn!(
    rectangular_mode_frequency,
    rectangular_mode_frequency_f32,
    (lengths, orders, speed),
    |c| {
        let lengths: Vec<T> = c.array("lengths", lengths)?;
        let orders = c.uints("orders", orders)?;
        let speed: T = c.real("speed", speed)?;
        c.out();
        let result = c.py().detach(move || {
            room::rectangular_mode_frequency(
                triple(&lengths, "lengths")?,
                triple(&orders, "orders")?,
                speed,
            )
        });
        c.real_out(result)
    }
);

py_fn!(
    exact_centre_frequency,
    exact_centre_frequency_f32,
    (fraction, index),
    |c| {
        let fraction = c.bits("fraction", fraction)?;
        let index = c.int("index", index)?;
        c.out();
        let result = c
            .py()
            .detach(move || bands::exact_centre_frequency::<T>(fraction, index));
        c.real_out(result)
    }
);

py_fn!(band_edges, band_edges_f32, (fraction, index), |c| {
    let fraction = c.bits("fraction", fraction)?;
    let index = c.int("index", index)?;
    c.out();
    let result = c
        .py()
        .detach(move || bands::band_edges::<T>(fraction, index));
    c.band_out(result)
});

py_fn!(band_index, band_index_f32, (fraction, frequency), |c| {
    let fraction = c.bits("fraction", fraction)?;
    let frequency: T = c.real("frequency", frequency)?;
    c.out();
    let result = c
        .py()
        .detach(move || bands::band_index(fraction, frequency));
    c.done(result, |index| index)
});

py_fn!(
    frequency_weighting,
    frequency_weighting_f32,
    (weighting, frequency),
    |c| {
        let weighting = c.int("weighting", weighting)?;
        let frequency: T = c.real("frequency", frequency)?;
        c.out();
        let result = c
            .py()
            .detach(move || wt::frequency_weighting(weighting_of(weighting)?, frequency));
        c.real_out(result)
    }
);

py_fn!(
    weighted_total_level,
    weighted_total_level_f32,
    (weighting, fraction, first_index, band_levels),
    |c| {
        let weighting = c.int("weighting", weighting)?;
        let fraction = c.bits("fraction", fraction)?;
        let first_index = c.int("first_index", first_index)?;
        let band_levels: Vec<T> = c.array("band_levels", band_levels)?;
        c.out();
        let result = c.py().detach(move || {
            wt::weighted_total_level(
                weighting_of(weighting)?,
                fraction,
                first_index,
                &band_levels,
            )
        });
        c.real_out(result)
    }
);

py_fn!(
    sos_response_db,
    sos_response_db_f32,
    (sos, frequency, sample_rate),
    |c| {
        let sos: Vec<T> = c.array("sos", sos)?;
        let frequency: T = c.real("frequency", frequency)?;
        let sample_rate: T = c.real("sample_rate", sample_rate)?;
        c.out();
        let result = c
            .py()
            .detach(move || wt::sos_response_db(&rows::<T, 6>(&sos), frequency, sample_rate));
        c.real_out(result)
    }
);

py_fn!(schroeder_decay, schroeder_decay_f32, (impulse, out), |c| {
    let impulse: Vec<T> = c.array("impulse", impulse)?;
    let (buf, mut data) = c.buffer::<T>("out", out)?;
    let (result, data) = c.py().detach(move || {
        let result = decay::schroeder_decay(&impulse, &mut data);
        (result, data)
    });
    c.store(&buf, &data)?;
    c.buffer_out(result, &buf)
});

py_fn!(
    exponential_mean_squares,
    exponential_mean_squares_f32,
    (pressures, sample_rate, time_constant, out),
    |c| {
        let pressures: Vec<T> = c.array("pressures", pressures)?;
        let sample_rate: T = c.real("sample_rate", sample_rate)?;
        let time_constant: T = c.real("time_constant", time_constant)?;
        let (buf, mut data) = c.buffer::<T>("out", out)?;
        let (result, data) = c.py().detach(move || {
            let result =
                lv::exponential_mean_squares(&pressures, sample_rate, time_constant, &mut data);
            (result, data)
        });
        c.store(&buf, &data)?;
        c.buffer_out(result, &buf)
    }
);

py_fn!(
    decay_time,
    decay_time_f32,
    (impulse, sample_rate, range, scratch),
    |c| {
        let impulse: Vec<T> = c.array("impulse", impulse)?;
        let sample_rate: T = c.real("sample_rate", sample_rate)?;
        let range = c.int("range", range)?;
        let (buf, mut data) = c.buffer::<T>("scratch", scratch)?;
        c.out();
        let (result, data) = c.py().detach(move || {
            let result = decay_range_of(range)
                .and_then(|range| decay::decay_time(&impulse, sample_rate, range, &mut data));
            (result, data)
        });
        c.store(&buf, &data)?;
        c.real_out(result)
    }
);

py_fn!(
    decay_time_between,
    decay_time_between_f32,
    (impulse, sample_rate, start_db, end_db, scratch),
    |c| {
        let impulse: Vec<T> = c.array("impulse", impulse)?;
        let sample_rate: T = c.real("sample_rate", sample_rate)?;
        let start_db: T = c.real("start_db", start_db)?;
        let end_db: T = c.real("end_db", end_db)?;
        let (buf, mut data) = c.buffer::<T>("scratch", scratch)?;
        c.out();
        let (result, data) = c.py().detach(move || {
            let result =
                decay::decay_time_between(&impulse, sample_rate, start_db, end_db, &mut data);
            (result, data)
        });
        c.store(&buf, &data)?;
        c.real_out(result)
    }
);

py_fn!(
    band_filter,
    band_filter_f32,
    (fraction, index, order, sample_rate, sos),
    |c| {
        let fraction = c.bits("fraction", fraction)?;
        let index = c.int("index", index)?;
        let order = c.bits("order", order)?;
        let sample_rate: T = c.real("sample_rate", sample_rate)?;
        let (buf, mut data) = c.buffer::<T>("sos", sos)?;
        c.out();
        let (result, data) = c.py().detach(move || {
            let mut sections = rows::<T, 6>(&data);
            let result = bands::band_filter(fraction, index, order, sample_rate, &mut sections);
            unrows(&mut data, &sections);
            (result, data)
        });
        c.store(&buf, &data)?;
        c.done(result, |count| count)
    }
);

py_fn!(
    weighting_filter,
    weighting_filter_f32,
    (weighting, sample_rate, sos),
    |c| {
        let weighting = c.int("weighting", weighting)?;
        let sample_rate: T = c.real("sample_rate", sample_rate)?;
        let (buf, mut data) = c.buffer::<T>("sos", sos)?;
        c.out();
        let (result, data) = c.py().detach(move || {
            let mut sections = rows::<T, 6>(&data);
            let result = weighting_of(weighting)
                .and_then(|weighting| wt::weighting_filter(weighting, sample_rate, &mut sections));
            unrows(&mut data, &sections);
            (result, data)
        });
        c.store(&buf, &data)?;
        c.done(result, |count| count)
    }
);

py_fn!(sos_filter, sos_filter_f32, (sos, state, input, out), |c| {
    let sos: Vec<T> = c.array("sos", sos)?;
    let (state_buf, mut state_data) = c.buffer::<T>("state", state)?;
    let input: Vec<T> = c.array("input", input)?;
    let (buf, mut data) = c.buffer::<T>("out", out)?;
    let (result, state_data, data) = c.py().detach(move || {
        let mut pairs = rows::<T, 2>(&state_data);
        let result = wt::sos_filter(&rows::<T, 6>(&sos), &mut pairs, &input, &mut data);
        unrows(&mut state_data, &pairs);
        (result, state_data, data)
    });
    c.store(&state_buf, &state_data)?;
    c.store(&buf, &data)?;
    c.buffer_out(result, &buf)
});

py_fn!(
    weighted_band_levels,
    weighted_band_levels_f32,
    (weighting, fraction, first_index, band_levels, out),
    |c| {
        let weighting = c.int("weighting", weighting)?;
        let fraction = c.bits("fraction", fraction)?;
        let first_index = c.int("first_index", first_index)?;
        let band_levels: Vec<T> = c.array("band_levels", band_levels)?;
        let (buf, mut data) = c.buffer::<T>("out", out)?;
        let (result, data) = c.py().detach(move || {
            let result = weighting_of(weighting).and_then(|weighting| {
                wt::weighted_band_levels(weighting, fraction, first_index, &band_levels, &mut data)
            });
            (result, data)
        });
        c.store(&buf, &data)?;
        c.buffer_out(result, &buf)
    }
);

/// The layout of a C code, with the error of the C library.
fn layout_of(code: i32) -> Result<Layout, Error> {
    match code {
        0 => Ok(Layout::Mono),
        1 => Ok(Layout::Stereo),
        2 => Ok(Layout::Surround51),
        _ => Err(Error::InvalidInput {
            name: "layout",
            reason: "the code is not 0, 1 or 2",
        }),
    }
}

/// Rows of four values as the two-by-two state of a segment filter.
fn quads<T: Copy>(values: &[T]) -> Vec<[[T; 2]; 2]> {
    values
        .chunks_exact(4)
        .map(|v| [[v[0], v[1]], [v[2], v[3]]])
        .collect()
}

/// Put segment filter states back over the first values of `values`.
fn unquads<T: Copy>(values: &mut [T], state: &[[[T; 2]; 2]]) {
    for (slot, value) in values.iter_mut().zip(state.iter().flatten().flatten()) {
        *slot = *value;
    }
}

/// Planar channels of `frames` values each, with the checks and errors of the C library.
fn planar<T>(samples: &[T], frames: usize, count: usize) -> Result<Vec<&[T]>, Error> {
    if count == 0 || count > 6 {
        return Err(Error::InvalidInput {
            name: "channel_count",
            reason: "the count must be 1 to 6",
        });
    }
    if frames.checked_mul(count) != Some(samples.len()) {
        return Err(Error::InvalidInput {
            name: "samples",
            reason: "the length must be frames times channels",
        });
    }
    Ok((0..count)
        .map(|k| &samples[k * frames..(k + 1) * frames])
        .collect())
}

py_fn!(
    highest_band_index,
    highest_band_index_f32,
    (fraction, sample_rate),
    |c| {
        let fraction = c.bits("fraction", fraction)?;
        let sample_rate: T = c.real("sample_rate", sample_rate)?;
        c.out();
        let result = c
            .py()
            .detach(move || recording::highest_band_index(fraction, sample_rate));
        c.done(result, |value| value)
    }
);

py_fn!(
    calibration_factor,
    calibration_factor_f32,
    (samples, known_rms),
    |c| {
        let samples: Vec<T> = c.array("samples", samples)?;
        let known_rms: T = c.real("known_rms", known_rms)?;
        c.out();
        let result = c
            .py()
            .detach(move || recording::calibration_factor(&samples, known_rms));
        c.real_out(result)
    }
);

py_fn!(
    calibration_level_u,
    calibration_level_u_f32,
    (calibration, calibration_u),
    |c| {
        let calibration: T = c.real("calibration", calibration)?;
        let calibration_u: T = c.real("calibration_u", calibration_u)?;
        c.out();
        let result = c
            .py()
            .detach(move || recording::calibration_level_u(calibration, calibration_u));
        c.real_out(result)
    }
);

py_fn!(
    band_bank_design,
    band_bank_design_f32,
    (fraction, first_index, order, sample_rate, sos),
    |c| {
        let fraction = c.bits("fraction", fraction)?;
        let first_index = c.int("first_index", first_index)?;
        let order = c.bits("order", order)?;
        let sample_rate: T = c.real("sample_rate", sample_rate)?;
        let (buf, mut data) = c.buffer::<T>("sos", sos)?;
        c.out();
        let (result, data) = c.py().detach(move || {
            let mut sections = rows::<T, 6>(&data);
            let result = recording::band_bank_design(
                fraction,
                first_index,
                order,
                sample_rate,
                &mut sections,
            );
            unrows(&mut data, &sections);
            (result, data)
        });
        c.store(&buf, &data)?;
        c.done(result, |count| count)
    }
);

py_fn!(
    band_bank_accumulate,
    band_bank_accumulate_f32,
    (order, sos, state, samples, calibration, energy),
    |c| {
        let order = c.bits("order", order)?;
        let sos: Vec<T> = c.array("sos", sos)?;
        let (state_buf, mut state_data) = c.buffer::<T>("state", state)?;
        let samples: Vec<T> = c.array("samples", samples)?;
        let calibration: T = c.real("calibration", calibration)?;
        let (buf, mut data) = c.buffer::<T>("energy", energy)?;
        let (result, state_data, data) = c.py().detach(move || {
            let mut pairs = rows::<T, 2>(&state_data);
            let result = recording::band_bank_accumulate(
                order,
                &rows::<T, 6>(&sos),
                &mut pairs,
                &samples,
                calibration,
                &mut data,
            );
            unrows(&mut state_data, &pairs);
            (result, state_data, data)
        });
        c.store(&state_buf, &state_data)?;
        c.store(&buf, &data)?;
        c.buffer_out(result, &buf)
    }
);

py_fn!(
    band_bank_levels,
    band_bank_levels_f32,
    (energy, count, reference, out),
    |c| {
        let energy: Vec<T> = c.array("energy", energy)?;
        let count = c.bits("count", count)? as usize;
        let reference: T = c.real("reference", reference)?;
        let (buf, mut data) = c.buffer::<T>("out", out)?;
        let (result, data) = c.py().detach(move || {
            let result = recording::band_bank_levels(&energy, count, reference, &mut data);
            (result, data)
        });
        c.store(&buf, &data)?;
        c.buffer_out(result, &buf)
    }
);

py_fn!(
    recording_band_levels,
    recording_band_levels_f32,
    (
        fraction,
        first_index,
        order,
        samples,
        sample_rate,
        calibration,
        reference,
        sos,
        state,
        out
    ),
    |c| {
        let fraction = c.bits("fraction", fraction)?;
        let first_index = c.int("first_index", first_index)?;
        let order = c.bits("order", order)?;
        let samples: Vec<T> = c.array("samples", samples)?;
        let sample_rate: T = c.real("sample_rate", sample_rate)?;
        let calibration: T = c.real("calibration", calibration)?;
        let reference: T = c.real("reference", reference)?;
        let (sos_buf, mut sos_data) = c.buffer::<T>("sos", sos)?;
        let (state_buf, mut state_data) = c.buffer::<T>("state", state)?;
        let (buf, mut data) = c.buffer::<T>("out", out)?;
        let (result, sos_data, state_data, data) = c.py().detach(move || {
            let setup = recording::Setup {
                sample_rate,
                calibration,
                reference,
            };
            let mut sections = rows::<T, 6>(&sos_data);
            let mut pairs = rows::<T, 2>(&state_data);
            let result = recording::recording_band_levels(
                fraction,
                first_index,
                order,
                &samples,
                setup,
                &mut sections,
                &mut pairs,
                &mut data,
            );
            unrows(&mut sos_data, &sections);
            unrows(&mut state_data, &pairs);
            (result, sos_data, state_data, data)
        });
        c.store(&sos_buf, &sos_data)?;
        c.store(&state_buf, &state_data)?;
        c.store(&buf, &data)?;
        c.buffer_out(result, &buf)
    }
);

py_fn!(
    weighted_energy_accumulate,
    weighted_energy_accumulate_f32,
    (sos, state, samples, calibration, energy),
    |c| {
        let sos: Vec<T> = c.array("sos", sos)?;
        let (state_buf, mut state_data) = c.buffer::<T>("state", state)?;
        let samples: Vec<T> = c.array("samples", samples)?;
        let calibration: T = c.real("calibration", calibration)?;
        let (buf, mut data) = c.buffer::<T>("energy", energy)?;
        let (result, state_data, data) = c.py().detach(move || {
            let mut pairs = rows::<T, 2>(&state_data);
            let result = match data.first_mut() {
                Some(total) => recording::weighted_energy_accumulate(
                    &rows::<T, 6>(&sos),
                    &mut pairs,
                    &samples,
                    calibration,
                    total,
                ),
                None => Err(Error::InvalidInput {
                    name: "energy",
                    reason: "needs one value",
                }),
            };
            unrows(&mut state_data, &pairs);
            (result, state_data, data)
        });
        c.store(&state_buf, &state_data)?;
        c.store(&buf, &data)?;
        c.buffer_out(result, &buf)
    }
);

py_fn!(
    recording_total_level,
    recording_total_level_f32,
    (
        weighting,
        samples,
        sample_rate,
        calibration,
        reference,
        sos,
        state
    ),
    |c| {
        let weighting = c.int("weighting", weighting)?;
        let samples: Vec<T> = c.array("samples", samples)?;
        let sample_rate: T = c.real("sample_rate", sample_rate)?;
        let calibration: T = c.real("calibration", calibration)?;
        let reference: T = c.real("reference", reference)?;
        let (sos_buf, mut sos_data) = c.buffer::<T>("sos", sos)?;
        let (state_buf, mut state_data) = c.buffer::<T>("state", state)?;
        c.out();
        let (result, sos_data, state_data) = c.py().detach(move || {
            let setup = recording::Setup {
                sample_rate,
                calibration,
                reference,
            };
            let mut sections = rows::<T, 6>(&sos_data);
            let mut pairs = rows::<T, 2>(&state_data);
            let result = weighting_of(weighting).and_then(|weighting| {
                recording::recording_total_level(
                    weighting,
                    &samples,
                    setup,
                    &mut sections,
                    &mut pairs,
                )
            });
            unrows(&mut sos_data, &sections);
            unrows(&mut state_data, &pairs);
            (result, sos_data, state_data)
        });
        c.store(&sos_buf, &sos_data)?;
        c.store(&state_buf, &state_data)?;
        c.real_out(result)
    }
);

py_fn!(
    recording_level_series,
    recording_level_series_f32,
    (
        weighting,
        samples,
        sample_rate,
        calibration,
        reference,
        time_constant,
        sos,
        state,
        out
    ),
    |c| {
        let weighting = c.int("weighting", weighting)?;
        let samples: Vec<T> = c.array("samples", samples)?;
        let sample_rate: T = c.real("sample_rate", sample_rate)?;
        let calibration: T = c.real("calibration", calibration)?;
        let reference: T = c.real("reference", reference)?;
        let time_constant: T = c.real("time_constant", time_constant)?;
        let (sos_buf, mut sos_data) = c.buffer::<T>("sos", sos)?;
        let (state_buf, mut state_data) = c.buffer::<T>("state", state)?;
        let (buf, mut data) = c.buffer::<T>("out", out)?;
        let (result, sos_data, state_data, data) = c.py().detach(move || {
            let setup = recording::Setup {
                sample_rate,
                calibration,
                reference,
            };
            let mut sections = rows::<T, 6>(&sos_data);
            let mut pairs = rows::<T, 2>(&state_data);
            let result = weighting_of(weighting).and_then(|weighting| {
                recording::recording_level_series(
                    weighting,
                    &samples,
                    setup,
                    time_constant,
                    &mut sections,
                    &mut pairs,
                    &mut data,
                )
            });
            unrows(&mut sos_data, &sections);
            unrows(&mut state_data, &pairs);
            (result, sos_data, state_data, data)
        });
        c.store(&sos_buf, &sos_data)?;
        c.store(&state_buf, &state_data)?;
        c.store(&buf, &data)?;
        c.buffer_out(result, &buf)
    }
);

py_fn!(
    channel_weights,
    channel_weights_f32,
    (layout, weights),
    |c| {
        let layout = c.int("layout", layout)?;
        let (buf, mut data) = c.buffer::<T>("weights", weights)?;
        c.out();
        let (result, data) = c.py().detach(move || {
            let result =
                layout_of(layout).and_then(|layout| loudness::channel_weights(layout, &mut data));
            (result, data)
        });
        c.store(&buf, &data)?;
        c.done(result, |count| count)
    }
);

py_fn!(
    k_weighting_design,
    k_weighting_design_f32,
    (sample_rate, out),
    |c| {
        let sample_rate: T = c.real("sample_rate", sample_rate)?;
        let (buf, mut data) = c.buffer::<T>("out", out)?;
        let length_at = c.params.last().map_or(0, |last| last.1) + 1;
        c.params.push(("out_len", length_at));
        let (result, data) = c.py().detach(move || {
            let result = loudness::k_weighting_design(sample_rate).and_then(|design| {
                if data.len() < 12 {
                    return Err(Error::InvalidInput {
                        name: "out_len",
                        reason: "twelve slots are needed",
                    });
                }
                unrows(&mut data, &design);
                Ok(())
            });
            (result, data)
        });
        c.store(&buf, &data)?;
        c.buffer_out(result, &buf)
    }
);

py_fn!(segment_length, segment_length_f32, (sample_rate), |c| {
    let sample_rate: T = c.real("sample_rate", sample_rate)?;
    c.out();
    let result = c.py().detach(move || loudness::segment_length(sample_rate));
    c.done(result, |count| count)
});

py_fn!(
    segment_powers,
    segment_powers_f32,
    (
        samples,
        frames,
        channel_count,
        weights,
        sample_rate,
        state,
        out
    ),
    |c| {
        let samples: Vec<T> = c.array("samples", samples)?;
        let frames = c.bits("frames", frames)? as usize;
        let channel_count = c.bits("channel_count", channel_count)? as usize;
        let weights: Vec<T> = c.array("weights", weights)?;
        let sample_rate: T = c.real("sample_rate", sample_rate)?;
        let (state_buf, mut state_data) = c.buffer::<T>("state", state)?;
        let (buf, mut data) = c.buffer::<T>("out", out)?;
        c.out();
        let (result, state_data, data) = c.py().detach(move || {
            let mut quad = quads(&state_data);
            let result = planar(&samples, frames, channel_count).and_then(|channels| {
                loudness::segment_powers(&channels, &weights, sample_rate, &mut quad, &mut data)
            });
            unquads(&mut state_data, &quad);
            (result, state_data, data)
        });
        c.store(&state_buf, &state_data)?;
        c.store(&buf, &data)?;
        c.done(result, |count| count)
    }
);

py_fn!(loudness_from_power, loudness_from_power_f32, (power), |c| {
    let power: T = c.real("power", power)?;
    c.out();
    let result = c.py().detach(move || loudness::loudness_from_power(power));
    c.real_out(result)
});

py_fn!(
    loudness_from_power_u,
    loudness_from_power_u_f32,
    (power, power_u),
    |c| {
        let power: T = c.real("power", power)?;
        let power_u: T = c.real("power_u", power_u)?;
        c.out();
        let result = c
            .py()
            .detach(move || loudness::loudness_from_power_u(power, power_u));
        c.real_out(result)
    }
);

py_fn!(
    windowed_loudness,
    windowed_loudness_f32,
    (segments, window, out),
    |c| {
        let segments: Vec<T> = c.array("segments", segments)?;
        let window = c.bits("window", window)? as usize;
        let (buf, mut data) = c.buffer::<T>("out", out)?;
        c.out();
        let (result, data) = c.py().detach(move || {
            let result = loudness::windowed_loudness(&segments, window, &mut data);
            (result, data)
        });
        c.store(&buf, &data)?;
        c.done(result, |count| count)
    }
);

py_fn!(
    momentary_loudness_series,
    momentary_loudness_series_f32,
    (segments, out),
    |c| {
        let segments: Vec<T> = c.array("segments", segments)?;
        let (buf, mut data) = c.buffer::<T>("out", out)?;
        c.out();
        let (result, data) = c.py().detach(move || {
            let result = loudness::momentary_loudness_series(&segments, &mut data);
            (result, data)
        });
        c.store(&buf, &data)?;
        c.done(result, |count| count)
    }
);

py_fn!(
    short_term_loudness_series,
    short_term_loudness_series_f32,
    (segments, out),
    |c| {
        let segments: Vec<T> = c.array("segments", segments)?;
        let (buf, mut data) = c.buffer::<T>("out", out)?;
        c.out();
        let (result, data) = c.py().detach(move || {
            let result = loudness::short_term_loudness_series(&segments, &mut data);
            (result, data)
        });
        c.store(&buf, &data)?;
        c.done(result, |count| count)
    }
);

py_fn!(
    integrated_loudness,
    integrated_loudness_f32,
    (segments),
    |c| {
        let segments: Vec<T> = c.array("segments", segments)?;
        c.out();
        let result = c
            .py()
            .detach(move || loudness::integrated_loudness(&segments));
        c.real_out(result)
    }
);

py_fn!(
    programme_loudness,
    programme_loudness_f32,
    (layout, samples, frames, sample_rate, segments),
    |c| {
        let layout = c.int("layout", layout)?;
        let samples: Vec<T> = c.array("samples", samples)?;
        let frames = c.bits("frames", frames)? as usize;
        let sample_rate: T = c.real("sample_rate", sample_rate)?;
        let (buf, mut data) = c.buffer::<T>("segments", segments)?;
        c.out();
        let (result, data) = c.py().detach(move || {
            let result = layout_of(layout).and_then(|layout| {
                let channels = planar(&samples, frames, layout.channels())?;
                loudness::programme_loudness(&channels, layout, sample_rate, &mut data)
            });
            (result, data)
        });
        c.store(&buf, &data)?;
        c.real_out(result)
    }
);

/// Add the f64 and f32 form of each named function to the module.
macro_rules! add_all {
    ($module:ident, $($name:ident $name_f32:ident),* $(,)?) => {
        $(
            $module.add_function(wrap_pyfunction!($name::$name, $module)?)?;
            $module.add_function(wrap_pyfunction!($name::$name_f32, $module)?)?;
        )*
    };
}

/// Add every public function to the module.
pub(crate) fn add(module: &Bound<'_, PyModule>) -> PyResult<()> {
    add_all!(
        module,
        db_from_power_ratio db_from_power_ratio_f32,
        db_from_amplitude_ratio db_from_amplitude_ratio_f32,
        power_ratio_from_db power_ratio_from_db_f32,
        amplitude_ratio_from_db amplitude_ratio_from_db_f32,
        db_sum db_sum_f32,
        db_mean db_mean_f32,
        db_difference db_difference_f32,
        speed_of_sound_air speed_of_sound_air_f32,
        air_density air_density_f32,
        characteristic_impedance_air characteristic_impedance_air_f32,
        wavelength wavelength_f32,
        exact_centre_frequency exact_centre_frequency_f32,
        band_edges band_edges_f32,
        band_index band_index_f32,
        equivalent_level equivalent_level_f32,
        exposure_level exposure_level_f32,
        exposure_level_from_leq exposure_level_from_leq_f32,
        exceedance_level exceedance_level_f32,
        schroeder_decay schroeder_decay_f32,
        decay_time decay_time_f32,
        decay_time_between decay_time_between_f32,
        clarity clarity_f32,
        definition definition_f32,
        centre_time centre_time_f32,
        molar_mass_humid_air molar_mass_humid_air_f32,
        heat_capacity_ratio_humid_air heat_capacity_ratio_humid_air_f32,
        speed_of_sound_humid_air speed_of_sound_humid_air_f32,
        humid_air_density humid_air_density_f32,
        band_filter band_filter_f32,
        exponential_mean_squares exponential_mean_squares_f32,
        max_time_weighted_level max_time_weighted_level_f32,
        peak_level peak_level_f32,
        daily_exposure_level daily_exposure_level_f32,
        noise_dose noise_dose_f32,
        allowed_duration allowed_duration_f32,
        dose_to_twa dose_to_twa_f32,
        mass_law_normal mass_law_normal_f32,
        mass_law_diffuse mass_law_diffuse_f32,
        critical_frequency critical_frequency_f32,
        absorption_area absorption_area_f32,
        mean_absorption_coefficient mean_absorption_coefficient_f32,
        sabine_reverberation_time sabine_reverberation_time_f32,
        eyring_reverberation_time eyring_reverberation_time_f32,
        sabine_absorption_area sabine_absorption_area_f32,
        eyring_mean_coefficient eyring_mean_coefficient_f32,
        millington_reverberation_time millington_reverberation_time_f32,
        room_constant room_constant_f32,
        critical_distance critical_distance_f32,
        direct_reverberant_level direct_reverberant_level_f32,
        schroeder_frequency schroeder_frequency_f32,
        rectangular_mode_frequency rectangular_mode_frequency_f32,
        mode_count mode_count_f32,
        modal_density modal_density_f32,
        mean_free_path mean_free_path_f32,
        fitzroy_reverberation_time fitzroy_reverberation_time_f32,
        a_weighting a_weighting_f32,
        c_weighting c_weighting_f32,
        frequency_weighting frequency_weighting_f32,
        weighting_filter weighting_filter_f32,
        sos_response_db sos_response_db_f32,
        sos_filter sos_filter_f32,
        weighted_band_levels weighted_band_levels_f32,
        weighted_total_level weighted_total_level_f32,
        highest_band_index highest_band_index_f32,
        calibration_factor calibration_factor_f32,
        calibration_level_u calibration_level_u_f32,
        band_bank_design band_bank_design_f32,
        band_bank_accumulate band_bank_accumulate_f32,
        band_bank_levels band_bank_levels_f32,
        recording_band_levels recording_band_levels_f32,
        weighted_energy_accumulate weighted_energy_accumulate_f32,
        recording_total_level recording_total_level_f32,
        recording_level_series recording_level_series_f32,
        channel_weights channel_weights_f32,
        k_weighting_design k_weighting_design_f32,
        segment_length segment_length_f32,
        segment_powers segment_powers_f32,
        loudness_from_power loudness_from_power_f32,
        loudness_from_power_u loudness_from_power_u_f32,
        windowed_loudness windowed_loudness_f32,
        momentary_loudness_series momentary_loudness_series_f32,
        short_term_loudness_series short_term_loudness_series_f32,
        integrated_loudness integrated_loudness_f32,
        programme_loudness programme_loudness_f32,
    );
    Ok(())
}
