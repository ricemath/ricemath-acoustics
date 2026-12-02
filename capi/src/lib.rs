//! Stateless C bindings for decibel arithmetic, dry air, and single partitions.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_acoustics::{Error, air, db, partition};

#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    // Core functions return errors. A static library is the last Rust artifact
    // of a firmware image and must hold the panic handler.
    loop {
        core::hint::spin_loop();
    }
}

/// The computation succeeded.
pub const RM_ACOUSTICS_OK: i32 = 0;
/// A core Error::InvalidInput.
pub const RM_ACOUSTICS_INVALID_INPUT: i32 = 1;
/// A core Error::NoValue.
pub const RM_ACOUSTICS_NO_VALUE: i32 = 2;
/// A required pointer is null.
pub const RM_ACOUSTICS_NULL_POINTER: i32 = 3;
/// A panic was caught.
pub const RM_ACOUSTICS_PANIC: i32 = 4;
/// An error variant unknown to this version.
pub const RM_ACOUSTICS_UNKNOWN_ERROR: i32 = 5;

fn at(kind: i32, position: Option<usize>) -> i32 {
    position
        .and_then(|p| i32::try_from(p).ok())
        .and_then(|p| p.checked_add(1))
        .and_then(|p| p.checked_mul(256))
        .and_then(|p| p.checked_add(kind))
        .unwrap_or(kind)
}

/// Encode an error kind and the first C parameter whose names contain its name.
/// Unmapped names and errors without a name have no parameter position.
#[must_use]
pub fn error_code(e: &Error, params: &[&[&str]]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => at(
            RM_ACOUSTICS_INVALID_INPUT,
            params.iter().position(|names| names.contains(name)),
        ),
        Error::NoValue { .. } => RM_ACOUSTICS_NO_VALUE,
        _ => RM_ACOUSTICS_UNKNOWN_ERROR,
    }
}

fn guard(f: impl FnOnce() -> Result<(), Error>) -> i32 {
    #[cfg(feature = "std")]
    let result = match std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) {
        Ok(result) => result,
        Err(_) => return RM_ACOUSTICS_PANIC,
    };
    #[cfg(not(feature = "std"))]
    let result = f();
    match result {
        Ok(()) => RM_ACOUSTICS_OK,
        Err(e) => error_code(&e, &[]),
    }
}

fn run(nulls: &[bool], params: &[&[&str]], f: impl FnOnce() -> Result<(), Error>) -> i32 {
    if let Some(position) = nulls.iter().position(|is_null| *is_null) {
        return at(RM_ACOUSTICS_NULL_POINTER, Some(position));
    }
    let mut code = RM_ACOUSTICS_OK;
    let guarded = guard(|| {
        if let Err(e) = f() {
            code = error_code(&e, params);
        }
        Ok(())
    });
    if guarded == RM_ACOUSTICS_OK {
        code
    } else {
        guarded
    }
}

unsafe fn put<V: Into<O>, O>(out: *mut O, result: Result<V, Error>) -> Result<(), Error> {
    let value = result?.into();
    // SAFETY: The caller supplies an aligned writable output pointer.
    unsafe { out.write(value) };
    Ok(())
}

unsafe fn slice<'a, T>(p: *const T, n: usize) -> &'a [T] {
    if n == 0 {
        &[]
    } else {
        // SAFETY: The caller guarantees n initialized contiguous elements and a valid lifetime.
        unsafe { core::slice::from_raw_parts(p, n) }
    }
}

#[rustfmt::skip]
macro_rules! abi {
    (val, $t:ty) => { $t };
    (len, $t:ty) => { usize };
    (arr, $t:ty) => { *const $t };
    (out, $t:ty) => { *mut $t };
}
#[rustfmt::skip]
macro_rules! null {
    ($a:ident, val) => { false };
    ($a:ident, len) => { false };
    ($a:ident, arr) => { $a.is_null() };
    ($a:ident, out) => { $a.is_null() };
}
#[rustfmt::skip]
macro_rules! names {
    ($a:ident, $kind:ident) => { &[stringify!($a)] };
}
macro_rules! export {
    ($doc:literal, $name:ident, $name_f32:ident, ($($a:ident: $kind:ident),*), $body:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their parameter lengths.
        /// Inputs must remain readable during the call; the scalar output must be writable.
        /// Output storage must not overlap an input array.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($a: abi!($kind, f64)),*) -> i32 {
            run(&[ $(null!($a, $kind)),* ], &[ $(names!($a, $kind)),* ], || {
                // SAFETY: Nulls were checked and the caller guarantees valid storage.
                unsafe { $body }
            })
        }
        #[doc = $doc]
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their parameter lengths.
        /// Inputs must remain readable during the call; the scalar output must be writable.
        /// Output storage must not overlap an input array.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name_f32($($a: abi!($kind, f32)),*) -> i32 {
            run(&[ $(null!($a, $kind)),* ], &[ $(names!($a, $kind)),* ], || {
                // SAFETY: Nulls were checked and the caller guarantees valid storage.
                unsafe { $body }
            })
        }
    };
}

export!("Power-ratio level, in dB.", rm_acoustics_db_from_power_ratio, rm_acoustics_db_from_power_ratio_f32, (ratio: val, out: out), put(out, db::db_from_power_ratio(ratio)));
export!("Amplitude-ratio level, in dB.", rm_acoustics_db_from_amplitude_ratio, rm_acoustics_db_from_amplitude_ratio_f32, (ratio: val, out: out), put(out, db::db_from_amplitude_ratio(ratio)));
export!("Power ratio from a level in dB, dimensionless.", rm_acoustics_power_ratio_from_db, rm_acoustics_power_ratio_from_db_f32, (level: val, out: out), put(out, db::power_ratio_from_db(level)));
export!("Amplitude ratio from a level in dB, dimensionless.", rm_acoustics_amplitude_ratio_from_db, rm_acoustics_amplitude_ratio_from_db_f32, (level: val, out: out), put(out, db::amplitude_ratio_from_db(level)));
export!("The energy sum of levels, in dB.", rm_acoustics_db_sum, rm_acoustics_db_sum_f32, (levels: arr, levels_len: len, out: out), put(out, db::db_sum(slice(levels, levels_len))));
export!("The energy mean of levels, in dB.", rm_acoustics_db_mean, rm_acoustics_db_mean_f32, (levels: arr, levels_len: len, out: out), put(out, db::db_mean(slice(levels, levels_len))));
export!("The energy difference of levels, in dB.", rm_acoustics_db_difference, rm_acoustics_db_difference_f32, (total: val, background: val, out: out), put(out, db::db_difference(total, background)));
export!("Dry-air sound speed at temperature in K, in m/s.", rm_acoustics_speed_of_sound_air, rm_acoustics_speed_of_sound_air_f32, (temperature: val, out: out), put(out, air::speed_of_sound_air(temperature)));
export!("Dry-air density at temperature in K and pressure in Pa, in kg/m^3.", rm_acoustics_air_density, rm_acoustics_air_density_f32, (temperature: val, pressure: val, out: out), put(out, air::air_density(temperature, pressure)));
export!("Dry-air impedance at temperature in K and pressure in Pa, in rayl.", rm_acoustics_characteristic_impedance_air, rm_acoustics_characteristic_impedance_air_f32, (temperature: val, pressure: val, out: out), put(out, air::characteristic_impedance_air(temperature, pressure)));
export!("Wavelength at speed in m/s and frequency in Hz, in m.", rm_acoustics_wavelength, rm_acoustics_wavelength_f32, (speed: val, frequency: val, out: out), put(out, air::wavelength(speed, frequency)));
export!("Normal mass-law loss for kg/m^2, Hz and rayl inputs, in dB.", rm_acoustics_mass_law_normal, rm_acoustics_mass_law_normal_f32, (surface_mass: val, frequency: val, impedance: val, out: out), put(out, partition::mass_law_normal(surface_mass, frequency, impedance)));
export!("Diffuse mass-law loss for kg/m^2, Hz, rayl and radian inputs, in dB.", rm_acoustics_mass_law_diffuse, rm_acoustics_mass_law_diffuse_f32, (surface_mass: val, frequency: val, impedance: val, limit_angle: val, out: out), put(out, partition::mass_law_diffuse(surface_mass, frequency, impedance, limit_angle)));
export!("Plate critical frequency for m/s, m, Pa, kg/m^3 and dimensionless inputs, in Hz.", rm_acoustics_critical_frequency, rm_acoustics_critical_frequency_f32, (speed: val, thickness: val, young_modulus: val, density: val, poisson_ratio: val, out: out), put(out, partition::critical_frequency(speed, thickness, young_modulus, density, poisson_ratio)));

/// Extract the kind from a full error code.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_acoustics_error_kind(code: i32) -> i32 {
    code & 255
}

/// Return a static nul-terminated kind name for a full error code.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_acoustics_error_kind_name(code: i32) -> *const c_char {
    match rm_acoustics_error_kind(code) {
        RM_ACOUSTICS_OK => c"ok".as_ptr(),
        RM_ACOUSTICS_INVALID_INPUT => c"invalid_input".as_ptr(),
        RM_ACOUSTICS_NO_VALUE => c"no_value".as_ptr(),
        RM_ACOUSTICS_NULL_POINTER => c"null_pointer".as_ptr(),
        RM_ACOUSTICS_PANIC => c"panic".as_ptr(),
        RM_ACOUSTICS_UNKNOWN_ERROR => c"unknown_error".as_ptr(),
        _ => c"unknown".as_ptr(),
    }
}

/// Return the core version as static nul-terminated text.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_acoustics_version() -> *const c_char {
    static VERSION: [u8; ricemath_acoustics::VERSION.len() + 1] = const {
        let mut buffer = [0; ricemath_acoustics::VERSION.len() + 1];
        let mut destination = buffer.as_mut_slice();
        let mut source = ricemath_acoustics::VERSION.as_bytes();
        while let (Some((out, rest_out)), Some((byte, rest_in))) =
            (destination.split_first_mut(), source.split_first())
        {
            *out = *byte;
            destination = rest_out;
            source = rest_in;
        }
        buffer
    };
    VERSION.as_ptr().cast()
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, ptr};

    macro_rules! same {
        ($t:ty, $ffi:ident, $core:expr, $($arg:expr),+) => {{
            let mut out: $t = -123.0;
            // SAFETY: Inputs are live arrays or values and out is a writable scalar.
            let code = unsafe { $ffi($($arg,)+ &raw mut out) };
            assert_eq!(code, RM_ACOUSTICS_OK);
            assert_eq!($core.map(<$t>::to_bits), Ok(out.to_bits()));
        }};
    }
    macro_rules! fails {
        ($t:ty, $ffi:ident, $code:expr, $($arg:expr),+) => {{
            let mut out: $t = -123.0;
            // SAFETY: Inputs are live arrays or null, which is checked before access.
            let code = unsafe { $ffi($($arg,)+ &raw mut out) };
            assert_eq!(code, $code);
            assert_eq!(out.to_bits(), { let sentinel: $t = -123.0; sentinel.to_bits() });
        }};
    }
    macro_rules! cases {
        ($module:ident, $t:ident, $power:ident, $amplitude:ident, $from_power:ident,
         $from_amplitude:ident, $sum:ident, $mean:ident, $difference:ident,
         $speed:ident, $density:ident, $impedance:ident, $wavelength:ident,
         $normal:ident, $diffuse:ident, $critical:ident) => {
            mod $module {
                use super::*;
                #[test]
                fn outputs_match_core_bits() {
                    for ratio in [1000.0, 0.5] {
                        same!($t, $power, db::db_from_power_ratio(ratio), ratio);
                        same!($t, $amplitude, db::db_from_amplitude_ratio(ratio), ratio);
                    }
                    for level in [20.0, -3.0] {
                        same!($t, $from_power, db::power_ratio_from_db(level), level);
                        same!(
                            $t,
                            $from_amplitude,
                            db::amplitude_ratio_from_db(level),
                            level
                        );
                    }
                    for levels in [&[90.0, 90.0, 93.0][..], &[42.5][..]] {
                        same!($t, $sum, db::db_sum(levels), levels.as_ptr(), levels.len());
                        same!(
                            $t,
                            $mean,
                            db::db_mean(levels),
                            levels.as_ptr(),
                            levels.len()
                        );
                    }
                    same!($t, $difference, db::db_difference(93.0, 90.0), 93.0, 90.0);
                    same!($t, $speed, air::speed_of_sound_air(293.15), 293.15);
                    same!(
                        $t,
                        $density,
                        air::air_density(293.15, 101_325.0),
                        293.15,
                        101_325.0
                    );
                    same!(
                        $t,
                        $impedance,
                        air::characteristic_impedance_air(293.15, 101_325.0),
                        293.15,
                        101_325.0
                    );
                    same!(
                        $t,
                        $wavelength,
                        air::wavelength(340.0, 1000.0),
                        340.0,
                        1000.0
                    );
                    same!(
                        $t,
                        $normal,
                        partition::mass_law_normal(10.0, 1000.0, 413.0),
                        10.0,
                        1000.0,
                        413.0
                    );
                    same!(
                        $t,
                        $diffuse,
                        partition::mass_law_diffuse(10.0, 1000.0, 413.0, 1.4),
                        10.0,
                        1000.0,
                        413.0,
                        1.4
                    );
                    same!(
                        $t,
                        $critical,
                        partition::critical_frequency(343.0, 0.01, 7e10, 2700.0, 0.33),
                        343.0,
                        0.01,
                        7e10,
                        2700.0,
                        0.33
                    );
                }
                #[test]
                fn errors_preserve_output_and_name_first_null() {
                    fails!($t, $power, 257, -1.0);
                    fails!($t, $density, 513, 300.0, $t::NAN);
                    fails!($t, $diffuse, 1025, 1.0, 1.0, core::$t::consts::PI, 2.0);
                    fails!($t, $critical, 1281, 1.0, 1.0, 12.0, 1.0, 1.0);
                    fails!($t, $power, 2, 0.0);
                    fails!($t, $difference, 2, 90.0, 90.0);
                    let levels: [$t; 2] = [1.0, $t::NAN];
                    fails!($t, $sum, 257, levels.as_ptr(), 2);
                    fails!($t, $sum, 257, levels.as_ptr(), 0);
                    for len in [2, 0] {
                        fails!($t, $sum, 259, ptr::null(), len);
                        // SAFETY: Both null pointers are rejected before access.
                        assert_eq!(unsafe { $sum(ptr::null(), len, ptr::null_mut()) }, 259);
                    }
                    // SAFETY: The null output is rejected before reading the live input.
                    assert_eq!(unsafe { $sum(levels.as_ptr(), 2, ptr::null_mut()) }, 771);
                }
            }
        };
    }
    cases!(
        double,
        f64,
        rm_acoustics_db_from_power_ratio,
        rm_acoustics_db_from_amplitude_ratio,
        rm_acoustics_power_ratio_from_db,
        rm_acoustics_amplitude_ratio_from_db,
        rm_acoustics_db_sum,
        rm_acoustics_db_mean,
        rm_acoustics_db_difference,
        rm_acoustics_speed_of_sound_air,
        rm_acoustics_air_density,
        rm_acoustics_characteristic_impedance_air,
        rm_acoustics_wavelength,
        rm_acoustics_mass_law_normal,
        rm_acoustics_mass_law_diffuse,
        rm_acoustics_critical_frequency
    );
    cases!(
        single,
        f32,
        rm_acoustics_db_from_power_ratio_f32,
        rm_acoustics_db_from_amplitude_ratio_f32,
        rm_acoustics_power_ratio_from_db_f32,
        rm_acoustics_amplitude_ratio_from_db_f32,
        rm_acoustics_db_sum_f32,
        rm_acoustics_db_mean_f32,
        rm_acoustics_db_difference_f32,
        rm_acoustics_speed_of_sound_air_f32,
        rm_acoustics_air_density_f32,
        rm_acoustics_characteristic_impedance_air_f32,
        rm_acoustics_wavelength_f32,
        rm_acoustics_mass_law_normal_f32,
        rm_acoustics_mass_law_diffuse_f32,
        rm_acoustics_critical_frequency_f32
    );

    #[test]
    fn stateless_error_codes_and_static_text() {
        let error = Error::InvalidInput {
            name: "missing",
            reason: "not exported",
        };
        assert_eq!(
            error_code(&error, &[&["ratio"]]),
            RM_ACOUSTICS_INVALID_INPUT
        );
        let duplicate = Error::InvalidInput {
            name: "ratio",
            reason: "test",
        };
        assert_eq!(error_code(&duplicate, &[&["ratio"], &["ratio"]]), 257);
        assert_eq!(rm_acoustics_error_kind(769), 1);
        for (code, name) in [
            (0, c"ok"),
            (769, c"invalid_input"),
            (2, c"no_value"),
            (3, c"null_pointer"),
            (4, c"panic"),
            (5, c"unknown_error"),
            (99, c"unknown"),
        ] {
            // SAFETY: The function returns a static nul-terminated string.
            assert_eq!(
                unsafe { CStr::from_ptr(rm_acoustics_error_kind_name(code)) },
                name
            );
        }
        // SAFETY: The version function returns a static nul-terminated string.
        assert_eq!(
            unsafe { CStr::from_ptr(rm_acoustics_version()) }.to_bytes(),
            ricemath_acoustics::VERSION.as_bytes()
        );
    }

    #[cfg(feature = "std")]
    #[test]
    fn panic_is_a_stateless_code() {
        assert_eq!(
            run(&[], &[], || std::panic::resume_unwind(Box::new(()))),
            RM_ACOUSTICS_PANIC
        );
        assert_eq!(
            run(&[true], &[], || std::panic::resume_unwind(Box::new(()))),
            259
        );
    }
}
