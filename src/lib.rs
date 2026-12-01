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
//! Units: levels are in decibels; the decibel functions take ratios to a reference that the
//! caller chooses. The air functions use SI units (kelvin, pascal). The other functions accept
//! any consistent set of units, as each module doc says.
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the modules [`db`] and [`air`] are written. Each other function module holds the
//! description of the functions that a row writes; functions are called by their module
//! path, for example `ricemath_acoustics::db::db_sum`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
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
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod error;
mod float;
mod types;

pub mod air;
pub mod bands;
pub mod clarity;
pub mod db;
pub mod decay;
pub mod levels;
pub mod partition;
pub mod room;
pub mod weighting;

pub use error::Error;
pub use float::Float;
pub use types::{Band, DecayRange, Weighting};

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use air::{air_density, characteristic_impedance_air, speed_of_sound_air, wavelength};
pub use db::{
    amplitude_ratio_from_db, db_difference, db_from_amplitude_ratio, db_from_power_ratio, db_mean,
    db_sum, power_ratio_from_db,
};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(super::VERSION.contains('.'));
    }
}
