//go:build cgo

package acousticscgo

import (
	"errors"
	"math"
	"slices"
	"strconv"
	"strings"
	"sync"
	"testing"

	acoustics "github.com/ricemath/ricemath-acoustics-rust/go"
	"github.com/ricemath/ricemath-acoustics-rust/go/internal/fixture"
)

type pair[T acoustics.Float] struct {
	name       string
	rust, pure func(string, []T) (T, error)
}

func pairsfloat64() []pair[float64] {
	return []pair[float64]{
		{"db_from_power_ratio", func(v string, a []float64) (float64, error) { return DbFromPowerRatio(a[0]) }, func(v string, a []float64) (float64, error) { return acoustics.DbFromPowerRatio[float64](a[0]) }},
		{"db_from_amplitude_ratio", func(v string, a []float64) (float64, error) { return DbFromAmplitudeRatio(a[0]) }, func(v string, a []float64) (float64, error) { return acoustics.DbFromAmplitudeRatio[float64](a[0]) }},
		{"power_ratio_from_db", func(v string, a []float64) (float64, error) { return PowerRatioFromDb(a[0]) }, func(v string, a []float64) (float64, error) { return acoustics.PowerRatioFromDb[float64](a[0]) }},
		{"amplitude_ratio_from_db", func(v string, a []float64) (float64, error) { return AmplitudeRatioFromDb(a[0]) }, func(v string, a []float64) (float64, error) { return acoustics.AmplitudeRatioFromDb[float64](a[0]) }},
		{"db_sum", func(v string, a []float64) (float64, error) { return DbSum(a) }, func(v string, a []float64) (float64, error) { return acoustics.DbSum[float64](a) }},
		{"db_mean", func(v string, a []float64) (float64, error) { return DbMean(a) }, func(v string, a []float64) (float64, error) { return acoustics.DbMean[float64](a) }},
		{"db_difference", func(v string, a []float64) (float64, error) { return DbDifference(a[0], a[1]) }, func(v string, a []float64) (float64, error) { return acoustics.DbDifference[float64](a[0], a[1]) }},
		{"speed_of_sound_air", func(v string, a []float64) (float64, error) { return SpeedOfSoundAir(a[0]) }, func(v string, a []float64) (float64, error) { return acoustics.SpeedOfSoundAir[float64](a[0]) }},
		{"air_density", func(v string, a []float64) (float64, error) { return AirDensity(a[0], a[1]) }, func(v string, a []float64) (float64, error) { return acoustics.AirDensity[float64](a[0], a[1]) }},
		{"characteristic_impedance_air", func(v string, a []float64) (float64, error) { return CharacteristicImpedanceAir(a[0], a[1]) }, func(v string, a []float64) (float64, error) {
			return acoustics.CharacteristicImpedanceAir[float64](a[0], a[1])
		}},
		{"wavelength", func(v string, a []float64) (float64, error) { return Wavelength(a[0], a[1]) }, func(v string, a []float64) (float64, error) { return acoustics.Wavelength[float64](a[0], a[1]) }},
		{"mass_law_normal", func(v string, a []float64) (float64, error) { return MassLawNormal(a[0], a[1], a[2]) }, func(v string, a []float64) (float64, error) {
			return acoustics.MassLawNormal[float64](a[0], a[1], a[2])
		}},
		{"mass_law_diffuse", func(v string, a []float64) (float64, error) { return MassLawDiffuse(a[0], a[1], a[2], a[3]) }, func(v string, a []float64) (float64, error) {
			return acoustics.MassLawDiffuse[float64](a[0], a[1], a[2], a[3])
		}},
		{"critical_frequency", func(v string, a []float64) (float64, error) { return CriticalFrequency(a[0], a[1], a[2], a[3], a[4]) }, func(v string, a []float64) (float64, error) {
			return acoustics.CriticalFrequency[float64](a[0], a[1], a[2], a[3], a[4])
		}},
		{"exact_centre_frequency", func(v string, a []float64) (float64, error) { return ExactCentreFrequency(uint32(a[0]), int32(a[1])) }, func(v string, a []float64) (float64, error) {
			return acoustics.ExactCentreFrequency[float64](uint32(a[0]), int32(a[1]))
		}},
		{"band_edges", func(v string, a []float64) (float64, error) {
			b, err := BandEdges(uint32(a[0]), int32(a[1]))
			return []float64{b.Lower, b.Centre, b.Upper}[variant(v, "lower", "centre", "upper")], err
		}, func(v string, a []float64) (float64, error) {
			b, err := acoustics.BandEdges[float64](uint32(a[0]), int32(a[1]))
			return []float64{b.Lower, b.Centre, b.Upper}[variant(v, "lower", "centre", "upper")], err
		}},
		{"band_index", func(v string, a []float64) (float64, error) {
			i, err := BandIndex(uint32(a[0]), a[1])
			return float64(i), err
		}, func(v string, a []float64) (float64, error) {
			i, err := acoustics.BandIndex[float64](uint32(a[0]), a[1])
			return float64(i), err
		}},
		{"a_weighting", func(v string, a []float64) (float64, error) { return AWeighting(a[0]) }, func(v string, a []float64) (float64, error) { return acoustics.AWeighting[float64](a[0]) }},
		{"c_weighting", func(v string, a []float64) (float64, error) { return CWeighting(a[0]) }, func(v string, a []float64) (float64, error) { return acoustics.CWeighting[float64](a[0]) }},
		{"frequency_weighting", func(v string, a []float64) (float64, error) {
			return FrequencyWeighting(acoustics.Weighting(variant(v, "A", "C", "Z")), a[0])
		}, func(v string, a []float64) (float64, error) {
			return acoustics.FrequencyWeighting[float64](acoustics.Weighting(variant(v, "A", "C", "Z")), a[0])
		}},
		{"equivalent_level", func(v string, a []float64) (float64, error) { return EquivalentLevel(a[:len(a)-1], a[len(a)-1]) }, func(v string, a []float64) (float64, error) {
			return acoustics.EquivalentLevel[float64](a[:len(a)-1], a[len(a)-1])
		}},
		{"exposure_level", func(v string, a []float64) (float64, error) {
			return ExposureLevel(a[:len(a)-2], a[len(a)-2], a[len(a)-1])
		}, func(v string, a []float64) (float64, error) {
			return acoustics.ExposureLevel[float64](a[:len(a)-2], a[len(a)-2], a[len(a)-1])
		}},
		{"exposure_level_from_leq", func(v string, a []float64) (float64, error) { return ExposureLevelFromLeq(a[0], a[1]) }, func(v string, a []float64) (float64, error) {
			return acoustics.ExposureLevelFromLeq[float64](a[0], a[1])
		}},
		{"exceedance_level", func(v string, a []float64) (float64, error) { return ExceedanceLevel(a[:len(a)-1], a[len(a)-1]) }, func(v string, a []float64) (float64, error) {
			return acoustics.ExceedanceLevel[float64](a[:len(a)-1], a[len(a)-1])
		}},
		{"absorption_area", func(v string, a []float64) (float64, error) { return AbsorptionArea(a[:len(a)/2], a[len(a)/2:]) }, func(v string, a []float64) (float64, error) {
			return acoustics.AbsorptionArea[float64](a[:len(a)/2], a[len(a)/2:])
		}},
		{"mean_absorption_coefficient", func(v string, a []float64) (float64, error) {
			return MeanAbsorptionCoefficient(a[:len(a)/2], a[len(a)/2:])
		}, func(v string, a []float64) (float64, error) {
			return acoustics.MeanAbsorptionCoefficient[float64](a[:len(a)/2], a[len(a)/2:])
		}},
		{"sabine_reverberation_time", func(v string, a []float64) (float64, error) { return SabineReverberationTime(a[0], a[1], a[2], a[3]) }, func(v string, a []float64) (float64, error) {
			return acoustics.SabineReverberationTime[float64](a[0], a[1], a[2], a[3])
		}},
		{"eyring_reverberation_time", func(v string, a []float64) (float64, error) {
			return EyringReverberationTime(a[0], a[1], a[2], a[3], a[4])
		}, func(v string, a []float64) (float64, error) {
			return acoustics.EyringReverberationTime[float64](a[0], a[1], a[2], a[3], a[4])
		}},
		{"millington_reverberation_time", func(v string, a []float64) (float64, error) {
			return MillingtonReverberationTime(a[0], a[1:1+(len(a)-3)/2], a[1+(len(a)-3)/2:len(a)-2], a[len(a)-2], a[len(a)-1])
		}, func(v string, a []float64) (float64, error) {
			return acoustics.MillingtonReverberationTime[float64](a[0], a[1:1+(len(a)-3)/2], a[1+(len(a)-3)/2:len(a)-2], a[len(a)-2], a[len(a)-1])
		}},
		{"schroeder_decay", func(v string, a []float64) (float64, error) {
			h := signal(a[:4])
			out := make([]float64, len(h))
			err := SchroederDecay(h, out)
			if err != nil {
				return 0, err
			}
			return out[int(a[4])], nil
		}, func(v string, a []float64) (float64, error) {
			h := signal(a[:4])
			out := make([]float64, len(h))
			err := acoustics.SchroederDecay[float64](h, out)
			if err != nil {
				return 0, err
			}
			return out[int(a[4])], nil
		}},
		{"decay_time", func(v string, a []float64) (float64, error) {
			h := signal(a[:4])
			return DecayTime(h, a[4], acoustics.DecayRange(variant(v, "EarlyDecay", "T20", "T30")), make([]float64, len(h)))
		}, func(v string, a []float64) (float64, error) {
			h := signal(a[:4])
			return acoustics.DecayTime[float64](h, a[4], acoustics.DecayRange(variant(v, "EarlyDecay", "T20", "T30")), make([]float64, len(h)))
		}},
		{"decay_time_between", func(v string, a []float64) (float64, error) {
			h := signal(a[:4])
			return DecayTimeBetween(h, a[4], a[5], a[6], make([]float64, len(h)))
		}, func(v string, a []float64) (float64, error) {
			h := signal(a[:4])
			return acoustics.DecayTimeBetween[float64](h, a[4], a[5], a[6], make([]float64, len(h)))
		}},
		{"clarity", func(v string, a []float64) (float64, error) { return Clarity(signal(a[:4]), a[4], a[5]) }, func(v string, a []float64) (float64, error) {
			return acoustics.Clarity[float64](signal(a[:4]), a[4], a[5])
		}},
		{"definition", func(v string, a []float64) (float64, error) { return Definition(signal(a[:4]), a[4], a[5]) }, func(v string, a []float64) (float64, error) {
			return acoustics.Definition[float64](signal(a[:4]), a[4], a[5])
		}},
		{"centre_time", func(v string, a []float64) (float64, error) { return CentreTime(signal(a[:4]), a[4]) }, func(v string, a []float64) (float64, error) {
			return acoustics.CentreTime[float64](signal(a[:4]), a[4])
		}},
	}
}

func pairsfloat32() []pair[float32] {
	return []pair[float32]{
		{"db_from_power_ratio", func(v string, a []float32) (float32, error) { return DbFromPowerRatioF32(a[0]) }, func(v string, a []float32) (float32, error) { return acoustics.DbFromPowerRatio[float32](a[0]) }},
		{"db_from_amplitude_ratio", func(v string, a []float32) (float32, error) { return DbFromAmplitudeRatioF32(a[0]) }, func(v string, a []float32) (float32, error) { return acoustics.DbFromAmplitudeRatio[float32](a[0]) }},
		{"power_ratio_from_db", func(v string, a []float32) (float32, error) { return PowerRatioFromDbF32(a[0]) }, func(v string, a []float32) (float32, error) { return acoustics.PowerRatioFromDb[float32](a[0]) }},
		{"amplitude_ratio_from_db", func(v string, a []float32) (float32, error) { return AmplitudeRatioFromDbF32(a[0]) }, func(v string, a []float32) (float32, error) { return acoustics.AmplitudeRatioFromDb[float32](a[0]) }},
		{"db_sum", func(v string, a []float32) (float32, error) { return DbSumF32(a) }, func(v string, a []float32) (float32, error) { return acoustics.DbSum[float32](a) }},
		{"db_mean", func(v string, a []float32) (float32, error) { return DbMeanF32(a) }, func(v string, a []float32) (float32, error) { return acoustics.DbMean[float32](a) }},
		{"db_difference", func(v string, a []float32) (float32, error) { return DbDifferenceF32(a[0], a[1]) }, func(v string, a []float32) (float32, error) { return acoustics.DbDifference[float32](a[0], a[1]) }},
		{"speed_of_sound_air", func(v string, a []float32) (float32, error) { return SpeedOfSoundAirF32(a[0]) }, func(v string, a []float32) (float32, error) { return acoustics.SpeedOfSoundAir[float32](a[0]) }},
		{"air_density", func(v string, a []float32) (float32, error) { return AirDensityF32(a[0], a[1]) }, func(v string, a []float32) (float32, error) { return acoustics.AirDensity[float32](a[0], a[1]) }},
		{"characteristic_impedance_air", func(v string, a []float32) (float32, error) { return CharacteristicImpedanceAirF32(a[0], a[1]) }, func(v string, a []float32) (float32, error) {
			return acoustics.CharacteristicImpedanceAir[float32](a[0], a[1])
		}},
		{"wavelength", func(v string, a []float32) (float32, error) { return WavelengthF32(a[0], a[1]) }, func(v string, a []float32) (float32, error) { return acoustics.Wavelength[float32](a[0], a[1]) }},
		{"mass_law_normal", func(v string, a []float32) (float32, error) { return MassLawNormalF32(a[0], a[1], a[2]) }, func(v string, a []float32) (float32, error) {
			return acoustics.MassLawNormal[float32](a[0], a[1], a[2])
		}},
		{"mass_law_diffuse", func(v string, a []float32) (float32, error) { return MassLawDiffuseF32(a[0], a[1], a[2], a[3]) }, func(v string, a []float32) (float32, error) {
			return acoustics.MassLawDiffuse[float32](a[0], a[1], a[2], a[3])
		}},
		{"critical_frequency", func(v string, a []float32) (float32, error) {
			return CriticalFrequencyF32(a[0], a[1], a[2], a[3], a[4])
		}, func(v string, a []float32) (float32, error) {
			return acoustics.CriticalFrequency[float32](a[0], a[1], a[2], a[3], a[4])
		}},
		{"exact_centre_frequency", func(v string, a []float32) (float32, error) {
			return ExactCentreFrequencyF32(uint32(a[0]), int32(a[1]))
		}, func(v string, a []float32) (float32, error) {
			return acoustics.ExactCentreFrequency[float32](uint32(a[0]), int32(a[1]))
		}},
		{"band_edges", func(v string, a []float32) (float32, error) {
			b, err := BandEdgesF32(uint32(a[0]), int32(a[1]))
			return []float32{b.Lower, b.Centre, b.Upper}[variant(v, "lower", "centre", "upper")], err
		}, func(v string, a []float32) (float32, error) {
			b, err := acoustics.BandEdges[float32](uint32(a[0]), int32(a[1]))
			return []float32{b.Lower, b.Centre, b.Upper}[variant(v, "lower", "centre", "upper")], err
		}},
		{"band_index", func(v string, a []float32) (float32, error) {
			i, err := BandIndexF32(uint32(a[0]), a[1])
			return float32(i), err
		}, func(v string, a []float32) (float32, error) {
			i, err := acoustics.BandIndex[float32](uint32(a[0]), a[1])
			return float32(i), err
		}},
		{"a_weighting", func(v string, a []float32) (float32, error) { return AWeightingF32(a[0]) }, func(v string, a []float32) (float32, error) { return acoustics.AWeighting[float32](a[0]) }},
		{"c_weighting", func(v string, a []float32) (float32, error) { return CWeightingF32(a[0]) }, func(v string, a []float32) (float32, error) { return acoustics.CWeighting[float32](a[0]) }},
		{"frequency_weighting", func(v string, a []float32) (float32, error) {
			return FrequencyWeightingF32(acoustics.Weighting(variant(v, "A", "C", "Z")), a[0])
		}, func(v string, a []float32) (float32, error) {
			return acoustics.FrequencyWeighting[float32](acoustics.Weighting(variant(v, "A", "C", "Z")), a[0])
		}},
		{"equivalent_level", func(v string, a []float32) (float32, error) { return EquivalentLevelF32(a[:len(a)-1], a[len(a)-1]) }, func(v string, a []float32) (float32, error) {
			return acoustics.EquivalentLevel[float32](a[:len(a)-1], a[len(a)-1])
		}},
		{"exposure_level", func(v string, a []float32) (float32, error) {
			return ExposureLevelF32(a[:len(a)-2], a[len(a)-2], a[len(a)-1])
		}, func(v string, a []float32) (float32, error) {
			return acoustics.ExposureLevel[float32](a[:len(a)-2], a[len(a)-2], a[len(a)-1])
		}},
		{"exposure_level_from_leq", func(v string, a []float32) (float32, error) { return ExposureLevelFromLeqF32(a[0], a[1]) }, func(v string, a []float32) (float32, error) {
			return acoustics.ExposureLevelFromLeq[float32](a[0], a[1])
		}},
		{"exceedance_level", func(v string, a []float32) (float32, error) { return ExceedanceLevelF32(a[:len(a)-1], a[len(a)-1]) }, func(v string, a []float32) (float32, error) {
			return acoustics.ExceedanceLevel[float32](a[:len(a)-1], a[len(a)-1])
		}},
		{"absorption_area", func(v string, a []float32) (float32, error) { return AbsorptionAreaF32(a[:len(a)/2], a[len(a)/2:]) }, func(v string, a []float32) (float32, error) {
			return acoustics.AbsorptionArea[float32](a[:len(a)/2], a[len(a)/2:])
		}},
		{"mean_absorption_coefficient", func(v string, a []float32) (float32, error) {
			return MeanAbsorptionCoefficientF32(a[:len(a)/2], a[len(a)/2:])
		}, func(v string, a []float32) (float32, error) {
			return acoustics.MeanAbsorptionCoefficient[float32](a[:len(a)/2], a[len(a)/2:])
		}},
		{"sabine_reverberation_time", func(v string, a []float32) (float32, error) {
			return SabineReverberationTimeF32(a[0], a[1], a[2], a[3])
		}, func(v string, a []float32) (float32, error) {
			return acoustics.SabineReverberationTime[float32](a[0], a[1], a[2], a[3])
		}},
		{"eyring_reverberation_time", func(v string, a []float32) (float32, error) {
			return EyringReverberationTimeF32(a[0], a[1], a[2], a[3], a[4])
		}, func(v string, a []float32) (float32, error) {
			return acoustics.EyringReverberationTime[float32](a[0], a[1], a[2], a[3], a[4])
		}},
		{"millington_reverberation_time", func(v string, a []float32) (float32, error) {
			return MillingtonReverberationTimeF32(a[0], a[1:1+(len(a)-3)/2], a[1+(len(a)-3)/2:len(a)-2], a[len(a)-2], a[len(a)-1])
		}, func(v string, a []float32) (float32, error) {
			return acoustics.MillingtonReverberationTime[float32](a[0], a[1:1+(len(a)-3)/2], a[1+(len(a)-3)/2:len(a)-2], a[len(a)-2], a[len(a)-1])
		}},
		{"schroeder_decay", func(v string, a []float32) (float32, error) {
			h := signal(a[:4])
			out := make([]float32, len(h))
			err := SchroederDecayF32(h, out)
			if err != nil {
				return 0, err
			}
			return out[int(a[4])], nil
		}, func(v string, a []float32) (float32, error) {
			h := signal(a[:4])
			out := make([]float32, len(h))
			err := acoustics.SchroederDecay[float32](h, out)
			if err != nil {
				return 0, err
			}
			return out[int(a[4])], nil
		}},
		{"decay_time", func(v string, a []float32) (float32, error) {
			h := signal(a[:4])
			return DecayTimeF32(h, a[4], acoustics.DecayRange(variant(v, "EarlyDecay", "T20", "T30")), make([]float32, len(h)))
		}, func(v string, a []float32) (float32, error) {
			h := signal(a[:4])
			return acoustics.DecayTime[float32](h, a[4], acoustics.DecayRange(variant(v, "EarlyDecay", "T20", "T30")), make([]float32, len(h)))
		}},
		{"decay_time_between", func(v string, a []float32) (float32, error) {
			h := signal(a[:4])
			return DecayTimeBetweenF32(h, a[4], a[5], a[6], make([]float32, len(h)))
		}, func(v string, a []float32) (float32, error) {
			h := signal(a[:4])
			return acoustics.DecayTimeBetween[float32](h, a[4], a[5], a[6], make([]float32, len(h)))
		}},
		{"clarity", func(v string, a []float32) (float32, error) { return ClarityF32(signal(a[:4]), a[4], a[5]) }, func(v string, a []float32) (float32, error) {
			return acoustics.Clarity[float32](signal(a[:4]), a[4], a[5])
		}},
		{"definition", func(v string, a []float32) (float32, error) { return DefinitionF32(signal(a[:4]), a[4], a[5]) }, func(v string, a []float32) (float32, error) {
			return acoustics.Definition[float32](signal(a[:4]), a[4], a[5])
		}},
		{"centre_time", func(v string, a []float32) (float32, error) { return CentreTimeF32(signal(a[:4]), a[4]) }, func(v string, a []float32) (float32, error) {
			return acoustics.CentreTime[float32](signal(a[:4]), a[4])
		}},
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

func agreement[T acoustics.Float](t *testing.T, suffix string, epsilon float64, cases []pair[T]) {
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
			y, e := c.rust(field("variant"), arguments[T](field("args")))
			g, ge := c.pure(field("variant"), arguments[T](field("args")))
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
	agreement(t, "", math.Ldexp(1, -52), pairsfloat64())
	agreement(t, "_f32", math.Ldexp(1, -23), pairsfloat32())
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
