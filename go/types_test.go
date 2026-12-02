package acoustics

import (
	"math"
	"testing"
)

func TestBandDecayRange(t *testing.T) {
	for i, want := range [][2]float64{{0, -10}, {-5, -25}, {-5, -35}} {
		s, e := DecayRange(i).LevelsDB()
		if math.Float64bits(s) != math.Float64bits(want[0]) || math.Float64bits(e) != math.Float64bits(want[1]) {
			t.Errorf("range %d: %g %g", i, s, e)
		}
		if decayRange(DecayRange(i).String()) != DecayRange(i) {
			t.Error("decay string")
		}
	}
	for _, w := range []Weighting{WeightingA, WeightingC, WeightingZ} {
		if weighting(w.String()) != w {
			t.Error("weighting string")
		}
	}
	b := Band[float32]{1, 2, 3}
	if !(b.Lower < b.Centre && b.Centre < b.Upper) || !near(bandField("centre", b), float32(2), 0) {
		t.Error("band")
	}
}

func TestFloatHelpers(t *testing.T) { floatHelpers[float32](t); floatHelpers[float64](t) }
func floatHelpers[T Float](t *testing.T) {
	for _, tc := range []struct {
		f       func(T) T
		x, want T
	}{
		{abs[T], -2, 2}, {floor[T], -1.5, -2}, {sqrt[T], 4, 2}, {exp[T], 0, 1}, {exp_m1[T], 0, 0}, {ln[T], 1, 0}, {ln_1p[T], 0, 0}, {log10[T], 1000, 3}, {exp10[T], 2, 100}, {sin[T], 0, 0}, {cos[T], 0, 1},
	} {
		if !near(tc.f(tc.x), tc.want, 2) {
			t.Error("float wrapper")
		}
	}
	floatEdges[T](t)
}

func floatEdges[T Float](t *testing.T) {
	nan := fromF64[T](math.NaN())
	negativeZero := fromF64[T](math.Copysign(0, -1))
	if !isNaN(fmin(T(1), nan)) || !isNaN(fmax(T(1), nan)) || !near(fmin(nan, T(1)), T(1), 0) || !near(fmax(nan, T(1)), T(1), 0) || !math.Signbit(float64(fmin(T(0), negativeZero))) {
		t.Error("NaN or signed zero rule")
	}
	if !near(powf(T(2), T(3)), T(8), 0) || toF64(fromI32[T](-4))+toF64(fromU32[T](4)) != 0 {
		t.Error("conversions")
	}
	if n, ok := floorToI32(T(-1.5)); !ok || n != -2 {
		t.Error("integer floor")
	}
	for _, x := range []float64{math.NaN(), math.Inf(1), 0x1p31, -0x1p31 - 256} {
		if _, ok := floorToI32(fromF64[T](x)); ok {
			t.Error("invalid integer floor")
		}
	}
	fixtureHelpers[T](t)
}

func fixtureHelpers[T Float](t *testing.T) {
	nan := fromF64[T](math.NaN())
	negativeZero := fromF64[T](math.Copysign(0, -1))
	if checkFinite("x", nan) == nil || checkNonNegative("x", T(-1)) == nil || checkSlice[T]("x", nil) == nil || checkSlice("x", []T{nan}) == nil || checkNonNegative("x", negativeZero) != nil || checkSlice("x", []T{1, -2}) != nil {
		t.Error("checks")
	}
	if len(signal([]T{1000, 1000, 0, 3})) != 3 || intArg(T(-4)) != -4 {
		t.Error("fixture helpers")
	}
	a, b := halves([]T{1, 2, 3, 4})
	if len(a) != len(b) || len(args[T]("-")) != 0 || len(args[T]("1;2.5")) != 2 {
		t.Error("argument helpers")
	}
}
