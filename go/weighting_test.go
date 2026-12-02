package acoustics

import (
	"errors"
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

func weightingProperties[T Float](t *testing.T) {
	f := fromF64[T]
	for _, call := range []func(T) (T, error){AWeighting[T], CWeighting[T]} {
		require(t, math.Abs(float64(must(call(f(1000))))) <= 1e-3, "1 kHz reference")
		for _, x := range []float64{0, -1, math.NaN(), math.Inf(1), math.Inf(-1)} {
			var invalid *InvalidInputError
			_, err := call(f(x))
			require(t, errors.As(err, &invalid) && invalid.Name == "frequency", "frequency %v: %v", x, err)
		}
	}
	for i := range 40 {
		hz := 10 * math.Pow(2000, float64(i)/39)
		if i == 39 {
			hz = 20000
		}
		a, c := must(AWeighting(f(hz))), must(CWeighting(f(hz)))
		require(t, pick(hz < 999.9, c >= a-f(1e-9), a >= c-f(1e-9)), "curve crossing %g", hz)
		for _, w := range []Weighting{WeightingA, WeightingC, WeightingZ} {
			y := must(FrequencyWeighting(w, f(hz)))
			require(t, math.Float64bits(float64(y)) == math.Float64bits(float64([]T{a, c, 0}[int(w)])), "dispatch bits")
			require(t, math.Abs(float64(y)-must(FrequencyWeighting(w, float64(f(hz))))) <= 1e-4, "precision agreement")
		}
	}
	for _, hz := range []float64{1e-30, 1, 1e30} {
		require(t, math.Float64bits(float64(must(FrequencyWeighting(WeightingZ, f(hz))))) == 0, "Z bits")
	}
	for i, call := range []func(T) (T, error){AWeighting[T], CWeighting[T]} {
		delta := must(call(f(1e-2))) - must(call(f(1e-3)))
		require(t, math.Abs(float64(delta)-[]float64{80, 40}[i]) <= 0.01, "low slope")
		delta = must(call(f(1e6))) - must(call(f(1e7)))
		require(t, math.Abs(float64(delta)-40) <= 0.01, "high slope")
	}
}

func TestAWeightingCWeightingProperties(t *testing.T) {
	weightingProperties[float64](t)
	weightingProperties[float32](t)
}

func TestWeightedBandLevelsWeightedTotalLevelProperties(t *testing.T) {
	levels := []float64{-12, 3, 8}
	total := must(WeightedTotalLevel(WeightingZ, 3, -1, levels))
	require(t, math.Abs(total-must(DbSum(levels))) < 1e-12, "Z energy sum")
	shifted := must(WeightedTotalLevel(WeightingZ, 3, -1, []float64{5, 20, 25}))
	require(t, math.Abs(shifted-total-17) < 1e-12 && total >= 8, "shift and maximum")
	require(t, math.Abs(must(WeightedTotalLevel(WeightingZ, 3, 0, []float64{4}))-4) < 1e-12, "singleton")
	require(t, matchesError(WeightedBandLevels(WeightingZ, 0, 0, levels, nil), "InvalidInput:fraction"), "fraction first")
	require(t, matchesError(WeightedBandLevels(WeightingZ, 3, 0, levels, nil), "InvalidInput:out"), "short out")
	_, err := WeightedTotalLevel[float64](WeightingZ, 3, 0, nil)
	require(t, matchesError(err, "InvalidInput:band_levels"), "empty spectrum")
}

func weightingFilterProperties[T Float](t *testing.T) {
	for _, w := range []Weighting{WeightingA, WeightingC} {
		for _, rate := range []int{8000, 44100, 48000, 96000} {
			var sos [4][6]T
			sos[3] = [6]T{9, 9, 9, 9, 9, 9}
			n := must(WeightingFilter(w, T(rate), sos[:]))
			require(t, sos[3] == [6]T{9, 9, 9, 9, 9, 9}, "design suffix")
			rows, fs := sos[:n], T(rate)
			response := must(SosResponseDb(rows, T(1000), fs))
			require(t, math.Abs(float64(response-must(FrequencyWeighting(w, T(1000))))) <= 2048*eps[T](), "normalization")
			for _, hz := range []T{100, 200, 300} {
				require(t, math.Abs(float64(must(SosResponseDb(rows, hz, fs))-must(FrequencyWeighting(w, hz)))) <= 0.5, "low response")
			}
			input, output, streamed := make([]T, rate), make([]T, rate), make([]T, rate)
			for i := range input {
				input[i] = sin(T(T(T(2)*T(math.Pi))*T(1000)) * T(i) / fs)
			}
			var state, splitState [3][2]T
			require(t, SosFilter(rows, state[:], input, output) == nil, "sine filter")
			split := rate / 2
			require(t, SosFilter(rows, splitState[:], input[:split], streamed[:split]) == nil, "first block")
			require(t, SosFilter(rows, splitState[:], input[split:], streamed[split:]) == nil, "second block")
			require(t, reflect.DeepEqual(output, streamed) && state == splitState, "streaming exact")
			eo, ei := 0.0, 0.0
			for i := split; i < rate; i++ {
				eo += float64(output[i]) * float64(output[i])
				ei += float64(input[i]) * float64(input[i])
			}
			require(t, math.Abs(10*math.Log10(eo/ei)-float64(response)) <= 0.002, "sine magnitude")
		}
	}
	var sos [3][6]T
	for i := range sos {
		sos[i] = [6]T{1, 1, 1, 1, 1, 1}
	}
	before := sos
	require(t, must(WeightingFilter(WeightingZ, T(1), sos[:])) == 0 && sos == before, "Z leaves coefficients")
	input, output := []T{1, -1, 3}, []T{0, 0, 0, 9}
	require(t, SosFilter[T](nil, nil, input, output) == nil && reflect.DeepEqual(input, output[:3]) && output[3] == 9, "Z bypass and suffix")
}

func TestWeightingFilterSosResponseDbSosFilterProperties(t *testing.T) {
	weightingFilterProperties[float64](t)
	weightingFilterProperties[float32](t)
}

func rustFunctionPorts() map[string]any {
	return map[string]any{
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
		"absorption_area":               AbsorptionArea[float64],
		"mean_absorption_coefficient":   MeanAbsorptionCoefficient[float64],
		"sabine_reverberation_time":     SabineReverberationTime[float64],
		"eyring_reverberation_time":     EyringReverberationTime[float64],
		"sabine_absorption_area":        SabineAbsorptionArea[float64],
		"eyring_mean_coefficient":       EyringMeanCoefficient[float64],
		"millington_reverberation_time": MillingtonReverberationTime[float64],
		"room_constant":                 RoomConstant[float64],
		"critical_distance":             CriticalDistance[float64],
		"direct_reverberant_level":      DirectReverberantLevel[float64],
		"schroeder_frequency":           SchroederFrequency[float64],
		"rectangular_mode_frequency":    RectangularModeFrequency[float64],
		"mode_count":                    ModeCount[float64],
		"modal_density":                 ModalDensity[float64],
		"mean_free_path":                MeanFreePath[float64],
		"fitzroy_reverberation_time":    FitzroyReverberationTime[float64],
		"a_weighting":                   AWeighting[float64],
		"c_weighting":                   CWeighting[float64],
		"frequency_weighting":           FrequencyWeighting[float64],
		"weighting_filter":              WeightingFilter[float64],
		"sos_response_db":               SosResponseDb[float64],
		"sos_filter":                    SosFilter[float64],
		"weighted_band_levels":          WeightedBandLevels[float64],
		"weighted_total_level":          WeightedTotalLevel[float64],
	}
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

func TestSosFilterSosResponseDbValidationAndMutation(t *testing.T) {
	identity := [][6]float64{{1, 0, 0, 1, 0, 0}}
	for _, tc := range []struct {
		rows  [][6]float64
		state [][2]float64
		input []float64
		size  int
		want  string
	}{
		{[][6]float64{{1, 0, 0, 2, 0, 0}}, nil, []float64{math.NaN()}, 0, "sos"},
		{[][6]float64{{1, 0, 0, 1, math.Inf(1), 0}}, nil, nil, 0, "sos"},
		{identity, nil, []float64{math.NaN()}, 0, "state"},
		{identity, [][2]float64{{math.NaN(), 0}}, nil, 0, "state"},
		{identity, [][2]float64{{0, 0}}, []float64{math.NaN()}, 0, "input"},
		{identity, [][2]float64{{0, 0}}, []float64{1}, 0, "out"},
	} {
		output := make([]float64, tc.size)
		require(t, matchesError(SosFilter(tc.rows, tc.state, tc.input, output), "InvalidInput:"+tc.want), "validation order %s", tc.want)
	}
	for _, tc := range []struct {
		rows   [][6]float64
		hz, fs float64
		want   string
	}{
		{[][6]float64{{1, 0, 0, 2, 0, 0}}, 0, 0, "sos"},
		{identity, 0, 0, "frequency"},
		{identity, 1, 0, "sample_rate"},
		{identity, 24000, 48000, "frequency"},
	} {
		_, err := SosResponseDb(tc.rows, tc.hz, tc.fs)
		require(t, matchesError(err, "InvalidInput:"+tc.want), "response validation %s", tc.want)
	}
	state := [][2]float64{{0, 0}, {math.NaN(), math.NaN()}}
	input := []float64{1, -2, 3}
	require(t, SosFilter(identity, state, input, input) == nil && reflect.DeepEqual(input, []float64{1, -2, 3}), "in-place and inactive state")
	// Overflow in the second state calculation must not commit the first update.
	state[0] = [2]float64{2, 3}
	rows := [][6]float64{{1, 1, math.MaxFloat64, 1, 0, 0}}
	output := []float64{9}
	require(t, errors.Is(SosFilter(rows, state, []float64{2}, output), ErrNoValue) && state[0] == [2]float64{2, 3} && output[0] == 9, "section updates are atomic")
}

func TestWeightedBandLevelsWeightedTotalLevelEdges(t *testing.T) {
	levels := []float64{1, 2}
	output := []float64{0, 0, 9}
	require(t, WeightedBandLevels(WeightingZ, 3, -1, levels, output) == nil && reflect.DeepEqual(output, []float64{1, 2, 9}), "band suffix")
	for _, tc := range []struct {
		fraction uint32
		index    int32
		levels   []float64
		want     string
	}{
		{0, 0, nil, "InvalidInput:fraction"},
		{3, 0, nil, "InvalidInput:band_levels"},
		{3, 0, []float64{math.NaN()}, "InvalidInput:band_levels"},
		{math.MaxUint32, math.MaxInt32, levels, "NoValue"},
		{1, math.MinInt32, levels, "NoValue"},
	} {
		err := WeightedBandLevels(WeightingZ, tc.fraction, tc.index, tc.levels, output)
		require(t, matchesError(err, tc.want), "bands: %v", err)
		_, err = WeightedTotalLevel(WeightingZ, tc.fraction, tc.index, tc.levels)
		require(t, matchesError(err, tc.want), "total: %v", err)
	}
	for _, w := range []Weighting{WeightingA, WeightingC, WeightingZ} {
		_, err := FrequencyWeighting(w, math.NaN())
		require(t, matchesError(err, "InvalidInput:frequency"), "all weightings validate frequency")
	}
	_, err := AWeighting(math.SmallestNonzeroFloat64)
	require(t, errors.Is(err, ErrNoValue), "unrepresentable pole ratio")
}
