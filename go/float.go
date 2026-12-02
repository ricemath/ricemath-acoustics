package acoustics

import "math"

// Abs and floor are exact, and sqrt is correctly rounded, also for float32.
// Other transcendental wrappers use Go algorithms rather than Rust libm;
// float32 inputs are evaluated in float64 then rounded within fixture tolerances.
func is32[T Float]() bool { return T(1)+T(0x1p-24) == T(1) }

func epsilon[T Float]() T {
	if is32[T]() {
		return 0x1p-23
	}
	return 0x1p-52
}
func fromF64[T Float](v float64) T { return T(v) }
func fromI32[T Float](v int32) T   { return T(v) }
func fromU32[T Float](v uint32) T  { return T(v) }
func toF64[T Float](v T) float64   { return float64(v) }
func abs[T Float](x T) T           { return T(math.Abs(float64(x))) }
func floor[T Float](x T) T         { return T(math.Floor(float64(x))) }
func sqrt[T Float](x T) T          { return T(math.Sqrt(float64(x))) }
func exp[T Float](x T) T           { return T(math.Exp(float64(x))) }

//nolint:revive // Preserves the corresponding Rust Float method spelling.
func exp_m1[T Float](x T) T { return T(math.Expm1(float64(x))) }
func ln[T Float](x T) T     { return T(math.Log(float64(x))) }

//nolint:revive // Preserves the corresponding Rust Float method spelling.
func ln_1p[T Float](x T) T       { return T(math.Log1p(float64(x))) }
func log10[T Float](x T) T       { return T(math.Log10(float64(x))) }
func exp10[T Float](x T) T       { return T(math.Pow(10, float64(x))) }
func powf[T Float](x, y T) T     { return T(math.Pow(float64(x), float64(y))) }
func sin[T Float](x T) T         { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T         { return T(math.Cos(float64(x))) }
func isNaN[T Float](x T) bool    { return math.IsNaN(float64(x)) }
func isFinite[T Float](x T) bool { return !isNaN(x) && !math.IsInf(float64(x), 0) }
func fmin[T Float](x, y T) T {
	if x < y {
		return x
	}
	return y
}

func fmax[T Float](x, y T) T {
	if x > y {
		return x
	}
	return y
}

func floorToI32[T Float](x T) (int32, bool) {
	v := math.Floor(float64(x))
	if !(v >= -0x1p31 && v < 0x1p31) {
		return 0, false
	}
	return int32(v), true
}

func check(ok bool, name, reason string) error {
	if !ok {
		return &InvalidInputError{Name: name, Reason: reason}
	}
	return nil
}

func checkFinite[T Float](name string, v T) error { return check(isFinite(v), name, "must be finite") }

func checkNonNegative[T Float](name string, v T) error {
	return check(isFinite(v) && v >= 0, name, "must be finite and at least 0")
}

func checkPositive[T Float](name string, v T) error {
	return check(isFinite(v) && v > 0, name, "must be finite and greater than 0")
}

func checkSlice[T Float](name string, values []T) error {
	if len(values) == 0 {
		return &InvalidInputError{Name: name, Reason: "must not be empty"}
	}
	for _, v := range values {
		if !isFinite(v) {
			return &InvalidInputError{Name: name, Reason: "each value must be finite"}
		}
	}
	return nil
}

func value[T Float](v T) (T, error) {
	if !isFinite(v) {
		return 0, &NoValueError{Reason: "the result is not a finite value of the type"}
	}
	return v, nil
}
