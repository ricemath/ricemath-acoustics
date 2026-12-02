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

func require(t reporter, ok bool, format string, args ...any) {
	if !ok {
		t.Errorf(format, args...)
	}
}
