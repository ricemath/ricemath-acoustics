//go:build cgo

package acousticscgo

import (
	"unsafe"

	acoustics "github.com/ricemath/ricemath-acoustics-rust/go"
)

// pointer keeps empty slices nonnull so the core validates them in argument order.
// The conversion is confined to the C boundary; Go owns the scalar-only storage.
func pointer[R ~float32 | ~float64, T acoustics.Float](a []T) *R {
	if len(a) == 0 {
		a = make([]T, 1)
	}
	return (*R)(unsafe.Pointer(&a[0]))
}
