package acoustics

import (
	"fmt"
	"math"
	"strings"
	"testing"
)

func TestReplayAirF64(t *testing.T) { replayAir[float64](t) }
func TestReplayAirF32(t *testing.T) { replayAir[float32](t) }
func replayAir[T Float](t *testing.T) {
	dry, humid := readTable[T](t, "values"), readTable[T](t, "humid_air")
	for _, tc := range []struct {
		name         string
		f            func(string, []T) (T, error)
		rows, errors int
	}{
		{"speed_of_sound_air", unary(SpeedOfSoundAir[T]), 12, 4},
		{"air_density", binary(AirDensity[T]), 32, 8},
		{"characteristic_impedance_air", binary(CharacteristicImpedanceAir[T]), 32, 8},
		{"wavelength", binary(Wavelength[T]), 13, 8},
		{"molar_mass_humid_air", unary(MolarMassHumidAir[T]), 8, 2},
		{"heat_capacity_ratio_humid_air", unary(HeatCapacityRatioHumidAir[T]), 8, 2},
		{"speed_of_sound_humid_air", binary(SpeedOfSoundHumidAir[T]), 56, 2},
		{"humid_air_density", ternary(HumidAirDensity[T]), 56, 2},
	} {
		table := dry
		if tc.name == "molar_mass_humid_air" || tc.name == "heat_capacity_ratio_humid_air" || tc.name == "speed_of_sound_humid_air" || tc.name == "humid_air_density" {
			table = humid
		}
		r := replay(t, table, tc.name, tc.f)
		if tc.name == "wavelength" && is32[T]() {
			tc.errors++
		}
		if r.Rows != tc.rows || r.ErrorRows != tc.errors || r.XRows != tc.rows-tc.errors {
			t.Errorf("%s: %+v", tc.name, r)
		}
	}
}

func TestAirDensityIdealGasScaling(t *testing.T) {
	c1, _ := SpeedOfSoundAir(250.0)
	c4, _ := SpeedOfSoundAir(1000.0)
	r1, _ := AirDensity(300.0, 1e5)
	r2, _ := AirDensity(300.0, 2e5)
	c, _ := SpeedOfSoundAir(293.15)
	w, _ := Wavelength(c, c/4)
	if !near(c4, 2*c1, 4) || !near(r2/r1, 2.0, 4) || math.Abs(c-343.236) >= 1e-3 || !near(w, 4.0, 2) {
		t.Error("ideal gas scaling")
	}
	for _, temp := range []float32{180, 293.15, 500} {
		z, _ := CharacteristicImpedanceAir(temp, 101325)
		rho, _ := AirDensity(temp, 101325)
		speed, _ := SpeedOfSoundAir(temp)
		if !near(z, rho*speed, 8) {
			t.Error("impedance")
		}
	}
}

func TestSpeedOfSoundAirModelAndHumidDryLimit(t *testing.T) {
	for _, temp := range []float64{200, 293.15, 400} {
		c, _ := SpeedOfSoundAir(temp)
		h, _ := SpeedOfSoundHumidAir(temp, 0)
		wet, _ := SpeedOfSoundHumidAir(temp, 1)
		if !near(c, math.Sqrt(1.4*8.314462618*temp/0.0289645), 4) || !near(h, c, 8) || !(wet > h) {
			t.Error("speed model")
		}
		for _, p := range []float64{50000, 101325, 200000} {
			rho, _ := AirDensity(temp, p)
			dry, _ := HumidAirDensity(temp, p, 0)
			wet, _ := HumidAirDensity(temp, p, 1)
			z, _ := CharacteristicImpedanceAir(temp, p)
			if !near(rho, p*0.0289645/(8.314462618*temp), 4) || !near(dry, rho, 8) || !(wet < dry) || !near(z, rho*c, 8) {
				t.Error("density model")
			}
		}
	}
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
		if len(c.messages) != 1 || !strings.HasPrefix(c.messages[0], "failed rows") {
			t.Fatalf("perturbation %g accepted: %v", factor, c.messages)
		}
		t.Logf("perturbation %g rejected: %s", factor, c.messages[0])
	}
	c := &captureReplay{}
	replay(c, table, "missing", unary(SpeedOfSoundAir[float64]))
	if len(c.messages) != 1 {
		t.Error("missing rows accepted")
	}
	if matchesError(&InvalidInputError{Name: "pressure"}, "InvalidInput:temperature") || matchesError(&NoValueError{}, "InvalidInput:temperature") || matchesError(nil, "NoValue") {
		t.Error("error matching")
	}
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
			if !matchesError(err, "InvalidInput:"+tc.name) {
				t.Errorf("%s: %v", tc.name, err)
			}
		}
	}
	for _, x := range []float64{-0.01, 1.01, math.NaN(), math.Inf(1)} {
		_, e := MolarMassHumidAir(x)
		_, g := HeatCapacityRatioHumidAir(x)
		if !matchesError(e, "InvalidInput:vapour_fraction") || !matchesError(g, "InvalidInput:vapour_fraction") {
			t.Error("fraction")
		}
	}
	_, err := Wavelength(math.MaxFloat64, 1e-300)
	if !matchesError(err, "NoValue") {
		t.Error("overflow")
	}
	if !near(kC, 1.4*gasConstant/massAir, 4) || !near(kRho, massAir/gasConstant, 4) || !near(kZ, 1.4*massAir/gasConstant, 4) {
		t.Error("model constants")
	}
}
