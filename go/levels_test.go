package acoustics

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-acoustics-rust/go/internal/fixture"
)

func TestEquivalentLevelExposureLevelExceedanceLevelReplay(t *testing.T) {
	levelsReplay[float64](t)
	levelsReplay[float32](t)
}

func levelsReplay[T Float](t *testing.T) {
	table := readTable[T]("values")
	cases := []struct {
		name      string
		call      func(string, []T) (T, error)
		rows, bad int
	}{
		{"equivalent_level", sliceUnary(EquivalentLevel[T]), 24, 8},
		{"exposure_level", sliceBinary(ExposureLevel[T]), 45, 13},
		{"exposure_level_from_leq", binary(ExposureLevelFromLeq[T]), 10, 6},
		{"exceedance_level", sliceUnary(ExceedanceLevel[T]), 23, 5},
	}
	for _, c := range cases {
		r := replay(t, table, c.name, c.call)
		t.Logf("float32=%v %s: %+v", is32[T](), c.name, r)
		require(t, r.Rows == c.rows && r.ErrorRows == c.bad, "counts: %+v", r)
	}
}

func TestDailyExposureLevelNoiseDoseAllowedDurationDoseToTwaReplay(t *testing.T) {
	doseReplay[float64](t)
	doseReplay[float32](t)
}

func doseReplay[T Float](t *testing.T) {
	table := must(fixture.Read("../tests/data/noise_dose" + pick(is32[T](), "_f32", "") + ".tsv"))
	// Adapt the grouped interval syntax to the shared replay helper without changing values.
	for _, row := range table.Rows {
		row[table.Col("args")] = strings.ReplaceAll(row[table.Col("args")], "_", "-")
	}
	// Replay each grouped row separately so empty and unequal slices retain their boundaries.
	counts := map[string]report{}
	for _, row := range table.Rows {
		name := row[0]
		groups := strings.Split(row[2], ";")
		a := make([][]T, len(groups))
		for i, g := range groups {
			a[i] = args[T](strings.ReplaceAll(g, ",", ";"))
		}
		var call func(string, []T) (T, error)
		switch name {
		case "allowed_duration":
			call = quaternary(AllowedDuration[T])
		case "dose_to_twa":
			call = ternary(DoseToTwa[T])
		}
		if name == "daily_exposure_level" {
			call = func(_ string, _ []T) (T, error) { return DailyExposureLevel(a[0], a[1], a[2][0]) }
		}
		if name == "noise_dose" {
			call = func(_ string, _ []T) (T, error) { return NoiseDose(a[0], a[1], a[2][0], a[3][0], a[4][0], a[5][0]) }
		}
		copyRow := append([]string(nil), row...)
		copyRow[2] = strings.ReplaceAll(row[2], ",", ";")
		// Grouped empty slices use '-', which the scalar parser cannot consume.
		if name == "daily_exposure_level" || name == "noise_dose" {
			copyRow[2] = "-"
		}
		r := replay(t, &fixture.Table{Columns: table.Columns, Rows: [][]string{copyRow}}, name, call)
		c := counts[name]
		c.Rows += r.Rows
		c.ErrorRows += r.ErrorRows
		c.XRows += r.XRows
		c.Worst = math.Max(c.Worst, r.Worst)
		counts[name] = c
	}
	total := 0
	for name, r := range counts {
		t.Logf("float32=%v %s: %+v", is32[T](), name, r)
		require(t, r.Rows >= 40 && r.ErrorRows >= 10 && r.XRows >= 35, "counts: %+v", r)
		total += r.Rows
	}
	require(t, total == 241, "dose rows %d", total)
}

func TestExponentialMeanSquaresMaxTimeWeightedLevelPeakLevelReplay(t *testing.T) {
	timeReplay[float64](t)
	timeReplay[float32](t)
}

func timeReplay[T Float](t *testing.T) {
	table := must(fixture.Read("../tests/data/time_weighting" + pick(is32[T](), "_f32", "") + ".tsv"))
	for _, row := range table.Rows {
		if row[table.Col("error")] == "InvalidInput:out" {
			row[table.Col("variant")] = "short:" + row[table.Col("variant")]
		}
	}
	cases := []struct {
		name      string
		rows, bad int
	}{{"exponential_mean_squares", 73, 13}, {"max_time_weighted_level", 56, 16}, {"peak_level", 68, 8}}
	for _, c := range cases {
		call := func(v string, a []T) (T, error) {
			p := make([]T, uintArg(a[3]))
			start, end := uintArg(a[4]), uintArg(a[5])
			block := a[6:]
			for i := start; i < end; i++ {
				p[i] = block[int(i)%len(block)]
			}
			switch c.name {
			case "peak_level":
				return PeakLevel(p, a[2])
			case "max_time_weighted_level":
				return MaxTimeWeightedLevel(p, a[0], a[1], a[2])
			default:
				index, short := strings.CutPrefix(v, "short:")
				at := must(strconv.Atoi(index))
				n := len(p)
				if short {
					n = at
				}
				out := make([]T, n)
				err := ExponentialMeanSquares(p, a[0], a[1], out)
				if err != nil {
					return 0, err
				}
				return out[at], nil
			}
		}
		r := replay(t, table, c.name, call)
		t.Logf("float32=%v %s: %+v", is32[T](), c.name, r)
		require(t, r.Rows == c.rows && r.ErrorRows == c.bad, "counts: %+v", r)
	}
}

func TestEquivalentLevelConstantPressureAndExposureLevelDuration(t *testing.T) {
	for _, p := range []float64{-0.2, 0.01, 2} {
		require(t, near(must(EquivalentLevel([]float64{p, p, p, p}, 2e-5)), 20*math.Log10(math.Abs(p)/2e-5), 16), "constant pressure")
	}
	p := []float64{0.1, -0.3, 0.2, -0.5}
	repeated := append(append([]float64(nil), p...), p...)
	require(t, near(must(EquivalentLevel(p, 2e-5)), must(EquivalentLevel(repeated, 2e-5)), 8), "repeated")
	for _, fs := range []float64{1, 8, 48000} {
		require(t, math.Abs(must(ExposureLevel(p, fs, 2e-5))-must(ExposureLevelFromLeq(must(EquivalentLevel(p, 2e-5)), 4/fs))) <= 1e-12, "duration")
	}
}

func TestExceedanceLevelExtremaAndMonotonicity(t *testing.T) {
	levels := []float64{20, -10, 80, 40, 40}
	for _, c := range []struct{ p, w float64 }{{0, 80}, {100, -10}, {20, 80}, {20.01, 40}} {
		require(t, math.Float64bits(must(ExceedanceLevel(levels, c.p))) == math.Float64bits(c.w), "rank")
	}
	previous := math.Inf(1)
	for n := 0; n <= 100; n += 10 {
		current := must(ExceedanceLevel(levels, float64(n)))
		require(t, current <= previous, "monotonic")
		previous = current
	}
	for i := 1; i < len(levels); i++ {
		require(t, levels[i-1] >= levels[i], "sorted")
	}
}

func TestEquivalentLevelErrorsAndArgumentOrder(t *testing.T) {
	cases := []struct {
		call func() (float64, error)
		want string
	}{
		{func() (float64, error) { return EquivalentLevel([]float64{0}, 2e-5) }, "NoValue"},
		{func() (float64, error) { return ExposureLevel([]float64{0}, 48000, 2e-5) }, "NoValue"},
		{func() (float64, error) { return ExceedanceLevel([]float64{}, 50) }, "InvalidInput:levels"},
		{func() (float64, error) { return ExposureLevel([]float64{math.NaN()}, 0, 0) }, "InvalidInput:pressures"},
		{func() (float64, error) { return ExposureLevel([]float64{0}, 0, 0) }, "InvalidInput:sample_rate"},
		{func() (float64, error) { return EquivalentLevel([]float64{0}, 0) }, "InvalidInput:reference"},
		{func() (float64, error) { return ExposureLevelFromLeq(math.NaN(), 0) }, "InvalidInput:leq"},
	}
	for _, c := range cases {
		_, err := c.call()
		require(t, matchesError(err, c.want), "%s: %v", c.want, err)
	}
	levels := []float64{1, 3, 2}
	_, err := ExceedanceLevel(levels, math.NaN())
	require(t, matchesError(err, "InvalidInput:percent") && math.Float64bits(levels[0]) == math.Float64bits(1) && math.Float64bits(levels[1]) == math.Float64bits(3) && math.Float64bits(levels[2]) == math.Float64bits(2), "unchanged")
	var invalid *InvalidInputError
	_, err = EquivalentLevel([]float64{math.Inf(1)}, 0)
	require(t, errors.As(err, &invalid) && invalid.Name == "pressures", "typed error: %v", err)
}

func TestExponentialMeanSquaresProperties(t *testing.T) {
	timeProperties[float64](t)
	timeProperties[float32](t)
}

func timeProperties[T Float](t *testing.T) {
	for _, tau := range []T{0.125, 1} {
		p := make([]T, 64)
		for i := range p {
			p[i] = 0.5
		}
		out := make([]T, 64)
		require(t, ExponentialMeanSquares(p, 8000, tau, out) == nil, "series")
		g := -math.Expm1(-1 / (8000 * float64(tau)))
		rest := 1.0
		for _, y := range out {
			rest *= 1 - g
			require(t, math.Abs(float64(y)-0.25*(1-rest)) <= 64*eps[T]()*0.25, "closed form")
		}
	}
}

func TestMaxTimeWeightedLevelDoublingAndLargePressures(t *testing.T) {
	p := []float64{0.1, -0.3, 0.2, -0.5, 0, 0.4}
	d := make([]float64, len(p))
	for i, v := range p {
		d[i] = 2 * v
	}
	for _, tau := range []float64{0.125, 1} {
		base := must(MaxTimeWeightedLevel(p, 48000, tau, 2e-5))
		rise := must(MaxTimeWeightedLevel(d, 48000, tau, 2e-5))
		require(t, math.Abs(rise-base-20*math.Log10(2)) <= 1e-12, "doubling")
		require(t, math.Abs(must(PeakLevel(d, 2e-5))-must(PeakLevel(p, 2e-5))-20*math.Log10(2)) <= 1e-12, "peak doubling")
		require(t, must(PeakLevel(p, 2e-5)) >= base, "peak")
	}
	large := []float32{1e20, 1e20, 1e20, 1e20}
	_, err := MaxTimeWeightedLevel(large, 8, 1, 1)
	require(t, err == nil, "scaled")
	out := []float32{7, 7, 7, 7, 7}
	require(t, errors.Is(ExponentialMeanSquares(large, 8, 1, out), ErrNoValue), "overflow")
	require(t, ExponentialMeanSquares([]float32{0, 0, 0, 0}, 8, 1, out) == nil, "zero")
	for i, v := range out {
		require(t, math.Float32bits(v) == math.Float32bits(pick(i == 4, float32(7), float32(0))), "tail")
	}
}

func TestAllowedDurationDailyExposureLevelDoseToTwaProperties(t *testing.T) {
	doseProperties[float64](t)
	doseProperties[float32](t)
}

func doseProperties[T Float](t *testing.T) {
	for _, q := range []T{3, 4, 5} {
		dose := must(NoiseDose([]T{85}, []T{8}, 85, 8, q, 85))
		require(t, near(dose, 100, 32) && near(must(DoseToTwa(dose, 85, q)), 85, 32), "criterion")
		require(t, near(must(AllowedDuration(T(85), 85, 8, q)), 2*must(AllowedDuration(85+q, 85, 8, q)), 32), "halving")
	}
	levels, times := []T{70, 85, 94}, []T{2, 3, 0.5}
	q := 10 * log10(T(2))
	dose := must(NoiseDose(levels, times, 85, 8, q, 0))
	require(t, near(must(DoseToTwa(dose, 85, q)), must(DailyExposureLevel(levels, times, 8)), 128), "energy exchange")
}
