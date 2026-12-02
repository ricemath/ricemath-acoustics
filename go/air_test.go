package acoustics

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-acoustics-rust/go/internal/fixture"
)

func TestReplayAirF64(t *testing.T) { replayAir[float64](t) }
func TestReplayAirF32(t *testing.T) { replayAir[float32](t) }
func replayAir[T Float](t *testing.T) {
	dry, humid := readTable[T]("values"), readTable[T]("humid_air")
	check := func(table *fixture.Table, name string, f func(string, []T) (T, error), rows, errors int) {
		r := replay(t, table, name, f)
		t.Logf("%s: %+v", name, r)
		require(t, r.Rows == rows && r.ErrorRows == errors && r.XRows == rows-errors, "%s: %+v", name, r)
	}
	check(dry, "speed_of_sound_air", unary(SpeedOfSoundAir[T]), 12, 4)
	check(dry, "air_density", binary(AirDensity[T]), 32, 8)
	check(dry, "characteristic_impedance_air", binary(CharacteristicImpedanceAir[T]), 32, 8)
	check(dry, "wavelength", binary(Wavelength[T]), 13, pick(is32[T](), 9, 8))
	check(humid, "molar_mass_humid_air", unary(MolarMassHumidAir[T]), 8, 2)
	check(humid, "heat_capacity_ratio_humid_air", unary(HeatCapacityRatioHumidAir[T]), 8, 2)
	check(humid, "speed_of_sound_humid_air", binary(SpeedOfSoundHumidAir[T]), 56, 2)
	check(humid, "humid_air_density", ternary(HumidAirDensity[T]), 56, 2)
}

func TestAirDensityIdealGasScaling(t *testing.T) {
	c1, c4, r1, r2 := must(SpeedOfSoundAir(250.0)), must(SpeedOfSoundAir(1000.0)), must(AirDensity(300.0, 1e5)), must(AirDensity(300.0, 2e5))
	c := must(SpeedOfSoundAir(293.15))
	require(t, near(c4, 2*c1, 4) && near(r2/r1, 2.0, 4) && math.Abs(c-343.236) < 1e-3 && near(must(Wavelength(c, c/4)), 4.0, 2), "ideal gas scaling")
	for _, temp := range []float64{200, 293.15, 400} {
		c, h, wet := must(SpeedOfSoundAir(temp)), must(SpeedOfSoundHumidAir(temp, 0)), must(SpeedOfSoundHumidAir(temp, 1))
		require(t, near(c, math.Sqrt(1.4*gasConstant*temp/massAir), 4) && near(h, c, 8) && wet > h, "speed model")
		for _, p := range []float64{50000, 101325, 200000} {
			rho, dry, wet, z := must(AirDensity(temp, p)), must(HumidAirDensity(temp, p, 0)), must(HumidAirDensity(temp, p, 1)), must(CharacteristicImpedanceAir(temp, p))
			require(t, near(rho, p*massAir/(gasConstant*temp), 4) && near(dry, rho, 8) && wet < dry && near(z, rho*c, 8), "density model")
		}
	}
	require(t, near(kC, 1.4*gasConstant/massAir, 4) && near(kRho, massAir/gasConstant, 4) && near(kZ, 1.4*massAir/gasConstant, 4), "model constants")
	for _, bad := range []float64{0, -1, math.NaN(), math.Inf(1)} {
		require(t, matchesError(fault(AirDensity(bad, bad)), "InvalidInput:temperature") && matchesError(fault(SpeedOfSoundHumidAir(bad, -1)), "InvalidInput:temperature") && matchesError(fault(HumidAirDensity(300, bad, -1)), "InvalidInput:pressure") && matchesError(fault(Wavelength(bad, bad)), "InvalidInput:speed"), "error priority %g", bad)
	}
	require(t, matchesError(fault(Wavelength(math.MaxFloat64, 1e-300)), "NoValue"), "overflow")
}

type captureReplay struct{ messages []string }

func (c *captureReplay) Errorf(f string, a ...any) {
	c.messages = append(c.messages, fmt.Sprintf(f, a...))
}

func TestReplayRejectsWrongResults(t *testing.T) {
	table := readTable[float64]("values")
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		c := &captureReplay{}
		replay(c, table, "speed_of_sound_air", unary(func(x float64) (float64, error) { y, e := SpeedOfSoundAir(x); return y * factor, e }))
		require(t, len(c.messages) == 1 && strings.HasPrefix(c.messages[0], "failed rows"), "perturbation %g accepted: %v", factor, c.messages)
	}
	c := &captureReplay{}
	replay(c, table, "missing", unary(SpeedOfSoundAir[float64]))
	require(t, len(c.messages) == 1 && !matchesError(&InvalidInputError{Name: "pressure"}, "InvalidInput:temperature") && !matchesError(&NoValueError{}, "InvalidInput:temperature") && !matchesError(nil, "NoValue"), "missing rows or error matching")
}

func fault[T Float](_ T, err error) error { return err }

func TestReplayEmptyArguments(t *testing.T) {
	table := &fixture.Table{Columns: []string{"function", "variant", "args", "error", "o", "scale", "k", "x"}, Rows: [][]string{{"empty", "-", "-", "InvalidInput:levels", "-", "-", "-", "-"}}}
	c := &captureReplay{}
	r := replay(c, table, "empty", func(_ string, a []float64) (float64, error) {
		return 0, checkSlice("levels", a)
	})
	require(t, r.Rows == 1 && r.ErrorRows == 1 && len(c.messages) == 0, "empty replay: %+v %v", r, c.messages)
}

func TestReplayNonfiniteWorst(t *testing.T) {
	c := &captureReplay{}
	r := replay(c, readTable[float64]("values"), "speed_of_sound_air", unary(func(x float64) (float64, error) {
		_, err := SpeedOfSoundAir(x)
		return math.NaN(), err
	}))
	require(t, len(c.messages) == 1 && !math.IsNaN(r.Worst), "nonfinite replay: %+v %v", r, c.messages)
}

func TestReplayExactBoundsAndErrorNames(t *testing.T) {
	table := &fixture.Table{Columns: []string{"function", "variant", "args", "error", "o", "scale", "k", "x"}, Rows: [][]string{
		{"exact", "-", "1", "-", "1", "0", "16", "1"},
		{"exact", "-", "nan", "InvalidInput:value", "-", "-", "-", "-"},
	}}
	c := &captureReplay{}
	replay(c, table, "exact", unary(func(x float64) (float64, error) {
		if isNaN(x) {
			return 0, &InvalidInputError{Name: "wrong"}
		}
		return math.Nextafter(x, math.Inf(1)), nil
	}))
	require(t, len(c.messages) == 1 && strings.HasPrefix(c.messages[0], "failed rows") && strings.Contains(c.messages[0], "route O") && strings.Contains(c.messages[0], "route X") && strings.Contains(c.messages[0], "InvalidInput:value"), "exact/error checks: %v", c.messages)
}

func TestCharacteristicImpedanceAirF32(t *testing.T) {
	for _, temp := range []float32{180, 293.15, 500} {
		z := must(CharacteristicImpedanceAir(temp, 101325))
		rc := must(AirDensity(temp, 101325)) * must(SpeedOfSoundAir(temp))
		require(t, near(z, rc, 8), "float32 impedance: %g vs %g", z, rc)
	}
}

func TestHumidAirDensityValidationAndProperties(t *testing.T) {
	humidProperties[float32](t)
	humidProperties[float64](t)
}

func humidProperties[T Float](t *testing.T) {
	for _, v := range []T{0, 0.01, 0.5, 1} {
		mass, ratio := must(MolarMassHumidAir(v)), must(HeatCapacityRatioHumidAir(v))
		require(t, near(mass, T(massAir+float64(v)*(massWater-massAir)), 4) && near(ratio, T(1+2/(5+float64(v))), 4), "mixture properties at %g", v)
		for _, temp := range []T{200, 293.15, 400} {
			c := must(SpeedOfSoundHumidAir(temp, v))
			rho := must(HumidAirDensity(temp, T(101325), v))
			require(t, near(c, T(math.Sqrt(float64(ratio)*gasConstant*float64(temp)/float64(mass))), 8) && near(rho, T(101325*float64(mass)/(gasConstant*float64(temp))), 8), "humid gas model")
		}
	}
	for _, bad := range []T{-0.01, 1.01, T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))} {
		for _, err := range []error{fault(MolarMassHumidAir(bad)), fault(HeatCapacityRatioHumidAir(bad)), fault(SpeedOfSoundHumidAir(T(300), bad)), fault(HumidAirDensity(T(300), T(101325), bad))} {
			var invalid *InvalidInputError
			ok := errors.As(err, &invalid)
			require(t, ok && invalid.Name == "vapour_fraction" && invalid.Reason == "must be finite and in [0, 1]", "fraction error: %v", err)
		}
	}
	require(t, matchesError(fault(HumidAirDensity(T(0), T(0), T(-1))), "InvalidInput:temperature") && matchesError(fault(HumidAirDensity(T(300), T(0), T(-1))), "InvalidInput:pressure"), "humid check order")
}
