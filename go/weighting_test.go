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

// pendingGo lists the uncertain forms of Rust (the suffixes _u and _propagate) that Go does not have yet.
// The Go row for uncertain numbers empties it. The test fails when a Rust function is missing in Go
// and not in the list, and when a name in the list has a Go function or is no longer in Rust.
var pendingGo = map[string]bool{}

func init() {
	for _, name := range []string{
		"a_weighting_propagate", "a_weighting_u",
		"c_weighting_propagate", "c_weighting_u",
		"direct_reverberant_level_propagate",
		"direct_reverberant_level_u",
		"eyring_mean_coefficient_propagate", "eyring_mean_coefficient_u",
		"eyring_reverberation_time_propagate", "eyring_reverberation_time_u", "frequency_weighting_propagate",
		"frequency_weighting_u",
		"mass_law_diffuse_propagate", "mass_law_diffuse_u",
		"mass_law_normal_propagate", "mass_law_normal_u",
		"sabine_absorption_area_propagate",
		"sabine_absorption_area_u",
		"schroeder_frequency_propagate", "schroeder_frequency_u",
	} {
		pendingGo[name] = true
	}
}

var portBoundary = regexp.MustCompile(`([a-z0-9])([A-Z])`)

// goPortName gives the Rust snake_case name of a Go function value.
func goPortName(call any) string {
	name := runtime.FuncForPC(reflect.ValueOf(call).Pointer()).Name()
	name, _, _ = strings.Cut(name, "[")
	name = name[strings.LastIndex(name, ".")+1:]
	return strings.ToLower(portBoundary.ReplaceAllString(name, "${1}_${2}"))
}

// smoothUncertainCalls lists the U and Propagate forms of the smooth function group.
func smoothUncertainCalls() []any {
	return []any{
		AirDensityU[float64], AirDensityPropagate[float64],
		AllowedDurationU[float64], AllowedDurationPropagate[float64],
		AmplitudeRatioFromDbU[float64], AmplitudeRatioFromDbPropagate[float64],
		CharacteristicImpedanceAirU[float64], CharacteristicImpedanceAirPropagate[float64],
		CriticalDistanceU[float64], CriticalDistancePropagate[float64],
		CriticalFrequencyU[float64], CriticalFrequencyPropagate[float64],
		DbDifferenceU[float64], DbDifferencePropagate[float64],
		DbFromAmplitudeRatioU[float64], DbFromAmplitudeRatioPropagate[float64],
		DbFromPowerRatioU[float64], DbFromPowerRatioPropagate[float64],
		DoseToTwaU[float64], DoseToTwaPropagate[float64],
		ExposureLevelFromLeqU[float64], ExposureLevelFromLeqPropagate[float64],
		HeatCapacityRatioHumidAirU[float64], HeatCapacityRatioHumidAirPropagate[float64],
		HumidAirDensityU[float64], HumidAirDensityPropagate[float64],
		MeanFreePathU[float64], MeanFreePathPropagate[float64],
		ModalDensityU[float64], ModalDensityPropagate[float64],
		ModeCountU[float64], ModeCountPropagate[float64],
		MolarMassHumidAirU[float64], MolarMassHumidAirPropagate[float64],
		PowerRatioFromDbU[float64], PowerRatioFromDbPropagate[float64],
		RoomConstantU[float64], RoomConstantPropagate[float64],
		SabineReverberationTimeU[float64], SabineReverberationTimePropagate[float64],
		SpeedOfSoundAirU[float64], SpeedOfSoundAirPropagate[float64],
		SpeedOfSoundHumidAirU[float64], SpeedOfSoundHumidAirPropagate[float64],
		WavelengthU[float64], WavelengthPropagate[float64],
	}
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{}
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
		AirDensityU[float64], AirDensityPropagate[float64],
		AllowedDurationU[float64], AllowedDurationPropagate[float64],
		AmplitudeRatioFromDbU[float64], AmplitudeRatioFromDbPropagate[float64],
		CharacteristicImpedanceAirU[float64], CharacteristicImpedanceAirPropagate[float64],
		CriticalDistanceU[float64], CriticalDistancePropagate[float64],
		CriticalFrequencyU[float64], CriticalFrequencyPropagate[float64],
		DbDifferenceU[float64], DbDifferencePropagate[float64],
		DbFromAmplitudeRatioU[float64], DbFromAmplitudeRatioPropagate[float64],
		DbFromPowerRatioU[float64], DbFromPowerRatioPropagate[float64],
		DoseToTwaU[float64], DoseToTwaPropagate[float64],
		ExposureLevelFromLeqU[float64], ExposureLevelFromLeqPropagate[float64],
		HeatCapacityRatioHumidAirU[float64], HeatCapacityRatioHumidAirPropagate[float64],
		HumidAirDensityU[float64], HumidAirDensityPropagate[float64],
		MeanFreePathU[float64], MeanFreePathPropagate[float64],
		ModalDensityU[float64], ModalDensityPropagate[float64],
		ModeCountU[float64], ModeCountPropagate[float64],
		MolarMassHumidAirU[float64], MolarMassHumidAirPropagate[float64],
		PowerRatioFromDbU[float64], PowerRatioFromDbPropagate[float64],
		RoomConstantU[float64], RoomConstantPropagate[float64],
		SabineReverberationTimeU[float64], SabineReverberationTimePropagate[float64],
		SpeedOfSoundAirU[float64], SpeedOfSoundAirPropagate[float64],
		SpeedOfSoundHumidAirU[float64], SpeedOfSoundHumidAirPropagate[float64],
		WavelengthU[float64], WavelengthPropagate[float64],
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
	rustUncertain := map[string]bool{}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)
	macroForms := regexp.MustCompile(`(?m)^u_forms!\(\n\s+"[a-z]+",\n\s+[a-z0-9_]+,\n\s+([a-z0-9_]+),\n\s+([a-z0-9_]+),`)
	for _, module := range []string{"air", "bands", "clarity", "db", "decay", "levels", "partition", "room", "weighting"} {
		source := string(must(fs.ReadFile(repoDir(t, "src"), module+".rs")))
		source, _, _ = strings.Cut(source, "#[cfg(test)]")
		// A macro `u_forms!` writes the `_u` and `_propagate` forms of a function: its call names them.
		for _, match := range macroForms.FindAllStringSubmatch(source, -1) {
			rustUncertain[match[1]] = true
			rustUncertain[match[2]] = true
		}
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			if strings.HasSuffix(match[1], "_u") || strings.HasSuffix(match[1], "_propagate") {
				rustUncertain[match[1]] = true
				continue
			}
			found[match[1]] = true
		}
	}
	plainPorts := 0
	for name := range ports {
		if !strings.HasSuffix(name, "_u") && !strings.HasSuffix(name, "_propagate") {
			plainPorts++
		}
	}
	require(t, len(found) == 63 && plainPorts == len(found), "Rust=%d Go=%d", len(found), plainPorts)
	for name := range found {
		require(t, ports[name] != nil && reflect.TypeOf(ports[name]).Kind() == reflect.Func, "missing Go function %s", name)
	}
	// Every Rust function with uncertainty must have a Go function or be named in pendingGo.
	for name := range rustUncertain {
		_, inGo := ports[name]
		require(t, inGo || pendingGo[name], "missing Go function %s", name)
	}
	for name := range pendingGo {
		_, inGo := ports[name]
		require(t, rustUncertain[name] && !inGo, "pendingGo has %s, which Go has or Rust has not", name)
	}
}
