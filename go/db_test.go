package acoustics

import (
	"errors"
	"math"
	"testing"
)

func TestDbReplay(t *testing.T) {
	dbReplay[float64](t)
	dbReplay[float32](t)
}

func dbReplay[T Float](t *testing.T) {
	table := readTable[T](t, "values")
	cases := []struct {
		name      string
		call      func(string, []T) (T, error)
		rows, bad int
	}{
		{"db_from_power_ratio", unary(DbFromPowerRatio[T]), 17, pick(is32[T](), 5, 4)},
		{"db_from_amplitude_ratio", unary(DbFromAmplitudeRatio[T]), 17, pick(is32[T](), 5, 4)},
		{"power_ratio_from_db", unary(PowerRatioFromDb[T]), pick(is32[T](), 22, 23), pick(is32[T](), 7, 4)},
		{"amplitude_ratio_from_db", unary(AmplitudeRatioFromDb[T]), pick(is32[T](), 22, 23), pick(is32[T](), 5, 3)},
		{"db_sum", sliceOnly(DbSum[T]), 16, 3},
		{"db_mean", sliceOnly(DbMean[T]), 16, 3},
		{"db_difference", binary(DbDifference[T]), 12, pick(is32[T](), 6, 5)},
	}
	for _, c := range cases {
		r := replay(t, table, c.name, c.call)
		t.Logf("float32=%v %s: %+v", is32[T](), c.name, r)
		require(t, r.Rows == c.rows && r.ErrorRows == c.bad, "counts: %+v", r)
	}
}

func TestDbRoundTrips(t *testing.T) {
	for _, l := range []float64{-120, -3, 0, 0.5, 20, 94, 140} {
		bound := 1e-12 * (1 + math.Abs(l))
		require(t, math.Abs(must(DbFromPowerRatio(must(PowerRatioFromDb(l))))-l) <= bound, "power %g", l)
		require(t, math.Abs(must(DbFromAmplitudeRatio(must(AmplitudeRatioFromDb(l))))-l) <= bound, "amplitude %g", l)
	}
}

func TestDbSumMeanAndDifference(t *testing.T) {
	require(t, near(must(DbSum([]float64{70, 80, 75})), must(DbSum([]float64{75, 70, 80})), 4), "order")
	require(t, near(must(DbSum([]float64{60, 60, 60, 60})), 60+10*math.Log10(4), 8), "four equal")
	require(t, near(must(DbMean([]float32{55.5, 55.5, 55.5, 55.5, 55.5, 55.5, 55.5})), 55.5, 4), "mean")
	require(t, math.Abs(must(DbDifference(must(DbSum([]float64{88, 85})), 85))-88) <= 1e-12, "difference")
	require(t, must(DbMean([]float64{90, 70})) < must(DbSum([]float64{90, 70})), "mean below sum")
}

func TestDbExactValues(t *testing.T) {
	type exact struct{ got, want float64 }
	for _, c := range []exact{
		{must(DbFromPowerRatio(1.0)), 0},
		{float64(must(DbFromPowerRatio(float32(100)))), 20},
		{must(DbFromAmplitudeRatio(10.0)), 20},
		{must(PowerRatioFromDb(0.0)), 1},
		{float64(must(AmplitudeRatioFromDb(float32(0)))), 1},
		{must(DbSum([]float64{42.5})), 42.5},
		{float64(must(DbMean([]float32{42.5, 42.5}))), 42.5},
	} {
		require(t, c.got == c.want, "exact %g want %g", c.got, c.want)
	}
}

func TestDbLargeLevelsDoNotOverflow(t *testing.T) {
	require(t, math.Abs(float64(must(DbSum([]float32{380, 380})))-383.0103) < 1e-3, "f32 sum")
	require(t, math.Abs(must(DbMean([]float64{3000, 3000}))-3000) < 1e-12, "f64 mean")
}

func TestDbErrorsNameTheFirstBadArgument(t *testing.T) {
	nan := math.NaN()
	for _, c := range []struct {
		err  error
		want string
	}{
		{fault(DbFromPowerRatio(0.0)), "NoValue"},
		{fault(DbFromPowerRatio(-1.0)), "InvalidInput:ratio"},
		{fault(DbFromPowerRatio(nan)), "InvalidInput:ratio"},
		{fault(DbFromAmplitudeRatio(float32(-1))), "InvalidInput:ratio"},
		{fault(PowerRatioFromDb(float32(400))), "NoValue"},
		{fault(AmplitudeRatioFromDb(nan)), "InvalidInput:level"},
		{fault(DbSum[float64](nil)), "InvalidInput:levels"},
		{fault(DbMean([]float32{1, float32(nan)})), "InvalidInput:levels"},
		{fault(DbDifference(90.0, 90.0)), "NoValue"},
		{fault(DbDifference(nan, 90.0)), "InvalidInput:total"},
		{fault(DbDifference(nan, nan)), "InvalidInput:total"},
		{fault(DbDifference(90.0, nan)), "InvalidInput:background"},
	} {
		require(t, matchesError(c.err, c.want), "got %v want %s", c.err, c.want)
	}
	var invalid *InvalidInputError
	require(t, errors.As(fault(DbFromPowerRatio(-1.0)), &invalid) && invalid.Name == "ratio", "errors.As")
}
