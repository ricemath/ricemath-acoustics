package acoustics

import (
	"io/fs"
	"math"
	"os"
	"reflect"
	"regexp"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-acoustics-rust/go/internal/fixture"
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
	for i, name := range []string{"a_weighting", "c_weighting", "frequency_weighting"} {
		r := replay(t, readTable[T]("values"), name, calls[name])
		t.Logf("float32=%v %s: %+v", is32[T](), name, r)
		require(t, r.Rows == []int{28, 28, 14}[i] && r.ErrorRows == []int{4, 4, 2}[i], "%s: %+v", name, r)
	}
	for _, group := range []struct {
		file  string
		names []string
	}{
		{"weighted_bands", []string{"weighted_band_levels", "weighted_total_level"}},
		{"weighting_filters", []string{"weighting_filter", "sos_response_db", "sos_filter"}},
	} {
		table := must(fixture.Read("../tests/data/" + group.file + pick(is32[T](), "_f32", "") + ".tsv"))
		total := 0
		for _, name := range group.names {
			r := replay(t, table, name, calls[name])
			total += r.Rows
			t.Logf("float32=%v %s: %+v", is32[T](), name, r)
		}
		require(t, total == len(table.Rows), "%s missing rows", group.file)
		if group.file == "weighting_filters" {
			require(t, total == 380, "filter rows %d", total)
		}
	}
}

func TestFrequencyWeightingReplays(t *testing.T) {
	weightingReplays[float64](t)
	weightingReplays[float32](t)
}

func rustFunctionPorts() map[string]any {
	ports := map[string]any{
		"speed_of_sound_air":            SpeedOfSoundAir[float64],
		"air_density":                   AirDensity[float64],
		"molar_mass_humid_air":          MolarMassHumidAir[float64],
		"heat_capacity_ratio_humid_air": HeatCapacityRatioHumidAir[float64],
		"speed_of_sound_humid_air":      SpeedOfSoundHumidAir[float64],
		"humid_air_density":             HumidAirDensity[float64],
		"characteristic_impedance_air":  CharacteristicImpedanceAir[float64],
		"wavelength":                    Wavelength[float64],
		"exact_centre_frequency":        ExactCentreFrequency[float64],
		"band_edges":                    BandEdges[float64],
		"band_index":                    BandIndex[float64],
		"band_filter":                   BandFilter[float64],
		"clarity":                       Clarity[float64],
		"definition":                    Definition[float64],
		"centre_time":                   CentreTime[float64],
		"db_from_power_ratio":           DbFromPowerRatio[float64],
		"db_from_amplitude_ratio":       DbFromAmplitudeRatio[float64],
		"power_ratio_from_db":           PowerRatioFromDb[float64],
		"amplitude_ratio_from_db":       AmplitudeRatioFromDb[float64],
		"db_sum":                        DbSum[float64],
		"db_mean":                       DbMean[float64],
		"db_difference":                 DbDifference[float64],
		"schroeder_decay":               SchroederDecay[float64],
		"decay_time":                    DecayTime[float64],
		"decay_time_between":            DecayTimeBetween[float64],
		"equivalent_level":              EquivalentLevel[float64],
		"exposure_level":                ExposureLevel[float64],
		"exposure_level_from_leq":       ExposureLevelFromLeq[float64],
		"exceedance_level":              ExceedanceLevel[float64],
		"exponential_mean_squares":      ExponentialMeanSquares[float64],
		"max_time_weighted_level":       MaxTimeWeightedLevel[float64],
		"peak_level":                    PeakLevel[float64],
		"daily_exposure_level":          DailyExposureLevel[float64],
		"noise_dose":                    NoiseDose[float64],
		"allowed_duration":              AllowedDuration[float64],
		"dose_to_twa":                   DoseToTwa[float64],
		"mass_law_normal":               MassLawNormal[float64],
		"mass_law_diffuse":              MassLawDiffuse[float64],
		"critical_frequency":            CriticalFrequency[float64],
	}
	for name, call := range roomCalls[float64]() {
		ports[name] = call
	}
	for name, call := range weightingCalls[float64]() {
		ports[name] = call
	}
	return ports
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := rustFunctionPorts()
	found := map[string]bool{}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	for _, module := range []string{"air", "bands", "clarity", "db", "decay", "levels", "partition", "room", "weighting"} {
		source := string(must(fs.ReadFile(os.DirFS("../src"), module+".rs")))
		source, _, _ = strings.Cut(source, "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			found[match[1]] = true
		}
	}
	require(t, len(found) == 63 && len(ports) == len(found), "Rust=%d Go=%d", len(found), len(ports))
	for name := range found {
		require(t, ports[name] != nil && reflect.TypeOf(ports[name]).Kind() == reflect.Func, "missing Go function %s", name)
	}
	for name := range ports {
		require(t, found[name], "extra Go function %s", name)
	}
}
