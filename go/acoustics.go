// Package acoustics ports the Rust crate ricemath-acoustics in this repository
// to Go, providing acoustics for float32 and float64. Levels are in decibels;
// decibel functions take ratios to a reference chosen by the caller. Air uses
// SI units (kelvin, pascal); other functions accept consistent units as documented.
package acoustics

// Version is the version of the corresponding Rust crate.
const Version = "0.1.0"

// Float is a supported floating-point type, including user-defined types.
type Float interface {
	~float32 | ~float64
}
