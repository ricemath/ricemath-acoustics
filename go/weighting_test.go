package acoustics

import (
	"io/fs"
	"math"
	"reflect"
	"regexp"
	"runtime"
	"strings"
	"testing"
)

func weightingCalls[T Float]() map[string]func(string, []T) (T, error) {
	return map[string]func(string, []T) (T, error){
		"a_weighting": unary(AWeighting[T]), "c_weighting": unary(CWeighting[T]),
		"frequency_weighting": weighted(FrequencyWeighting[T]),
		"weighted_total_level": func(v string, a []T) (T, error) {
			return WeightedTotalLevel(weighting(v), uintArg(a[0]), intArg(a[1]), a[3:3+int(uintArg(a[2]))])
		},
		"weighted_band_levels": func(v string, a []T) (T, error) {
			result := make([]T, int(uintArg(a[2])))
			err := WeightedBandLevels(weighting(v), uintArg(a[0]), intArg(a[1]), a[3:3+len(result)], result)
			return result[0], err
		},
		"weighting_filter": func(v string, a []T) (T, error) {
			var sos [3][6]T
			_, err := WeightingFilter(weighting(v), a[0], sos[:int(uintArg(a[3]))])
			return sos[uintArg(a[1])][uintArg(a[2])], err
		},
		"sos_response_db": func(v string, a []T) (T, error) {
			var sos [3][6]T
			n := must(WeightingFilter(weighting(pick(v == "zero", "A", v)), a[0], sos[:]))
			if v == "zero" {
				sos[0][0], sos[0][1], sos[0][2] = 0, 0, 0
			}
			return SosResponseDb(sos[:n], a[1], a[0])
		},
		"sos_filter": filterFixture[T],
	}
}

func filterFixture[T Float](v string, a []T) (T, error) {
	var sos [3][6]T
	var state [3][2]T
	output, input := [2]T{}, [2]T{1, 1}
	must(WeightingFilter(WeightingA, a[0], sos[:]))
	switch v {
	case "sos":
		sos[0][3] = 2
	case "input":
		input[0] = T(math.NaN())
	case "overflow":
		sos[0][0], input[0] = T(pick(is32[T](), float64(math.MaxFloat32), math.MaxFloat64)), T(pick(is32[T](), float64(math.MaxFloat32), math.MaxFloat64))
	}
	err := SosFilter(sos[:], state[:pick(v == "state", 2, 3)], input[:], output[:pick(v == "out", 1, 2)])
	return output[0], err
}

func weightingReplays[T Float](t *testing.T) {
	calls := weightingCalls[T]()
	for _, group := range []struct {
		file, names string
		rows        int
	}{
		{"values", "a_weighting c_weighting frequency_weighting", 70},
		{"weighted_bands", "weighted_band_levels weighted_total_level", 0},
		{"weighting_filters", "weighting_filter sos_response_db sos_filter", 380},
	} {
		table := readTable[T](t, "values")
		if group.file != "values" {
			table = repoTable(t, "tests/data/"+group.file+pick(is32[T](), "_f32", "")+".tsv")
		}
		total := 0
		for _, name := range strings.Fields(group.names) {
			r := replay(t, table, name, calls[name])
			total += r.Rows
			t.Logf("float32=%v %s: %+v", is32[T](), name, r)
		}
		require(t, total == pick(group.rows > 0, group.rows, len(table.Rows)), "%s missing rows: %d", group.file, total)
	}
	input, output := []T{1, -2, 3}, make([]T, 3)
	state := [][2]T{{0, 0}}
	require(t, SosFilter([][6]T{{1, 0, 0, 1, 0, 0}}, state, input, output) == nil && reflect.DeepEqual(input, output), "identity SOS")
	require(t, SosFilter[T](nil, nil, input, input) == nil && reflect.DeepEqual(input, output), "Z in-place bypass")
}

func TestFrequencyWeightingReplays(t *testing.T) {
	weightingReplays[float64](t)
	weightingReplays[float32](t)
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{}
	boundary := regexp.MustCompile(`([a-z0-9])([A-Z])`)
	for _, call := range []any{
		SpeedOfSoundAir[float64], AirDensity[float64], MolarMassHumidAir[float64], HeatCapacityRatioHumidAir[float64],
		SpeedOfSoundHumidAir[float64], HumidAirDensity[float64], CharacteristicImpedanceAir[float64], Wavelength[float64],
		ExactCentreFrequency[float64], BandEdges[float64], BandIndex[float64], BandFilter[float64],
		Clarity[float64], Definition[float64], CentreTime[float64], DbFromPowerRatio[float64],
		DbFromAmplitudeRatio[float64], PowerRatioFromDb[float64], AmplitudeRatioFromDb[float64], DbSum[float64],
		DbMean[float64], DbDifference[float64], SchroederDecay[float64], DecayTime[float64],
		DecayTimeBetween[float64], EquivalentLevel[float64], ExposureLevel[float64], ExposureLevelFromLeq[float64],
		ExceedanceLevel[float64], ExponentialMeanSquares[float64], MaxTimeWeightedLevel[float64], PeakLevel[float64],
		DailyExposureLevel[float64], NoiseDose[float64], AllowedDuration[float64], DoseToTwa[float64],
		MassLawNormal[float64], MassLawDiffuse[float64], CriticalFrequency[float64],
	} {
		name := runtime.FuncForPC(reflect.ValueOf(call).Pointer()).Name()
		name, _, _ = strings.Cut(name, "[")
		name = name[strings.LastIndex(name, ".")+1:]
		ports[strings.ToLower(boundary.ReplaceAllString(name, "${1}_${2}"))] = call
	}
	for name, call := range roomCalls[float64]() {
		ports[name] = call
	}
	for name, call := range weightingCalls[float64]() {
		ports[name] = call
	}
	found := map[string]bool{}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	for _, module := range []string{"air", "bands", "clarity", "db", "decay", "levels", "partition", "room", "weighting"} {
		source := string(must(fs.ReadFile(repoDir(t, "src"), module+".rs")))
		source, _, _ = strings.Cut(source, "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			// The uncertain forms of Rust are not in this language yet.
			if strings.HasSuffix(match[1], "_u") || strings.HasSuffix(match[1], "_u_f") ||
				strings.HasSuffix(match[1], "_propagate") || strings.HasSuffix(match[1], "_propagate_f") {
				continue
			}
			found[match[1]] = true
		}
	}
	require(t, len(found) == 63 && len(ports) == len(found), "Rust=%d Go=%d", len(found), len(ports))
	for name := range found {
		require(t, ports[name] != nil && reflect.TypeOf(ports[name]).Kind() == reflect.Func, "missing Go function %s", name)
	}
}
