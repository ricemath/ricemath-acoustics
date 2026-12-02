package acoustics

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-acoustics-rust/go/internal/fixture"
)

func TestBandEdgesClarityDefinitionCentreTimeReplay(t *testing.T) {
	bandsReplay[float64](t)
	bandsReplay[float32](t)
}

func bandsReplay[T Float](t *testing.T) {
	table := readTable[T]("values")
	cases := []struct {
		name      string
		call      func(string, []T) (T, error)
		rows, bad int
	}{
		{"exact_centre_frequency", indexed(ExactCentreFrequency[T]), 56, pick(is32[T](), 7, 4)},
		{"band_edges", bandEdges(BandEdges[T]), 168, pick(is32[T](), 21, 12)},
		{"band_index", bandIndex(BandIndex[T]), pick(is32[T](), 78, 82), 5},
		{"clarity", signalBinary(Clarity[T]), 39, 23},
		{"definition", signalBinary(Definition[T]), 39, 9},
		{"centre_time", signalUnary(CentreTime[T]), 11, 5},
	}
	for _, c := range cases {
		r := replay(t, table, c.name, c.call)
		t.Logf("float32=%v %s: %+v", is32[T](), c.name, r)
		require(t, r.Rows == c.rows && r.ErrorRows == c.bad, "counts: %+v", r)
	}
}

func TestBandIndexJoinedEdgesAndRoundTrips(t *testing.T) {
	joinedBands[float64](t)
	joinedBands[float32](t)
}

func joinedBands[T Float](t *testing.T) {
	for _, c := range []struct {
		fraction uint32
		span     int32
	}{{1, 1}, {3, 3}, {6, 6}, {12, 12}} {
		b := c.fraction
		for x := int32(-20); x <= 20; x++ {
			band, next := must(BandEdges[T](b, x)), must(BandEdges[T](b, x+1))
			require(t, near(band.Upper, next.Lower, 64), "joined b=%d x=%d", b, x)
			require(t, near(sqrt(band.Lower*band.Upper), band.Centre, 64), "geometric mean")
			require(t, near(must(ExactCentreFrequency[T](b, x+c.span))/band.Centre, exp10(T(0.3)), 64), "octave span")
			double := must(BandEdges[float64](b, x))
			for _, pair := range [][2]T{{band.Lower, T(double.Lower)}, {band.Centre, T(double.Centre)}, {band.Upper, T(double.Upper)}} {
				require(t, near(pair[0], pair[1], 64), "precision agreement")
			}
			for _, c := range []struct {
				f    T
				want int32
			}{{must(ExactCentreFrequency[T](b, x)), x}, {band.Lower, x}, {next.Lower, x + 1}, {band.Upper, pick(band.Upper >= next.Lower, x+1, x)}} {
				require(t, must(BandIndex(b, c.f)) == c.want, "membership b=%d x=%d f=%g", b, x, c.f)
			}
		}
	}
}

func TestExactCentreFrequencyInputOrderAndUnrepresentableResults(t *testing.T) {
	var invalid *InvalidInputError
	err := fault(ExactCentreFrequency[float64](0, 0))
	require(t, errors.As(err, &invalid) && invalid.Name == "fraction" && invalid.Reason == "must be at least 1", "typed error: %v", err)
	for _, c := range []struct {
		err  error
		want string
	}{
		{bandFault(BandIndex(0, math.NaN())), "InvalidInput:fraction"},
		{bandFault(BandEdges[float64](0, 0)), "InvalidInput:fraction"},
		{fault(ExactCentreFrequency[float32](1, 1000)), "NoValue"},
		{fault(ExactCentreFrequency[float32](1, -140)), "NoValue"},
		{bandFault(BandEdges[float64](1, math.MinInt32)), "NoValue"},
		{bandFault(BandEdges[float64](1, math.MaxInt32)), "NoValue"},
	} {
		require(t, matchesError(c.err, c.want), "input error: %v want %s", c.err, c.want)
	}
	for _, f := range []float64{0, -1, math.NaN(), math.Inf(1)} {
		require(t, matchesError(bandFault(BandIndex(1, f)), "InvalidInput:frequency"), "frequency")
	}
}

// Numeric filter oracles await the SOS response API port; replay its error rows here.
func TestBandFilterFixtureErrors(t *testing.T) {
	bandFilterErrors[float64](t)
	bandFilterErrors[float32](t)
}

func bandFilterErrors[T Float](t *testing.T) {
	table := must(fixture.Read("../tests/data/band_filters.tsv"))
	rows := 0
	for _, row := range table.Rows {
		if row[3] == "-" {
			continue
		}
		a := args[T](row[2])
		sos := make([][6]T, int(uintArg(a[5])))
		_, err := BandFilter(uintArg(a[0]), intArg(a[1]), uintArg(a[2]), a[3], sos)
		require(t, matchesError(err, row[3]), "filter error: %v want %s", err, row[3])
		rows++
	}
	t.Logf("BandFilter float32=%v: %d error rows", is32[T](), rows)
	require(t, rows == 5, "filter error count %d", rows)
}

func bandFault[V any](_ V, err error) error { return err }
