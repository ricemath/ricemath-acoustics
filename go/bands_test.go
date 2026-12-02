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
	for _, b := range []uint32{1, 3, 6, 12} {
		for x := int32(-20); x <= 20; x++ {
			band, next := must(BandEdges[T](b, x)), must(BandEdges[T](b, x+1))
			require(t, near(band.Upper, next.Lower, 64), "joined b=%d x=%d", b, x)
			require(t, near(sqrt(band.Lower*band.Upper), band.Centre, 64), "geometric mean")
			require(t, near(must(ExactCentreFrequency[T](b, x+int32(b)))/band.Centre, exp10(T(0.3)), 64), "octave span")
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
	_, err = BandIndex(0, math.NaN())
	require(t, matchesError(err, "InvalidInput:fraction"), "fraction first")
	_, err = BandEdges[float64](0, 0)
	require(t, matchesError(err, "InvalidInput:fraction"), "edges fraction")
	for _, f := range []float64{0, -1, math.NaN(), math.Inf(1)} {
		_, err = BandIndex(1, f)
		require(t, matchesError(err, "InvalidInput:frequency"), "frequency")
	}
	for _, x := range []int32{1000, -140} {
		require(t, matchesError(fault(ExactCentreFrequency[float32](1, x)), "NoValue"), "normal frequency")
	}
	for _, x := range []int32{math.MinInt32, math.MaxInt32} {
		_, err = BandEdges[float64](1, x)
		require(t, matchesError(err, "NoValue"), "extreme index")
	}
}

// Numeric band-filter oracle replays also require the SOS response API and are
// deferred to its port. Keep fixture error validation independent of that API.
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
