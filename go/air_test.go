package acoustics

import (
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-acoustics-rust/go/internal/fixture"
)

func TestReplayAirF64(t *testing.T) { replayAir[float64](t) }
func TestReplayAirF32(t *testing.T) { replayAir[float32](t) }
func replayAir[T Float](t *testing.T) {
	dry, humid := readTable[T](t, "values"), readTable[T](t, "humid_air")
	check := func(table *fixture.Table, name string, f func(string, []T) (T, error), rows, errors int) {
		r := replay(t, table, name, f)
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
	c1, c4 := must(SpeedOfSoundAir(250.0)), must(SpeedOfSoundAir(1000.0))
	r1, r2 := must(AirDensity(300.0, 1e5)), must(AirDensity(300.0, 2e5))
	c, w := must(SpeedOfSoundAir(293.15)), must(Wavelength(c, c/4))
	require(t, near(c4, 2*c1, 4) && near(r2/r1, 2.0, 4) && math.Abs(c-343.236) < 1e-3 && near(w, 4.0, 2), "ideal gas scaling")
	for _, temp := range []float64{200, 293.15, 400} {
		c, h := must(SpeedOfSoundAir(temp)), must(SpeedOfSoundHumidAir(temp, 0))
		wet := must(SpeedOfSoundHumidAir(temp, 1))
		require(t, near(c, math.Sqrt(1.4*gasConstant*temp/massAir), 4) && near(h, c, 8) && wet > h, "speed model")
		for _, p := range []float64{50000, 101325, 200000} {
			rho, dry := must(AirDensity(temp, p)), must(HumidAirDensity(temp, p, 0))
			wet, z := must(HumidAirDensity(temp, p, 1)), must(CharacteristicImpedanceAir(temp, p))
			require(t, near(rho, p*massAir/(gasConstant*temp), 4) && near(dry, rho, 8) && wet < dry && near(z, rho*c, 8), "density model")
		}
	}
	require(t, near(kC, 1.4*gasConstant/massAir, 4) && near(kRho, massAir/gasConstant, 4) && near(kZ, 1.4*massAir/gasConstant, 4), "model constants")
}

// captureReplay lets rejection tests inspect every failure without failing their parent.
type captureReplay struct{ messages []string }

func (c *captureReplay) Errorf(f string, a ...any) {
	c.messages = append(c.messages, fmt.Sprintf(f, a...))
}
func (*captureReplay) Logf(string, ...any) {}
func TestReplayRejectsWrongResults(t *testing.T) {
	table := readTable[float64](t, "values")
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		c := &captureReplay{}
		replay(c, table, "speed_of_sound_air", unary(func(x float64) (float64, error) { y, e := SpeedOfSoundAir(x); return y * factor, e }))
		require(t, !(len(c.messages) != 1 || !strings.HasPrefix(c.messages[0], "failed rows")), "perturbation %g accepted: %v", factor, c.messages)
		t.Logf("perturbation %g rejected: %s", factor, c.messages[0])
	}
	c := &captureReplay{}
	replay(c, table, "missing", unary(SpeedOfSoundAir[float64]))
	require(t, !(len(c.messages) != 1), "missing rows accepted")
	require(t, !(matchesError(&InvalidInputError{Name: "pressure"}, "InvalidInput:temperature") || matchesError(&NoValueError{}, "InvalidInput:temperature") || matchesError(nil, "NoValue")), "error matching")
}

func TestSpeedOfSoundAirErrors(t *testing.T) {
	for _, bad := range []float64{0, -1, math.NaN(), math.Inf(1)} {
		for _, tc := range []struct {
			name string
			run  func() (float64, error)
		}{
			{"temperature", func() (float64, error) { return SpeedOfSoundAir(bad) }},
			{"temperature", func() (float64, error) { return AirDensity(bad, bad) }},
			{"pressure", func() (float64, error) { return AirDensity(300, bad) }},
			{"temperature", func() (float64, error) { return SpeedOfSoundHumidAir(bad, -1) }},
			{"pressure", func() (float64, error) { return HumidAirDensity(300, bad, -1) }},
			{"temperature", func() (float64, error) { return CharacteristicImpedanceAir(bad, bad) }},
			{"speed", func() (float64, error) { return Wavelength(bad, bad) }},
			{"frequency", func() (float64, error) { return Wavelength(340, bad) }},
		} {
			_, err := tc.run()
			require(t, !(!matchesError(err, "InvalidInput:"+tc.name)), "%s: %v", tc.name, err)
		}
	}
	for _, x := range []float64{-0.01, 1.01, math.NaN(), math.Inf(1)} {
		_, e := MolarMassHumidAir(x)
		_, g := HeatCapacityRatioHumidAir(x)
		require(t, !(!matchesError(e, "InvalidInput:vapour_fraction") || !matchesError(g, "InvalidInput:vapour_fraction")), "fraction")
	}
	_, err := Wavelength(math.MaxFloat64, 1e-300)
	require(t, !(!matchesError(err, "NoValue")), "overflow")
}
