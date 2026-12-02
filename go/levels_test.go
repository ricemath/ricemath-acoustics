package acoustics

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-acoustics-rust/go/internal/fixture"
)

func TestEquivalentLevelExposureLevelExceedanceLevelDailyExposureLevelNoiseDoseAllowedDurationDoseToTwaExponentialMeanSquaresReplay(t *testing.T) {
	levelsReplay[float64](t)
	levelsReplay[float32](t)
}

func levelsReplay[T Float](t *testing.T) {
	for _, set := range []struct {
		file string
		rows int
	}{{"values", 102}, {"noise_dose", 241}, {"time_weighting", 197}} {
		table := readTable[T]("values")
		if set.file != "values" {
			table = must(fixture.Read("../tests/data/" + set.file + pick(is32[T](), "_f32", "") + ".tsv"))
		}
		counts := map[string]report{}
		for _, row := range table.Rows {
			name, variant, list := row[0], row[1], row[2]
			call, ok := map[string]func(string, []T) (T, error){
				"equivalent_level": sliceUnary(EquivalentLevel[T]), "exposure_level": sliceBinary(ExposureLevel[T]),
				"exposure_level_from_leq": binary(ExposureLevelFromLeq[T]), "exceedance_level": sliceUnary(ExceedanceLevel[T]),
				"allowed_duration": quaternary(AllowedDuration[T]), "dose_to_twa": ternary(DoseToTwa[T]),
			}[name]
			if set.file == "values" && !ok {
				continue
			}
			if set.file == "noise_dose" {
				groups := strings.Split(strings.ReplaceAll(list, "_", "-"), ";")
				a := make([][]T, len(groups))
				for i, g := range groups {
					a[i] = args[T](strings.ReplaceAll(g, ",", ";"))
				}
				switch name {
				case "daily_exposure_level":
					call = func(_ string, _ []T) (T, error) { return DailyExposureLevel(a[0], a[1], a[2][0]) }
				case "noise_dose":
					call = func(_ string, _ []T) (T, error) { return NoiseDose(a[0], a[1], a[2][0], a[3][0], a[4][0], a[5][0]) }
				}
				list = strings.ReplaceAll(list, ",", ";")
				if name == "daily_exposure_level" || name == "noise_dose" {
					list = "-"
				}
			}
			if set.file == "time_weighting" {
				if row[table.Col("error")] == "InvalidInput:out" {
					variant = "short:" + variant
				}
				call = func(v string, a []T) (T, error) { return timeFixture(name, v, a) }
			}
			copyRow := append([]string(nil), row...)
			copyRow[1], copyRow[2] = variant, list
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
			total += r.Rows
		}
		require(t, total == set.rows, "%s rows %d", set.file, total)
	}
}

func timeFixture[T Float](name, v string, a []T) (T, error) {
	p := make([]T, uintArg(a[3]))
	for i := uintArg(a[4]); i < uintArg(a[5]); i++ {
		p[i] = a[6:][int(i)%len(a[6:])]
	}
	switch name {
	case "peak_level":
		return PeakLevel(p, a[2])
	case "max_time_weighted_level":
		return MaxTimeWeightedLevel(p, a[0], a[1], a[2])
	default:
		index, short := strings.CutPrefix(v, "short:")
		at := must(strconv.Atoi(index))
		out := make([]T, pick(short, at, len(p)))
		if err := ExponentialMeanSquares(p, a[0], a[1], out); err != nil {
			return 0, err
		}
		return out[at], nil
	}
}

func TestEquivalentLevelErrorsAndArgumentOrder(t *testing.T) {
	for _, c := range []struct {
		p    []float64
		ref  float64
		want string
	}{
		{nil, 0, "InvalidInput:pressures"}, {[]float64{math.Inf(1)}, 0, "InvalidInput:pressures"},
		{[]float64{0}, 0, "InvalidInput:reference"}, {[]float64{0}, 1, "NoValue"},
	} {
		_, err := EquivalentLevel(c.p, c.ref)
		require(t, matchesError(err, c.want), "%s: %v", c.want, err)
		var invalid *InvalidInputError
		if strings.HasPrefix(c.want, "InvalidInput:") {
			require(t, errors.As(err, &invalid) && invalid.Name == strings.TrimPrefix(c.want, "InvalidInput:"), "typed error: %v", err)
		}
	}
}
