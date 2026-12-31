//! Acoustics for `f32` and `f64`: decibel arithmetic, fractional-octave bands, frequency
//! weighting, levels, room reverberation and room metrics, air and the mass law.
//!
//! Decibel arithmetic (levels from ratios and back, energy sum, mean and difference);
//! fractional-octave bands with the base-10 octave ratio (exact mid-band frequencies, band
//! edges, the band of a frequency); the A, C and Z frequency weightings; the equivalent
//! continuous level, the sound exposure level and the exceedance level; the reverberation
//! time by Sabine, Eyring and Millington; the Schroeder decay curve with EDT, T20 and T30, and
//! the clarity, definition and centre time of an impulse response; the speed of sound, the
//! density and the impedance of air; the mass law and the critical frequency of a partition.
//! Every function returns a value or an [`Error`]. The functions are generic over the sealed
//! trait [`Float`].
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! Units: levels are in decibels; the decibel functions take ratios to a reference that the
//! caller chooses. The air functions use SI units (kelvin, pascal). The other functions accept
//! any consistent set of units, as each module doc says.
//!
//! `PLAN.md` in the repository lists the rows that build this crate. The crate root
//! re-exports the 35 release functions of 0.1, so `ricemath_acoustics::db_sum` and
//! `ricemath_acoustics::db::db_sum` are the same function. The 28 extension functions (humid
//! air, band filters, weighting filters, weighted band levels, time weighting, noise dose, room
//! field, room inverse and room modes) are not re-exported: call them by module path, for
//! example `ricemath_acoustics::air::speed_of_sound_humid_air`.
//!
//! Each public function names its citation provenance (the spec in `spec/` and its `read` and
//! `locator` values) and its float evaluation policy (owner decision D45) in its own doc.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform. The
//! crate also depends on `ricemath-core` for shared float, measurement and uncertainty types.
//!
//! ```
//! use ricemath_acoustics::{db_difference, db_sum};
//! // Two equal incoherent sources are 3.01 dB louder than one.
//! let total = db_sum(&[90.0_f64, 90.0]).unwrap();
//! assert!((total - 93.0103).abs() < 1e-4);
//! // The source level from the total and the background.
//! let source = db_difference(total, 90.0).unwrap();
//! assert!((source - 90.0).abs() < 1e-11);
//! ```
//!
//! One function of each function module, through the root path:
//!
//! ```
//! use ricemath_acoustics as a;
//! assert!(a::exact_centre_frequency::<f64>(3, 0).is_ok()); // bands
//! assert!(a::a_weighting(1000.0_f64).is_ok()); // weighting
//! assert!(a::equivalent_level(&[1.0_f64, 1.0], 1.0).is_ok()); // levels
//! assert!(a::absorption_area(&[10.0_f64], &[0.5]).is_ok()); // room
//! let h = [1.0_f64, 0.5, 0.25, 0.125];
//! let mut s = [0.0_f64; 4];
//! assert!(a::schroeder_decay(&h, &mut s).is_ok()); // decay
//! assert!(a::centre_time(&h, 1000.0).is_ok()); // clarity
//! assert!(a::mass_law_normal(10.0_f64, 1000.0, 413.0).is_ok()); // partition
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

mod error;
mod float;
mod number;
mod types;

pub mod air;
pub mod bands;
pub mod batch;
pub mod clarity;
pub mod db;
pub mod decay;
pub mod levels;
pub mod loudness;
pub mod partition;
pub mod recording;
pub mod room;
pub mod uncertain;
pub mod weighting;
pub mod whole_task;

pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};
pub use types::{Band, DecayRange, Weighting};

// Root-level re-exports of the 35 release functions; the extensions use module paths.
pub use air::{air_density, characteristic_impedance_air, speed_of_sound_air, wavelength};
pub use bands::{band_edges, band_index, exact_centre_frequency};
pub use clarity::{centre_time, clarity, definition};
pub use db::{
    amplitude_ratio_from_db, db_difference, db_from_amplitude_ratio, db_from_power_ratio, db_mean,
    db_sum, power_ratio_from_db,
};
pub use decay::{decay_time, decay_time_between, schroeder_decay};
pub use levels::{equivalent_level, exceedance_level, exposure_level, exposure_level_from_leq};
pub use partition::{critical_frequency, mass_law_diffuse, mass_law_normal};
pub use room::{
    absorption_area, eyring_reverberation_time, mean_absorption_coefficient,
    millington_reverberation_time, sabine_reverberation_time,
};
pub use weighting::{a_weighting, c_weighting, frequency_weighting};

// Generated forms follow the root paths of the plain release functions.
pub use air::{air_density_ratio, characteristic_impedance_air_ratio, speed_of_sound_air_ratio, wavelength_ratio};
pub use bands::{band_index_ratio};
pub use clarity::{centre_time_ratio, clarity_ratio, definition_ratio};
pub use db::{amplitude_ratio_from_db_ratio, db_difference_ratio, db_from_amplitude_ratio_ratio, db_from_power_ratio_ratio, db_mean_ratio, db_sum_ratio, power_ratio_from_db_ratio};
pub use decay::{decay_time_between_ratio, schroeder_decay_ratio};
pub use levels::{equivalent_level_ratio, exceedance_level_ratio, exposure_level_ratio, exposure_level_from_leq_ratio};
pub use partition::{critical_frequency_ratio, mass_law_diffuse_ratio, mass_law_normal_ratio};
pub use room::{absorption_area_ratio, eyring_reverberation_time_ratio, mean_absorption_coefficient_ratio, millington_reverberation_time_ratio, sabine_reverberation_time_ratio};
pub use weighting::{a_weighting_ratio, c_weighting_ratio, frequency_weighting_ratio};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION, "0.1.2");
    }
}
