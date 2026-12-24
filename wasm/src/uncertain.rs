//! Uncertain calls of the WebAssembly adapter: the core `_propagate` forms with independent inputs.
//!
//! Argument layout: the non-real parameters (the weighting code only), then the values, then the
//! standard deviations, one for each real input in the plain order. Result layout: value,
//! `std_dev`, the 1-based position of the input named by a `near_limit` warning (0 for none), then
//! the full gradient. The computations stay in the core.
use super::{Fault, bad, integer};
use core::ffi::CStr;
use ricemath_acoustics::uncertain::{Propagated, UncertainError, WarningKind};
use ricemath_acoustics::{Error, Float, Weighting, air, db, levels, partition, room, weighting};
use ricemath_acoustics_capi as capi;

const BAD_STD_DEV: i32 = 16;
const BAD_CORRELATION: i32 = 17;
const ALL_UNAVAILABLE: i32 = 18;

fn weighting_code(x: f64) -> Result<Weighting, UncertainError> {
    match integer(x) {
        Ok(0) => Ok(Weighting::A),
        Ok(1) => Ok(Weighting::C),
        Ok(2) => Ok(Weighting::Z),
        _ => Err(UncertainError::Plain(Error::InvalidInput {
            name: "weighting",
            reason: "the code is not 0, 1 or 2",
        })),
    }
}

/// Core error to a detail whose code names the position of the input.
fn fault_of(e: &UncertainError, names: &[&'static str]) -> Fault {
    let (kind, inner) = match e {
        UncertainError::Plain(p) => (None, *p),
        UncertainError::BadStdDev { input } => (
            Some(BAD_STD_DEV),
            Error::InvalidInput {
                name: input,
                reason: "the standard deviation is negative, infinite or NaN",
            },
        ),
        UncertainError::Unavailable(u) => {
            (Some(ALL_UNAVAILABLE), Error::NoValue { reason: u.reason })
        }
        UncertainError::BadCorrelation { reason } => {
            (Some(BAD_CORRELATION), Error::NoValue { reason })
        }
        _ => (Some(5), Error::NoValue { reason: "" }),
    };
    let mut detail = capi::fault_of(&inner, &[]).detail();
    let field: Vec<u8> = detail
        .field
        .iter()
        .map(|c| c.to_ne_bytes()[0])
        .take_while(|c| *c != 0)
        .collect();
    let at = core::str::from_utf8(&field)
        .ok()
        .and_then(|f| names.iter().position(|n| *n == f));
    let base = kind.unwrap_or(detail.code & 255);
    detail.code = at
        .and_then(|p| i32::try_from(p + 1).ok())
        .map_or(base, |p| base + 256 * p);
    Fault::Detail(Box::new(detail))
}

fn run<T: Float, const N: usize>(
    args: &[f64],
    pre: usize,
    names: &[&'static str],
    core: impl FnOnce(&[f64], [T; N], [T; N]) -> Result<Propagated<T, N>, UncertainError>,
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    if args.len() != pre + 2 * N {
        return Err(bad());
    }
    let (head, rest) = args.split_at(pre);
    let (v, s) = rest.split_at(N);
    let take = |x: &[f64]| -> [T; N] {
        let mut a = [T::ZERO; N];
        for (d, x) in a.iter_mut().zip(x) {
            *d = T::from_f64(*x);
        }
        a
    };
    let p = core(head, take(v), take(s)).map_err(|e| fault_of(&e, names))?;
    let warned = p.output.warning.map_or(0.0, |w| match w.kind {
        WarningKind::NearLimit => names
            .iter()
            .position(|n| *n == w.input)
            .map_or(0.0, |i| f64::from(u32::try_from(i + 1).unwrap_or(0))),
        _ => 0.0,
    });
    out.push(p.output.value.to_f64());
    out.push(p.output.std_dev.to_f64());
    out.push(warned);
    out.extend(p.gradient.iter().map(|g| g.to_f64()));
    Ok(())
}

macro_rules! ucalls {
    ($(($name:literal, $core:expr, $pre:expr, [$($p:literal),+]));* $(;)?) => {
        /// Names of the functions with an uncertain form, in call-number order.
        pub const UNCERTAIN_NAMES: &[&CStr] = &[$($name),*];
        /// Run a numbered uncertain call; the output holds value, `std_dev`, warning input, gradient.
        /// # Errors
        /// Malformed calls give `BadCall`; core failures give the C-compatible detail.
        pub fn call_u<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
            out.clear();
            let mut n = 0_u32;
            $(
                if function == n {
                    const NAMES: &[&str] = &[$($p),+];
                    const N: usize = NAMES.len() - $pre;
                    let r = run::<T, N>(args, $pre, NAMES, $core, out);
                    if r.is_err() { out.clear(); }
                    return r;
                }
                n += 1;
            )*
            let _ = n;
            Err(bad())
        }
    };
}

#[rustfmt::skip]
ucalls! {
    (c"speed_of_sound_air", |_, v, s| air::speed_of_sound_air_propagate(v, s, None), 0, ["temperature"]);
    (c"air_density", |_, v, s| air::air_density_propagate(v, s, None), 0, ["temperature", "pressure"]);
    (c"characteristic_impedance_air", |_, v, s| air::characteristic_impedance_air_propagate(v, s, None), 0, ["temperature", "pressure"]);
    (c"wavelength", |_, v, s| air::wavelength_propagate(v, s, None), 0, ["speed", "frequency"]);
    (c"molar_mass_humid_air", |_, v, s| air::molar_mass_humid_air_propagate(v, s, None), 0, ["vapour_fraction"]);
    (c"heat_capacity_ratio_humid_air", |_, v, s| air::heat_capacity_ratio_humid_air_propagate(v, s, None), 0, ["vapour_fraction"]);
    (c"speed_of_sound_humid_air", |_, v, s| air::speed_of_sound_humid_air_propagate(v, s, None), 0, ["temperature", "vapour_fraction"]);
    (c"humid_air_density", |_, v, s| air::humid_air_density_propagate(v, s, None), 0, ["temperature", "pressure", "vapour_fraction"]);
    (c"db_from_power_ratio", |_, v, s| db::db_from_power_ratio_propagate(v, s, None), 0, ["ratio"]);
    (c"db_from_amplitude_ratio", |_, v, s| db::db_from_amplitude_ratio_propagate(v, s, None), 0, ["ratio"]);
    (c"power_ratio_from_db", |_, v, s| db::power_ratio_from_db_propagate(v, s, None), 0, ["level"]);
    (c"amplitude_ratio_from_db", |_, v, s| db::amplitude_ratio_from_db_propagate(v, s, None), 0, ["level"]);
    (c"db_difference", |_, v, s| db::db_difference_propagate(v, s, None), 0, ["total", "background"]);
    (c"exposure_level_from_leq", |_, v, s| levels::exposure_level_from_leq_propagate(v, s, None), 0, ["leq", "duration"]);
    (c"allowed_duration", |_, v, s| levels::allowed_duration_propagate(v, s, None), 0, ["level", "criterion_level", "criterion_duration", "exchange_rate"]);
    (c"dose_to_twa", |_, v, s| levels::dose_to_twa_propagate(v, s, None), 0, ["dose", "criterion_level", "exchange_rate"]);
    (c"mass_law_normal", |_, v, s| partition::mass_law_normal_propagate(v, s, None), 0, ["surface_mass", "frequency", "impedance"]);
    (c"mass_law_diffuse", |_, v, s| partition::mass_law_diffuse_propagate(v, s, None), 0, ["surface_mass", "frequency", "impedance", "limit_angle"]);
    (c"critical_frequency", |_, v, s| partition::critical_frequency_propagate(v, s, None), 0, ["speed", "thickness", "young_modulus", "density", "poisson_ratio"]);
    (c"sabine_reverberation_time", |_, v, s| room::sabine_reverberation_time_propagate(v, s, None), 0, ["volume", "absorption_area", "speed", "attenuation"]);
    (c"eyring_reverberation_time", |_, v, s| room::eyring_reverberation_time_propagate(v, s, None), 0, ["volume", "surface_area", "mean_coefficient", "speed", "attenuation"]);
    (c"sabine_absorption_area", |_, v, s| room::sabine_absorption_area_propagate(v, s, None), 0, ["volume", "reverberation_time", "speed", "attenuation"]);
    (c"eyring_mean_coefficient", |_, v, s| room::eyring_mean_coefficient_propagate(v, s, None), 0, ["volume", "surface_area", "reverberation_time", "speed", "attenuation"]);
    (c"room_constant", |_, v, s| room::room_constant_propagate(v, s, None), 0, ["absorption_area", "mean_coefficient"]);
    (c"critical_distance", |_, v, s| room::critical_distance_propagate(v, s, None), 0, ["directivity", "room_constant"]);
    (c"direct_reverberant_level", |_, v, s| room::direct_reverberant_level_propagate(v, s, None), 0, ["power_level", "directivity", "distance", "room_constant"]);
    (c"schroeder_frequency", |_, v, s| room::schroeder_frequency_propagate(v, s, None), 0, ["reverberation_time", "volume", "speed"]);
    (c"mode_count", |_, v, s| room::mode_count_propagate(v, s, None), 0, ["volume", "area", "edge_length", "frequency", "speed"]);
    (c"modal_density", |_, v, s| room::modal_density_propagate(v, s, None), 0, ["volume", "area", "edge_length", "frequency", "speed"]);
    (c"mean_free_path", |_, v, s| room::mean_free_path_propagate(v, s, None), 0, ["volume", "area"]);
    (c"a_weighting", |_, v, s| weighting::a_weighting_propagate(v, s, None), 0, ["frequency"]);
    (c"c_weighting", |_, v, s| weighting::c_weighting_propagate(v, s, None), 0, ["frequency"]);
    (c"frequency_weighting", |h, v, s| weighting::frequency_weighting_propagate(weighting_code(h.first().copied().unwrap_or(f64::NAN))?, v, s, None), 1, ["weighting", "frequency"]);
}

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    #[test]
    fn matches_core_and_reports_errors() {
        let mut out = Vec::new();
        call_u::<f64>(1, &[293.15, 101_325.0, 0.5, 100.0], &mut out).unwrap();
        let p = air::air_density_propagate::<f64>([293.15, 101_325.0], [0.5, 100.0], None).unwrap();
        assert_eq!(out[0].to_bits(), p.output.value.to_bits());
        assert_eq!(out[1].to_bits(), p.output.std_dev.to_bits());
        assert_eq!(out.len(), 5);
        let Err(Fault::Detail(d)) = call_u::<f64>(1, &[293.15, 101_325.0, 0.5, -1.0], &mut out) else { panic!("expected detail") };
        assert_eq!(d.code, BAD_STD_DEV + 512);
        assert_eq!(out.len(), 0);
        assert!(call_u::<f32>(1, &[1.0], &mut out).is_err());
        assert!(call_u::<f32>(9999, &[], &mut out).is_err());
        assert_eq!(UNCERTAIN_NAMES.len(), 33);
    }
}
