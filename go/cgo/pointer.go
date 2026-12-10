//go:build cgo && ricemath_capi

package acousticscgo

import acoustics "ricemath.com/acoustics"

// pointer keeps empty slices nonnull so the core validates them in argument order.
// Go owns the scalar-only storage; callers convert pointers with matching base types.
func pointer[T acoustics.Float](a []T) *T {
	if len(a) == 0 {
		a = make([]T, 1)
	}
	return &a[0]
}
