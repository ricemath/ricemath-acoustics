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
	require(t, b.Lower < b.Centre && b.Centre < b.Upper && near(bandField(centreVariant, b), float32(2), 0), "band")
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
	require(t, near(fromI32[T](-7), T(-7), 0) && near(fromU32[T](7), T(7), 0) && math.Float64bits(toF64(T(0.5))) == math.Float64bits(0.5), "integer conversions")
	v, ok := floorToI32(T(-2.5))
	require(t, ok && v == -3 && near(fromF64[T](0.1), T(0.1), 0), "conversions")
	for _, err := range []error{checkFinite("x", n), checkNonNegative("x", T(-1)), checkPositive("x", negZero), checkSlice[T]("x", nil), checkSlice("x", []T{1, n})} {
		require(t, matchesError(err, "InvalidInput:x"), "helper error: %v", err)
	}
	require(t, checkNonNegative("x", negZero) == nil && checkSlice("x", []T{1, -2}) == nil, "valid checks")
}

func TestReplayArgumentAdapters(t *testing.T) {
	f := func(a ...float64) (float64, error) {
		sum, place := 0.0, 1.0
		for _, v := range a {
			sum += v * place
			place *= 10
		}
		return sum, nil
	}
	a := []float64{1, 2, 3, 4, 5}
	for i, call := range []func(string, []float64) (float64, error){
		quaternary(func(a, b, c, d float64) (float64, error) { return f(a, b, c, d) }),
		quinary(func(a, b, c, d, e float64) (float64, error) { return f(a, b, c, d, e) }),
		sliceOnly(func(a []float64) (float64, error) { return f(a...) }),
		sliceUnary(func(a []float64, b float64) (float64, error) { return f(append(a, b)...) }),
		sliceBinary(func(a []float64, b, c float64) (float64, error) { return f(append(a, b, c)...) }),
		pairedSlices(func(a, b []float64) (float64, error) { return f(append(a, b...)...) }),
	} {
		y, err := call("-", append([]float64(nil), a...))
		require(t, err == nil && near(y, []float64{4321, 54321, 54321, 54321, 54321, 54321}[i], 0), "adapter: %g %v", y, err)
	}
	i := indexed(func(b uint32, x int32) (float64, error) { return float64(b) + float64(x), nil })
	j := bandIndex(func(b uint32, x float64) (int32, error) {
		require(t, b == 1 && near(x, 2.0, 0), "band index arguments")
		return 3, nil
	})
	b := bandEdges(func(_ uint32, _ int32) (Band[float64], error) { return Band[float64]{1, 2, 3}, nil })
	w := weighted(func(w Weighting, x float64) (float64, error) { return x + float64(w), nil })
	require(t, near(must(i("-", a)), 3.0, 0) && near(must(j("-", a)), 3.0, 0) && near(must(b("upper", a)), 3.0, 0) && near(must(w("Z", a)), 3.0, 0), "variant adapters")
	signalAdapters(t)
}

func signalAdapters(t *testing.T) {
	a := []float64{1000, 1000, 0, 3, 1, 2, 3}
	for i, call := range []func(string, []float64) (float64, error){
		signalUnary(func(h []float64, fs float64) (float64, error) { return h[0] + fs, nil }),
		signalBinary(func(h []float64, fs, cut float64) (float64, error) { return h[0] + fs + cut, nil }),
		signalTernary(func(h []float64, fs, start, end float64) (float64, error) { return h[0] + fs + start + end, nil }),
		signalRange(func(h []float64, fs float64, d DecayRange) (float64, error) { return h[0] + fs + float64(d), nil }),
		signalOut(func(h, out []float64) error { copy(out, h); return nil }),
	} {
		y, err := call("T20", a)
		require(t, err == nil && near(y, []float64{2, 4, 7, 3, math.Sqrt(math.Pow(10, -0.006))}[i], 0), "signal adapter: %g %v", y, err)
	}
	for i, v := range signal(a[:4]) {
		require(t, near(v, math.Sqrt(math.Pow(10, -6*float64(i)/1000)), 0), "signal sample %d", i)
	}
}
