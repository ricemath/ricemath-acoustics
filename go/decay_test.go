package acoustics

import (
	"math"
	"testing"
)

func TestDecayReplay(t *testing.T) {
	decayReplay[float64](t)
	decayReplay[float32](t)
}

func decayReplay[T Float](t *testing.T) {
	table := readTable[T](t, "values")
	between := func(_ string, a []T) (T, error) {
		h := signal(a[:4])
		return DecayTimeBetween(h, a[4], a[5], a[6], make([]T, len(h)))
	}
	cases := []struct {
		name      string
		call      func(string, []T) (T, error)
		rows, bad int
	}{
		{"schroeder_decay", signalOut(SchroederDecay[T]), 37, 1},
		{"decay_time_between", between, pick(is32[T](), 28, 31), 12},
	}
	for _, c := range cases {
		r := replay(t, table, c.name, c.call)
		t.Logf("float32=%v %s: %+v", is32[T](), c.name, r)
		require(t, r.Rows == c.rows && r.ErrorRows == c.bad, "counts: %+v", r)
	}
}

func checkCurve[T Float](t *testing.T, impulse []T) {
	out := make([]T, len(impulse)+1)
	out[len(impulse)] = 7.5
	require(t, SchroederDecay(impulse, out) == nil, "decay")
	require(t, abs(out[0]) == 0, "curve starts at 0 dB")
	for i := 1; i < len(impulse); i++ {
		require(t, out[i] <= out[i-1], "the decay curve rises at %d", i)
	}
	require(t, out[len(impulse)] == 7.5, "sample past the impulse changed")
}

func TestDecayCurveStartsAtZeroAndDoesNotRise(t *testing.T) {
	checkCurve(t, signal[float64]([]float64{1000, 1000, 0, 2500}))
	checkCurve(t, signal[float32]([]float32{1000, 1000, 0, 2500}))
	checkCurve(t, signal[float64]([]float64{1500, 300, 9, 3000}))
	out := []float64{1, 1, 1}
	require(t, SchroederDecay([]float64{1, 0.5, 0}, out) == nil, "tail of zeros")
	require(t, out[0] == 0 && out[1] <= out[0] && out[2] <= out[1] && math.IsInf(out[2], -1), "zero tail %v", out)
}

func exponential[T Float](n float64) []T { return signal([]T{1000, 1000, 0, T(n)}) }

func timeOf[T Float](impulse []T, r DecayRange) (T, error) {
	start, end := r.LevelsDB()
	return DecayTimeBetween(impulse, 1000, T(start), T(end), make([]T, len(impulse)))
}

func TestDecayExponentialT20AndT30AreNearOneSecond(t *testing.T) {
	for _, r := range []DecayRange{DecayRangeT20, DecayRangeT30} {
		require(t, math.Abs(must(timeOf(exponential[float64](2500), r))-1) <= 1e-3, "f64 %v", r)
		require(t, math.Abs(float64(must(timeOf(exponential[float32](2500), r)))-1) <= 1e-3, "f32 %v", r)
	}
}

func TestDecayScaledImpulseKeepsTheDecayTime(t *testing.T) {
	impulse := exponential[float64](2500)
	scaled := make([]float64, len(impulse))
	for i, v := range impulse {
		scaled[i] = v * 1e10
	}
	for _, r := range []DecayRange{DecayRangeT20, DecayRangeT30} {
		a, b := must(timeOf(impulse, r)), must(timeOf(scaled, r))
		require(t, math.Abs(a-b) <= 1e-12*math.Abs(a), "%v: %g vs %g", r, a, b)
	}
}

func TestDecayEarlyDecayIsShorterThanT30ForTwoSlopes(t *testing.T) {
	h64, h32 := signal([]float64{1500, 300, 9, 3000}), signal([]float32{1500, 300, 9, 3000})
	require(t, must(timeOf(h64, DecayRangeEarlyDecay)) < must(timeOf(h64, DecayRangeT30)), "f64")
	require(t, must(timeOf(h32, DecayRangeEarlyDecay)) < must(timeOf(h32, DecayRangeT30)), "f32")
}

func TestDecayT30NeedsTheCurveToReachMinus35(t *testing.T) {
	short := exponential[float64](40)
	require(t, fault(timeOf(short, DecayRangeEarlyDecay)) == nil, "EDT")
	require(t, matchesError(fault(timeOf(short, DecayRangeT30)), "NoValue"), "f64 T30")
	require(t, matchesError(fault(timeOf(exponential[float32](40), DecayRangeT30)), "NoValue"), "f32 T30")
}

func TestDecayErrorsNameTheInput(t *testing.T) {
	h := []float64{1, 0.5, 0.25, 0.125}
	for _, c := range []struct {
		err  error
		want string
	}{
		{SchroederDecay(h, make([]float64, 3)), "InvalidInput:out"},
		{SchroederDecay([]float32{1, 0.5, 0.25}, make([]float32, 2)), "InvalidInput:out"},
		{SchroederDecay([]float64{0, math.Copysign(0, -1)}, make([]float64, 2)), "NoValue"},
		{SchroederDecay[float64](nil, nil), "InvalidInput:impulse"},
		{fault(DecayTimeBetween(h, 1000, -5, -25, make([]float64, 3))), "InvalidInput:scratch"},
		{fault(DecayTimeBetween(h, 0, 1, 1, nil)), "InvalidInput:sample_rate"},
		{fault(DecayTimeBetween(h, 1000, 1, 1, nil)), "InvalidInput:start_db"},
		{fault(DecayTimeBetween(h, 1000, 0, 0, nil)), "InvalidInput:end_db"},
	} {
		require(t, matchesError(c.err, c.want), "got %v want %s", c.err, c.want)
	}
}

// Given the withdrawn decay_time, when it runs, then it returns the NoValue error.
func TestDecayTimeIsWithdrawn(t *testing.T) {
	h := exponential[float64](40)
	_, err := DecayTime(h, 1000, DecayRangeT20, make([]float64, len(h)))
	require(t, matchesError(err, "NoValue"), "decay_time error: %v", err)
}
