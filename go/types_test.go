package acoustics

import (
	"math"
	"testing"
)

func TestBandDecayRange(t *testing.T) {
	for i, want := range [][2]float64{{0, -10}, {-5, -25}, {-5, -35}} {
		s, e := DecayRange(i).LevelsDB()
		require(t, math.Float64bits(s) == math.Float64bits(want[0]) && math.Float64bits(e) == math.Float64bits(want[1]) && decayRange(DecayRange(i).String()) == DecayRange(i), "range %d: %g %g", i, s, e)
	}
	require(t, weighting(WeightingA.String()) == WeightingA && weighting(WeightingC.String()) == WeightingC && weighting(WeightingZ.String()) == WeightingZ, "weighting strings")
	b, n := Band[float32]{1, 2, 3}, math.NaN()
	require(t, b.Lower < b.Centre && b.Centre < b.Upper && near(bandField("centre", b), float32(2), 0), "band")
	_ = []any{fromI32[float32], fromU32[float64], toF64[float32], abs[float32], floor[float64], exp[float32], expM1[float64], ln[float32], ln1p[float64], log10[float32], exp10[float64], powf[float32], sin[float64], cos[float32], floorToI32[float64], checkFinite[float32], checkNonNegative[float64], checkSlice[float32], signal[float64], halves[float32], intArg[float64]}
	require(t, isNaN(fmin(1.0, n)) && isNaN(fmax(1.0, n)) && near(fmin(n, 1.0)+fmax(n, 1.0), 2.0, 0), "NaN selection")
}

func require(t interface{ Errorf(string, ...any) }, ok bool, format string, args ...any) {
	if !ok {
		t.Errorf(format, args...)
	}
}

func TestFloatHelpers(t *testing.T) {
	floatHelpers[float32](t)
	floatHelpers[float64](t)
}

func floatHelpers[T Float](t *testing.T) {
	for _, pair := range [][2]T{{sqrt(T(9)), 3}, {floor(T(-2.5)), -3}, {exp(T(0)), 1}, {expM1(T(0)), 0}, {ln(T(1)), 0}, {ln1p(T(0)), 0}, {log10(T(1000)), 3}, {exp10(T(2)), 100}, {powf(T(2), T(10)), 1024}, {sin(T(0)), 0}, {cos(T(0)), 1}} {
		require(t, near(pair[0], pair[1], 4), "float helper: %v", pair)
	}
	negZero, n := T(math.Copysign(0, -1)), T(math.NaN())
	require(t, !math.Signbit(float64(abs(negZero))) && math.Signbit(float64(fmin(T(0), negZero))) && math.Signbit(float64(fmax(T(0), negZero))), "signed zero")
	require(t, isNaN(fmin(n, n)) && isNaN(fmax(n, n)) && !isFinite(n) && !isFinite(T(math.Inf(-1))), "nonfinite helpers")
	for _, v := range []T{n, T(math.Inf(1)), T(0x1p31), T(-0x1p32)} {
		_, ok := floorToI32(v)
		require(t, !ok, "floor accepted %g", v)
	}
	v, ok := floorToI32(T(-2.5))
	require(t, ok && v == -3 && near(fromF64[T](0.1), T(0.1), 0), "conversions")
	for _, err := range []error{checkFinite("x", n), checkNonNegative("x", T(-1)), checkPositive("x", negZero), checkSlice[T]("x", nil), checkSlice("x", []T{1, n})} {
		require(t, matchesError(err, "InvalidInput:x"), "helper error: %v", err)
	}
	require(t, checkNonNegative("x", negZero) == nil && checkSlice("x", []T{1, -2}) == nil, "valid checks")
}
