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

// Type-check the remaining helpers for future rows; fixture replays exercise air arithmetic.
var _ = []any{fromI32[float32], fromU32[float64], toF64[float32], abs[float32], floor[float64], exp[float32], expM1[float64], ln[float32], ln1p[float64], log10[float32], exp10[float64], powf[float32], sin[float64], cos[float32], floorToI32[float64], checkFinite[float32], checkNonNegative[float64], checkSlice[float32], signal[float64], halves[float32], intArg[float64]}

func TestFloatHelpers(t *testing.T) {
	n := math.NaN()
	require(t, isNaN(fmin(1.0, n)) && isNaN(fmax(1.0, n)) && near(fmin(n, 1.0)+fmax(n, 1.0), 2.0, 0), "NaN selection")
}

func require(t reporter, ok bool, format string, args ...any) {
	if !ok {
		t.Errorf(format, args...)
	}
}
