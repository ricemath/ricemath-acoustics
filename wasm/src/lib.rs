//! Numbered, allocation-owning WebAssembly adapter; computations remain in the core.
use core::cell::RefCell;
use core::ffi::CStr;
use ricemath_acoustics::clarity::clarity as clarity_value;
use ricemath_acoustics::{
    DecayRange, Error, Float, Weighting, air, bands, clarity, db, decay, levels, partition, room,
    weighting, whole_task,
};
use ricemath_acoustics::{
    loudness::{self, Layout},
    recording,
};
use ricemath_acoustics_capi as capi;
mod uncertain;
pub use uncertain::{UNCERTAIN_NAMES, call_u};
const LIMIT: usize = 16_777_216;
/// Invalid call shape or unavailable function.
pub const RM_ACOUSTICS_WASM_BAD_CALL: i32 = 100;
/// A malformed call or a core error with its C parameter mapping.
#[derive(Debug)]
pub enum Fault {
    /// Invalid function number, argument count, or integer encoding.
    BadCall(&'static str),
    /// Core failure, preserving C error details.
    Core(capi::Fault),
    /// Uncertain-call failure, with its full error detail.
    Detail(Box<capi::RmAcousticsErrorDetail>),
}
#[rustfmt::skip]
fn bad() -> Fault { Fault::BadCall("invalid function, count or integer") }
#[rustfmt::skip]
fn integer(x: f64) -> Result<i32, Fault> { x.floor_to_i32() .filter(|i| (f64::from(*i) - x).abs() <= 0.0) .ok_or_else(bad) }
#[rustfmt::skip]
fn uint(x: f64) -> Result<u32, Fault> { if x >= 2_147_483_648.0 { Ok(u32::try_from(integer(x - 2_147_483_648.0)?).map_err(|_| bad())? + 2_147_483_648) } else { u32::try_from(integer(x)?).map_err(|_| bad()) } }
#[rustfmt::skip]
fn values<T: Float>(a: &[f64]) -> Vec<T> { a.iter().copied().map(T::from_f64).collect() }
#[rustfmt::skip]
fn one<T: Float>(r: Result<T, Error>) -> Result<Vec<f64>, Error> { r.map(|x| vec![x.to_f64()]) }
#[rustfmt::skip]
fn filter<T: Float>(fraction: u32, index: i32, order: u32, rate: T) -> Result<Vec<f64>, Error> { let mut sos = [[T::ZERO; 6]; 4]; let n = bands::band_filter(fraction, index, order, rate, &mut sos)?; Ok(sos.iter().take(n).flatten().map(|x| x.to_f64()).collect()) }
#[rustfmt::skip]
fn curve<T: Float>(a: &[f64], timing: Option<(T, T)>) -> Result<Vec<f64>, Error> { let input = values::<T>(a); let mut output = vec![T::ZERO; a.len()]; if let Some((rate, tau)) = timing { levels::exponential_mean_squares(&input, rate, tau, &mut output)?; } else { decay::schroeder_decay(&input, &mut output)?; } Ok(output.into_iter().map(Float::to_f64).collect()) }
#[rustfmt::skip]
fn time<T: Float>( a: &[f64], rate: T, range: Option<f64>, start: T, end: T, ) -> Result<Vec<f64>, Error> { let input = values::<T>(a); let mut scratch = vec![T::ZERO; a.len()]; match range { None => one(decay::decay_time_between( &input, rate, start, end, &mut scratch, )), Some(r) => { let range = match r { 0.0 => DecayRange::EarlyDecay, 1.0 => DecayRange::T20, 2.0 => DecayRange::T30, _ => { return Err(Error::InvalidInput { name: "range", reason: "the code is not 0, 1 or 2", }); } }; one(decay::decay_time(&input, rate, range, &mut scratch)) } } }
#[rustfmt::skip]
fn intervals<T: Float>( a: &[f64], count: f64, params: &[&[&str]], f: impl FnOnce(&[T], &[T]) -> Result<T, Error>, ) -> Result<Vec<f64>, Fault> { let n = usize::try_from(uint(count)?).map_err(|_| bad())?; let left = a.get(..n).ok_or_else(bad)?; let right = a.get(n..).ok_or_else(bad)?; one(f(&values::<T>(left), &values::<T>(right))) .map_err(|e| Fault::Core(capi::fault_of(&e, params))) }
#[rustfmt::skip]
macro_rules! calls {
    ($(($id:literal, $name:ident, $pattern:pat, $expr:expr, $direct:expr, $params:expr, [$($valid:expr),*]));* $(;)?) => {
        /// Run a numbered core call, clearing output on failure.
        /// # Errors
        /// Malformed calls give `BadCall`; core failures retain C codes and details.
        pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
            out.clear(); if args.len() > LIMIT { return Err(bad()); }
            let result = match (function, args) {
                $(($id, $pattern) => {
                    let value: Result<Vec<f64>, Error> = $expr;
                    value.map_err(|e| Fault::Core(capi::fault_of(&e, $params)))
                },)*
                _ => remaining::<T>(function, args),
            }?;
            *out = result; Ok(())
        }
        #[cfg(test)]
        mod parity {
            use super::*;
            $(#[test] fn $name() { check::<f64>($id, &[$($valid),*]); check::<f32>($id, &[$($valid),*]); })*
            fn check<T: Float>(id: u32, args: &[f64]) {
                let direct = match (id, args) {
                    $(($id, $pattern) => { let direct = || -> Result<Vec<f64>, Fault> {
                        let r: Result<Vec<f64>, Error> = $direct;
                        r.map_err(|e| Fault::Core(capi::fault_of(&e, $params)))
                    }; match direct() { Ok(v) => v, Err(e) => {
                        // withdrawn functions (decay_time) must fail the same way on both paths
                        let mut actual = Vec::new(); assert!(call::<T>(id, args, &mut actual).is_err(), "{e:?}");
                        return;
                    } } },)*
                    _ => panic!("missing case"),
                };
                let mut actual = Vec::new(); call::<T>(id, args, &mut actual).unwrap();
                let expected: Vec<_> = direct.iter().map(|x| x.to_bits()).collect();
                assert_eq!(actual.iter().map(|x| x.to_bits()).collect::<Vec<_>>(), expected);
                STATE.with_borrow_mut(|s| s.args = args.to_vec()); assert_eq!(run::<T>(id), 0);
                STATE.with_borrow(|s| assert_eq!(s.out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(), expected));
            }
        }
    };
}
#[rustfmt::skip]
calls! {
    (0, db_from_power_ratio, [ratio], one(db::db_from_power_ratio(T::from_f64(*ratio))), one(db::db_from_power_ratio(T::from_f64(*ratio))), &[&["ratio"], &["out"]], [2.3]);
    (1, db_from_amplitude_ratio, [ratio], one(db::db_from_amplitude_ratio(T::from_f64(*ratio))), one(db::db_from_amplitude_ratio(T::from_f64(*ratio))), &[&["ratio"], &["out"]], [2.3]);
    (2, power_ratio_from_db, [level], one(db::power_ratio_from_db(T::from_f64(*level))), one(db::power_ratio_from_db(T::from_f64(*level))), &[&["level"], &["out"]], [13.7]);
    (3, amplitude_ratio_from_db, [level], one(db::amplitude_ratio_from_db(T::from_f64(*level))), one(db::amplitude_ratio_from_db(T::from_f64(*level))), &[&["level"], &["out"]], [13.7]);
    (4, db_sum, rest, one(db::db_sum(&values::<T>(rest))), one(db::db_sum(&values::<T>(rest))), &[&["levels"], &["levels_len"], &["out"]], [60.1, 70.2, 80.3]);
    (5, db_mean, rest, one(db::db_mean(&values::<T>(rest))), one(db::db_mean(&values::<T>(rest))), &[&["levels"], &["levels_len"], &["out"]], [60.1, 70.2, 80.3]);
    (6, db_difference, [total, background], one(db::db_difference(T::from_f64(*total), T::from_f64(*background))), one(db::db_difference(T::from_f64(*total), T::from_f64(*background))), &[&["total"], &["background"], &["out"]], [70.3, 60.1]);
    (7, speed_of_sound_air, [temperature], one(air::speed_of_sound_air(T::from_f64(*temperature))), one(air::speed_of_sound_air(T::from_f64(*temperature))), &[&["temperature"], &["out"]], [293.15]);
    (8, air_density, [temperature, pressure], one(air::air_density(T::from_f64(*temperature), T::from_f64(*pressure))), one(air::air_density(T::from_f64(*temperature), T::from_f64(*pressure))), &[&["temperature"], &["pressure"], &["out"]], [293.15, 101_325.0]);
    (9, characteristic_impedance_air, [temperature, pressure], one(air::characteristic_impedance_air(T::from_f64(*temperature), T::from_f64(*pressure))), one(air::characteristic_impedance_air(T::from_f64(*temperature), T::from_f64(*pressure))), &[&["temperature"], &["pressure"], &["out"]], [293.15, 101_325.0]);
    (10, wavelength, [speed, frequency], one(air::wavelength(T::from_f64(*speed), T::from_f64(*frequency))), one(air::wavelength(T::from_f64(*speed), T::from_f64(*frequency))), &[&["speed"], &["frequency"], &["out"]], [343.1, 1000.1]);
    (14, exact_centre_frequency, [fraction, index], one(bands::exact_centre_frequency::<T>(uint(*fraction)?, integer(*index)?)), one(bands::exact_centre_frequency::<T>(uint(*fraction)?, integer(*index)?)), &[&["fraction"], &["index"], &["out"]], [3.0, -2.0]);
    (15, band_edges, [fraction, index], bands::band_edges::<T>(uint(*fraction)?, integer(*index)?).map(|b| vec![b.lower.to_f64(), b.centre.to_f64(), b.upper.to_f64()]), bands::band_edges::<T>(uint(*fraction)?, integer(*index)?).map(|b| vec![b.lower.to_f64(), b.centre.to_f64(), b.upper.to_f64()]), &[&["fraction"], &["index"], &["out"]], [3.0, -2.0]);
    (16, band_index, [fraction, frequency], bands::band_index::<T>(uint(*fraction)?, T::from_f64(*frequency)).map(|i| vec![f64::from(i)]), bands::band_index::<T>(uint(*fraction)?, T::from_f64(*frequency)).map(|i| vec![f64::from(i)]), &[&["fraction"], &["frequency"], &["out"]], [3.0, 1100.3]);
    (20, equivalent_level, [reference, rest @ ..], one(levels::equivalent_level(&values::<T>(rest), T::from_f64(*reference))), one(levels::equivalent_level(&values::<T>(rest), T::from_f64(*reference))), &[&["pressures"], &["pressures_len"], &["reference"], &["out"]], [0.1, 1.1, 0.7]);
    (21, exposure_level, [sample_rate, reference, rest @ ..], one(levels::exposure_level(&values::<T>(rest), T::from_f64(*sample_rate), T::from_f64(*reference))), one(levels::exposure_level(&values::<T>(rest), T::from_f64(*sample_rate), T::from_f64(*reference))), &[&["pressures"], &["pressures_len"], &["sample_rate"], &["reference"], &["out"]], [10.1, 0.1, 1.1, 0.7]);
    (22, exposure_level_from_leq, [leq, duration], one(levels::exposure_level_from_leq(T::from_f64(*leq), T::from_f64(*duration))), one(levels::exposure_level_from_leq(T::from_f64(*leq), T::from_f64(*duration))), &[&["leq"], &["duration"], &["out"]], [65.3, 2.7]);
    (23, exceedance_level, [percent, rest @ ..], one(levels::exceedance_level(&mut values::<T>(rest), T::from_f64(*percent))), one(levels::exceedance_level(&mut values::<T>(rest), T::from_f64(*percent))), &[&["levels"], &["levels_len"], &["percent"], &["out"]], [33.3, 70.1, 80.2, 60.3]);
    (29, schroeder_decay, rest, curve::<T>(rest, None), { let input: Vec<T> = rest.iter().map(|v| T::from_f64(*v)).collect(); let mut output = vec![T::ZERO; input.len()]; decay::schroeder_decay(&input, &mut output).map(|()| output.into_iter().map(Float::to_f64).collect()) }, &[&["impulse"], &["impulse_len"], &["out"], &["out_len"]], [1.0, 0.5, 0.25, 0.125]);
    (30, decay_time, [sample_rate, range, rest @ ..], time::<T>(rest, T::from_f64(*sample_rate), Some(*range), T::ZERO, T::ZERO), { let input: Vec<T> = rest.iter().map(|v| T::from_f64(*v)).collect(); let mut scratch = vec![T::ZERO; input.len()]; let _ = range; one(decay::decay_time(&input, T::from_f64(*sample_rate), DecayRange::EarlyDecay, &mut scratch)) }, &[&["impulse"], &["impulse_len"], &["sample_rate"], &["range"], &["scratch"], &["scratch_len"], &["out"]], [1000.1, 0.0, 1.0, 0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015_625, 0.007_812_5]);
    (31, decay_time_between, [sample_rate, start_db, end_db, rest @ ..], time::<T>(rest, T::from_f64(*sample_rate), None, T::from_f64(*start_db), T::from_f64(*end_db)), { let input: Vec<T> = rest.iter().map(|v| T::from_f64(*v)).collect(); let mut scratch = vec![T::ZERO; input.len()]; one(decay::decay_time_between(&input, T::from_f64(*sample_rate), T::from_f64(*start_db), T::from_f64(*end_db), &mut scratch)) }, &[&["impulse"], &["impulse_len"], &["sample_rate"], &["start_db"], &["end_db"], &["scratch"], &["scratch_len"], &["out"]], [1000.1, -1.0, -20.0, 1.0, 0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015_625, 0.007_812_5]);
    (32, clarity, [sample_rate, early_time, rest @ ..], one(clarity_value(&values::<T>(rest), T::from_f64(*sample_rate), T::from_f64(*early_time))), one(clarity_value(&values::<T>(rest), T::from_f64(*sample_rate), T::from_f64(*early_time))), &[&["impulse"], &["impulse_len"], &["sample_rate"], &["early_time"], &["out"]], [10.1, 0.15, 1.0, 0.5, 0.25, 0.125]);
    (33, definition, [sample_rate, early_time, rest @ ..], one(clarity::definition(&values::<T>(rest), T::from_f64(*sample_rate), T::from_f64(*early_time))), one(clarity::definition(&values::<T>(rest), T::from_f64(*sample_rate), T::from_f64(*early_time))), &[&["impulse"], &["impulse_len"], &["sample_rate"], &["early_time"], &["out"]], [10.1, 0.15, 1.0, 0.5, 0.25, 0.125]);
    (34, centre_time, [sample_rate, rest @ ..], one(clarity::centre_time(&values::<T>(rest), T::from_f64(*sample_rate))), one(clarity::centre_time(&values::<T>(rest), T::from_f64(*sample_rate))), &[&["impulse"], &["impulse_len"], &["sample_rate"], &["out"]], [10.1, 1.0, 0.5, 0.25, 0.125]);
    (35, molar_mass_humid_air, [vapour_fraction], one(air::molar_mass_humid_air(T::from_f64(*vapour_fraction))), one(air::molar_mass_humid_air(T::from_f64(*vapour_fraction))), &[&["vapour_fraction"], &["out"]], [0.0123]);
    (36, heat_capacity_ratio_humid_air, [vapour_fraction], one(air::heat_capacity_ratio_humid_air(T::from_f64(*vapour_fraction))), one(air::heat_capacity_ratio_humid_air(T::from_f64(*vapour_fraction))), &[&["vapour_fraction"], &["out"]], [0.0123]);
    (37, speed_of_sound_humid_air, [temperature, vapour_fraction], one(air::speed_of_sound_humid_air(T::from_f64(*temperature), T::from_f64(*vapour_fraction))), one(air::speed_of_sound_humid_air(T::from_f64(*temperature), T::from_f64(*vapour_fraction))), &[&["temperature"], &["vapour_fraction"], &["out"]], [293.15, 0.0123]);
    (38, humid_air_density, [temperature, pressure, vapour_fraction], one(air::humid_air_density(T::from_f64(*temperature), T::from_f64(*pressure), T::from_f64(*vapour_fraction))), one(air::humid_air_density(T::from_f64(*temperature), T::from_f64(*pressure), T::from_f64(*vapour_fraction))), &[&["temperature"], &["pressure"], &["vapour_fraction"], &["out"]], [293.15, 101_325.0, 0.0123]);
    (39, band_filter, [fraction, index, order, sample_rate], filter::<T>(uint(*fraction)?, integer(*index)?, uint(*order)?, T::from_f64(*sample_rate)), { let mut sos = [[T::ZERO; 6]; 4]; bands::band_filter(uint(*fraction)?, integer(*index)?, uint(*order)?, T::from_f64(*sample_rate), &mut sos).map(|n| sos.iter().take(n).flatten().map(|v| v.to_f64()).collect()) }, &[&["fraction"], &["index"], &["order"], &["sample_rate"], &["sos"], &["sos_len"], &["out"]], [3.0, 0.0, 2.0, 48000.1]);
    (40, exponential_mean_squares, [sample_rate, time_constant, rest @ ..], curve::<T>(rest, Some((T::from_f64(*sample_rate), T::from_f64(*time_constant)))), { let input: Vec<T> = rest.iter().map(|v| T::from_f64(*v)).collect(); let mut output = vec![T::ZERO; input.len()]; levels::exponential_mean_squares(&input, T::from_f64(*sample_rate), T::from_f64(*time_constant), &mut output).map(|()| output.into_iter().map(Float::to_f64).collect()) }, &[&["pressures"], &["pressures_len"], &["sample_rate"], &["time_constant"], &["out"], &["out_len"]], [10.1, 0.125, 1.1, 0.7]);
    (41, max_time_weighted_level, [sample_rate, time_constant, reference, rest @ ..], one(levels::max_time_weighted_level(&values::<T>(rest), T::from_f64(*sample_rate), T::from_f64(*time_constant), T::from_f64(*reference))), one(levels::max_time_weighted_level(&values::<T>(rest), T::from_f64(*sample_rate), T::from_f64(*time_constant), T::from_f64(*reference))), &[&["pressures"], &["pressures_len"], &["sample_rate"], &["time_constant"], &["reference"], &["out"]], [10.1, 0.125, 0.1, 1.1, -0.7]);
    (42, peak_level, [reference, rest @ ..], one(levels::peak_level(&values::<T>(rest), T::from_f64(*reference))), one(levels::peak_level(&values::<T>(rest), T::from_f64(*reference))), &[&["pressures"], &["pressures_len"], &["reference"], &["out"]], [0.1, 1.1, -0.7]);
    (43, daily_exposure_level, [reference_duration, count, rest @ ..], Ok(intervals::<T>(rest, *count, &[&["levels"], &["levels_len"], &["durations"], &["durations_len"], &["reference_duration"], &["out"]], |l, d| levels::daily_exposure_level(l, d, T::from_f64(*reference_duration)))?), { let left = [T::from_f64(85.1), T::from_f64(88.2)]; let right = [T::from_f64(4.0), T::from_f64(2.0)]; let _ = (count, rest); one(levels::daily_exposure_level(&left, &right, T::from_f64(*reference_duration))) }, &[&["levels"], &["levels_len"], &["durations"], &["durations_len"], &["reference_duration"], &["out"]], [8.0, 2.0, 85.1, 88.2, 4.0, 2.0]);
    (44, noise_dose, [criterion_level, criterion_duration, exchange_rate, threshold, count, rest @ ..], Ok(intervals::<T>(rest, *count, &[&["levels"], &["levels_len"], &["durations"], &["durations_len"], &["criterion_level"], &["criterion_duration"], &["exchange_rate"], &["threshold"], &["out"]], |l, d| levels::noise_dose(l, d, T::from_f64(*criterion_level), T::from_f64(*criterion_duration), T::from_f64(*exchange_rate), T::from_f64(*threshold)))?), { let left = [T::from_f64(85.1), T::from_f64(88.2)]; let right = [T::from_f64(4.0), T::from_f64(2.0)]; let _ = (count, rest); one(levels::noise_dose(&left, &right, T::from_f64(*criterion_level), T::from_f64(*criterion_duration), T::from_f64(*exchange_rate), T::from_f64(*threshold))) }, &[&["levels"], &["levels_len"], &["durations"], &["durations_len"], &["criterion_level"], &["criterion_duration"], &["exchange_rate"], &["threshold"], &["out"]], [85.0, 8.0, 3.0, 80.0, 2.0, 85.1, 88.2, 4.0, 2.0]);
    (45, allowed_duration, [level, criterion_level, criterion_duration, exchange_rate], one(levels::allowed_duration(T::from_f64(*level), T::from_f64(*criterion_level), T::from_f64(*criterion_duration), T::from_f64(*exchange_rate))), one(levels::allowed_duration(T::from_f64(*level), T::from_f64(*criterion_level), T::from_f64(*criterion_duration), T::from_f64(*exchange_rate))), &[&["level"], &["criterion_level"], &["criterion_duration"], &["exchange_rate"], &["out"]], [88.1, 85.0, 8.0, 3.0]);
    (46, dose_to_twa, [dose, criterion_level, exchange_rate], one(levels::dose_to_twa(T::from_f64(*dose), T::from_f64(*criterion_level), T::from_f64(*exchange_rate))), one(levels::dose_to_twa(T::from_f64(*dose), T::from_f64(*criterion_level), T::from_f64(*exchange_rate))), &[&["dose"], &["criterion_level"], &["exchange_rate"], &["out"]], [110.3, 85.0, 3.0]);
}

/// Run a call with explicit output and state capacities for fixture replay.
/// Empty capacities select the normal allocation sizes. Other calls ignore capacities.
/// # Errors
/// Invalid capacities give `BadCall`; core errors retain their C details.
#[rustfmt::skip]
pub fn call_with_buffers<T: Float>(id: u32, args: &[f64], capacities: &[usize], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > LIMIT || capacities.iter().any(|n| *n > LIMIT) { return Err(bad()); }
    let Some(&capacity) = capacities.first() else { return call::<T>(id, args, out); };
    let f = T::from_f64;
    let (result, params): (Result<Vec<f64>, Error>, &[&[&str]]) = match (id, args) {
        (39, [fraction, index, order, rate]) => {
            let mut sos = vec![[T::ZERO; 6]; capacity];
            (bands::band_filter(uint(*fraction)?, integer(*index)?, uint(*order)?, f(*rate), &mut sos).map(|n| sos.iter().take(n).flatten().map(|v| v.to_f64()).collect()), &[&["fraction"], &["index"], &["order"], &["sample_rate"], &["sos"], &["sos_len"], &["out"]])
        }
        (40, [rate, tau, input @ ..]) => {
            let mut output = vec![T::ZERO; capacity];
            (levels::exponential_mean_squares(&values::<T>(input), f(*rate), f(*tau), &mut output).map(|()| output.iter().map(|v| v.to_f64()).collect()), &[&["pressures"], &["pressures_len"], &["sample_rate"], &["time_constant"], &["out"], &["out_len"]])
        }
        (58, [w, rate]) => {
            let mut sos = vec![[T::ZERO; 6]; capacity];
            (weighting::weighting_filter(selected(*w)?, f(*rate), &mut sos).map(|n| sos.iter().take(n).flatten().map(|v| v.to_f64()).collect()), &[&["weighting"], &["sample_rate"], &["sos"], &["sos_len"], &["out"]])
        }
        (60, [count, rest @ ..]) => {
            let n = usize::try_from(uint(*count)?).map_err(|_| bad())?;
            let (coeff, rest) = rest.split_at_checked(n.checked_mul(6).ok_or_else(bad)?).ok_or_else(bad)?;
            let (initial, input) = rest.split_at_checked(n.checked_mul(2).ok_or_else(bad)?).ok_or_else(bad)?;
            let mut state = rows::<T, 2>(initial)?;
            state.resize(capacities.get(1).copied().unwrap_or(n), [T::ZERO; 2]);
            let mut output = vec![T::ZERO; capacity];
            (weighting::sos_filter(&rows::<T, 6>(coeff)?, &mut state, &values::<T>(input), &mut output).map(|()| output.iter().chain(state.iter().flatten()).map(|v| v.to_f64()).collect()), &[&["sos"], &["sos_len"], &["state"], &["state_len"], &["input"], &["input_len"], &["out"], &["out_len"]])
        }
        _ => return call::<T>(id, args, out),
    };
    *out = result.map_err(|e| Fault::Core(capi::fault_of(&e, params)))?;
    Ok(())
}

#[rustfmt::skip]
fn selected(x: f64) -> Result<Weighting, Fault> { match integer(x)? { 0 => Ok(Weighting::A), 1 => Ok(Weighting::C), 2 => Ok(Weighting::Z), _ => Err(Fault::Core(capi::fault_of(&Error::InvalidInput { name: "weighting", reason: "the code is not 0, 1 or 2" }, &[&["weighting"]]))) } }
#[rustfmt::skip]
fn rows<T: Float, const N: usize>(a: &[f64]) -> Result<Vec<[T; N]>, Fault> { if a.len() % N != 0 { return Err(bad()); } a.chunks_exact(N).map(|r| values::<T>(r).try_into().map_err(|_| bad())).collect() }
#[rustfmt::skip]
fn remaining<T: Float>(id: u32, args: &[f64]) -> Result<Vec<f64>, Fault> {
    let f = T::from_f64;
    let (result, params): (Result<Vec<f64>, Error>, &[&[&str]]) = match (id, args) {
        (11, [surface_mass, frequency, impedance]) => (one(partition::mass_law_normal(f(*surface_mass), f(*frequency), f(*impedance))), &[&["surface_mass"], &["frequency"], &["impedance"], &["out"]]),
        (12, [surface_mass, frequency, impedance, limit_angle]) => (one(partition::mass_law_diffuse(f(*surface_mass), f(*frequency), f(*impedance), f(*limit_angle))), &[&["surface_mass"], &["frequency"], &["impedance"], &["limit_angle"], &["out"]]),
        (13, [speed, thickness, young_modulus, density, poisson_ratio]) => (one(partition::critical_frequency(f(*speed), f(*thickness), f(*young_modulus), f(*density), f(*poisson_ratio))), &[&["speed"], &["thickness"], &["young_modulus"], &["density"], &["poisson_ratio"], &["out"]]),
        (17, [frequency]) => (one(weighting::a_weighting(f(*frequency))), &[&["frequency"], &["out"]]),
        (18, [frequency]) => (one(weighting::c_weighting(f(*frequency))), &[&["frequency"], &["out"]]),
        (19, [weighting, frequency]) => (one(weighting::frequency_weighting(selected(*weighting)?, f(*frequency))), &[&["weighting"], &["frequency"], &["out"]]),
        (26, [volume, absorption_area, speed, attenuation]) => (one(room::sabine_reverberation_time(f(*volume), f(*absorption_area), f(*speed), f(*attenuation))), &[&["volume"], &["absorption_area"], &["speed"], &["attenuation"], &["out"]]),
        (27, [volume, surface_area, mean_coefficient, speed, attenuation]) => (one(room::eyring_reverberation_time(f(*volume), f(*surface_area), f(*mean_coefficient), f(*speed), f(*attenuation))), &[&["volume"], &["surface_area"], &["mean_coefficient"], &["speed"], &["attenuation"], &["out"]]),
        (47, [volume, reverberation_time, speed, attenuation]) => (one(room::sabine_absorption_area(f(*volume), f(*reverberation_time), f(*speed), f(*attenuation))), &[&["volume"], &["reverberation_time"], &["speed"], &["attenuation"], &["out"]]),
        (48, [volume, surface_area, reverberation_time, speed, attenuation]) => (one(room::eyring_mean_coefficient(f(*volume), f(*surface_area), f(*reverberation_time), f(*speed), f(*attenuation))), &[&["volume"], &["surface_area"], &["reverberation_time"], &["speed"], &["attenuation"], &["out"]]),
        (49, [absorption_area, mean_coefficient]) => (one(room::room_constant(f(*absorption_area), f(*mean_coefficient))), &[&["absorption_area"], &["mean_coefficient"], &["out"]]),
        (50, [directivity, room_constant]) => (one(room::critical_distance(f(*directivity), f(*room_constant))), &[&["directivity"], &["room_constant"], &["out"]]),
        (51, [power_level, directivity, distance, room_constant]) => (one(room::direct_reverberant_level(f(*power_level), f(*directivity), f(*distance), f(*room_constant))), &[&["power_level"], &["directivity"], &["distance"], &["room_constant"], &["out"]]),
        (52, [reverberation_time, volume, speed]) => (one(room::schroeder_frequency(f(*reverberation_time), f(*volume), f(*speed))), &[&["reverberation_time"], &["volume"], &["speed"], &["out"]]),
        (54, [volume, area, edge_length, frequency, speed]) => (one(room::mode_count(f(*volume), f(*area), f(*edge_length), f(*frequency), f(*speed))), &[&["volume"], &["area"], &["edge_length"], &["frequency"], &["speed"], &["out"]]),
        (55, [volume, area, edge_length, frequency, speed]) => (one(room::modal_density(f(*volume), f(*area), f(*edge_length), f(*frequency), f(*speed))), &[&["volume"], &["area"], &["edge_length"], &["frequency"], &["speed"], &["out"]]),
        (56, [volume, area]) => (one(room::mean_free_path(f(*volume), f(*area))), &[&["volume"], &["area"], &["out"]]),
        (24 | 25, [count, rest @ ..]) => return intervals::<T>(rest, *count, &[&["areas"], &["areas_len"], &["coefficients"], &["coefficients_len"], &["out"]], |a, c| if id == 24 { room::absorption_area(a, c) } else { room::mean_absorption_coefficient(a, c) }),
        (28, [volume, speed, attenuation, count, rest @ ..]) => return intervals::<T>(rest, *count, &[&["volume"], &["areas"], &["areas_len"], &["coefficients"], &["coefficients_len"], &["speed"], &["attenuation"], &["out"]], |a, c| room::millington_reverberation_time(f(*volume), a, c, f(*speed), f(*attenuation))),
        (53, [speed, x, y, z, i, j, k]) => (one(room::rectangular_mode_frequency([f(*x), f(*y), f(*z)], [uint(*i)?, uint(*j)?, uint(*k)?], f(*speed))), &[&["lengths"], &["lengths_len"], &["orders"], &["orders_len"], &["speed"], &["out"]]),
        (57, [volume, speed, x, y, z, a, b, c]) => (one(room::fitzroy_reverberation_time(f(*volume), [f(*x), f(*y), f(*z)], [f(*a), f(*b), f(*c)], f(*speed))), &[&["volume"], &["areas"], &["areas_len"], &["coefficients"], &["coefficients_len"], &["speed"], &["out"]]),
        (58, [w, rate]) => {
            let mut sos = [[T::ZERO; 6]; 3];
            (weighting::weighting_filter(selected(*w)?, f(*rate), &mut sos).map(|n| sos.iter().take(n).flatten().map(|v| v.to_f64()).collect()), &[&["weighting"], &["sample_rate"], &["sos"], &["sos_len"], &["out"]])
        }
        (59, [frequency, rate, rest @ ..]) => (one(weighting::sos_response_db(&rows::<T, 6>(rest)?, f(*frequency), f(*rate))), &[&["sos"], &["sos_len"], &["frequency"], &["sample_rate"], &["out"]]),
        (60, [count, rest @ ..]) => {
            let n = usize::try_from(uint(*count)?).map_err(|_| bad())?;
            let (coeff, rest) = rest.split_at_checked(n.checked_mul(6).ok_or_else(bad)?).ok_or_else(bad)?;
            let (initial, input) = rest.split_at_checked(n.checked_mul(2).ok_or_else(bad)?).ok_or_else(bad)?;
            let mut state = rows::<T, 2>(initial)?; let mut out = vec![T::ZERO; input.len()];
            (weighting::sos_filter(&rows::<T, 6>(coeff)?, &mut state, &values::<T>(input), &mut out).map(|()| out.iter().chain(state.iter().flatten()).map(|v| v.to_f64()).collect()), &[&["sos"], &["sos_len"], &["state"], &["state_len"], &["input"], &["input_len"], &["out"], &["out_len"]])
        }
        (61 | 62, [w, fraction, index, rest @ ..]) => {
            let (w, fraction, index) = (selected(*w)?, uint(*fraction)?, integer(*index)?); let input = values::<T>(rest);
            let r = if id == 62 { one(weighting::weighted_total_level(w, fraction, index, &input)) } else { let mut out = vec![T::ZERO; input.len()]; weighting::weighted_band_levels(w, fraction, index, &input, &mut out).map(|()| out.iter().map(|v| v.to_f64()).collect()) };
            (r, &[&["weighting"], &["fraction"], &["first_index"], &["band_levels"], &["band_levels_len"], &["out"], &["out_len"]])
        }
        _ => return recording_arms::<T>(id, args),
    };
    result.map_err(|e| Fault::Core(capi::fault_of(&e, params)))
}

#[rustfmt::skip]
fn recording_arms<T: Float>(id: u32, args: &[f64]) -> Result<Vec<f64>, Fault> {
    let f = T::from_f64;
    let (result, params): (Result<Vec<f64>, Error>, &[&[&str]]) = match (id, args) {
        (63, [fraction, first_index, order, rate, calibration, reference, bands, rest @ ..]) => {
            let (n, k) = (usize::try_from(uint(*order)?).map_err(|_| bad())?, usize::try_from(uint(*bands)?).map_err(|_| bad())?);
            let rows = k.checked_mul(n).filter(|r| *r <= LIMIT).ok_or_else(bad)?;
            let (mut sos, mut state, mut out) = (vec![[T::ZERO; 6]; rows], vec![[T::ZERO; 2]; rows], vec![T::ZERO; k]);
            let setup = recording::Setup { sample_rate: f(*rate), calibration: f(*calibration), reference: f(*reference) };
            (recording::recording_band_levels(uint(*fraction)?, integer(*first_index)?, uint(*order)?, &values::<T>(rest), setup, &mut sos, &mut state, &mut out).map(|()| out.iter().map(|v| v.to_f64()).collect()), &[&["fraction"], &["first_index"], &["order"], &["samples"], &["samples_len"], &["sample_rate"], &["calibration"], &["reference"], &["sos"], &["sos_len"], &["state"], &["state_len"], &["out"], &["out_len"]])
        }
        (64 | 65, [w, rate, calibration, reference, rest @ ..]) => {
            let w = selected(*w)?; let setup = recording::Setup { sample_rate: f(*rate), calibration: f(*calibration), reference: f(*reference) };
            let (mut sos, mut state) = ([[T::ZERO; 6]; 3], [[T::ZERO; 2]; 3]);
            if id == 64 {
                (one(recording::recording_total_level(w, &values::<T>(rest), setup, &mut sos, &mut state)), &[&["weighting"], &["samples"], &["samples_len"], &["sample_rate"], &["calibration"], &["reference"], &["sos"], &["sos_len"], &["state"], &["state_len"], &["out"]])
            } else {
                let Some((tau, samples)) = rest.split_first() else { return Err(bad()); };
                let mut out = vec![T::ZERO; samples.len()];
                (recording::recording_level_series(w, &values::<T>(samples), setup, f(*tau), &mut sos, &mut state, &mut out).map(|()| out.iter().map(|v| v.to_f64()).collect()), &[&["weighting"], &["samples"], &["samples_len"], &["sample_rate"], &["calibration"], &["reference"], &["time_constant"], &["sos"], &["sos_len"], &["state"], &["state_len"], &["out"], &["out_len"]])
            }
        }
        (67, [fraction, rate]) => (recording::highest_band_index(uint(*fraction)?, f(*rate)).map(|i| vec![f64::from(i)]), &[&["fraction"], &["sample_rate"], &["out"]]),
        (68, [known_rms, rest @ ..]) => (one(recording::calibration_factor(&values::<T>(rest), f(*known_rms))), &[&["samples"], &["samples_len"], &["known_rms"], &["out"]]),
        (69, [calibration, calibration_u]) => (one(recording::calibration_level_u(f(*calibration), f(*calibration_u))), &[&["calibration"], &["calibration_u"], &["out"]]),
        _ => return bank_arms::<T>(id, args),
    };
    result.map_err(|e| Fault::Core(capi::fault_of(&e, params)))
}

#[rustfmt::skip]
fn bank_arms<T: Float>(id: u32, args: &[f64]) -> Result<Vec<f64>, Fault> {
    let f = T::from_f64;
    let (result, params): (Result<Vec<f64>, Error>, &[&[&str]]) = match (id, args) {
        (70, [fraction, first_index, order, rate, bands]) => {
            let rows = usize::try_from(uint(*order)?).map_err(|_| bad())?.checked_mul(usize::try_from(uint(*bands)?).map_err(|_| bad())?).filter(|r| *r <= LIMIT).ok_or_else(bad)?;
            let mut sos = vec![[T::ZERO; 6]; rows];
            (recording::band_bank_design(uint(*fraction)?, integer(*first_index)?, uint(*order)?, f(*rate), &mut sos).map(|n| sos.iter().take(n.saturating_mul(usize::try_from(uint(*order).unwrap_or(0)).unwrap_or(0))).flatten().map(|v| v.to_f64()).collect()), &[&["fraction"], &["first_index"], &["order"], &["sample_rate"], &["sos"], &["sos_len"], &["out"]])
        }
        (72, [count, reference, rest @ ..]) => {
            let mut out = vec![T::ZERO; rest.len()];
            (recording::band_bank_levels(&values::<T>(rest), usize::try_from(uint(*count)?).map_err(|_| bad())?, f(*reference), &mut out).map(|()| out.iter().map(|v| v.to_f64()).collect()), &[&["energy"], &["energy_len"], &["count"], &["reference"], &["out"], &["out_len"]])
        }
        _ => return accumulate_arms::<T>(id, args),
    };
    result.map_err(|e| Fault::Core(capi::fault_of(&e, params)))
}

type Split<'a> = (&'a [f64], &'a [f64], &'a [f64]);
#[rustfmt::skip]
fn sos_split(count: f64, rest: &[f64]) -> Result<Split<'_>, Fault> {
    let n = usize::try_from(uint(count)?).map_err(|_| bad())?;
    let (coeff, rest) = rest.split_at_checked(n.checked_mul(6).ok_or_else(bad)?).ok_or_else(bad)?;
    let (initial, rest) = rest.split_at_checked(n.checked_mul(2).ok_or_else(bad)?).ok_or_else(bad)?;
    Ok((coeff, initial, rest))
}

#[rustfmt::skip]
fn accumulate_arms<T: Float>(id: u32, args: &[f64]) -> Result<Vec<f64>, Fault> {
    let f = T::from_f64;
    let (result, params): (Result<Vec<f64>, Error>, &[&[&str]]) = match (id, args) {
        (71, [order, count, rest @ ..]) => {
            let (coeff, initial, rest) = sos_split(*count, rest)?;
            let [calibration, bands, rest @ ..] = rest else { return Err(bad()); };
            let k = usize::try_from(uint(*bands)?).map_err(|_| bad())?;
            let (energy, samples) = rest.split_at_checked(k).ok_or_else(bad)?;
            let mut state = rows::<T, 2>(initial)?; let mut energy = values::<T>(energy);
            (recording::band_bank_accumulate(uint(*order)?, &rows::<T, 6>(coeff)?, &mut state, &values::<T>(samples), f(*calibration), &mut energy).map(|()| state.iter().flatten().chain(energy.iter()).map(|v| v.to_f64()).collect()), &[&["order"], &["sos"], &["sos_len"], &["state"], &["state_len"], &["samples"], &["samples_len"], &["calibration"], &["energy"], &["energy_len"]])
        }
        (73, [count, rest @ ..]) => {
            let (coeff, initial, rest) = sos_split(*count, rest)?;
            let [calibration, energy, samples @ ..] = rest else { return Err(bad()); };
            let mut state = rows::<T, 2>(initial)?; let mut energy = f(*energy);
            (recording::weighted_energy_accumulate(&rows::<T, 6>(coeff)?, &mut state, &values::<T>(samples), f(*calibration), &mut energy).map(|()| state.iter().flatten().map(|v| v.to_f64()).chain([energy.to_f64()]).collect()), &[&["sos"], &["sos_len"], &["state"], &["state_len"], &["samples"], &["samples_len"], &["calibration"], &["energy"]])
        }
        _ => return loudness_arms::<T>(id, args),
    };
    result.map_err(|e| Fault::Core(capi::fault_of(&e, params)))
}

#[rustfmt::skip]
fn loudness_arms<T: Float>(id: u32, args: &[f64]) -> Result<Vec<f64>, Fault> {
    let f = T::from_f64;
    let (result, params): (Result<Vec<f64>, Error>, &[&[&str]]) = match (id, args) {
        (74, [layout]) => {
            let layout = match integer(*layout)? { 0 => Layout::Mono, 1 => Layout::Stereo, 2 => Layout::Surround51, _ => return Err(Fault::Core(capi::fault_of(&Error::InvalidInput { name: "layout", reason: "the code is not 0, 1 or 2" }, &[&["layout"]]))) };
            let mut weights = [T::ZERO; 6];
            (loudness::channel_weights(layout, &mut weights).map(|n| weights.iter().take(n).map(|v| v.to_f64()).collect()), &[&["layout"], &["weights"], &["weights_len"], &["out"]])
        }
        (75, [rate]) => (loudness::k_weighting_design(f(*rate)).map(|s| s.iter().flatten().map(|v| v.to_f64()).collect()), &[&["sample_rate"], &["out"], &["out_len"]]),
        (76, [rate]) => (loudness::segment_length(f(*rate)).map(|n| vec![u32::try_from(n).map_or(f64::NAN, f64::from)]), &[&["sample_rate"], &["out"]]),
        (77, [frames, rate, count, rest @ ..]) => {
            let (frames, k) = (usize::try_from(uint(*frames)?).map_err(|_| bad())?, usize::try_from(uint(*count)?).map_err(|_| bad())?);
            let (weights, rest) = rest.split_at_checked(k).ok_or_else(bad)?;
            let (initial, samples) = rest.split_at_checked(k.checked_mul(4).ok_or_else(bad)?).ok_or_else(bad)?;
            if k == 0 || samples.len() != frames.checked_mul(k).ok_or_else(bad)? { return Err(bad()); }
            let input = values::<T>(samples); let channels: Vec<&[T]> = if frames == 0 { vec![&input[..]; k] } else { input.chunks_exact(frames).collect() };
            let mut state: Vec<[[T; 2]; 2]> = values::<T>(initial).chunks_exact(4).filter_map(|c| match *c { [a, b, d, e] => Some([[a, b], [d, e]]), _ => None }).collect();
            let seg = loudness::segment_length(f(*rate)).unwrap_or(1).max(1);
            let mut out = vec![T::ZERO; frames / seg + 1];
            (loudness::segment_powers(&channels, &values::<T>(weights), f(*rate), &mut state, &mut out).map(|n| out.iter().take(n).map(|v| v.to_f64()).chain(state.iter().flatten().flatten().map(|v| v.to_f64())).collect()), &[&["samples"], &["samples_len"], &["frames"], &["channel_count"], &["weights"], &["weights_len"], &["sample_rate"], &["state"], &["state_len"], &["out"], &["out_len"], &["written"]])
        }
        (78, [power]) => (one(loudness::loudness_from_power(f(*power))), &[&["power"], &["out"]]),
        (79, [power, power_u]) => (one(loudness::loudness_from_power_u(f(*power), f(*power_u))), &[&["power"], &["power_u"], &["out"]]),
        (80, [window, rest @ ..]) => {
            let mut out = vec![T::ZERO; rest.len()];
            (loudness::windowed_loudness(&values::<T>(rest), usize::try_from(uint(*window)?).map_err(|_| bad())?, &mut out).map(|n| out.iter().take(n).map(|v| v.to_f64()).collect()), &[&["segments"], &["segments_len"], &["window"], &["out"], &["out_len"], &["written"]])
        }
        (81 | 82, rest) => {
            let mut out = vec![T::ZERO; rest.len()];
            let r = if id == 81 { loudness::momentary_loudness_series(&values::<T>(rest), &mut out) } else { loudness::short_term_loudness_series(&values::<T>(rest), &mut out) };
            (r.map(|n| out.iter().take(n).map(|v| v.to_f64()).collect()), &[&["segments"], &["segments_len"], &["out"], &["out_len"], &["written"]])
        }
        (84, [reference_distance, distance, rest @ ..]) => (whole_task::level_sum_and_distance(&values::<T>(rest), f(*reference_distance), f(*distance)).map(|r| vec![r.level_sum.to_f64(), r.attenuation.to_f64(), r.level.to_f64(), f64::from(u32::try_from(r.loudest).unwrap_or(u32::MAX)), r.above_loudest.to_f64()]), &[&["levels"], &["levels_len"], &["reference_distance"], &["distance"], &["out"]]),
        (83, rest) => (one(loudness::integrated_loudness(&values::<T>(rest))), &[&["segments"], &["segments_len"], &["out"]]),
        (66, [layout, frames, rate, rest @ ..]) => {
            let layout = match integer(*layout)? { 0 => Layout::Mono, 1 => Layout::Stereo, 2 => Layout::Surround51, _ => return Err(Fault::Core(capi::fault_of(&Error::InvalidInput { name: "layout", reason: "the code is not 0, 1 or 2" }, &[&["layout"]]))) };
            let frames = usize::try_from(uint(*frames)?).map_err(|_| bad())?;
            if rest.len() != frames.checked_mul(layout.channels()).ok_or_else(bad)? { return Err(bad()); }
            let input = values::<T>(rest);
            let planar: Vec<&[T]> = if frames == 0 { vec![&input[..]; layout.channels()] } else { input.chunks_exact(frames).collect() };
            let params: &[&[&str]] = &[&["layout"], &["samples"], &["samples_len"], &["frames"], &["sample_rate"], &["segments"], &["segments_len"], &["out"]];
            let r = loudness::segment_length(f(*rate)).and_then(|len| { let mut segments = vec![T::ZERO; frames / len.max(1) + 1]; loudness::programme_loudness(&planar, layout, f(*rate), &mut segments) });
            (one(r), params)
        }
        _ => return Err(bad()),
    };
    result.map_err(|e| Fault::Core(capi::fault_of(&e, params)))
}

/// C export stems in stable export-line order.
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 63] = [     c"db_from_power_ratio",     c"db_from_amplitude_ratio",     c"power_ratio_from_db",     c"amplitude_ratio_from_db",     c"db_sum",     c"db_mean",     c"db_difference",     c"speed_of_sound_air",     c"air_density",     c"characteristic_impedance_air",     c"wavelength",     c"mass_law_normal",     c"mass_law_diffuse",     c"critical_frequency",     c"exact_centre_frequency",     c"band_edges",     c"band_index",     c"a_weighting",     c"c_weighting",     c"frequency_weighting",     c"equivalent_level",     c"exposure_level",     c"exposure_level_from_leq",     c"exceedance_level",     c"absorption_area",     c"mean_absorption_coefficient",     c"sabine_reverberation_time",     c"eyring_reverberation_time",     c"millington_reverberation_time",     c"schroeder_decay",     c"decay_time",     c"decay_time_between",     c"clarity",     c"definition",     c"centre_time",     c"molar_mass_humid_air",     c"heat_capacity_ratio_humid_air",     c"speed_of_sound_humid_air",     c"humid_air_density",     c"band_filter",     c"exponential_mean_squares",     c"max_time_weighted_level",     c"peak_level",     c"daily_exposure_level",     c"noise_dose",     c"allowed_duration",     c"dose_to_twa", c"sabine_absorption_area", c"eyring_mean_coefficient", c"room_constant", c"critical_distance", c"direct_reverberant_level", c"schroeder_frequency", c"rectangular_mode_frequency", c"mode_count", c"modal_density", c"mean_free_path", c"fitzroy_reverberation_time", c"weighting_filter", c"sos_response_db", c"sos_filter", c"weighted_band_levels", c"weighted_total_level",];
/// Numbers 63 and up: recording levels and programme loudness (the fixture replays of other languages read only `FUNCTION_NAMES`).
pub const RECORDING_NAMES: [&CStr; 22] = [
    c"recording_band_levels",
    c"recording_total_level",
    c"recording_level_series",
    c"programme_loudness",
    c"highest_band_index",
    c"calibration_factor",
    c"calibration_level_u",
    c"band_bank_design",
    c"band_bank_accumulate",
    c"band_bank_levels",
    c"weighted_energy_accumulate",
    c"channel_weights",
    c"k_weighting_design",
    c"segment_length",
    c"segment_powers",
    c"loudness_from_power",
    c"loudness_from_power_u",
    c"windowed_loudness",
    c"momentary_loudness_series",
    c"short_term_loudness_series",
    c"integrated_loudness",
    c"level_sum_and_distance",
];
/// The name of function number `i`, or none.
#[must_use]
pub fn name_of(i: usize) -> Option<&'static CStr> {
    FUNCTION_NAMES
        .get(i)
        .or_else(|| {
            i.checked_sub(FUNCTION_NAMES.len())
                .and_then(|k| RECORDING_NAMES.get(k))
        })
        .copied()
}

#[derive(Debug)]
#[rustfmt::skip]
struct State { args: Vec<f64>, out: Vec<f64>, capacities: Vec<usize>, detail: capi::RmAcousticsErrorDetail }
#[rustfmt::skip]
fn empty_detail() -> capi::RmAcousticsErrorDetail {
    let mut d = capi::fault_of(&Error::NoValue { reason: "" }, &[]).detail(); d.code = 0; d
}
std::thread_local! { static STATE: RefCell<State> = RefCell::new(State { args: Vec::new(), out: Vec::new(), capacities: Vec::new(), detail: empty_detail() }); }
#[rustfmt::skip]
fn run<T: Float>(function: u32) -> i32 { run_with::<T>(function, false) }
#[rustfmt::skip]
fn run_with<T: Float>(function: u32, measured: bool) -> i32 {
    STATE.with_borrow_mut(|s| {
        s.out.clear();
        let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| if measured { call_u::<T>(function, &s.args, &mut s.out) } else { call_with_buffers::<T>(function, &s.args, &s.capacities, &mut s.out) }));
        s.detail = match result {
            Ok(Ok(())) => empty_detail(),
            Ok(Err(Fault::Core(fault))) => fault.detail(),
            Ok(Err(Fault::Detail(detail))) => *detail,
            other => {
                let (code, reason) = match other { Ok(Err(Fault::BadCall(reason))) => (100, reason), _ => (4, "the library had an internal error") };
                let mut d = capi::fault_of(&Error::NoValue { reason }, &[]).detail(); d.code = code; d
            }
        };
        s.capacities.clear(); if s.detail.code != 0 { s.out.clear(); } s.detail.code
    })
}
#[rustfmt::skip]
fn address<T>(p: *const T) -> u32 { u32::try_from(p as usize).unwrap_or(0) }
#[rustfmt::skip]
macro_rules! abi {
    ($($name:ident($($arg:ident: $t:ty),*) -> $result:ty $body:block)*) => { $(
        #[doc = concat!("WebAssembly ABI: `", stringify!($name), "`; see docs/wasm.md.")]
        #[must_use]
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $t),*) -> $result $body
    )* };
}
#[rustfmt::skip]
abi! {
    rm_acoustics_wasm_args(count: u32) -> u32 {
        STATE.with_borrow_mut(|s| {
            s.args.clear(); s.out.clear(); s.detail = empty_detail();
            let count = usize::try_from(count).unwrap_or(usize::MAX);
            if count > LIMIT { s.detail.code = 100; return 0; }
            s.args.resize(count, 0.0); address(s.args.as_ptr())
        })
    }
    rm_acoustics_wasm_buffers(output: u32, state: u32) -> i32 {
        STATE.with_borrow_mut(|s| {
            s.capacities = [output, state].iter().map(|n| usize::try_from(*n).unwrap_or(usize::MAX)).collect();
            0
        })
    }
    rm_acoustics_wasm_call(function: u32) -> i32 { run::<f64>(function) }
    rm_acoustics_wasm_call_f32(function: u32) -> i32 { run::<f32>(function) }
    rm_acoustics_wasm_call_u(function: u32) -> i32 { run_with::<f64>(function, true) }
    rm_acoustics_wasm_call_u_f32(function: u32) -> i32 { run_with::<f32>(function, true) }
    rm_acoustics_wasm_u_count() -> u32 { u32::try_from(UNCERTAIN_NAMES.len()).unwrap_or(0) }
    rm_acoustics_wasm_u_name(function: u32) -> u32 { usize::try_from(function).ok().and_then(|i| UNCERTAIN_NAMES.get(i)).map_or(0, |n| address(n.as_ptr())) }
    rm_acoustics_wasm_result_ptr() -> u32 { STATE.with_borrow(|s| address(s.out.as_ptr())) }
    rm_acoustics_wasm_result_len() -> u32 { STATE.with_borrow(|s| u32::try_from(s.out.len()).unwrap_or(0)) }
    rm_acoustics_wasm_error_ptr() -> u32 { STATE.with_borrow(|s| address(&raw const s.detail)) }
    rm_acoustics_wasm_function_count() -> u32 { u32::try_from(FUNCTION_NAMES.len() + RECORDING_NAMES.len()).unwrap_or(0) }
    rm_acoustics_wasm_function_name(function: u32) -> u32 { usize::try_from(function).ok().and_then(name_of).map_or(0, |n| address(n.as_ptr())) }
    rm_acoustics_wasm_status_name(status: i32) -> u32 { address(if status == 100 { c"bad_call".as_ptr() } else { capi::rm_acoustics_error_kind_name(status) }) }
    rm_acoustics_wasm_version() -> u32 { address(capi::rm_acoustics_version()) }
}
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    #[test]
    fn fixture_buffer_capacities_preserve_core_errors() {
        fn check<T: Float>() {
            for (id, args, capacities, code, field) in [
                (39, vec![3.0, 0.0, 3.0, 48000.0], vec![2], 1281, "sos"),
                (58, vec![0.0, 48000.0], vec![2], 769, "sos"),
                (40, vec![8.0, 1.0, 1.0, 1.0], vec![1], 1281, "out"),
            ] {
                let mut out = vec![99.0];
                let Err(Fault::Core(fault)) = call_with_buffers::<T>(id, &args, &capacities, &mut out) else { panic!("expected core error"); };
                let detail = fault.detail();
                assert_eq!(detail.code, code);
                let bytes: Vec<_> = detail.field.iter().take_while(|c| **c != 0).map(|c| c.to_ne_bytes()[0]).collect();
                assert_eq!(bytes, field.as_bytes());
                assert_eq!(out.len(), 0);
            }
        }
        check::<f64>(); check::<f32>();
        STATE.with_borrow_mut(|s| s.args = vec![3.0, 0.0, 3.0, 48000.0]);
        assert_eq!(rm_acoustics_wasm_buffers(2, 0), 0);
        assert_eq!(run::<f64>(39), 1281);
        assert_eq!(run::<f64>(39), 0);
        assert_eq!(rm_acoustics_wasm_buffers(u32::MAX, 0), 0);
        assert_eq!(run::<f32>(39), 100);
    }
    #[test]
    fn wrong_count_clears_results() {
        STATE.with_borrow_mut(|s| { s.out.push(1.0); s.args = vec![1.0, 2.0]; });
        assert_eq!(run::<f64>(0), 100);
        STATE.with_borrow(|s| assert_eq!(s.out.len(), 0));
        for id in [63, 64, u32::MAX] { assert_eq!(run::<f32>(id), 100); assert_eq!(rm_acoustics_wasm_result_len(), 0); }
        let mut out = vec![1.0]; assert!(call::<f64>(14, &[1.5, 0.0], &mut out).is_err()); assert_eq!(out.len(), 0);
        assert_eq!(rm_acoustics_wasm_args(16_777_217), 0);
        STATE.with_borrow(|s| assert_eq!(s.detail.code, 100));
    }
    #[test]
    fn c_names_and_errors() {
        let source = include_str!("../../capi/src/lib.rs");
        let names: Vec<_> = source.lines().filter(|l| l.starts_with("export!(")).filter_map(|l| l.split(", rm_acoustics_").nth(1)).filter_map(|l| l.split(',').next()).collect();
        // Later C export rows can extend the catalog beyond this Wasm part.
        assert!(names.len() >= FUNCTION_NAMES.len());
        for (actual, expected) in FUNCTION_NAMES.iter().zip(names) { assert_eq!(actual.to_str().unwrap(), expected); }
        for (id, args, field, code) in [(0, vec![-1.0], "ratio", 257), (8, vec![293.0, -1.0], "pressure", 513), (14, vec![0.0, 0.0], "fraction", 257), (32, vec![0.0, 0.1, 1.0], "sample_rate", 769), (29, vec![f64::NAN], "impulse", 257), (20, vec![-1.0, 1.0], "reference", 769)] {
            for single in [false, true] {
                STATE.with_borrow_mut(|s| { s.args.clone_from(&args); s.out.push(1.0); });
                assert_eq!(if single { run::<f32>(id) } else { run::<f64>(id) }, code);
                STATE.with_borrow(|s| { assert_eq!(s.out.len(), 0); let bytes: Vec<u8> = s.detail.field.iter().map(|c| c.to_ne_bytes()[0]).take_while(|c| *c != 0).collect(); assert_eq!(bytes, field.as_bytes()); });
            }
        }
    }
}

#[cfg(test)]
#[rustfmt::skip]
mod part_two {
    use super::*;
    use ricemath_acoustics::{partition, room, weighting, Weighting};
    fn check<T: Float>(id: u32, args: &[f64], expected: &[T]) {
        STATE.with_borrow_mut(|s| { s.args = args.to_vec(); s.out = vec![99.0]; });
        assert_eq!(run::<T>(id), 0, "function {id}");
        STATE.with_borrow(|s| assert_eq!(s.out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>()));
    }
    macro_rules! scalar {
        ($name:ident, $id:literal, [$($arg:expr),*], $core:expr) => {
            #[test] fn $name() { fn both<T: Float>() { check::<T>($id, &[$($arg),*], &[$core.unwrap()]); } both::<f64>(); both::<f32>(); }
        };
    }
    scalar!(normal, 11, [10.1, 1000.1, 413.1], partition::mass_law_normal(T::from_f64(10.1), T::from_f64(1000.1), T::from_f64(413.1)));
    scalar!(diffuse, 12, [10.1, 1000.1, 413.1, 1.3], partition::mass_law_diffuse(T::from_f64(10.1), T::from_f64(1000.1), T::from_f64(413.1), T::from_f64(1.3)));
    scalar!(critical, 13, [343.1, 0.01, 7e10, 2700.1, 0.3], partition::critical_frequency(T::from_f64(343.1), T::from_f64(0.01), T::from_f64(7e10), T::from_f64(2700.1), T::from_f64(0.3)));
    scalar!(a, 17, [123.4], weighting::a_weighting(T::from_f64(123.4)));
    scalar!(c, 18, [123.4], weighting::c_weighting(T::from_f64(123.4)));
    scalar!(selected, 19, [1.0, 123.4], weighting::frequency_weighting(Weighting::C, T::from_f64(123.4)));
    scalar!(area, 24, [2.0, 20.1, 30.2, 0.2, 0.3], room::absorption_area(&[T::from_f64(20.1), T::from_f64(30.2)], &[T::from_f64(0.2), T::from_f64(0.3)]));
    scalar!(mean, 25, [2.0, 20.1, 30.2, 0.2, 0.3], room::mean_absorption_coefficient(&[T::from_f64(20.1), T::from_f64(30.2)], &[T::from_f64(0.2), T::from_f64(0.3)]));
    scalar!(sabine, 26, [100.1, 20.2, 343.1, 0.001], room::sabine_reverberation_time(T::from_f64(100.1), T::from_f64(20.2), T::from_f64(343.1), T::from_f64(0.001)));
    scalar!(eyring, 27, [100.1, 200.2, 0.3, 343.1, 0.001], room::eyring_reverberation_time(T::from_f64(100.1), T::from_f64(200.2), T::from_f64(0.3), T::from_f64(343.1), T::from_f64(0.001)));
    scalar!(millington, 28, [100.1, 343.1, 0.001, 2.0, 20.1, 30.2, 0.2, 0.3], room::millington_reverberation_time(T::from_f64(100.1), &[T::from_f64(20.1), T::from_f64(30.2)], &[T::from_f64(0.2), T::from_f64(0.3)], T::from_f64(343.1), T::from_f64(0.001)));
    scalar!(inverse_sabine, 47, [100.1, 1.2, 343.1, 0.001], room::sabine_absorption_area(T::from_f64(100.1), T::from_f64(1.2), T::from_f64(343.1), T::from_f64(0.001)));
    scalar!(inverse_eyring, 48, [100.1, 200.2, 1.2, 343.1, 0.001], room::eyring_mean_coefficient(T::from_f64(100.1), T::from_f64(200.2), T::from_f64(1.2), T::from_f64(343.1), T::from_f64(0.001)));
    scalar!(constant, 49, [20.1, 0.3], room::room_constant(T::from_f64(20.1), T::from_f64(0.3)));
    scalar!(distance, 50, [2.1, 40.2], room::critical_distance(T::from_f64(2.1), T::from_f64(40.2)));
    scalar!(level, 51, [80.1, 2.1, 3.2, 40.2], room::direct_reverberant_level(T::from_f64(80.1), T::from_f64(2.1), T::from_f64(3.2), T::from_f64(40.2)));
    scalar!(schroeder, 52, [1.2, 100.1, 343.1], room::schroeder_frequency(T::from_f64(1.2), T::from_f64(100.1), T::from_f64(343.1)));
    scalar!(mode, 53, [343.1, 5.1, 4.2, 3.3, 1.0, 2.0, 0.0], room::rectangular_mode_frequency([T::from_f64(5.1), T::from_f64(4.2), T::from_f64(3.3)], [1, 2, 0], T::from_f64(343.1)));
    scalar!(count, 54, [100.1, 200.2, 40.3, 1000.1, 343.1], room::mode_count(T::from_f64(100.1), T::from_f64(200.2), T::from_f64(40.3), T::from_f64(1000.1), T::from_f64(343.1)));
    scalar!(density, 55, [100.1, 200.2, 40.3, 1000.1, 343.1], room::modal_density(T::from_f64(100.1), T::from_f64(200.2), T::from_f64(40.3), T::from_f64(1000.1), T::from_f64(343.1)));
    scalar!(path, 56, [100.1, 200.2], room::mean_free_path(T::from_f64(100.1), T::from_f64(200.2)));
    scalar!(fitzroy, 57, [100.1, 343.1, 40.1, 50.2, 60.3, 0.2, 0.3, 0.4], room::fitzroy_reverberation_time(T::from_f64(100.1), [T::from_f64(40.1), T::from_f64(50.2), T::from_f64(60.3)], [T::from_f64(0.2), T::from_f64(0.3), T::from_f64(0.4)], T::from_f64(343.1)));
    scalar!(response, 59, [123.4, 48000.0, 1.1, 0.2, 0.3, 1.0, -0.2, 0.1], weighting::sos_response_db(&[[T::from_f64(1.1), T::from_f64(0.2), T::from_f64(0.3), T::ONE, T::from_f64(-0.2), T::from_f64(0.1)]], T::from_f64(123.4), T::from_f64(48000.0)));
    scalar!(total, 62, [0.0, 3.0, -1.0, 60.1, 70.2], weighting::weighted_total_level(Weighting::A, 3, -1, &[T::from_f64(60.1), T::from_f64(70.2)]));
    #[test] fn buffers() { fn both<T: Float>() {
        let mut sos = [[T::ZERO; 6]; 3];
        let n = weighting::weighting_filter(Weighting::A, T::from_f64(48000.0), &mut sos).unwrap();
        check::<T>(58, &[0.0, 48000.0], &sos.iter().take(n).flatten().copied().collect::<Vec<_>>());
        let mut state = [[T::from_f64(0.1), T::from_f64(-0.2)]];
        let input = [T::from_f64(0.4), T::from_f64(-0.3)]; let mut out = [T::ZERO; 2];
        weighting::sos_filter(&[[T::ONE, T::ZERO, T::ZERO, T::ONE, T::ZERO, T::ZERO]], &mut state, &input, &mut out).unwrap();
        let expected: Vec<_> = out.into_iter().chain(state.into_iter().flatten()).collect();
        check::<T>(60, &[1.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.1, -0.2, 0.4, -0.3], &expected);
        weighting::weighted_band_levels(Weighting::C, 3, -1, &input, &mut out).unwrap();
        check::<T>(61, &[1.0, 3.0, -1.0, 0.4, -0.3], &out);
    } both::<f64>(); both::<f32>(); }
    #[test] fn empty_and_weighting_edges() { fn both<T: Float>() {
        check::<T>(58, &[2.0, 48000.0], &[]);
        let mut sos = [[T::ZERO; 6]; 3];
        let n = weighting::weighting_filter(Weighting::C, T::from_f64(48000.0), &mut sos).unwrap();
        check::<T>(58, &[1.0, 48000.0], &sos.iter().take(n).flatten().copied().collect::<Vec<_>>());
        check::<T>(60, &[0.0, 0.4, -0.3], &[T::from_f64(0.4), T::from_f64(-0.3)]);
        check::<T>(61, &[2.0, 3.0, -1.0, 60.1, 70.2], &[T::from_f64(60.1), T::from_f64(70.2)]);
    } both::<f64>(); both::<f32>(); }
    #[test] fn errors_and_shapes() { for single in [false, true] {
        for (id, args, code, field) in [(11, vec![-1.0, 1000.0, 413.0], 257, "surface_mass"), (26, vec![100.0, -1.0, 343.0, 0.0], 513, "absorption_area"), (19, vec![0.0, -1.0], 513, "frequency"), (19, vec![3.0, 100.0], 257, "weighting"), (58, vec![0.0, 0.0], 513, "sample_rate"), (53, vec![0.0, 5.0, 4.0, 3.0, 1.0, 0.0, 0.0], 1281, "speed"), (53, vec![343.0, -1.0, 4.0, 3.0, 1.0, 0.0, 0.0], 257, "lengths"), (57, vec![100.0, 0.0, 40.0, 50.0, 60.0, 0.2, 0.3, 0.4], 1537, "speed"), (57, vec![100.0, 343.0, 40.0, 50.0, 60.0, -0.1, 0.3, 0.4], 1025, "coefficients")] {
            STATE.with_borrow_mut(|s| { s.args = args; s.out = vec![1.0]; });
            assert_eq!(if single { run::<f32>(id) } else { run::<f64>(id) }, code);
            STATE.with_borrow(|s| { assert_eq!(s.out.len(), 0); assert_eq!(s.detail.field.iter().take_while(|c| **c != 0).map(|c| c.to_ne_bytes()[0]).collect::<Vec<_>>(), field.as_bytes()); });
        }
        for (id, args) in [(11, vec![]), (24, vec![3.0, 1.0]), (53, vec![343.0, 1.0, 2.0]), (58, vec![0.0]), (59, vec![100.0, 48000.0, 1.0]), (60, vec![1.0, 1.0]), (60, vec![4_294_967_295.0]), (53, vec![343.0, 5.0, 4.0, 3.0, 1.5, 0.0, 0.0]), (19, vec![0.5, 100.0]), (62, vec![0.0, 1.5, 0.0, 60.0]), (u32::MAX, vec![])] {
            STATE.with_borrow_mut(|s| { s.args = args; s.out = vec![1.0]; });
            assert_eq!(if single { run::<f32>(id) } else { run::<f64>(id) }, 100);
            STATE.with_borrow(|s| assert_eq!(s.out.len(), 0));
        }
    } }
}
#[cfg(test)]
mod recording_calls {
    use super::*;
    fn sine(n: u32) -> Vec<f64> {
        (0..n)
            .map(|i| (core::f64::consts::TAU * 1000.0 * f64::from(i) / 48000.0).sin())
            .collect()
    }
    fn run_call<T: Float>(id: u32, args: &[f64]) -> Result<Vec<f64>, Fault> {
        let mut out = Vec::new();
        call::<T>(id, args, &mut out).map(|()| out)
    }
    #[test]
    fn names_follow_the_numbers() {
        assert_eq!(
            name_of(63).unwrap().to_str().unwrap(),
            "recording_band_levels"
        );
        assert_eq!(name_of(66).unwrap().to_str().unwrap(), "programme_loudness");
        assert!(name_of(85).is_none());
    }
    #[test]
    fn band_levels_match_the_core() {
        let x = sine(4800);
        let args = [vec![1.0, 0.0, 3.0, 48000.0, 1.0, 1.0, 1.0], x.clone()].concat();
        let mut out = [0.0];
        recording::recording_band_levels(
            1,
            0,
            3,
            &x,
            recording::Setup {
                sample_rate: 48000.0,
                calibration: 1.0,
                reference: 1.0,
            },
            &mut [[0.0; 6]; 3],
            &mut [[0.0; 2]; 3],
            &mut out,
        )
        .unwrap();
        assert_eq!(
            run_call::<f64>(63, &args).unwrap()[0].to_bits(),
            out[0].to_bits()
        );
    }
    #[test]
    fn total_level_and_series_have_the_right_shape() {
        let x = sine(4800);
        assert_eq!(
            run_call::<f64>(64, &[vec![0.0, 48000.0, 1.0, 1.0], x.clone()].concat())
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            run_call::<f32>(65, &[vec![1.0, 48000.0, 1.0, 1.0, 0.125], x].concat())
                .unwrap()
                .len(),
            4800
        );
    }
    #[test]
    fn programme_loudness_of_a_sine() {
        let x = sine(48000);
        let r = run_call::<f64>(66, &[vec![0.0, 48000.0, 48000.0], x].concat()).unwrap();
        assert!(r[0] < -3.0 && r[0] > -4.0);
    }
    #[test]
    fn invalid_input_names_the_input() {
        let x = sine(4800);
        for (id, args, field) in [
            (
                63,
                [vec![1.0, 0.0, 3.0, 48000.0, 0.0, 1.0, 1.0], x.clone()].concat(),
                "calibration",
            ),
            (
                64,
                [vec![0.0, 48000.0, 1.0, 0.0], x.clone()].concat(),
                "reference",
            ),
            (
                65,
                [vec![1.0, 48000.0, 1.0, 1.0, 0.0], x.clone()].concat(),
                "time_constant",
            ),
            (
                66,
                [vec![1.0, 2400.0, 0.0], vec![0.5; 4800]].concat(),
                "sample_rate",
            ),
        ] {
            let Err(Fault::Core(f)) = run_call::<f64>(id, &args) else {
                panic!("{id} must fail")
            };
            let d = f.detail();
            let bytes: Vec<u8> = d
                .field
                .iter()
                .map(|c| c.to_ne_bytes()[0])
                .take_while(|c| *c != 0)
                .collect();
            assert_eq!(bytes, field.as_bytes(), "{id}");
        }
        assert!(matches!(
            run_call::<f64>(66, &[1.0, 5.0, 48000.0, 1.0]),
            Err(Fault::BadCall(_))
        ));
    }
}

#[cfg(test)]
#[rustfmt::skip]
mod whole_task_tests {
    use super::*;
    fn run_call<T: Float>(args: &[f64]) -> i32 {
        STATE.with_borrow_mut(|s| { s.args = args.to_vec(); s.out = vec![99.0]; });
        run::<T>(84)
    }
    #[test]
    fn level_sum_and_distance_has_the_bits_of_the_core() {
        let r = whole_task::level_sum_and_distance(&[85.0_f64, 88.0, 80.0], 1.0, 10.0).unwrap();
        assert_eq!(run_call::<f64>(&[1.0, 10.0, 85.0, 88.0, 80.0]), 0);
        STATE.with_borrow(|s| {
            let bits: Vec<u64> = s.out.iter().map(|v| v.to_bits()).collect();
            assert_eq!(bits, [r.level_sum.to_bits(), r.attenuation.to_bits(), r.level.to_bits(), 1.0_f64.to_bits(), r.above_loudest.to_bits()]);
        });
        let g = whole_task::level_sum_and_distance(&[70.0_f64, 70.0], 2.0, 1.0).unwrap();
        assert_eq!(run_call::<f64>(&[2.0, 1.0, 70.0, 70.0]), 0);
        STATE.with_borrow(|s| { assert_eq!(s.out[2].to_bits(), g.level.to_bits()); assert_eq!(s.out[3].to_bits(), 0.0_f64.to_bits()); });
        assert_eq!(run_call::<f32>(&[1.0, 10.0, 85.0, 88.0, 80.0]), 0);
        assert_eq!(name_of(84).unwrap().to_str().unwrap(), "level_sum_and_distance");
    }
    #[test]
    fn level_sum_and_distance_names_the_argument() {
        for (args, field, code) in [(vec![1.0, 10.0], "levels", 257), (vec![0.0, 10.0, 80.0], "reference_distance", 769), (vec![1.0, f64::NAN, 80.0], "distance", 1025)] {
            assert_ne!(run_call::<f64>(&args), 0);
            STATE.with_borrow(|s| {
                let bytes: Vec<u8> = s.detail.field.iter().map(|c| c.to_ne_bytes()[0]).take_while(|c| *c != 0).collect();
                assert_eq!(bytes, field.as_bytes(), "{code}");
            });
        }
    }
}
