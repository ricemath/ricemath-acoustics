package acoustics

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-acoustics-rust/go/internal/fixture"
)

func TestBandEdgesReplay(t *testing.T) { bandsReplay[float64](t); bandsReplay[float32](t) }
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
			for _, c := range []struct {
				f    T
				want int32
			}{{must(ExactCentreFrequency[T](b, x)), x}, {band.Lower, x}, {next.Lower, x + 1}, {band.Upper, pick(band.Upper >= next.Lower, x+1, x)}} {
				require(t, must(BandIndex(b, c.f)) == c.want, "membership b=%d x=%d f=%g", b, x, c.f)
			}
		}
	}
}

func TestBandEdgesGeometricMeanAndOctaveSpan(t *testing.T) {
	for _, b := range []uint32{1, 3, 6, 12} {
		for x := int32(-20); x <= 20; x++ {
			band := must(BandEdges[float64](b, x))
			mean := math.Sqrt(band.Lower * band.Upper)
			require(t, math.Abs(band.Centre-mean) <= 1e-14*mean && near(must(ExactCentreFrequency[float64](b, x+int32(b)))/band.Centre, math.Pow(10, 0.3), 64), "geometry")
			single := must(BandEdges[float32](b, x))
			for _, p := range [][2]float64{{float64(single.Lower), band.Lower}, {float64(single.Centre), band.Centre}, {float64(single.Upper), band.Upper}} {
				require(t, math.Abs(p[0]-p[1]) <= 64*eps[float32]()*p[1], "precision")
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

// filterResponse evaluates the SOS transfer polynomial independently in float64.
// The Go response API is outside this row; these tests exercise only BandFilter.
func filterResponse[T Float](sos [][6]T, f, fs T) float64 {
	w := 2 * math.Pi * float64(f) / float64(fs)
	z := complex(math.Cos(w), -math.Sin(w))
	h := complex(1.0, 0)
	for _, row := range sos {
		h *= (complex(float64(row[0]), 0) + complex(float64(row[1]), 0)*z + complex(float64(row[2]), 0)*z*z) / (complex(float64(row[3]), 0) + complex(float64(row[4]), 0)*z + complex(float64(row[5]), 0)*z*z)
	}
	return 10 * math.Log10(real(h)*real(h)+imag(h)*imag(h))
}

func TestBandFilterOracleRows(t *testing.T) { filterReplay[float64](t); filterReplay[float32](t) }
func filterReplay[T Float](t *testing.T) {
	table := must(fixture.Read("../tests/data/band_filters.tsv"))
	r := report{}
	for _, row := range table.Rows {
		a := args[T](row[2])
		sos := make([][6]T, int(uintArg(a[5])))
		n, err := BandFilter(uintArg(a[0]), intArg(a[1]), uintArg(a[2]), a[3], sos)
		r.Rows++
		if row[3] != "-" {
			r.ErrorRows++
			require(t, matchesError(err, row[3]), "filter error: %v want %s", err, row[3])
			continue
		}
		require(t, err == nil, "filter: %v", err)
		if err != nil {
			continue
		}
		y, o := filterResponse(sos[:n], a[4], a[3]), num(row[4])
		bound := num(row[pick(is32[T](), 7, 6)]) * eps[T]() * num(row[5])
		require(t, within(math.Abs(y-o), bound), "filter %s: %g vs %g bound %g", row[2], y, o, bound)
		require(t, within(math.Abs(o-num(row[8])), 1e-5*num(row[5])), "filter route X")
	}
	t.Logf("BandFilter float32=%v: %+v", is32[T](), r)
	require(t, r.Rows == 45 && r.ErrorRows == 5, "filter counts %+v", r)
}

func TestBandFilterEdgesPeakAndStopband(t *testing.T) {
	filterProperties[float64](t, 1e-6)
	filterProperties[float32](t, 0.15)
}

func filterProperties[T Float](t *testing.T, tolerance float64) {
	for _, c := range [][4]int{{1, -5, 1, 44100}, {1, 3, 4, 48000}, {3, -15, 3, 44100}, {3, 9, 2, 44100}} {
		fs := T(c[3])
		sos := [5][6]T{}
		sos[4] = [6]T{7, 7, 7, 7, 7, 7}
		n := must(BandFilter(uint32(c[0]), int32(c[1]), uint32(c[2]), fs, sos[:]))
		require(t, n == c[2], "output length")
		for _, v := range sos[4] {
			require(t, math.Float64bits(float64(v)) == math.Float64bits(7), "unchanged tail")
		}
		for _, r := range sos[:n] {
			require(t, r[5] < 1, "stable poles")
		}
		band := must(BandEdges[T](uint32(c[0]), int32(c[1])))
		for _, edge := range []T{band.Lower, band.Upper} {
			db := filterResponse(sos[:n], edge, fs)
			require(t, math.Abs(db+10*math.Log10(2)) < tolerance, "edge response %g", db)
		}
		warp := func(f float64) float64 { return 2 * float64(fs) * math.Tan(math.Pi*f/float64(fs)) }
		peak := float64(fs) * math.Atan(math.Sqrt(warp(float64(band.Lower))*warp(float64(band.Upper)))/(2*float64(fs))) / math.Pi
		require(t, math.Abs(filterResponse(sos[:n], T(peak), fs)) < tolerance, "peak")
		for i := 1; i < 60; i++ {
			f := 10 * math.Pow(0.45*float64(fs)/10, float64(i)/60)
			require(t, filterResponse(sos[:n], T(f), fs) < tolerance, "stopband")
		}
	}
}
