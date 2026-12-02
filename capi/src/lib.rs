//! Stateless C bindings for decibel arithmetic, dry air, and single partitions.
#![cfg_attr(not(feature = "std"), no_std)]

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
                        same!($t, $from_amplitude, db::amplitude_ratio_from_db(level), level);
                    }
                    for levels in [&[90.0, 90.0, 93.0][..], &[42.5][..]] {
                        same!($t, $sum, db::db_sum(levels), levels.as_ptr(), levels.len());
                        same!($t, $mean, db::db_mean(levels), levels.as_ptr(), levels.len());
                    }
                    same!($t, $difference, db::db_difference(93.0, 90.0), 93.0, 90.0);
                    same!($t, $speed, air::speed_of_sound_air(293.15), 293.15);
                    same!($t, $density, air::air_density(293.15, 101_325.0), 293.15, 101_325.0);
                    same!($t, $impedance, air::characteristic_impedance_air(293.15, 101_325.0), 293.15, 101_325.0);
                    same!($t, $wavelength, air::wavelength(340.0, 1000.0), 340.0, 1000.0);
                    same!($t, $normal, partition::mass_law_normal(10.0, 1000.0, 413.0), 10.0, 1000.0, 413.0);
                    same!($t, $diffuse, partition::mass_law_diffuse(10.0, 1000.0, 413.0, 1.4), 10.0, 1000.0, 413.0, 1.4);
                    same!($t, $critical, partition::critical_frequency(343.0, 0.01, 7e10, 2700.0, 0.33), 343.0, 0.01, 7e10, 2700.0, 0.33);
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
    cases!(double, f64, rm_acoustics_db_from_power_ratio, rm_acoustics_db_from_amplitude_ratio,
        rm_acoustics_power_ratio_from_db, rm_acoustics_amplitude_ratio_from_db,
        rm_acoustics_db_sum, rm_acoustics_db_mean, rm_acoustics_db_difference,
        rm_acoustics_speed_of_sound_air, rm_acoustics_air_density,
        rm_acoustics_characteristic_impedance_air, rm_acoustics_wavelength,
        rm_acoustics_mass_law_normal, rm_acoustics_mass_law_diffuse, rm_acoustics_critical_frequency);
    cases!(single, f32, rm_acoustics_db_from_power_ratio_f32, rm_acoustics_db_from_amplitude_ratio_f32,
        rm_acoustics_power_ratio_from_db_f32, rm_acoustics_amplitude_ratio_from_db_f32,
        rm_acoustics_db_sum_f32, rm_acoustics_db_mean_f32, rm_acoustics_db_difference_f32,
        rm_acoustics_speed_of_sound_air_f32, rm_acoustics_air_density_f32,
        rm_acoustics_characteristic_impedance_air_f32, rm_acoustics_wavelength_f32,
        rm_acoustics_mass_law_normal_f32, rm_acoustics_mass_law_diffuse_f32, rm_acoustics_critical_frequency_f32);

    #[test]
    fn stateless_error_codes_and_static_text() {
        let error = Error::InvalidInput { name: "missing", reason: "not exported" };
        assert_eq!(error_code(&error, &[&["ratio"]]), RM_ACOUSTICS_INVALID_INPUT);
        let duplicate = Error::InvalidInput { name: "ratio", reason: "test" };
        assert_eq!(error_code(&duplicate, &[&["ratio"], &["ratio"]]), 257);
        assert_eq!(rm_acoustics_error_kind(769), 1);
        for (code, name) in [(0, c"ok"), (769, c"invalid_input"), (2, c"no_value"),
            (3, c"null_pointer"), (4, c"panic"), (5, c"unknown_error"), (99, c"unknown")] {
            // SAFETY: The function returns a static nul-terminated string.
            assert_eq!(unsafe { CStr::from_ptr(rm_acoustics_error_kind_name(code)) }, name);
        }
        // SAFETY: The version function returns a static nul-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(rm_acoustics_version()) }.to_bytes(), ricemath_acoustics::VERSION.as_bytes());
    }

    #[cfg(feature = "std")]
    #[test]
    fn panic_is_a_stateless_code() {
        assert_eq!(run(&[], &[], || std::panic::resume_unwind(std::boxed::Box::new(()))), RM_ACOUSTICS_PANIC);
        assert_eq!(run(&[true], &[], || std::panic::resume_unwind(std::boxed::Box::new(()))), 259);
    }
}
