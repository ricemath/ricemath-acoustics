package acoustics

import (
	"math"
	"testing"
)

func TestClarityDefinitionCentreTimeReplay(t *testing.T) {
	clarityReplay[float64](t)
	clarityReplay[float32](t)
}

func clarityReplay[T Float](t *testing.T) {
	table := readTable[T]("values")
	for _, c := range []struct {
		name      string
		call      func(string, []T) (T, error)
		rows, bad int
	}{
		{"clarity", signalBinary(Clarity[T]), 39, 23}, {"definition", signalBinary(Definition[T]), 39, 9}, {"centre_time", signalUnary(CentreTime[T]), 11, 5},
	} {
		r := replay(t, table, c.name, c.call)
		t.Logf("float32=%v %s: %+v", is32[T](), c.name, r)
		require(t, r.Rows == c.rows && r.ErrorRows == c.bad, "counts %+v", r)
	}
}

func TestClarityMatchesDefinitionAndRises(t *testing.T) {
	h := signal([]float64{1000, 1000, 0, 2500})
	previous := math.Inf(-1)
	for _, early := range []float64{0.002, 0.05, 0.08} {
		c, d := must(Clarity(h, 1000, early)), must(Definition(h, 1000, early))
		require(t, d >= 0 && d <= 1 && math.Abs(c-10*math.Log10(d/(1-d))) <= 1e-10 && c > previous, "clarity relation and rise")
		previous = c
	}
}

func TestClarityScaledImpulseGivesTheSameResults(t *testing.T) {
	h := signal([]float64{1000, 1000, 0, 2500})
	big := make([]float64, len(h))
	for i, v := range h {
		big[i] = v * 1e10
	}
	for _, early := range []float64{0.05, 0.08} {
		for _, f := range []func([]float64, float64, float64) (float64, error){Clarity[float64], Definition[float64]} {
			a, b := must(f(h, 1000, early)), must(f(big, 1000, early))
			require(t, math.Abs(b-a) <= 1e-12*math.Abs(a), "gain invariance")
		}
	}
	a, b := must(CentreTime(h, 1000)), must(CentreTime(big, 1000))
	require(t, math.Abs(b-a) <= 1e-12*math.Abs(a), "centre gain invariance")
}

func TestCentreTimeRisesWhenTheDecayIsSlower(t *testing.T) {
	previous := 0.0
	for _, ma := range []float64{500, 1000, 2000} {
		ts := must(CentreTime(signal([]float64{ma, ma, 0, 8000}), 48000))
		require(t, ts > previous, "slower decay")
		previous = ts
	}
}

func TestClarityDefinitionCentreTimeZerosAndInvalidEarlyTime(t *testing.T) {
	for _, err := range []error{fault(Clarity(make([]float64, 4), 1000, 0.05)), fault(Definition(make([]float64, 4), 1000, 0.05)), fault(CentreTime(make([]float64, 4), 1000)), fault(Clarity(make([]float32, 2), 1000, 0.08))} {
		require(t, matchesError(err, "NoValue"), "zero impulse: %v", err)
	}
	h := []float64{1, 1}
	for _, c := range []struct {
		err  error
		want string
	}{
		{fault(Clarity(h, 1000, 0)), "early_time"}, {fault(Definition(h, 48000, 0)), "early_time"}, {fault(Clarity([]float64{math.NaN()}, 0, 0)), "impulse"}, {fault(Clarity(h, 0, 0)), "sample_rate"}, {fault(CentreTime(h, math.Inf(1))), "sample_rate"},
	} {
		require(t, matchesError(c.err, "InvalidInput:"+c.want), "validation order: %v", c.err)
	}
}
