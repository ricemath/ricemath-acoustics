// Package acoustics calculates room and building acoustics, sound levels and
// frequency weighting for float32 and float64 values. It is a port to Go of the
// Rust crate ricemath-acoustics in the same repository.
//
// The package is pure Go. It uses the standard library only. It needs no cgo
// and no other module.
//
// Levels are in decibels. The decibel functions take ratios to a reference that
// the caller chooses. Air functions use SI units (kelvin, pascal). Other
// functions accept consistent units, as each function comment says.
//
// # Functions
//
// The package has 63 functions in these groups: air, bands, decibels, levels,
// room, decay, clarity, partition and weighting. The names map one to one from
// the Rust names. For example, speed_of_sound_air becomes [SpeedOfSoundAir].
//
// # Types
//
// [Float] is the set of supported types: float32, float64 and defined types
// with those underlying types. [Band] holds the lower, centre and upper
// frequency of a band in Hz. [Weighting] selects a frequency weighting.
// [DecayRange] selects a decay fit. [Version] is the version of the Rust crate.
//
// # Errors
//
// A function that can fail returns an error. Check it before you use the
// result. Use errors.Is with [ErrInvalidInput] for an input that is not finite
// or is out of domain. Use errors.Is with [ErrNoValue] for a valid input that
// has no finite result. Use errors.As to get [InvalidInputError] or
// [NoValueError].
//
// # Examples
//
// See the examples in example_test.go and the README.md file of the module.
package acoustics
