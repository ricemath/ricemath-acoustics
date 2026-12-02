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
	if !(b.Lower < b.Centre && b.Centre < b.Upper) || !close(bandField("centre", b), float32(2), 0) {
		t.Error("band")
	}
}
