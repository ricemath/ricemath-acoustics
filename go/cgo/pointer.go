//go:build cgo

package acousticscgo

import acoustics "github.com/ricemath/ricemath-acoustics-rust/go"

// pointer keeps empty slices nonnull so the core validates them in argument order.
// Go owns the scalar-only storage; callers convert pointers with matching base types.
func pointer[T acoustics.Float](a []T) *T {
	if len(a) == 0 {
		a = make([]T, 1)
	}
	return &a[0]
}
