package acoustics

import (
	"math"
	"testing"
)

func TestBandDecayRange(t *testing.T) {
	for i, want := range [][2]float64{{0, -10}, {-5, -25}, {-5, -35}} {
		s, e := DecayRange(i).LevelsDB()
		require(t, math.Float64bits(s) == math.Float64bits(want[0]) && math.Float64bits(e) == math.Float64bits(want[1]), "range %d: %g %g", i, s, e)
		require(t, decayRange(DecayRange(i).String()) == DecayRange(i), "decay string")
	}
	for _, w := range []Weighting{WeightingA, WeightingC, WeightingZ} {
		require(t, weighting(w.String()) == w, "weighting string")
	}
	b := Band[float32]{1, 2, 3}
	require(t, b.Lower < b.Centre && b.Centre < b.Upper && near(bandField("centre", b), float32(2), 0), "band")
}

// Keep every float and future-row fixture helper type checked for both precisions.
func TestFloatHelpers(t *testing.T) { floatHelpers[float32](t); floatHelpers[float64](t) }

func floatHelpers[T Float](t *testing.T) {
	nan := fromF64[T](math.NaN())
	a, b := halves([]T{1, 2})
	n, ok := floorToI32(T(-1.5))
	require(t, len(a) == len(b) && n == -2 && ok && len(signal([]T{1000, 1000, 0, 3})) == 3 && intArg(T(-4)) == -4, "fixture helpers")
	require(t, near(abs(T(-2))+floor(T(-1.5))+sqrt(T(4)), T(2), 0) && near(exp(T(0))+expM1(T(0))+ln(T(1))+ln1p(T(0)), T(1), 0) && near(log10(T(1000))+exp10(T(2))+sin(T(0))+cos(T(0)), T(104), 2), "wrappers")
	require(t, isNaN(fmin(T(1), nan)) && isNaN(fmax(T(1), nan)) && near(fmin(nan, T(1))+fmax(nan, T(1)), T(2), 0) && near(powf(T(2), T(3)), T(8), 0) && toF64(fromI32[T](-4))+toF64(fromU32[T](4)) == 0, "float edges")
	require(t, checkFinite("x", nan) != nil && checkNonNegative("x", T(-1)) != nil && checkSlice[T]("x", nil) != nil && checkSlice("x", []T{nan}) != nil, "checks")
}

func require(t reporter, ok bool, format string, args ...any) {
	if !ok {
		t.Errorf(format, args...)
	}
}
