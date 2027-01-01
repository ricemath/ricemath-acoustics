//! Stateless C bindings for acoustics with caller-owned outputs and error details.
#![cfg_attr(not(feature = "std"), no_std)]

pub mod number_forms;
pub mod uncertain;
pub mod uncertain_calls;

use core::ffi::c_char;
use ricemath_acoustics::{
    Band, DecayRange, Error, Float, Weighting, air, bands, clarity, db, decay, levels,
    loudness::{self, Layout},
    partition,
    recording::{self, Setup},
    room, weighting, whole_task,
};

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
/// A core `Error::InvalidInput`.
pub const RM_ACOUSTICS_INVALID_INPUT: i32 = 1;
/// A core `Error::NoValue`.
pub const RM_ACOUSTICS_NO_VALUE: i32 = 2;
/// A required pointer is null.
pub const RM_ACOUSTICS_NULL_POINTER: i32 = 3;
/// A panic was caught.
pub const RM_ACOUSTICS_PANIC: i32 = 4;
/// An error variant unknown to this version.
pub const RM_ACOUSTICS_UNKNOWN_ERROR: i32 = 5;

/// `expected` contains a valid integer.
pub const RM_ACOUSTICS_DETAIL_EXPECTED: u32 = 1;
/// `found` contains a valid integer.
pub const RM_ACOUSTICS_DETAIL_FOUND: u32 = 2;
/// `index` contains a valid integer.
pub const RM_ACOUSTICS_DETAIL_INDEX: u32 = 4;
/// `expected_value` contains a valid number.
pub const RM_ACOUSTICS_DETAIL_EXPECTED_VALUE: u32 = 8;
/// `found_value` contains a valid number.
pub const RM_ACOUSTICS_DETAIL_FOUND_VALUE: u32 = 16;

/// A weighting code.
pub const RM_ACOUSTICS_WEIGHTING_A: i32 = 0;
/// C weighting code.
pub const RM_ACOUSTICS_WEIGHTING_C: i32 = 1;
/// Z weighting code.
pub const RM_ACOUSTICS_WEIGHTING_Z: i32 = 2;
/// Early decay range code.
pub const RM_ACOUSTICS_DECAY_RANGE_EARLY_DECAY: i32 = 0;
/// T20 decay range code.
pub const RM_ACOUSTICS_DECAY_RANGE_T20: i32 = 1;
/// T30 decay range code.
pub const RM_ACOUSTICS_DECAY_RANGE_T30: i32 = 2;

/// A fractional-octave band's frequencies in hertz, in C field order.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmAcousticsBand<T> {
    /// Lower band edge.
    pub lower: T,
    /// Exact centre frequency.
    pub centre: T,
    /// Upper band edge.
    pub upper: T,
}

/// The record of `level_sum_and_distance`, in C field order.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmAcousticsLevelAtDistance<T> {
    /// Level of all sources together at the reference distance, in dB.
    pub level_sum: T,
    /// Fall of the level from the reference distance to the distance, in dB.
    pub attenuation: T,
    /// Level of all sources together at the distance, in dB.
    pub level: T,
    /// Index of the largest level, from 0.
    pub loudest: usize,
    /// How much `level_sum` is above the largest single level, in dB.
    pub above_loudest: T,
}

impl<T> From<whole_task::LevelAtDistance<T>> for RmAcousticsLevelAtDistance<T> {
    fn from(r: whole_task::LevelAtDistance<T>) -> Self {
        Self {
            level_sum: r.level_sum,
            attenuation: r.attenuation,
            level: r.level,
            loudest: r.loudest,
            above_loudest: r.above_loudest,
        }
    }
}

impl<T> From<Band<T>> for RmAcousticsBand<T> {
    fn from(band: Band<T>) -> Self {
        Self {
            lower: band.lower,
            centre: band.centre,
            upper: band.upper,
        }
    }
}

fn weighting_of(code: i32) -> Result<Weighting, Error> {
    match code {
        RM_ACOUSTICS_WEIGHTING_A => Ok(Weighting::A),
        RM_ACOUSTICS_WEIGHTING_C => Ok(Weighting::C),
        RM_ACOUSTICS_WEIGHTING_Z => Ok(Weighting::Z),
        _ => Err(Error::InvalidInput {
            name: "weighting",
            reason: "the code is not 0, 1 or 2",
        }),
    }
}

fn decay_range_of(code: i32) -> Result<DecayRange, Error> {
    match code {
        RM_ACOUSTICS_DECAY_RANGE_EARLY_DECAY => Ok(DecayRange::EarlyDecay),
        RM_ACOUSTICS_DECAY_RANGE_T20 => Ok(DecayRange::T20),
        RM_ACOUSTICS_DECAY_RANGE_T30 => Ok(DecayRange::T30),
        _ => Err(Error::InvalidInput {
            name: "range",
            reason: "the code is not 0, 1 or 2",
        }),
    }
}

/// Caller-owned error information shared by both float precisions.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmAcousticsErrorDetail {
    /// The full error code, or zero on success.
    pub code: i32,
    /// Valid-number bits; currently always zero.
    pub set: u32,
    /// Expected integer, valid only with `RM_ACOUSTICS_DETAIL_EXPECTED`.
    pub expected: u64,
    /// Found integer, valid only with `RM_ACOUSTICS_DETAIL_FOUND`.
    pub found: u64,
    /// Element index, valid only with `RM_ACOUSTICS_DETAIL_INDEX`.
    pub index: u64,
    /// Expected number, valid only with `RM_ACOUSTICS_DETAIL_EXPECTED_VALUE`.
    pub expected_value: f64,
    /// Found number, valid only with `RM_ACOUSTICS_DETAIL_FOUND_VALUE`.
    pub found_value: f64,
    /// Core argument name, or the C parameter name for a null pointer; UTF-8, nul-terminated.
    pub field: [c_char; 32],
    /// Explanation in UTF-8, nul-terminated.
    pub reason: [c_char; 128],
}

/// Compact error used until the C boundary writes the caller's detail.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}

fn copy_text(destination: &mut [c_char], source: &str) {
    let capacity = destination.len().saturating_sub(1);
    let mut end = source.len().min(capacity);
    while !source.is_char_boundary(end) {
        end = end.saturating_sub(1);
    }
    for (out, byte) in destination.iter_mut().zip(source.bytes().take(end)) {
        *out = c_char::from_ne_bytes([byte]);
    }
}

impl Fault {
    /// Return zeroed numeric fields and bounded, nul-terminated UTF-8 text.
    #[must_use]
    pub fn detail(&self) -> RmAcousticsErrorDetail {
        let mut detail = RmAcousticsErrorDetail {
            code: self.code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        };
        copy_text(&mut detail.field, self.field);
        copy_text(&mut detail.reason, self.reason);
        detail
    }
}

/// Preserve the core field and reason while encoding the C parameter position.
#[must_use]
pub fn fault_of(e: &Error, params: &[&[&str]]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, params),
        field,
        reason,
    }
}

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

fn run(
    nulls: &[bool],
    params: &[&[&'static str]],
    f: impl FnOnce() -> Result<(), Error>,
) -> Result<(), Fault> {
    if let Some(position) = nulls.iter().position(|is_null| *is_null) {
        return Err(Fault {
            code: at(RM_ACOUSTICS_NULL_POINTER, Some(position)),
            field: params
                .get(position)
                .and_then(|names| names.first())
                .copied()
                .unwrap_or(""),
            reason: "the pointer is null",
        });
    }
    #[cfg(feature = "std")]
    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).map_err(|_| Fault {
        code: RM_ACOUSTICS_PANIC,
        field: "",
        reason: "the library had an internal error",
    })?;
    #[cfg(not(feature = "std"))]
    let result = f();
    result.map_err(|e| fault_of(&e, params))
}

fn finish(result: Result<(), Fault>, detail: *mut RmAcousticsErrorDetail) -> i32 {
    let fault = result.err().unwrap_or(Fault {
        code: 0,
        field: "",
        reason: "",
    });
    if !detail.is_null() {
        // SAFETY: The C caller guarantees aligned, writable, disjoint detail storage.
        unsafe { detail.write(fault.detail()) };
    }
    fault.code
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

unsafe fn put_centre<T: Float>(out: *mut T, fraction: u32, index: i32) -> Result<(), Error> {
    // SAFETY: The caller supplies an aligned writable output pointer.
    unsafe { put(out, bands::exact_centre_frequency::<T>(fraction, index)) }
}

unsafe fn slice_mut<'a, T>(p: *mut T, n: usize) -> &'a mut [T] {
    if n == 0 {
        &mut []
    } else {
        // SAFETY: The caller guarantees n initialized elements and exclusive access for the lifetime.
        unsafe { core::slice::from_raw_parts_mut(p, n) }
    }
}

// Fixed triples are checked before constructing a slice or reading caller storage.
unsafe fn triple<T: Copy>(p: *const T, n: usize, name: &'static str) -> Result<[T; 3], Error> {
    if n != 3 {
        return Err(Error::InvalidInput {
            name,
            reason: "the array must contain exactly three elements",
        });
    }
    // SAFETY: The boundary checked nulls and the caller provides three live elements.
    let values = unsafe { slice(p, n) };
    values.try_into().map_err(|_| Error::InvalidInput {
        name,
        reason: "the array must contain exactly three elements",
    })
}

/// Mono layout code.
pub const RM_ACOUSTICS_LAYOUT_MONO: i32 = 0;
/// Stereo layout code.
pub const RM_ACOUSTICS_LAYOUT_STEREO: i32 = 1;
/// 5.1 surround layout code (L, R, C, LFE, Ls, Rs).
pub const RM_ACOUSTICS_LAYOUT_SURROUND51: i32 = 2;

fn layout_of(code: i32) -> Result<Layout, Error> {
    match code {
        RM_ACOUSTICS_LAYOUT_MONO => Ok(Layout::Mono),
        RM_ACOUSTICS_LAYOUT_STEREO => Ok(Layout::Stereo),
        RM_ACOUSTICS_LAYOUT_SURROUND51 => Ok(Layout::Surround51),
        _ => Err(Error::InvalidInput {
            name: "layout",
            reason: "the code is not 0, 1 or 2",
        }),
    }
}

/// Call `f` with planar channels: channel `c` is `samples[c * frames..(c + 1) * frames]`.
fn with_planar<T: Copy, R>(
    samples: &[T],
    frames: usize,
    channels: usize,
    f: impl FnOnce(&[&[T]]) -> Result<R, Error>,
) -> Result<R, Error> {
    let bad = |reason| Error::InvalidInput {
        name: "samples",
        reason,
    };
    if channels == 0 || channels > 6 {
        return Err(Error::InvalidInput {
            name: "channel_count",
            reason: "the count must be 1 to 6",
        });
    }
    if frames.checked_mul(channels) != Some(samples.len()) {
        return Err(bad("the length must be frames times channels"));
    }
    let mut list: [&[T]; 6] = [&[]; 6];
    for (c, slot) in list.iter_mut().take(channels).enumerate() {
        *slot = samples
            .get(c * frames..(c + 1) * frames)
            .ok_or(bad("short"))?;
    }
    f(list.get(..channels).ok_or(bad("short"))?)
}

unsafe fn put_k_weighting<T: Float>(
    sample_rate: T,
    out: *mut T,
    out_len: usize,
) -> Result<(), Error> {
    let design = loudness::k_weighting_design(sample_rate)?;
    if out_len < 12 {
        return Err(Error::InvalidInput {
            name: "out_len",
            reason: "twelve slots are needed",
        });
    }
    // SAFETY: The caller guarantees out_len writable slots.
    let out = unsafe { slice_mut(out, out_len) };
    for (slot, v) in out.iter_mut().zip(design.iter().flatten()) {
        *slot = *v;
    }
    Ok(())
}

#[rustfmt::skip]
macro_rules! abi {
    (val, $t:ty) => { $t };
    (len, $t:ty) => { usize };
    (arr, $t:ty) => { *const $t };
    (uint_arr, $t:ty) => { *const u32 };
    (out, $t:ty) => { *mut $t };
    (uint, $t:ty) => { u32 };
    (int, $t:ty) => { i32 };
    (code, $t:ty) => { i32 };
    (buf, $t:ty) => { *mut $t };
    (out_int, $t:ty) => { *mut i32 };
    (out_len, $t:ty) => { *mut usize };
    (out_band, $t:ty) => { *mut RmAcousticsBand<$t> };
    (out_level_at_distance, $t:ty) => { *mut RmAcousticsLevelAtDistance<$t> };
}
#[rustfmt::skip]
macro_rules! null {
    ($a:ident, val) => { false };
    ($a:ident, len) => { false };
    ($a:ident, arr) => { $a.is_null() };
    ($a:ident, uint_arr) => { $a.is_null() };
    ($a:ident, out) => { $a.is_null() };
    ($a:ident, uint) => { false };
    ($a:ident, int) => { false };
    ($a:ident, code) => { false };
    ($a:ident, buf) => { $a.is_null() };
    ($a:ident, out_int) => { $a.is_null() };
    ($a:ident, out_len) => { $a.is_null() };
    ($a:ident, out_band) => { $a.is_null() };
    ($a:ident, out_level_at_distance) => { $a.is_null() };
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
        /// Arrays must remain valid during the call; buffers and outputs must be writable.
        /// Buffers and output storage must not overlap another array.
        /// `detail` is null, or aligned and valid for a write of one struct, and it
        /// does not overlap another argument. The library does not check overlap.
        /// A thread or task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($a: abi!($kind, f64),)* detail: *mut RmAcousticsErrorDetail) -> i32 {
            finish(run(&[ $(null!($a, $kind)),* ], &[ $(names!($a, $kind)),* ], || {
                // SAFETY: Nulls were checked and the caller guarantees valid storage.
                unsafe { $body }
            }), detail)
        }
        #[doc = $doc]
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their parameter lengths.
        /// Arrays must remain valid during the call; buffers and outputs must be writable.
        /// Buffers and output storage must not overlap another array.
        /// `detail` is null, or aligned and valid for a write of one struct, and it
        /// does not overlap another argument. The library does not check overlap.
        /// A thread or task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name_f32($($a: abi!($kind, f32),)* detail: *mut RmAcousticsErrorDetail) -> i32 {
            finish(run(&[ $(null!($a, $kind)),* ], &[ $(names!($a, $kind)),* ], || {
                // SAFETY: Nulls were checked and the caller guarantees valid storage.
                unsafe { $body }
            }), detail)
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

export!("Exact band centre in Hz.", rm_acoustics_exact_centre_frequency, rm_acoustics_exact_centre_frequency_f32, (fraction: uint, index: int, out: out), put_centre(out, fraction, index));
export!("Band edges and centre in Hz.", rm_acoustics_band_edges, rm_acoustics_band_edges_f32, (fraction: uint, index: int, out: out_band), put(out, bands::band_edges(fraction, index)));
export!("Band index at frequency in Hz.", rm_acoustics_band_index, rm_acoustics_band_index_f32, (fraction: uint, frequency: val, out: out_int), put(out, bands::band_index(fraction, frequency)));
export!("A frequency weighting in dB.", rm_acoustics_a_weighting, rm_acoustics_a_weighting_f32, (frequency: val, out: out), put(out, weighting::a_weighting(frequency)));
export!("C frequency weighting in dB.", rm_acoustics_c_weighting, rm_acoustics_c_weighting_f32, (frequency: val, out: out), put(out, weighting::c_weighting(frequency)));
export!("Selected frequency weighting in dB.", rm_acoustics_frequency_weighting, rm_acoustics_frequency_weighting_f32, (weighting: code, frequency: val, out: out), put(out, weighting::frequency_weighting(weighting_of(weighting)?, frequency)));
export!("Equivalent pressure level in dB.", rm_acoustics_equivalent_level, rm_acoustics_equivalent_level_f32, (pressures: arr, pressures_len: len, reference: val, out: out), put(out, levels::equivalent_level(slice(pressures, pressures_len), reference)));
export!("Exposure level in dB at sample rate in Hz.", rm_acoustics_exposure_level, rm_acoustics_exposure_level_f32, (pressures: arr, pressures_len: len, sample_rate: val, reference: val, out: out), put(out, levels::exposure_level(slice(pressures, pressures_len), sample_rate, reference)));
export!("Exposure level in dB from Leq and duration in seconds.", rm_acoustics_exposure_level_from_leq, rm_acoustics_exposure_level_from_leq_f32, (leq: val, duration: val, out: out), put(out, levels::exposure_level_from_leq(leq, duration)));
export!("Exceedance level in dB; valid inputs sort levels largest first.", rm_acoustics_exceedance_level, rm_acoustics_exceedance_level_f32, (levels: buf, levels_len: len, percent: val, out: out), put(out, levels::exceedance_level(slice_mut(levels, levels_len), percent)));
export!("Absorption area in square metres.", rm_acoustics_absorption_area, rm_acoustics_absorption_area_f32, (areas: arr, areas_len: len, coefficients: arr, coefficients_len: len, out: out), put(out, room::absorption_area(slice(areas, areas_len), slice(coefficients, coefficients_len))));
export!("Area-weighted absorption coefficient, dimensionless.", rm_acoustics_mean_absorption_coefficient, rm_acoustics_mean_absorption_coefficient_f32, (areas: arr, areas_len: len, coefficients: arr, coefficients_len: len, out: out), put(out, room::mean_absorption_coefficient(slice(areas, areas_len), slice(coefficients, coefficients_len))));
export!("Sabine reverberation time in seconds for SI inputs.", rm_acoustics_sabine_reverberation_time, rm_acoustics_sabine_reverberation_time_f32, (volume: val, absorption_area: val, speed: val, attenuation: val, out: out), put(out, room::sabine_reverberation_time(volume, absorption_area, speed, attenuation)));
export!("Eyring reverberation time in seconds for SI inputs.", rm_acoustics_eyring_reverberation_time, rm_acoustics_eyring_reverberation_time_f32, (volume: val, surface_area: val, mean_coefficient: val, speed: val, attenuation: val, out: out), put(out, room::eyring_reverberation_time(volume, surface_area, mean_coefficient, speed, attenuation)));
export!("Millington reverberation time in seconds for SI inputs.", rm_acoustics_millington_reverberation_time, rm_acoustics_millington_reverberation_time_f32, (volume: val, areas: arr, areas_len: len, coefficients: arr, coefficients_len: len, speed: val, attenuation: val, out: out), put(out, room::millington_reverberation_time(volume, slice(areas, areas_len), slice(coefficients, coefficients_len), speed, attenuation)));
export!("Decay curve in dB; writes `impulse_len` slots and preserves later slots.", rm_acoustics_schroeder_decay, rm_acoustics_schroeder_decay_f32, (impulse: arr, impulse_len: len, out: buf, out_len: len), decay::schroeder_decay(slice(impulse, impulse_len), slice_mut(out, out_len)));
export!("Standard decay time in seconds; overwrites scratch.", rm_acoustics_decay_time, rm_acoustics_decay_time_f32, (impulse: arr, impulse_len: len, sample_rate: val, range: code, scratch: buf, scratch_len: len, out: out), put(out, decay::decay_time(slice(impulse, impulse_len), sample_rate, decay_range_of(range)?, slice_mut(scratch, scratch_len))));
export!("Custom decay time in seconds; overwrites scratch.", rm_acoustics_decay_time_between, rm_acoustics_decay_time_between_f32, (impulse: arr, impulse_len: len, sample_rate: val, start_db: val, end_db: val, scratch: buf, scratch_len: len, out: out), put(out, decay::decay_time_between(slice(impulse, impulse_len), sample_rate, start_db, end_db, slice_mut(scratch, scratch_len))));
export!("Clarity in dB at sample rate in Hz and early time in seconds.", rm_acoustics_clarity, rm_acoustics_clarity_f32, (impulse: arr, impulse_len: len, sample_rate: val, early_time: val, out: out), put(out, clarity(slice(impulse, impulse_len), sample_rate, early_time)));
export!("Early energy fraction at sample rate in Hz and early time in seconds.", rm_acoustics_definition, rm_acoustics_definition_f32, (impulse: arr, impulse_len: len, sample_rate: val, early_time: val, out: out), put(out, clarity::definition(slice(impulse, impulse_len), sample_rate, early_time)));
export!("Energy-weighted centre time in seconds at sample rate in Hz.", rm_acoustics_centre_time, rm_acoustics_centre_time_f32, (impulse: arr, impulse_len: len, sample_rate: val, out: out), put(out, clarity::centre_time(slice(impulse, impulse_len), sample_rate)));

export!("Humid-air molar mass in kg/mol.", rm_acoustics_molar_mass_humid_air, rm_acoustics_molar_mass_humid_air_f32, (vapour_fraction: val, out: out), put(out, air::molar_mass_humid_air(vapour_fraction)));
export!("Humid-air heat capacity ratio.", rm_acoustics_heat_capacity_ratio_humid_air, rm_acoustics_heat_capacity_ratio_humid_air_f32, (vapour_fraction: val, out: out), put(out, air::heat_capacity_ratio_humid_air(vapour_fraction)));
export!("Humid-air speed in m/s at temperature in K.", rm_acoustics_speed_of_sound_humid_air, rm_acoustics_speed_of_sound_humid_air_f32, (temperature: val, vapour_fraction: val, out: out), put(out, air::speed_of_sound_humid_air(temperature, vapour_fraction)));
export!("Humid-air density in kg/m^3 at temperature in K and pressure in Pa.", rm_acoustics_humid_air_density, rm_acoustics_humid_air_density_f32, (temperature: val, pressure: val, vapour_fraction: val, out: out), put(out, air::humid_air_density(temperature, pressure, vapour_fraction)));
export!("Butterworth band-pass SOS; `sos_len` counts six-coefficient sections, out receives the written section count.", rm_acoustics_band_filter, rm_acoustics_band_filter_f32, (fraction: uint, index: int, order: uint, sample_rate: val, sos: buf, sos_len: len, out: out_len), put(out, bands::band_filter(fraction, index, order, sample_rate, slice_mut(sos.cast::<[_; 6]>(), sos_len))));
export!("Exponential mean squares; writes `pressures_len` slots, preserves later slots; time constant in seconds.", rm_acoustics_exponential_mean_squares, rm_acoustics_exponential_mean_squares_f32, (pressures: arr, pressures_len: len, sample_rate: val, time_constant: val, out: buf, out_len: len), levels::exponential_mean_squares(slice(pressures, pressures_len), sample_rate, time_constant, slice_mut(out, out_len)));
export!("Maximum time-weighted level in dB; sample rate in Hz and time constant in seconds.", rm_acoustics_max_time_weighted_level, rm_acoustics_max_time_weighted_level_f32, (pressures: arr, pressures_len: len, sample_rate: val, time_constant: val, reference: val, out: out), put(out, levels::max_time_weighted_level(slice(pressures, pressures_len), sample_rate, time_constant, reference)));
export!("Peak pressure level in dB.", rm_acoustics_peak_level, rm_acoustics_peak_level_f32, (pressures: arr, pressures_len: len, reference: val, out: out), put(out, levels::peak_level(slice(pressures, pressures_len), reference)));
export!("Daily exposure in dB; durations share one time unit.", rm_acoustics_daily_exposure_level, rm_acoustics_daily_exposure_level_f32, (levels: arr, levels_len: len, durations: arr, durations_len: len, reference_duration: val, out: out), put(out, levels::daily_exposure_level(slice(levels, levels_len), slice(durations, durations_len), reference_duration)));
export!("Noise dose in percent; durations share one time unit.", rm_acoustics_noise_dose, rm_acoustics_noise_dose_f32, (levels: arr, levels_len: len, durations: arr, durations_len: len, criterion_level: val, criterion_duration: val, exchange_rate: val, threshold: val, out: out), put(out, levels::noise_dose(slice(levels, levels_len), slice(durations, durations_len), criterion_level, criterion_duration, exchange_rate, threshold)));
export!("Allowed duration.", rm_acoustics_allowed_duration, rm_acoustics_allowed_duration_f32, (level: val, criterion_level: val, criterion_duration: val, exchange_rate: val, out: out), put(out, levels::allowed_duration(level, criterion_level, criterion_duration, exchange_rate)));
export!("Dose to twa.", rm_acoustics_dose_to_twa, rm_acoustics_dose_to_twa_f32, (dose: val, criterion_level: val, exchange_rate: val, out: out), put(out, levels::dose_to_twa(dose, criterion_level, exchange_rate)));

export!("Sabine absorption area in square metres.", rm_acoustics_sabine_absorption_area, rm_acoustics_sabine_absorption_area_f32, (volume: val, reverberation_time: val, speed: val, attenuation: val, out: out), put(out, room::sabine_absorption_area(volume, reverberation_time, speed, attenuation)));
export!("Eyring mean absorption coefficient, dimensionless.", rm_acoustics_eyring_mean_coefficient, rm_acoustics_eyring_mean_coefficient_f32, (volume: val, surface_area: val, reverberation_time: val, speed: val, attenuation: val, out: out), put(out, room::eyring_mean_coefficient(volume, surface_area, reverberation_time, speed, attenuation)));
export!("Room constant in square metres.", rm_acoustics_room_constant, rm_acoustics_room_constant_f32, (absorption_area: val, mean_coefficient: val, out: out), put(out, room::room_constant(absorption_area, mean_coefficient)));
export!("Critical distance in metres.", rm_acoustics_critical_distance, rm_acoustics_critical_distance_f32, (directivity: val, room_constant: val, out: out), put(out, room::critical_distance(directivity, room_constant)));
export!("Direct and reverberant sound level in dB.", rm_acoustics_direct_reverberant_level, rm_acoustics_direct_reverberant_level_f32, (power_level: val, directivity: val, distance: val, room_constant: val, out: out), put(out, room::direct_reverberant_level(power_level, directivity, distance, room_constant)));
export!("Schroeder frequency in Hz.", rm_acoustics_schroeder_frequency, rm_acoustics_schroeder_frequency_f32, (reverberation_time: val, volume: val, speed: val, out: out), put(out, room::schroeder_frequency(reverberation_time, volume, speed)));
export!("Rectangular mode frequency in Hz; lengths in metres and orders each require exactly three elements.", rm_acoustics_rectangular_mode_frequency, rm_acoustics_rectangular_mode_frequency_f32, (lengths: arr, lengths_len: len, orders: uint_arr, orders_len: len, speed: val, out: out), put(out, room::rectangular_mode_frequency(triple(lengths, lengths_len, "lengths")?, triple(orders, orders_len, "orders")?, speed)));
export!("Cumulative room mode count, dimensionless.", rm_acoustics_mode_count, rm_acoustics_mode_count_f32, (volume: val, area: val, edge_length: val, frequency: val, speed: val, out: out), put(out, room::mode_count(volume, area, edge_length, frequency, speed)));
export!("Modal density; SI units.", rm_acoustics_modal_density, rm_acoustics_modal_density_f32, (volume: val, area: val, edge_length: val, frequency: val, speed: val, out: out), put(out, room::modal_density(volume, area, edge_length, frequency, speed)));
export!("Mean free path; SI units.", rm_acoustics_mean_free_path, rm_acoustics_mean_free_path_f32, (volume: val, area: val, out: out), put(out, room::mean_free_path(volume, area)));
export!("Fitzroy time in seconds; areas and coefficients each require exactly three elements.", rm_acoustics_fitzroy_reverberation_time, rm_acoustics_fitzroy_reverberation_time_f32, (volume: val, areas: arr, areas_len: len, coefficients: arr, coefficients_len: len, speed: val, out: out), put(out, room::fitzroy_reverberation_time(volume, triple(areas, areas_len, "areas")?, triple(coefficients, coefficients_len, "coefficients")?, speed)));
export!("Weighting SOS; `sos_len` counts six-scalar rows; out receives the written row count.", rm_acoustics_weighting_filter, rm_acoustics_weighting_filter_f32, (weighting: code, sample_rate: val, sos: buf, sos_len: len, out: out_len), put(out, weighting::weighting_filter(weighting_of(weighting)?, sample_rate, slice_mut(sos.cast::<[_; 6]>(), sos_len))));
export!("SOS response in dB; `sos_len` counts six-scalar rows.", rm_acoustics_sos_response_db, rm_acoustics_sos_response_db_f32, (sos: arr, sos_len: len, frequency: val, sample_rate: val, out: out), put(out, weighting::sos_response_db(slice(sos.cast::<[_; 6]>(), sos_len), frequency, sample_rate)));
export!("SOS filter; `sos_len` and `state_len` count rows of six and two scalars; writes `input_len` output slots and updates state.", rm_acoustics_sos_filter, rm_acoustics_sos_filter_f32, (sos: arr, sos_len: len, state: buf, state_len: len, input: arr, input_len: len, out: buf, out_len: len), weighting::sos_filter(slice(sos.cast::<[_; 6]>(), sos_len), slice_mut(state.cast::<[_; 2]>(), state_len), slice(input, input_len), slice_mut(out, out_len)));
export!("Weighted band levels in dB; writes `band_levels_len` slots.", rm_acoustics_weighted_band_levels, rm_acoustics_weighted_band_levels_f32, (weighting: code, fraction: uint, first_index: int, band_levels: arr, band_levels_len: len, out: buf, out_len: len), weighting::weighted_band_levels(weighting_of(weighting)?, fraction, first_index, slice(band_levels, band_levels_len), slice_mut(out, out_len)));
export!("Weighted total level in dB.", rm_acoustics_weighted_total_level, rm_acoustics_weighted_total_level_f32, (weighting: code, fraction: uint, first_index: int, band_levels: arr, band_levels_len: len, out: out), put(out, weighting::weighted_total_level(weighting_of(weighting)?, fraction, first_index, slice(band_levels, band_levels_len))));
export!("Highest octave-fraction band index that the sample rate can give.", rm_acoustics_highest_band_index, rm_acoustics_highest_band_index_f32, (fraction: uint, sample_rate: val, out: out_int), put(out, recording::highest_band_index(fraction, sample_rate)));
export!("Calibration factor from samples to pascal, from the known RMS in pascal.", rm_acoustics_calibration_factor, rm_acoustics_calibration_factor_f32, (samples: arr, samples_len: len, known_rms: val, out: out), put(out, recording::calibration_factor(slice(samples, samples_len), known_rms)));
export!("Calibration factor uncertainty in dB, first order.", rm_acoustics_calibration_level_u, rm_acoustics_calibration_level_u_f32, (calibration: val, calibration_u: val, out: out), put(out, recording::calibration_level_u(calibration, calibration_u)));
export!("Band-bank filter design; `sos_len` counts six-scalar rows; out receives the written row count.", rm_acoustics_band_bank_design, rm_acoustics_band_bank_design_f32, (fraction: uint, first_index: int, order: uint, sample_rate: val, sos: buf, sos_len: len, out: out_len), put(out, recording::band_bank_design(fraction, first_index, order, sample_rate, slice_mut(sos.cast::<[_; 6]>(), sos_len))));
export!("Add the band energies of a part of a recording; `sos_len` and `state_len` count rows of six and two scalars; `energy_len` counts bands.", rm_acoustics_band_bank_accumulate, rm_acoustics_band_bank_accumulate_f32, (order: uint, sos: arr, sos_len: len, state: buf, state_len: len, samples: arr, samples_len: len, calibration: val, energy: buf, energy_len: len), recording::band_bank_accumulate(order, slice(sos.cast::<[_; 6]>(), sos_len), slice_mut(state.cast::<[_; 2]>(), state_len), slice(samples, samples_len), calibration, slice_mut(energy, energy_len)));
export!("Band levels in dB from summed energies; `count` is the sample count; writes the bands of `out_len`.", rm_acoustics_band_bank_levels, rm_acoustics_band_bank_levels_f32, (energy: arr, energy_len: len, count: len, reference: val, out: buf, out_len: len), recording::band_bank_levels(slice(energy, energy_len), count, reference, slice_mut(out, out_len)));
export!("Octave-band levels of a recording in dB; `sos_len` and `state_len` count rows; `out_len` counts bands.", rm_acoustics_recording_band_levels, rm_acoustics_recording_band_levels_f32, (fraction: uint, first_index: int, order: uint, samples: arr, samples_len: len, sample_rate: val, calibration: val, reference: val, sos: buf, sos_len: len, state: buf, state_len: len, out: buf, out_len: len), recording::recording_band_levels(fraction, first_index, order, slice(samples, samples_len), Setup { sample_rate, calibration, reference }, slice_mut(sos.cast::<[_; 6]>(), sos_len), slice_mut(state.cast::<[_; 2]>(), state_len), slice_mut(out, out_len)));
export!("Add the weighted energy of a part of a recording; rows as in the SOS filter.", rm_acoustics_weighted_energy_accumulate, rm_acoustics_weighted_energy_accumulate_f32, (sos: arr, sos_len: len, state: buf, state_len: len, samples: arr, samples_len: len, calibration: val, energy: out), recording::weighted_energy_accumulate(slice(sos.cast::<[_; 6]>(), sos_len), slice_mut(state.cast::<[_; 2]>(), state_len), slice(samples, samples_len), calibration, &mut *energy));
export!("Weighted total level of a recording in dB.", rm_acoustics_recording_total_level, rm_acoustics_recording_total_level_f32, (weighting: code, samples: arr, samples_len: len, sample_rate: val, calibration: val, reference: val, sos: buf, sos_len: len, state: buf, state_len: len, out: out), put(out, recording::recording_total_level(weighting_of(weighting)?, slice(samples, samples_len), Setup { sample_rate, calibration, reference }, slice_mut(sos.cast::<[_; 6]>(), sos_len), slice_mut(state.cast::<[_; 2]>(), state_len))));
export!("Time-weighted level series of a recording in dB; writes `out_len` slots.", rm_acoustics_recording_level_series, rm_acoustics_recording_level_series_f32, (weighting: code, samples: arr, samples_len: len, sample_rate: val, calibration: val, reference: val, time_constant: val, sos: buf, sos_len: len, state: buf, state_len: len, out: buf, out_len: len), recording::recording_level_series(weighting_of(weighting)?, slice(samples, samples_len), Setup { sample_rate, calibration, reference }, time_constant, slice_mut(sos.cast::<[_; 6]>(), sos_len), slice_mut(state.cast::<[_; 2]>(), state_len), slice_mut(out, out_len)));
export!("Channel weights of a layout; out receives the written count.", rm_acoustics_channel_weights, rm_acoustics_channel_weights_f32, (layout: code, weights: buf, weights_len: len, out: out_len), put(out, loudness::channel_weights(layout_of(layout)?, slice_mut(weights, weights_len))));
export!("K-weighting filter rows, twelve scalars: two rows of six; `out_len` must be at least twelve.", rm_acoustics_k_weighting_design, rm_acoustics_k_weighting_design_f32, (sample_rate: val, out: buf, out_len: len), put_k_weighting(sample_rate, out, out_len));
export!("Samples in one 100 ms segment.", rm_acoustics_segment_length, rm_acoustics_segment_length_f32, (sample_rate: val, out: out_len), put(out, loudness::segment_length(sample_rate)));
export!("Segment powers of planar channels (channel c at samples[c * frames..]); `state_len` counts channels of four scalars; `written` receives the segment count.", rm_acoustics_segment_powers, rm_acoustics_segment_powers_f32, (samples: arr, samples_len: len, frames: len, channel_count: len, weights: arr, weights_len: len, sample_rate: val, state: buf, state_len: len, out: buf, out_len: len, written: out_len), put(written, with_planar(slice(samples, samples_len), frames, channel_count, |channels| loudness::segment_powers(channels, slice(weights, weights_len), sample_rate, slice_mut(state.cast::<[[_; 2]; 2]>(), state_len), slice_mut(out, out_len)))));
export!("Loudness in LUFS from a weighted power.", rm_acoustics_loudness_from_power, rm_acoustics_loudness_from_power_f32, (power: val, out: out), put(out, loudness::loudness_from_power(power)));
export!("Loudness uncertainty in LU from a power and its uncertainty.", rm_acoustics_loudness_from_power_u, rm_acoustics_loudness_from_power_u_f32, (power: val, power_u: val, out: out), put(out, loudness::loudness_from_power_u(power, power_u)));
export!("Loudness of sliding windows of segments in LUFS; `written` receives the count.", rm_acoustics_windowed_loudness, rm_acoustics_windowed_loudness_f32, (segments: arr, segments_len: len, window: len, out: buf, out_len: len, written: out_len), put(written, loudness::windowed_loudness(slice(segments, segments_len), window, slice_mut(out, out_len))));
export!("Momentary loudness series in LUFS; `written` receives the count.", rm_acoustics_momentary_loudness_series, rm_acoustics_momentary_loudness_series_f32, (segments: arr, segments_len: len, out: buf, out_len: len, written: out_len), put(written, loudness::momentary_loudness_series(slice(segments, segments_len), slice_mut(out, out_len))));
export!("Short-term loudness series in LUFS; `written` receives the count.", rm_acoustics_short_term_loudness_series, rm_acoustics_short_term_loudness_series_f32, (segments: arr, segments_len: len, out: buf, out_len: len, written: out_len), put(written, loudness::short_term_loudness_series(slice(segments, segments_len), slice_mut(out, out_len))));
export!("Gated integrated loudness in LUFS.", rm_acoustics_integrated_loudness, rm_acoustics_integrated_loudness_f32, (segments: arr, segments_len: len, out: out), put(out, loudness::integrated_loudness(slice(segments, segments_len))));
export!("Programme loudness in LUFS of planar channels; `segments_len` slots of work memory.", rm_acoustics_programme_loudness, rm_acoustics_programme_loudness_f32, (layout: code, samples: arr, samples_len: len, frames: len, sample_rate: val, segments: buf, segments_len: len, out: out), put(out, with_planar(slice(samples, samples_len), frames, layout_of(layout)?.channels(), |channels| loudness::programme_loudness(channels, layout_of(layout)?, sample_rate, slice_mut(segments, segments_len)))));
export!("Level of several sources together at a distance, in one record, in dB.", rm_acoustics_level_sum_and_distance, rm_acoustics_level_sum_and_distance_f32, (levels: arr, levels_len: len, reference_distance: val, distance: val, out: out_level_at_distance), put(out, whole_task::level_sum_and_distance(slice(levels, levels_len), reference_distance, distance)));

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
        uncertain::RM_ACOUSTICS_BAD_STD_DEV => c"bad_std_dev".as_ptr(),
        uncertain::RM_ACOUSTICS_BAD_CORRELATION => c"bad_correlation".as_ptr(),
        uncertain::RM_ACOUSTICS_ALL_UNAVAILABLE => c"all_unavailable".as_ptr(),
        _ => c"unknown".as_ptr(),
    }
}

/// Return the core version as static nul-terminated text.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_acoustics_version() -> *const c_char {
    static VERSION: [u8; ricemath_acoustics::VERSION.len() + 1] = const {
        let mut buffer = [0; ricemath_acoustics::VERSION.len() + 1];
        let mut destination: &mut [u8] = &mut buffer;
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
            let code = unsafe { $ffi($($arg,)+ &raw mut out, ptr::null_mut()) };
            assert_eq!(code, RM_ACOUSTICS_OK);
            assert_eq!($core.map(<$t>::to_bits), Ok(out.to_bits()));
        }};
    }
    macro_rules! fails {
        ($t:ty, $ffi:ident, $code:expr, $($arg:expr),+) => {{
            let mut out: $t = -123.0;
            // SAFETY: Inputs are live arrays or null, which is checked before access.
            let code = unsafe { $ffi($($arg,)+ &raw mut out, ptr::null_mut()) };
            assert_eq!(code, $code);
            assert_eq!(out.to_bits(), { let sentinel: $t = -123.0; sentinel.to_bits() });
        }};
    }
    fn dirty() -> RmAcousticsErrorDetail {
        RmAcousticsErrorDetail {
            code: -1,
            set: u32::MAX,
            expected: 1,
            found: 2,
            index: 3,
            expected_value: 4.0,
            found_value: 5.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }

    fn text<const N: usize>(actual: &[c_char; N], expected: &str) {
        let mut bytes = actual.iter().map(|c| {
            let [byte] = c.to_ne_bytes();
            byte
        });
        for byte in expected.bytes() {
            assert_eq!(bytes.next(), Some(byte));
        }
        assert!(bytes.all(|b| b == 0));
    }

    fn check_detail(d: &RmAcousticsErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(
            (d.code, d.set, d.expected, d.found, d.index),
            (code, 0, 0, 0, 0)
        );
        assert_eq!(d.expected_value.to_bits(), 0.0_f64.to_bits());
        assert_eq!(d.found_value.to_bits(), 0.0_f64.to_bits());
        text(&d.field, field);
        text(&d.reason, reason);
    }

    macro_rules! detailed_failure {
        ($t:ty, $ffi:ident, $code:expr, $field:expr, $reason:expr, $($arg:expr),+) => {{
            let mut d = dirty();
            let mut out: $t = -123.0;
            // SAFETY: All non-null pointers refer to live, disjoint storage.
            let code = unsafe { $ffi($($arg,)+ &raw mut out, &raw mut d) };
            assert_eq!(code, $code);
            assert_eq!(out.to_bits(), { let marker: $t = -123.0; marker.to_bits() });
            check_detail(&d, $code, $field, $reason);
            fails!($t, $ffi, $code, $($arg),+);
        }};
    }

    macro_rules! boundary_call {
        ($function:ident, $($arg:expr),+ $(,)?) => {
            // SAFETY: Tests provide live disjoint storage or nulls rejected by the boundary.
            unsafe { $function($($arg),+) }
        };
    }
    #[rustfmt::skip]
    macro_rules! room_weighting_cases {
        ($module:ident, $t:ident, $density:ident, $path:ident, $fit:ident, $design:ident,
         $response:ident, $filter:ident, $bands:ident, $total:ident) => {
            mod $module {
                use super::*;
                #[test]
                fn outputs_and_streaming_match_core_bits() {
                    let areas: [$t; 3] = [30.0, 42.0, 70.0];
                    let coefficients: [$t; 3] = [0.2; 3];
                    same!($t, $density, room::modal_density(105.0, 142.0, 60.0, 500.0, 343.0), 105.0, 142.0, 60.0, 500.0, 343.0);
                    same!($t, $path, room::mean_free_path(105.0, 142.0), 105.0, 142.0);
                    same!($t, $fit, room::fitzroy_reverberation_time(105.0, areas, coefficients, 343.0), 105.0, areas.as_ptr(), 3, coefficients.as_ptr(), 3, 343.0);
                    for (code, weight) in [(0, Weighting::A), (1, Weighting::C), (2, Weighting::Z)] {
                        let mut expected = [[-123.0; 6]; 4];
                        let mut actual = expected;
                        let n = weighting::weighting_filter(weight, 48000.0, &mut expected).unwrap();
                        let mut written = usize::MAX;
                        let mut detail = dirty();
                        // SAFETY: Buffers and outputs are live, aligned and disjoint.
                        assert_eq!(unsafe { $design(code, 48000.0, actual.as_mut_ptr().cast(), 4, &raw mut written, &raw mut detail) }, 0);
                        assert_eq!(written, n);
                        assert_eq!(actual.map(|r| r.map($t::to_bits)), expected.map(|r| r.map($t::to_bits)));
                        check_detail(&detail, 0, "", "");
                        same!($t, $response, weighting::sos_response_db(expected.get(..n).unwrap(), 1000.0, 48000.0), actual.as_ptr().cast(), n, 1000.0, 48000.0);
                        let input: [$t; 3] = [1.0, 2.0, 3.0];
                        let mut state = [[0.0; 2]; 4];
                        let mut want_state = state;
                        let mut output = [-123.0; 4];
                        let mut want = output;
                        weighting::sos_filter(expected.get(..n).unwrap(), &mut want_state, &input, &mut want).unwrap();
                        for (start, end) in [(0, 1), (1, 3)] {
                            let block = input.get(start..end).unwrap();
                            let dest = output.get_mut(start..end).unwrap();
                            // SAFETY: All slices are live and disjoint; row counts match storage.
                            assert_eq!(unsafe { $filter(actual.as_ptr().cast(), n, state.as_mut_ptr().cast(), 4, block.as_ptr(), block.len(), dest.as_mut_ptr(), dest.len(), ptr::null_mut()) }, 0);
                        }
                        assert_eq!(state.map(|r| r.map($t::to_bits)), want_state.map(|r| r.map($t::to_bits)));
                        assert_eq!(output.map($t::to_bits), want.map($t::to_bits));
                        weighting::weighted_band_levels(weight, 3, 0, &input, &mut want).unwrap();
                        // SAFETY: Input and output storage are live and disjoint.
                        assert_eq!(unsafe { $bands(code, 3, 0, input.as_ptr(), 3, output.as_mut_ptr(), 4, ptr::null_mut()) }, 0);
                        assert_eq!(output.map($t::to_bits), want.map($t::to_bits));
                        same!($t, $total, weighting::weighted_total_level(weight, 3, 0, &input), code, 3, 0, input.as_ptr(), 3);
                    }
                }
                #[test]
                fn errors_and_null_outputs_preserve_storage() {
                    let areas: [$t; 3] = [30.0, 42.0, 70.0];
                    let coefficients: [$t; 3] = [0.2; 3];
                    let sos: [[$t; 6]; 1] = [[1.0, 0.0, 0.0, 1.0, 0.0, 0.0]];
                    let mut buffer: [$t; 24] = [-123.0; 24];
                    let mut state: [$t; 2] = [0.0; 2];
                    let mut written = usize::MAX;
                    let mut detail = dirty();
                    // SAFETY: Non-null pointers are live, disjoint and valid for their stated lengths.
                    let errors = [
                        (boundary_call!($density, -1.0, 142.0, 60.0, 500.0, 343.0, buffer.as_mut_ptr(), &raw mut detail), 257, "volume", detail),
                        (boundary_call!($path, 105.0, 0.0, buffer.as_mut_ptr(), &raw mut detail), 513, "area", detail),
                        (boundary_call!($fit, 105.0, areas.as_ptr(), 2, coefficients.as_ptr(), 3, 343.0, buffer.as_mut_ptr(), &raw mut detail), 513, "areas", detail),
                        (boundary_call!($design, 0, 48000.0, buffer.as_mut_ptr(), 2, &raw mut written, &raw mut detail), 769, "sos", detail),
                        (boundary_call!($response, sos.as_ptr().cast(), 1, 0.0, 48000.0, buffer.as_mut_ptr(), &raw mut detail), 769, "frequency", detail),
                        (boundary_call!($filter, sos.as_ptr().cast(), 1, state.as_mut_ptr(), 0, areas.as_ptr(), 3, buffer.as_mut_ptr(), 3, &raw mut detail), 769, "state", detail),
                        (boundary_call!($bands, 0, 0, 0, areas.as_ptr(), 3, buffer.as_mut_ptr(), 3, &raw mut detail), 513, "fraction", detail),
                        (boundary_call!($total, 0, 0, 0, areas.as_ptr(), 3, buffer.as_mut_ptr(), &raw mut detail), 513, "fraction", detail),
                    ];
                    for (code, expected, field, d) in errors {
                        assert_eq!(code, expected);
                        assert_eq!(d.code, expected);
                        text(&d.field, field);
                    }
                    assert_eq!(buffer.map($t::to_bits), [-123.0; 24].map($t::to_bits));
                    assert_eq!(state.map($t::to_bits), [0.0; 2].map($t::to_bits));
                    assert_eq!(written, usize::MAX);
                    // SAFETY: Null outputs are rejected before access; other storage is valid.
                    let nulls = [
                        (boundary_call!($density, 105.0, 142.0, 60.0, 500.0, 343.0, ptr::null_mut(), &raw mut detail), 1539),
                        (boundary_call!($path, 105.0, 142.0, ptr::null_mut(), &raw mut detail), 771),
                        (boundary_call!($fit, 105.0, areas.as_ptr(), 3, coefficients.as_ptr(), 3, 343.0, ptr::null_mut(), &raw mut detail), 1795),
                        (boundary_call!($design, 0, 48000.0, buffer.as_mut_ptr(), 4, ptr::null_mut(), &raw mut detail), 1283),
                        (boundary_call!($response, sos.as_ptr().cast(), 1, 1000.0, 48000.0, ptr::null_mut(), &raw mut detail), 1283),
                        (boundary_call!($filter, sos.as_ptr().cast(), 1, state.as_mut_ptr(), 1, areas.as_ptr(), 3, ptr::null_mut(), 3, &raw mut detail), 1795),
                        (boundary_call!($bands, 0, 3, 0, areas.as_ptr(), 3, ptr::null_mut(), 3, &raw mut detail), 1539),
                        (boundary_call!($total, 0, 3, 0, areas.as_ptr(), 3, ptr::null_mut(), &raw mut detail), 1539),
                    ];
                    for (code, expected) in nulls { assert_eq!(code, expected); }
                }
            }
        };
    }
    room_weighting_cases!(
        room_weighting_f64,
        f64,
        rm_acoustics_modal_density,
        rm_acoustics_mean_free_path,
        rm_acoustics_fitzroy_reverberation_time,
        rm_acoustics_weighting_filter,
        rm_acoustics_sos_response_db,
        rm_acoustics_sos_filter,
        rm_acoustics_weighted_band_levels,
        rm_acoustics_weighted_total_level
    );
    room_weighting_cases!(
        room_weighting_f32,
        f32,
        rm_acoustics_modal_density_f32,
        rm_acoustics_mean_free_path_f32,
        rm_acoustics_fitzroy_reverberation_time_f32,
        rm_acoustics_weighting_filter_f32,
        rm_acoustics_sos_response_db_f32,
        rm_acoustics_sos_filter_f32,
        rm_acoustics_weighted_band_levels_f32,
        rm_acoustics_weighted_total_level_f32
    );

    #[rustfmt::skip]
    macro_rules! remaining_cases {
        ($module:ident, $t:ident, $centre:ident, $edges:ident, $index:ident,
         $a:ident, $c:ident, $weight:ident, $leq:ident, $sel:ident, $from_leq:ident,
         $exceed:ident, $area:ident, $mean:ident, $sabine:ident, $eyring:ident,
         $millington:ident, $curve:ident, $time:ident, $between:ident,
         $clarity:ident, $definition:ident, $centre_time:ident) => {
            mod $module {
                use super::*;
                use ricemath_acoustics::{bands, weighting, levels, room, decay, clarity, DecayRange, Weighting};
                #[test]
                fn scalar_and_band_outputs_match_core() {
                    for (fraction, index) in [(3, 0), (24, 5)] {
                        same!($t, $centre, bands::exact_centre_frequency::<$t>(fraction, index), fraction, index);
                        let mut out = RmAcousticsBand { lower: 0.0, centre: 0.0, upper: 0.0 };
                        // SAFETY: out is live writable storage; detail is optional.
                        assert_eq!(unsafe { $edges(fraction, index, &raw mut out, ptr::null_mut()) }, 0);
                        let expected = bands::band_edges::<$t>(fraction, index).map(|b| [b.lower.to_bits(), b.centre.to_bits(), b.upper.to_bits()]);
                        assert_eq!(Ok([out.lower.to_bits(), out.centre.to_bits(), out.upper.to_bits()]), expected);
                    }
                    let mut index = -123;
                    // SAFETY: index is live writable storage.
                    assert_eq!(unsafe { $index(3, 1000.0, &raw mut index, ptr::null_mut()) }, 0);
                    assert_eq!(Ok(index), bands::band_index::<$t>(3, 1000.0));
                    for frequency in [10.0, 1000.0, 10_000.0] {
                        same!($t, $a, weighting::a_weighting(frequency), frequency);
                        same!($t, $c, weighting::c_weighting(frequency), frequency);
                        for (code, weight) in [(RM_ACOUSTICS_WEIGHTING_A, Weighting::A), (RM_ACOUSTICS_WEIGHTING_C, Weighting::C), (RM_ACOUSTICS_WEIGHTING_Z, Weighting::Z)] {
                            same!($t, $weight, weighting::frequency_weighting(weight, frequency), code, frequency);
                        }
                    }
                    let pressures: [$t; 8] = [1.0; 8];
                    same!($t, $leq, levels::equivalent_level(&pressures, 1.0), pressures.as_ptr(), 8, 1.0);
                    same!($t, $sel, levels::exposure_level(&pressures, 8.0, 1.0), pressures.as_ptr(), 8, 8.0, 1.0);
                    same!($t, $from_leq, levels::exposure_level_from_leq(60.0, 10.0), 60.0, 10.0);
                    let areas: [$t; 2] = [8.0, 4.0];
                    let coefficients: [$t; 2] = [0.5, 0.25];
                    same!($t, $area, room::absorption_area(&areas, &coefficients), areas.as_ptr(), 2, coefficients.as_ptr(), 2);
                    same!($t, $mean, room::mean_absorption_coefficient(&areas, &coefficients), areas.as_ptr(), 2, coefficients.as_ptr(), 2);
                    same!($t, $sabine, room::sabine_reverberation_time(100.0, 20.0, 343.0, 0.0), 100.0, 20.0, 343.0, 0.0);
                    same!($t, $eyring, room::eyring_reverberation_time(100.0, 100.0, 0.2, 343.0, 0.0), 100.0, 100.0, 0.2, 343.0, 0.0);
                    same!($t, $millington, room::millington_reverberation_time(100.0, &[100.0], &[0.2], 343.0, 0.0), 100.0, [100.0].as_ptr(), 1, [0.2].as_ptr(), 1, 343.0, 0.0);
                    let impulse: [$t; 2] = [1.0, 1.0];
                    same!($t, $clarity, clarity(&impulse, 1.0, 1.0), impulse.as_ptr(), 2, 1.0, 1.0);
                    same!($t, $definition, clarity::definition(&impulse, 1.0, 1.0), impulse.as_ptr(), 2, 1.0, 1.0);
                    same!($t, $centre_time, clarity::centre_time(&impulse, 1.0), impulse.as_ptr(), 2, 1.0);
                }
                #[test]
                fn mutable_buffers_match_core() {
                    let impulse: [$t; 3] = [4.0, 2.0, 1.0];
                    let mut expected = [-123.0; 4];
                    let mut actual = [-123.0; 4];
                    assert!(decay::schroeder_decay(&impulse, &mut expected).is_ok());
                    // SAFETY: Input and output arrays are live and disjoint.
                    assert_eq!(unsafe { $curve(impulse.as_ptr(), 3, actual.as_mut_ptr(), 4, ptr::null_mut()) }, 0);
                    assert_eq!(actual.map($t::to_bits), expected.map($t::to_bits));
                    for (code, range) in [(RM_ACOUSTICS_DECAY_RANGE_EARLY_DECAY, DecayRange::EarlyDecay), (RM_ACOUSTICS_DECAY_RANGE_T20, DecayRange::T20), (RM_ACOUSTICS_DECAY_RANGE_T30, DecayRange::T30)] {
                        let mut out: $t = -123.0;
                        let result = decay::decay_time(&impulse, 1.0, range, &mut expected);
                        // SAFETY: All pointers refer to live disjoint storage.
                        let code = unsafe { $time(impulse.as_ptr(), 3, 1.0, code, actual.as_mut_ptr(), 4, &raw mut out, ptr::null_mut()) };
                        match result {
                            Ok(value) => { assert_eq!(code, 0); assert_eq!(out.to_bits(), value.to_bits()); }
                            Err(error) => { assert_eq!(rm_acoustics_error_kind(code), error_code(&error, &[])); assert_eq!(code, 2); }
                        }
                        assert_eq!(actual.map($t::to_bits), expected.map($t::to_bits));
                    }
                    same!($t, $between, decay::decay_time_between(&impulse, 1.0, 0.0, -10.0, &mut expected), impulse.as_ptr(), 3, 1.0, 0.0, -10.0, actual.as_mut_ptr(), 4);
                    assert_eq!(actual.map($t::to_bits), expected.map($t::to_bits));
                    let mut levels: [$t; 3] = [20.0, 80.0, 40.0];
                    same!($t, $exceed, Ok::<$t, Error>(40.0), levels.as_mut_ptr(), 3, 50.0);
                    assert_eq!(levels.map($t::to_bits), [80.0, 40.0, 20.0].map($t::to_bits));
                }
                #[test]
                fn full_codes_and_error_details() {
                    let impulse: [$t; 3] = [4.0, 2.0, 1.0];
                    let mut scratch = [-123.0; 3];
                    let mut levels: [$t; 3] = [20.0, 80.0, 40.0];
                    detailed_failure!($t, $exceed, 769, "percent", "must be between 0 and 100", levels.as_mut_ptr(), 3, 101.0);
                    assert_eq!(levels.map($t::to_bits), [20.0, 80.0, 40.0].map($t::to_bits));
                    detailed_failure!($t, $weight, 257, "weighting", "the code is not 0, 1 or 2", 3, 1000.0);
                    detailed_failure!($t, $between, 1025, "start_db", "must be finite and at most 0", impulse.as_ptr(), 3, 1.0, 1.0, -10.0, scratch.as_mut_ptr(), 3);
                    detailed_failure!($t, $between, 1539, "scratch", "the pointer is null", impulse.as_ptr(), 3, 1.0, 0.0, -10.0, ptr::null_mut(), 3);
                    fails!($t, $time, 1025, impulse.as_ptr(), 3, 1.0, 7, scratch.as_mut_ptr(), 3);
                    let mut index = -123;
                    // SAFETY: Output is live and the inputs are values.
                    assert_eq!(unsafe { $index(0, 1000.0, &raw mut index, ptr::null_mut()) }, 257);
                    // SAFETY: Output is live and the inputs are values.
                    assert_eq!(unsafe { $index(3, 0.0, &raw mut index, ptr::null_mut()) }, 513);
                    assert_eq!(index, -123);
                    fails!($t, $area, 769, [8.0, 4.0].as_ptr(), 2, [0.5].as_ptr(), 1);
                    fails!($t, $between, 1537, impulse.as_ptr(), 3, 1.0, 0.0, -10.0, scratch.as_mut_ptr(), 2);
                    fails!($t, $clarity, 259, ptr::null(), 2, 1.0, 1.0);
                    // SAFETY: Null pointers are checked before any access or conversion.
                    assert_eq!(unsafe { $time(ptr::null(), 3, 1.0, 7, scratch.as_mut_ptr(), 3, ptr::null_mut(), ptr::null_mut()) }, 259);
                    // SAFETY: Output is disjoint and valid for its stated length.
                    assert_eq!(unsafe { $curve(impulse.as_ptr(), 3, scratch.as_mut_ptr(), 2, ptr::null_mut()) }, 769);
                    assert_eq!(scratch.map($t::to_bits), [-123.0; 3].map($t::to_bits));
                    // SAFETY: Null output is checked before access.
                    assert_eq!(unsafe { $curve(impulse.as_ptr(), 3, ptr::null_mut(), 3, ptr::null_mut()) }, 771);
                    let mut band = RmAcousticsBand { lower: 0.0, centre: 0.0, upper: 0.0 };
                    // SAFETY: band is writable and detail is optional.
                    assert_eq!(unsafe { $edges(1, 1100, &raw mut band, ptr::null_mut()) }, 2);
                    fails!($t, $mean, 2, [0.0].as_ptr(), 1, [0.5].as_ptr(), 1);
                    // SAFETY: Both arrays are live and disjoint.
                    assert_eq!(unsafe { $curve([0.0, 0.0].as_ptr(), 2, scratch.as_mut_ptr(), 3, ptr::null_mut()) }, 2);
                    fails!($t, $clarity, 2, [1.0, 1.0].as_ptr(), 2, 1.0, 10.0);
                }
                #[test]
                fn band_layout() {
                    use core::mem::{size_of, offset_of};
                    assert_eq!(size_of::<RmAcousticsBand<$t>>(), 3 * size_of::<$t>());
                    assert_eq!([offset_of!(RmAcousticsBand<$t>, lower), offset_of!(RmAcousticsBand<$t>, centre), offset_of!(RmAcousticsBand<$t>, upper)], [0, size_of::<$t>(), 2 * size_of::<$t>()]);
                }
            }
        };
    }
    remaining_cases!(
        remaining_f64,
        f64,
        rm_acoustics_exact_centre_frequency,
        rm_acoustics_band_edges,
        rm_acoustics_band_index,
        rm_acoustics_a_weighting,
        rm_acoustics_c_weighting,
        rm_acoustics_frequency_weighting,
        rm_acoustics_equivalent_level,
        rm_acoustics_exposure_level,
        rm_acoustics_exposure_level_from_leq,
        rm_acoustics_exceedance_level,
        rm_acoustics_absorption_area,
        rm_acoustics_mean_absorption_coefficient,
        rm_acoustics_sabine_reverberation_time,
        rm_acoustics_eyring_reverberation_time,
        rm_acoustics_millington_reverberation_time,
        rm_acoustics_schroeder_decay,
        rm_acoustics_decay_time,
        rm_acoustics_decay_time_between,
        rm_acoustics_clarity,
        rm_acoustics_definition,
        rm_acoustics_centre_time
    );
    remaining_cases!(
        remaining_f32,
        f32,
        rm_acoustics_exact_centre_frequency_f32,
        rm_acoustics_band_edges_f32,
        rm_acoustics_band_index_f32,
        rm_acoustics_a_weighting_f32,
        rm_acoustics_c_weighting_f32,
        rm_acoustics_frequency_weighting_f32,
        rm_acoustics_equivalent_level_f32,
        rm_acoustics_exposure_level_f32,
        rm_acoustics_exposure_level_from_leq_f32,
        rm_acoustics_exceedance_level_f32,
        rm_acoustics_absorption_area_f32,
        rm_acoustics_mean_absorption_coefficient_f32,
        rm_acoustics_sabine_reverberation_time_f32,
        rm_acoustics_eyring_reverberation_time_f32,
        rm_acoustics_millington_reverberation_time_f32,
        rm_acoustics_schroeder_decay_f32,
        rm_acoustics_decay_time_f32,
        rm_acoustics_decay_time_between_f32,
        rm_acoustics_clarity_f32,
        rm_acoustics_definition_f32,
        rm_acoustics_centre_time_f32
    );

    #[rustfmt::skip]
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
                        same!( $t, $from_amplitude, db::amplitude_ratio_from_db(level), level );
                    }
                    for levels in [&[90.0, 90.0, 93.0][..], &[42.5][..]] {
                        same!($t, $sum, db::db_sum(levels), levels.as_ptr(), levels.len());
                        same!( $t, $mean, db::db_mean(levels), levels.as_ptr(), levels.len() );
                    }
                    same!($t, $difference, db::db_difference(93.0, 90.0), 93.0, 90.0);
                    same!($t, $speed, air::speed_of_sound_air(293.15), 293.15);
                    same!( $t, $density, air::air_density(293.15, 101_325.0), 293.15, 101_325.0 );
                    same!( $t, $impedance, air::characteristic_impedance_air(293.15, 101_325.0), 293.15, 101_325.0 );
                    same!( $t, $wavelength, air::wavelength(340.0, 1000.0), 340.0, 1000.0 );
                    same!( $t, $normal, partition::mass_law_normal(10.0, 1000.0, 413.0), 10.0, 1000.0, 413.0 );
                    same!( $t, $diffuse, partition::mass_law_diffuse(10.0, 1000.0, 413.0, 1.4), 10.0, 1000.0, 413.0, 1.4 );
                    same!( $t, $critical, partition::critical_frequency(343.0, 0.01, 7e10, 2700.0, 0.33), 343.0, 0.01, 7e10, 2700.0, 0.33 );
                }
                #[test]
                fn error_details_and_success_reset() {
                    detailed_failure!($t, $power, 257, "ratio", "must be finite and at least 0", -1.0);
                    detailed_failure!($t, $density, 513, "pressure", "must be finite and greater than 0", 300.0, $t::NAN);
                    detailed_failure!($t, $diffuse, 1025, "limit_angle", "must be at most pi / 2", 1.0, 1.0, core::$t::consts::PI, 2.0);
                    detailed_failure!($t, $difference, 2, "", "the total level must be greater than the background level", 90.0, 90.0);
                    detailed_failure!($t, $sum, 259, "levels", "the pointer is null", ptr::null(), 2);
                    let levels: [$t; 2] = [1.0, 2.0];
                    let mut d = dirty();
                    // SAFETY: The null output is checked; detail is live and disjoint.
                    assert_eq!(unsafe { $sum(levels.as_ptr(), 2, ptr::null_mut(), &raw mut d) }, 771);
                    check_detail(&d, 771, "out", "the pointer is null");
                    let mut out: $t = -123.0;
                    // SAFETY: Both outputs are live and disjoint.
                    assert_eq!(unsafe { $power(1.0, &raw mut out, &raw mut d) }, 0);
                    assert_eq!(out.to_bits(), <$t>::to_bits(0.0));
                    check_detail(&d, 0, "", "");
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
                        assert_eq!(unsafe { $sum(ptr::null(), len, ptr::null_mut(), ptr::null_mut()) }, 259);
                    }
                    // SAFETY: The null output is rejected before reading the live input.
                    assert_eq!(unsafe { $sum(levels.as_ptr(), 2, ptr::null_mut(), ptr::null_mut()) }, 771);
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
            let actual = unsafe { CStr::from_ptr(rm_acoustics_error_kind_name(code)) };
            assert_eq!(actual, name);
        }
        // SAFETY: The version function returns a static nul-terminated string.
        let version = unsafe { CStr::from_ptr(rm_acoustics_version()) };
        assert_eq!(version.to_bytes(), ricemath_acoustics::VERSION.as_bytes());
    }

    #[test]
    fn detail_layout_and_bits() {
        use core::mem::{offset_of, size_of};
        assert_eq!(size_of::<RmAcousticsErrorDetail>(), 208);
        assert_eq!(
            [
                offset_of!(RmAcousticsErrorDetail, code),
                offset_of!(RmAcousticsErrorDetail, set),
                offset_of!(RmAcousticsErrorDetail, expected),
                offset_of!(RmAcousticsErrorDetail, found),
                offset_of!(RmAcousticsErrorDetail, index),
                offset_of!(RmAcousticsErrorDetail, expected_value),
                offset_of!(RmAcousticsErrorDetail, found_value),
                offset_of!(RmAcousticsErrorDetail, field),
                offset_of!(RmAcousticsErrorDetail, reason),
            ],
            [0, 4, 8, 16, 24, 32, 40, 48, 80]
        );
        assert_eq!(
            [
                RM_ACOUSTICS_DETAIL_EXPECTED,
                RM_ACOUSTICS_DETAIL_FOUND,
                RM_ACOUSTICS_DETAIL_INDEX,
                RM_ACOUSTICS_DETAIL_EXPECTED_VALUE,
                RM_ACOUSTICS_DETAIL_FOUND_VALUE
            ],
            [1, 2, 4, 8, 16]
        );
    }

    #[test]
    fn faults_keep_core_names_and_reasons() {
        for (error, code, field, reason) in [
            (
                Error::InvalidInput {
                    name: "levels",
                    reason: "invalid",
                },
                257,
                "levels",
                "invalid",
            ),
            (
                Error::NoValue {
                    reason: "no result",
                },
                2,
                "",
                "no result",
            ),
            (
                Error::InvalidInput {
                    name: "unknown",
                    reason: "invalid",
                },
                1,
                "unknown",
                "invalid",
            ),
        ] {
            check_detail(
                &fault_of(&error, &[&["levels"], &[], &["out"]]).detail(),
                code,
                field,
                reason,
            );
        }
    }

    #[test]
    fn text_truncates_at_utf8_boundaries() {
        for input in [
            "a".repeat(31),
            "a".repeat(32),
            "a".repeat(40),
            "a".repeat(30) + "é",
        ] {
            let mut field = [0; 32];
            copy_text(&mut field, &input);
            let expected = if input.ends_with('é') {
                "a".repeat(30)
            } else {
                "a".repeat(31)
            };
            text(&field, &expected);
        }
        for input in ["a".repeat(127), "a".repeat(128), "a".repeat(126) + "é"] {
            let mut reason = [0; 128];
            copy_text(&mut reason, &input);
            let expected = if input.ends_with('é') {
                "a".repeat(126)
            } else {
                "a".repeat(127)
            };
            text(&reason, &expected);
        }
    }

    #[cfg(feature = "std")]
    #[test]
    fn panic_is_a_stateless_code() {
        let mut d = dirty();
        let result = run(&[], &[], || std::panic::resume_unwind(Box::new(())));
        assert_eq!(finish(result, &raw mut d), 4);
        check_detail(&d, 4, "", "the library had an internal error");
        let result = run(&[true], &[&["levels"]], || {
            std::panic::resume_unwind(Box::new(()))
        });
        assert_eq!(finish(result, &raw mut d), 259);
        check_detail(&d, 259, "levels", "the pointer is null");
    }

    #[cfg(feature = "std")]
    #[test]
    fn concurrent_calls_own_their_details() {
        std::thread::scope(|scope| {
            let a = scope.spawn(|| {
                let mut d = dirty();
                let mut out = -123.0;
                assert_eq!(
                    // SAFETY: Outputs are live, disjoint, and owned by this thread.
                    unsafe { rm_acoustics_db_from_power_ratio(-1.0, &raw mut out, &raw mut d) },
                    257
                );
                d
            });
            let b = scope.spawn(|| {
                let mut d = dirty();
                let mut out = -123.0_f32;
                assert_eq!(
                    // SAFETY: Outputs are live, disjoint, and owned by this thread.
                    unsafe {
                        rm_acoustics_air_density_f32(300.0, f32::NAN, &raw mut out, &raw mut d)
                    },
                    513
                );
                d
            });
            let c = scope.spawn(|| {
                let mut d = dirty();
                let mut out = -123.0;
                assert_eq!(
                    // SAFETY: Outputs are live, disjoint, and owned by this thread.
                    unsafe { rm_acoustics_db_difference(90.0, 90.0, &raw mut out, &raw mut d) },
                    2
                );
                d
            });
            let d = scope.spawn(|| {
                let mut d = dirty();
                let mut out = -123.0_f32;
                assert_eq!(
                    // SAFETY: Null input is checked; outputs are live and disjoint.
                    unsafe { rm_acoustics_db_sum_f32(ptr::null(), 2, &raw mut out, &raw mut d) },
                    259
                );
                d
            });
            for (handle, code, field, reason) in [
                (a, 257, "ratio", "must be finite and at least 0"),
                (b, 513, "pressure", "must be finite and greater than 0"),
                (
                    c,
                    2,
                    "",
                    "the total level must be greater than the background level",
                ),
                (d, 259, "levels", "the pointer is null"),
            ] {
                assert!(
                    handle
                        .join()
                        .map(|detail| check_detail(&detail, code, field, reason))
                        .is_ok()
                );
            }
        });
    }

    // Given valid, invalid, and null outputs, both precisions preserve the C contract.
    macro_rules! new_scalar_case {
        ($t:ty, $ffi:ident, $core:expr, ($($good:expr),*), ($($bad:expr),*), $code:expr, $field:literal, $null_code:expr) => {{
            same!($t, $ffi, $core, $($good),*);
            let mut out: $t = -123.0;
            let mut detail = dirty();
            // SAFETY: All pointers refer to live, disjoint storage.
            assert_eq!(unsafe { $ffi($($bad,)* &raw mut out, &raw mut detail) }, $code);
            assert_eq!(detail.code, $code);
            text(&detail.field, $field);
            assert_eq!(out.to_bits(), { let marker: $t = -123.0; marker.to_bits() });
            // SAFETY: Null output is rejected before access.
            assert_eq!(unsafe { $ffi($($good,)* ptr::null_mut(), &raw mut detail) }, $null_code);
            assert_eq!(detail.code, $null_code);
            text(&detail.field, "out");
        }};
    }
    #[test]
    #[rustfmt::skip]
    fn molar_mass_humid_air_contract_f64() {
        new_scalar_case!(f64, rm_acoustics_molar_mass_humid_air, air::molar_mass_humid_air(0.0), (0.0), (-1.0), 257, "vapour_fraction", 515);
    }
    #[test]
    #[rustfmt::skip]
    fn heat_capacity_ratio_humid_air_contract_f64() {
        new_scalar_case!(f64, rm_acoustics_heat_capacity_ratio_humid_air, air::heat_capacity_ratio_humid_air(0.0), (0.0), (-1.0), 257, "vapour_fraction", 515);
    }
    #[test]
    #[rustfmt::skip]
    fn speed_of_sound_humid_air_contract_f64() {
        new_scalar_case!(f64, rm_acoustics_speed_of_sound_humid_air, air::speed_of_sound_humid_air(293.15, 0.0), (293.15, 0.0), (0.0, 0.0), 257, "temperature", 771);
    }
    #[test]
    #[rustfmt::skip]
    fn humid_air_density_contract_f64() {
        new_scalar_case!(f64, rm_acoustics_humid_air_density, air::humid_air_density(293.15, 101_325.0, 0.0), (293.15, 101_325.0, 0.0), (0.0, 101_325.0, 0.0), 257, "temperature", 1027);
    }
    #[test]
    #[rustfmt::skip]
    fn max_time_weighted_level_contract_f64() {
        let p = [1.0_f64; 8];
        new_scalar_case!(f64, rm_acoustics_max_time_weighted_level, levels::max_time_weighted_level(&p, 8.0, 1.0, 1.0), (p.as_ptr(), 8, 8.0, 1.0, 1.0), (p.as_ptr(), 8, 0.0, 1.0, 1.0), 769, "sample_rate", 1539);
    }
    #[test]
    #[rustfmt::skip]
    fn peak_level_contract_f64() {
        let p = [1.0_f64; 8];
        new_scalar_case!(f64, rm_acoustics_peak_level, levels::peak_level(&p, 1.0), (p.as_ptr(), 8, 1.0), (p.as_ptr(), 8, 0.0), 769, "reference", 1027);
    }
    #[test]
    #[rustfmt::skip]
    fn daily_exposure_level_contract_f64() {
        let l = [85.0_f64];
        let d = [8.0_f64];
        new_scalar_case!(f64, rm_acoustics_daily_exposure_level, levels::daily_exposure_level(&l, &d, 8.0), (l.as_ptr(), 1, d.as_ptr(), 1, 8.0), (l.as_ptr(), 1, d.as_ptr(), 1, 0.0), 1281, "reference_duration", 1539);
    }
    #[test]
    #[rustfmt::skip]
    fn noise_dose_contract_f64() {
        let l = [85.0_f64];
        let d = [8.0_f64];
        new_scalar_case!(f64, rm_acoustics_noise_dose, levels::noise_dose(&l, &d, 85.0, 8.0, 3.0, 80.0), (l.as_ptr(), 1, d.as_ptr(), 1, 85.0, 8.0, 3.0, 80.0), (l.as_ptr(), 1, d.as_ptr(), 1, 85.0, 0.0, 3.0, 80.0), 1537, "criterion_duration", 2307);
    }
    #[test]
    #[rustfmt::skip]
    fn molar_mass_humid_air_contract_f32() {
        new_scalar_case!(f32, rm_acoustics_molar_mass_humid_air_f32, air::molar_mass_humid_air(0.0), (0.0), (-1.0), 257, "vapour_fraction", 515);
    }
    #[test]
    #[rustfmt::skip]
    fn heat_capacity_ratio_humid_air_contract_f32() {
        new_scalar_case!(f32, rm_acoustics_heat_capacity_ratio_humid_air_f32, air::heat_capacity_ratio_humid_air(0.0), (0.0), (-1.0), 257, "vapour_fraction", 515);
    }
    #[test]
    #[rustfmt::skip]
    fn speed_of_sound_humid_air_contract_f32() {
        new_scalar_case!(f32, rm_acoustics_speed_of_sound_humid_air_f32, air::speed_of_sound_humid_air(293.15, 0.0), (293.15, 0.0), (0.0, 0.0), 257, "temperature", 771);
    }
    #[test]
    #[rustfmt::skip]
    fn humid_air_density_contract_f32() {
        new_scalar_case!(f32, rm_acoustics_humid_air_density_f32, air::humid_air_density(293.15, 101_325.0, 0.0), (293.15, 101_325.0, 0.0), (0.0, 101_325.0, 0.0), 257, "temperature", 1027);
    }
    #[test]
    #[rustfmt::skip]
    fn max_time_weighted_level_contract_f32() {
        let p = [1.0_f32; 8];
        new_scalar_case!(f32, rm_acoustics_max_time_weighted_level_f32, levels::max_time_weighted_level(&p, 8.0, 1.0, 1.0), (p.as_ptr(), 8, 8.0, 1.0, 1.0), (p.as_ptr(), 8, 0.0, 1.0, 1.0), 769, "sample_rate", 1539);
    }
    #[test]
    #[rustfmt::skip]
    fn peak_level_contract_f32() {
        let p = [1.0_f32; 8];
        new_scalar_case!(f32, rm_acoustics_peak_level_f32, levels::peak_level(&p, 1.0), (p.as_ptr(), 8, 1.0), (p.as_ptr(), 8, 0.0), 769, "reference", 1027);
    }
    #[test]
    #[rustfmt::skip]
    fn daily_exposure_level_contract_f32() {
        let l = [85.0_f32];
        let d = [8.0_f32];
        new_scalar_case!(f32, rm_acoustics_daily_exposure_level_f32, levels::daily_exposure_level(&l, &d, 8.0), (l.as_ptr(), 1, d.as_ptr(), 1, 8.0), (l.as_ptr(), 1, d.as_ptr(), 1, 0.0), 1281, "reference_duration", 1539);
    }
    #[test]
    #[rustfmt::skip]
    fn noise_dose_contract_f32() {
        let l = [85.0_f32];
        let d = [8.0_f32];
        new_scalar_case!(f32, rm_acoustics_noise_dose_f32, levels::noise_dose(&l, &d, 85.0, 8.0, 3.0, 80.0), (l.as_ptr(), 1, d.as_ptr(), 1, 85.0, 8.0, 3.0, 80.0), (l.as_ptr(), 1, d.as_ptr(), 1, 85.0, 0.0, 3.0, 80.0), 1537, "criterion_duration", 2307);
    }
    #[rustfmt::skip]
    macro_rules! new_buffer_contracts {
        ($test:ident, $t:ident, $filter:ident, $squares:ident) => {
            #[test]
            fn $test() {
                let p = [<$t>::from_f64(1.0); 8];
                let mut expected = [-123.0; 9];
                let mut out = [-123.0; 9];
                levels::exponential_mean_squares(&p, 8.0, 1.0, &mut expected).unwrap();
                // SAFETY: Live, disjoint arrays with their actual lengths.
                assert_eq!(unsafe { $squares(p.as_ptr(), 8, 8.0, 1.0, out.as_mut_ptr(), 9, ptr::null_mut()) }, 0);
                assert_eq!(out.map($t::to_bits), expected.map($t::to_bits));
                let mut d = dirty();
                out.fill(-123.0);
                // SAFETY: Live, disjoint arrays; invalid sample rate is checked.
                assert_eq!(unsafe { $squares(p.as_ptr(), 8, 0.0, 1.0, out.as_mut_ptr(), 9, &raw mut d) }, 769);
                text(&d.field, "sample_rate");
                assert_eq!(d.code, 769);
                assert_eq!(out.map($t::to_bits), [-123.0; 9].map($t::to_bits));
                // SAFETY: Null output is rejected before access.
                assert_eq!(unsafe { $squares(p.as_ptr(), 8, 8.0, 1.0, ptr::null_mut(), 9, &raw mut d) }, 1283);
                text(&d.field, "out");
                assert_eq!(d.code, 1283);
                // SAFETY: The live output has nine slots; the shorter declared length is valid.
                assert_eq!(unsafe { $squares(p.as_ptr(), 8, 8.0, 1.0, out.as_mut_ptr(), 7, &raw mut d) }, 1281);
                assert_eq!(d.code, 1281);
                text(&d.field, "out");
                assert_eq!(out.map($t::to_bits), [-123.0; 9].map($t::to_bits));
                // SAFETY: Both null pointers are rejected, including with zero declared lengths.
                assert_eq!(unsafe { $squares(ptr::null(), 0, 0.0, 1.0, ptr::null_mut(), 0, &raw mut d) }, 259);
                assert_eq!(d.code, 259);
                text(&d.field, "pressures");
                let mut expected = [[-123.0; 6]; 3];
                let mut sos = [[-123.0; 6]; 3];
                let n = bands::band_filter(3, 0, 2, 48_000.0, &mut expected).unwrap();
                let mut out = 99;
                // SAFETY: SOS storage holds three contiguous six-coefficient sections.
                assert_eq!(unsafe { $filter(3, 0, 2, 48_000.0, sos.as_mut_ptr().cast(), 3, &raw mut out, &raw mut d) }, 0);
                assert_eq!(out, n);
                assert_eq!(sos.map(|r| r.map($t::to_bits)), expected.map(|r| r.map($t::to_bits)));
                sos.fill([-123.0; 6]);
                out = 99;
                // SAFETY: Live disjoint storage; invalid fraction is checked first.
                assert_eq!(unsafe { $filter(0, 0, 2, 48_000.0, sos.as_mut_ptr().cast(), 3, &raw mut out, &raw mut d) }, 257);
                assert_eq!(d.code, 257);
                text(&d.field, "fraction");
                assert_eq!(out, 99);
                assert_eq!(sos.map(|r| r.map($t::to_bits)), [[-123.0; 6]; 3].map(|r| r.map($t::to_bits)));
                // SAFETY: Null count output is rejected before buffer access.
                assert_eq!(unsafe { $filter(3, 0, 2, 48_000.0, sos.as_mut_ptr().cast(), 3, ptr::null_mut(), &raw mut d) }, 1795);
                text(&d.field, "out");
                assert_eq!(d.code, 1795);
                // SAFETY: The buffer is live; its declared capacity cannot hold two sections.
                assert_eq!(unsafe { $filter(3, 0, 2, 48_000.0, sos.as_mut_ptr().cast(), 1, &raw mut out, &raw mut d) }, 1281);
                assert_eq!(d.code, 1281);
                text(&d.field, "sos");
                assert_eq!(out, 99);
                assert_eq!(sos.map(|r| r.map($t::to_bits)), [[-123.0; 6]; 3].map(|r| r.map($t::to_bits)));
                // SAFETY: Null SOS storage is rejected before invalid fraction and null count.
                assert_eq!(unsafe { $filter(0, 0, 2, 48_000.0, ptr::null_mut(), 0, ptr::null_mut(), &raw mut d) }, 1283);
                assert_eq!(d.code, 1283);
                text(&d.field, "sos");
            }
        };
    }
    new_buffer_contracts!(
        new_buffers_f64,
        f64,
        rm_acoustics_band_filter,
        rm_acoustics_exponential_mean_squares
    );
    new_buffer_contracts!(
        new_buffers_f32,
        f32,
        rm_acoustics_band_filter_f32,
        rm_acoustics_exponential_mean_squares_f32
    );
    #[test]
    #[rustfmt::skip]
    fn allowed_duration_contract_f64() {
        new_scalar_case!(f64, rm_acoustics_allowed_duration, levels::allowed_duration(85.0, 85.0, 8.0, 3.0), (85.0, 85.0, 8.0, 3.0), (85.0, 85.0, 0.0, 3.0), 769, "criterion_duration", 1283);
    }
    #[test]
    #[rustfmt::skip]
    fn dose_to_twa_contract_f64() {
        new_scalar_case!(f64, rm_acoustics_dose_to_twa, levels::dose_to_twa(100.0, 85.0, 3.0), (100.0, 85.0, 3.0), (100.0, 85.0, 0.0), 769, "exchange_rate", 1027);
    }
    #[test]
    #[rustfmt::skip]
    fn sabine_absorption_area_contract_f64() {
        new_scalar_case!(f64, rm_acoustics_sabine_absorption_area, room::sabine_absorption_area(300.0, 0.7, 343.0, 0.002), (300.0, 0.7, 343.0, 0.002), (0.0, 0.7, 343.0, 0.002), 257, "volume", 1283);
    }
    #[test]
    #[rustfmt::skip]
    fn eyring_mean_coefficient_contract_f64() {
        new_scalar_case!(f64, rm_acoustics_eyring_mean_coefficient, room::eyring_mean_coefficient(300.0, 420.0, 0.7, 343.0, 0.002), (300.0, 420.0, 0.7, 343.0, 0.002), (300.0, 0.0, 0.7, 343.0, 0.002), 513, "surface_area", 1539);
    }
    #[test]
    #[rustfmt::skip]
    fn room_constant_contract_f64() {
        new_scalar_case!(f64, rm_acoustics_room_constant, room::room_constant(40.0, 0.5), (40.0, 0.5), (40.0, 1.0), 513, "mean_coefficient", 771);
    }
    #[test]
    #[rustfmt::skip]
    fn critical_distance_contract_f64() {
        new_scalar_case!(f64, rm_acoustics_critical_distance, room::critical_distance(2.0, 80.0), (2.0, 80.0), (0.0, 80.0), 257, "directivity", 771);
    }
    #[test]
    #[rustfmt::skip]
    fn direct_reverberant_level_contract_f64() {
        new_scalar_case!(f64, rm_acoustics_direct_reverberant_level, room::direct_reverberant_level(90.0, 2.0, 1.0, 80.0), (90.0, 2.0, 1.0, 80.0), (90.0, 2.0, 0.0, 80.0), 769, "distance", 1283);
    }
    #[test]
    #[rustfmt::skip]
    fn schroeder_frequency_contract_f64() {
        new_scalar_case!(f64, rm_acoustics_schroeder_frequency, room::schroeder_frequency(4.0, 40.0, 343.0), (4.0, 40.0, 343.0), (4.0, 0.0, 343.0), 513, "volume", 1027);
    }
    #[test]
    #[rustfmt::skip]
    fn mode_count_contract_f64() {
        new_scalar_case!(f64, rm_acoustics_mode_count, room::mode_count(105.0, 142.0, 60.0, 500.0, 343.0), (105.0, 142.0, 60.0, 500.0, 343.0), (105.0, 142.0, 60.0, -1.0, 343.0), 1025, "frequency", 1539);
    }
    #[test]
    #[rustfmt::skip]
    fn rectangular_mode_frequency_contract_f64() {
        let lengths = [7.0_f64, 5.0, 3.0];
        let orders = [1, 0, 0];
        new_scalar_case!(f64, rm_acoustics_rectangular_mode_frequency, room::rectangular_mode_frequency(lengths, orders, 343.0), (lengths.as_ptr(), 3, orders.as_ptr(), 3, 343.0), (lengths.as_ptr(), 3, orders.as_ptr(), 3, 0.0), 1281, "speed", 1539);
    }
    #[test]
    #[rustfmt::skip]
    fn rectangular_mode_frequency_lengths_f64() {
        let lengths = [7.0_f64, 5.0, 3.0];
        let orders = [1, 0, 0];
        new_scalar_case!(f64, rm_acoustics_rectangular_mode_frequency, room::rectangular_mode_frequency(lengths, orders, 343.0), (lengths.as_ptr(), 3, orders.as_ptr(), 3, 343.0), (lengths.as_ptr(), 2, orders.as_ptr(), 3, 343.0), 257, "lengths", 1539);
        new_scalar_case!(f64, rm_acoustics_rectangular_mode_frequency, room::rectangular_mode_frequency(lengths, orders, 343.0), (lengths.as_ptr(), 3, orders.as_ptr(), 3, 343.0), (lengths.as_ptr(), 3, orders.as_ptr(), 4, 343.0), 769, "orders", 1539);
    }
    #[test]
    #[rustfmt::skip]
    fn allowed_duration_contract_f32() {
        new_scalar_case!(f32, rm_acoustics_allowed_duration_f32, levels::allowed_duration(85.0, 85.0, 8.0, 3.0), (85.0, 85.0, 8.0, 3.0), (85.0, 85.0, 0.0, 3.0), 769, "criterion_duration", 1283);
    }
    #[test]
    #[rustfmt::skip]
    fn dose_to_twa_contract_f32() {
        new_scalar_case!(f32, rm_acoustics_dose_to_twa_f32, levels::dose_to_twa(100.0, 85.0, 3.0), (100.0, 85.0, 3.0), (100.0, 85.0, 0.0), 769, "exchange_rate", 1027);
    }
    #[test]
    #[rustfmt::skip]
    fn sabine_absorption_area_contract_f32() {
        new_scalar_case!(f32, rm_acoustics_sabine_absorption_area_f32, room::sabine_absorption_area(300.0, 0.7, 343.0, 0.002), (300.0, 0.7, 343.0, 0.002), (0.0, 0.7, 343.0, 0.002), 257, "volume", 1283);
    }
    #[test]
    #[rustfmt::skip]
    fn eyring_mean_coefficient_contract_f32() {
        new_scalar_case!(f32, rm_acoustics_eyring_mean_coefficient_f32, room::eyring_mean_coefficient(300.0, 420.0, 0.7, 343.0, 0.002), (300.0, 420.0, 0.7, 343.0, 0.002), (300.0, 0.0, 0.7, 343.0, 0.002), 513, "surface_area", 1539);
    }
    #[test]
    #[rustfmt::skip]
    fn room_constant_contract_f32() {
        new_scalar_case!(f32, rm_acoustics_room_constant_f32, room::room_constant(40.0, 0.5), (40.0, 0.5), (40.0, 1.0), 513, "mean_coefficient", 771);
    }
    #[test]
    #[rustfmt::skip]
    fn critical_distance_contract_f32() {
        new_scalar_case!(f32, rm_acoustics_critical_distance_f32, room::critical_distance(2.0, 80.0), (2.0, 80.0), (0.0, 80.0), 257, "directivity", 771);
    }
    #[test]
    #[rustfmt::skip]
    fn direct_reverberant_level_contract_f32() {
        new_scalar_case!(f32, rm_acoustics_direct_reverberant_level_f32, room::direct_reverberant_level(90.0, 2.0, 1.0, 80.0), (90.0, 2.0, 1.0, 80.0), (90.0, 2.0, 0.0, 80.0), 769, "distance", 1283);
    }
    #[test]
    #[rustfmt::skip]
    fn schroeder_frequency_contract_f32() {
        new_scalar_case!(f32, rm_acoustics_schroeder_frequency_f32, room::schroeder_frequency(4.0, 40.0, 343.0), (4.0, 40.0, 343.0), (4.0, 0.0, 343.0), 513, "volume", 1027);
    }
    #[test]
    #[rustfmt::skip]
    fn mode_count_contract_f32() {
        new_scalar_case!(f32, rm_acoustics_mode_count_f32, room::mode_count(105.0, 142.0, 60.0, 500.0, 343.0), (105.0, 142.0, 60.0, 500.0, 343.0), (105.0, 142.0, 60.0, -1.0, 343.0), 1025, "frequency", 1539);
    }
    #[test]
    #[rustfmt::skip]
    fn rectangular_mode_frequency_contract_f32() {
        let lengths = [7.0_f32, 5.0, 3.0];
        let orders = [1, 0, 0];
        new_scalar_case!(f32, rm_acoustics_rectangular_mode_frequency_f32, room::rectangular_mode_frequency(lengths, orders, 343.0), (lengths.as_ptr(), 3, orders.as_ptr(), 3, 343.0), (lengths.as_ptr(), 3, orders.as_ptr(), 3, 0.0), 1281, "speed", 1539);
    }
    #[test]
    #[rustfmt::skip]
    fn rectangular_mode_frequency_lengths_f32() {
        let lengths = [7.0_f32, 5.0, 3.0];
        let orders = [1, 0, 0];
        new_scalar_case!(f32, rm_acoustics_rectangular_mode_frequency_f32, room::rectangular_mode_frequency(lengths, orders, 343.0), (lengths.as_ptr(), 3, orders.as_ptr(), 3, 343.0), (lengths.as_ptr(), 2, orders.as_ptr(), 3, 343.0), 257, "lengths", 1539);
        new_scalar_case!(f32, rm_acoustics_rectangular_mode_frequency_f32, room::rectangular_mode_frequency(lengths, orders, 343.0), (lengths.as_ptr(), 3, orders.as_ptr(), 3, 343.0), (lengths.as_ptr(), 3, orders.as_ptr(), 4, 343.0), 769, "orders", 1539);
    }
    // Given null arrays and invalid lengths, reject the first pointer before conversions.
    macro_rules! mode_null_inputs {
        ($test:ident, $t:ty, $ffi:ident) => {
            #[test]
            fn $test() {
                let lengths: [$t; 3] = [7.0, 5.0, 3.0];
                let orders = [1_u32, 0, 0];
                for (lengths_ptr, orders_ptr, code, field) in [
                    (ptr::null(), ptr::null(), 259, "lengths"),
                    (ptr::null(), orders.as_ptr(), 259, "lengths"),
                    (lengths.as_ptr(), ptr::null(), 771, "orders"),
                ] {
                    for len in [0, 2, 3, usize::MAX] {
                        let mut out: $t = -123.0;
                        let mut detail = dirty();
                        // SAFETY: Nulls are rejected before reading arrays or checking lengths.
                        let actual = unsafe {
                            $ffi(
                                lengths_ptr,
                                len,
                                orders_ptr,
                                len,
                                0.0,
                                &raw mut out,
                                &raw mut detail,
                            )
                        };
                        assert_eq!(actual, code);
                        check_detail(&detail, code, field, "the pointer is null");
                        let marker: $t = -123.0;
                        assert_eq!(out.to_bits(), marker.to_bits());
                    }
                }
            }
        };
    }
    mode_null_inputs!(
        rectangular_mode_null_inputs_f64,
        f64,
        rm_acoustics_rectangular_mode_frequency
    );
    mode_null_inputs!(
        rectangular_mode_null_inputs_f32,
        f32,
        rm_acoustics_rectangular_mode_frequency_f32
    );
}
