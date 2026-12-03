//go:build cgo

package acousticscgo

import (
	"errors"
	"math"
	"reflect"
	"slices"
	"strconv"
	"sync"
	"testing"

	acoustics "github.com/ricemath/ricemath-acoustics-rust/go"
	"github.com/ricemath/ricemath-acoustics-rust/go/internal/fixture"
)

type pair struct {
	name                           string
	rust64, pure64, rust32, pure32 any
}

func pairs() []pair {
	return []pair{
		{"db_from_power_ratio", DbFromPowerRatio, acoustics.DbFromPowerRatio[float64], DbFromPowerRatioF32, acoustics.DbFromPowerRatio[float32]},
		{"db_from_amplitude_ratio", DbFromAmplitudeRatio, acoustics.DbFromAmplitudeRatio[float64], DbFromAmplitudeRatioF32, acoustics.DbFromAmplitudeRatio[float32]},
		{"power_ratio_from_db", PowerRatioFromDb, acoustics.PowerRatioFromDb[float64], PowerRatioFromDbF32, acoustics.PowerRatioFromDb[float32]},
		{"amplitude_ratio_from_db", AmplitudeRatioFromDb, acoustics.AmplitudeRatioFromDb[float64], AmplitudeRatioFromDbF32, acoustics.AmplitudeRatioFromDb[float32]},
		{"db_sum", DbSum, acoustics.DbSum[float64], DbSumF32, acoustics.DbSum[float32]},
		{"db_mean", DbMean, acoustics.DbMean[float64], DbMeanF32, acoustics.DbMean[float32]},
		{"db_difference", DbDifference, acoustics.DbDifference[float64], DbDifferenceF32, acoustics.DbDifference[float32]},
		{"speed_of_sound_air", SpeedOfSoundAir, acoustics.SpeedOfSoundAir[float64], SpeedOfSoundAirF32, acoustics.SpeedOfSoundAir[float32]},
		{"air_density", AirDensity, acoustics.AirDensity[float64], AirDensityF32, acoustics.AirDensity[float32]},
		{"characteristic_impedance_air", CharacteristicImpedanceAir, acoustics.CharacteristicImpedanceAir[float64], CharacteristicImpedanceAirF32, acoustics.CharacteristicImpedanceAir[float32]},
		{"wavelength", Wavelength, acoustics.Wavelength[float64], WavelengthF32, acoustics.Wavelength[float32]},
		{"mass_law_normal", MassLawNormal, acoustics.MassLawNormal[float64], MassLawNormalF32, acoustics.MassLawNormal[float32]},
		{"mass_law_diffuse", MassLawDiffuse, acoustics.MassLawDiffuse[float64], MassLawDiffuseF32, acoustics.MassLawDiffuse[float32]},
		{"critical_frequency", CriticalFrequency, acoustics.CriticalFrequency[float64], CriticalFrequencyF32, acoustics.CriticalFrequency[float32]},
		{"exact_centre_frequency", ExactCentreFrequency, acoustics.ExactCentreFrequency[float64], ExactCentreFrequencyF32, acoustics.ExactCentreFrequency[float32]},
		{"band_edges", BandEdges, acoustics.BandEdges[float64], BandEdgesF32, acoustics.BandEdges[float32]},
		{"band_index", BandIndex, acoustics.BandIndex[float64], BandIndexF32, acoustics.BandIndex[float32]},
		{"a_weighting", AWeighting, acoustics.AWeighting[float64], AWeightingF32, acoustics.AWeighting[float32]},
		{"c_weighting", CWeighting, acoustics.CWeighting[float64], CWeightingF32, acoustics.CWeighting[float32]},
		{"frequency_weighting", FrequencyWeighting, acoustics.FrequencyWeighting[float64], FrequencyWeightingF32, acoustics.FrequencyWeighting[float32]},
		{"equivalent_level", EquivalentLevel, acoustics.EquivalentLevel[float64], EquivalentLevelF32, acoustics.EquivalentLevel[float32]},
		{"exposure_level", ExposureLevel, acoustics.ExposureLevel[float64], ExposureLevelF32, acoustics.ExposureLevel[float32]},
		{"exposure_level_from_leq", ExposureLevelFromLeq, acoustics.ExposureLevelFromLeq[float64], ExposureLevelFromLeqF32, acoustics.ExposureLevelFromLeq[float32]},
		{"exceedance_level", ExceedanceLevel, acoustics.ExceedanceLevel[float64], ExceedanceLevelF32, acoustics.ExceedanceLevel[float32]},
		{"absorption_area", AbsorptionArea, acoustics.AbsorptionArea[float64], AbsorptionAreaF32, acoustics.AbsorptionArea[float32]},
		{"mean_absorption_coefficient", MeanAbsorptionCoefficient, acoustics.MeanAbsorptionCoefficient[float64], MeanAbsorptionCoefficientF32, acoustics.MeanAbsorptionCoefficient[float32]},
		{"sabine_reverberation_time", SabineReverberationTime, acoustics.SabineReverberationTime[float64], SabineReverberationTimeF32, acoustics.SabineReverberationTime[float32]},
		{"eyring_reverberation_time", EyringReverberationTime, acoustics.EyringReverberationTime[float64], EyringReverberationTimeF32, acoustics.EyringReverberationTime[float32]},
		{"millington_reverberation_time", MillingtonReverberationTime, acoustics.MillingtonReverberationTime[float64], MillingtonReverberationTimeF32, acoustics.MillingtonReverberationTime[float32]},
		{"schroeder_decay", SchroederDecay, acoustics.SchroederDecay[float64], SchroederDecayF32, acoustics.SchroederDecay[float32]},
		{"decay_time", DecayTime, acoustics.DecayTime[float64], DecayTimeF32, acoustics.DecayTime[float32]},
		{"decay_time_between", DecayTimeBetween, acoustics.DecayTimeBetween[float64], DecayTimeBetweenF32, acoustics.DecayTimeBetween[float32]},
		{"clarity", Clarity, acoustics.Clarity[float64], ClarityF32, acoustics.Clarity[float32]},
		{"definition", Definition, acoustics.Definition[float64], DefinitionF32, acoustics.Definition[float32]},
		{"centre_time", CentreTime, acoustics.CentreTime[float64], CentreTimeF32, acoustics.CentreTime[float32]},
	}
}

func fixtureCall[T acoustics.Float](fn any, name, v string, a []T) (T, error) {
	input := make([]any, len(a))
	for i, x := range a {
		input[i] = x
	}
	switch name {
	case "db_sum", "db_mean":
		input = []any{a}
	case "equivalent_level", "exceedance_level":
		input = []any{a[:len(a)-1], a[len(a)-1]}
	case "exposure_level":
		input = []any{a[:len(a)-2], a[len(a)-2], a[len(a)-1]}
	case "absorption_area", "mean_absorption_coefficient":
		input = []any{a[:len(a)/2], a[len(a)/2:]}
	case "millington_reverberation_time":
		n := len(a)
		mid := 1 + (n-3)/2
		input = []any{a[0], a[1:mid], a[mid : n-2], a[n-2], a[n-1]}
	case "frequency_weighting":
		input = []any{variant(v, "A", "C", "Z"), a[0]}
	case "schroeder_decay", "decay_time", "decay_time_between", "clarity", "definition", "centre_time":
		input = signalInputs(name, v, a)
	}
	f := reflect.ValueOf(fn)
	args := make([]reflect.Value, len(input))
	for i, x := range input {
		args[i] = reflect.ValueOf(x).Convert(f.Type().In(i))
	}
	out := f.Call(args)
	if err, ok := out[len(out)-1].Interface().(error); ok {
		return 0, err
	}
	if name == "schroeder_decay" {
		return input[1].([]T)[int(a[4])], nil
	}
	y := out[0]
	switch {
	case y.Kind() == reflect.Struct:
		return T(y.Field(variant(v, "lower", "centre", "upper")).Float()), nil
	case y.Kind() == reflect.Int32:
		return T(y.Int()), nil
	default:
		return T(y.Float()), nil
	}
}

func signalInputs[T acoustics.Float](name, v string, a []T) []any {
	h := signal(a[:4])
	switch name {
	case "schroeder_decay":
		return []any{h, make([]T, len(h))}
	case "decay_time":
		return []any{h, a[4], variant(v, "EarlyDecay", "T20", "T30"), make([]T, len(h))}
	case "decay_time_between":
		return []any{h, a[4], a[5], a[6], make([]T, len(h))}
	case "clarity", "definition":
		return []any{h, a[4], a[5]}
	default:
		return []any{h, a[4]}
	}
}
func variant(v string, names ...string) int { return slices.Index(names, v) }
func number(s string) float64 {
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		panic(err)
	}
	return v
}

func signal[T acoustics.Float](a []T) []T {
	h := make([]T, int(a[3]))
	for i := range h {
		h[i] = T(math.Sqrt(math.Pow(10, -6*float64(i)/float64(a[0])) + float64(float64(a[2])*math.Pow(10, -6*float64(i)/float64(a[1])))))
	}
	return h
}

func arguments[T acoustics.Float](s string) []T {
	a, err := fixture.Floats(s, ";")
	if err != nil {
		panic(err)
	}
	out := make([]T, len(a))
	for i, v := range a {
		out[i] = T(v)
	}
	return out
}

func errorKey(err error) string {
	if err == nil {
		return "-"
	}
	var invalid *acoustics.InvalidInputError
	if errors.As(err, &invalid) {
		return "InvalidInput:" + invalid.Name
	}
	var noValue *acoustics.NoValueError
	if errors.As(err, &noValue) {
		return "NoValue"
	}
	return err.Error()
}

func agreement[T acoustics.Float](t *testing.T, suffix string, epsilon float64, cases []pair) {
	t.Helper()
	table, err := fixture.Read("../../tests/fixtures/values" + suffix + ".tsv")
	if err != nil {
		t.Fatal(err)
	}
	equal, total := 0, 0
	for _, c := range cases {
		count := 0
		for _, row := range table.Rows {
			field := func(k string) string { return row[table.Col(k)] }
			if field("function") != c.name {
				continue
			}
			count++
			rust, pure := c.rust64, c.pure64
			if suffix != "" {
				rust, pure = c.rust32, c.pure32
			}
			y, e := fixtureCall(rust, c.name, field("variant"), arguments[T](field("args")))
			g, ge := fixtureCall(pure, c.name, field("variant"), arguments[T](field("args")))
			if errorKey(e) != field("error") || errorKey(ge) != field("error") {
				t.Errorf("%s %s: Rust %v Go %v want %s", c.name, field("args"), e, ge, field("error"))
				continue
			}
			if e != nil {
				continue
			}
			o := number(field("o"))
			bound := number(field("k")) * epsilon * number(field("scale"))
			yf, gf := float64(y), float64(g)
			if !(math.Abs(yf-o) <= bound && math.Abs(gf-o) <= bound && math.Abs(yf-gf) <= 2*bound) {
				t.Errorf("%s %s: Rust %g Go %g oracle %g bound %g", c.name, field("args"), y, g, o, bound)
			}
			total++
			if math.Float64bits(yf) == math.Float64bits(gf) {
				equal++
			}
		}
		if count == 0 {
			t.Errorf("no rows for %s", c.name)
		}
	}
	t.Logf("%s equal bits: %d/%d successful rows", suffix, equal, total)
}

func TestFixtureAgreement(t *testing.T) {
	agreement[float64](t, "", math.Ldexp(1, -52), pairs())
	agreement[float32](t, "_f32", math.Ldexp(1, -23), pairs())
}

func TestConcurrentCallerOwnedErrors(t *testing.T) {
	var wg sync.WaitGroup
	for worker := 0; worker < 8; worker++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for i := 0; i < 100; i++ {
				input := float64(worker + 1)
				if worker%2 == 0 {
					input = -input
				}
				y, e := SpeedOfSoundAir(input)
				g, ge := acoustics.SpeedOfSoundAir(input)
				if errorKey(e) != errorKey(ge) || e == nil && math.Abs(y-g) > 1e-12 {
					t.Errorf("worker %d: %g %v, want %g %v", worker, y, e, g, ge)
				}
				_, e = AirDensity(float64(worker+1), -1)
				if errorKey(e) != "InvalidInput:pressure" {
					t.Errorf("worker %d: %v", worker, e)
				}
			}
		}()
	}
	wg.Wait()
}

var benchmarkResult float64

func bench(b *testing.B, name string, f func(float64) (float64, error)) {
	b.Helper()
	table, err := fixture.Read("../../tests/fixtures/values.tsv")
	if err != nil {
		b.Fatal(err)
	}
	for _, row := range table.Rows {
		if row[table.Col("function")] != name || row[table.Col("error")] != "-" {
			continue
		}
		x := number(row[table.Col("args")])
		b.ResetTimer()
		for i := 0; i < b.N; i++ {
			y, e := f(x)
			if e != nil {
				b.Fatal(e)
			}
			benchmarkResult = y
		}
		return
	}
	b.Fatal("no successful fixture row")
}
func BenchmarkAWeightingGo(b *testing.B)  { bench(b, "a_weighting", acoustics.AWeighting[float64]) }
func BenchmarkAWeightingCgo(b *testing.B) { bench(b, "a_weighting", AWeighting) }
func BenchmarkSpeedOfSoundAirGo(b *testing.B) {
	bench(b, "speed_of_sound_air", acoustics.SpeedOfSoundAir[float64])
}
func BenchmarkSpeedOfSoundAirCgo(b *testing.B) { bench(b, "speed_of_sound_air", SpeedOfSoundAir) }
