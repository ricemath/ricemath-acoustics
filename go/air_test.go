package acoustics

import (
	"math"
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
		{"speed_of_sound_humid_air", binary(SpeedOfSoundHumidAir[T]), 32, 2},
		{"humid_air_density", ternary(HumidAirDensity[T]), 80, 2},
	} {
		table := dry
		if tc.name == "molar_mass_humid_air" || tc.name == "heat_capacity_ratio_humid_air" || tc.name == "speed_of_sound_humid_air" || tc.name == "humid_air_density" {
			table = humid
		}
		r := replay(t, table, tc.name, tc.f)
		if tc.name == "wavelength" && is32[T]() {
			tc.errors++
		}
		if r.Rows != tc.rows || r.ErrorRows != tc.errors {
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
	if !close(c4, 2*c1, 4) || !close(r2/r1, 2.0, 4) || math.Abs(c-343.236) >= 1e-3 || !close(w, 4.0, 2) {
		t.Error("ideal gas scaling")
	}
	for _, temp := range []float32{180, 293.15, 500} {
		z, _ := CharacteristicImpedanceAir(temp, 101325)
		rho, _ := AirDensity(temp, 101325)
		speed, _ := SpeedOfSoundAir(temp)
		if !close(z, rho*speed, 8) {
			t.Error("impedance")
		}
	}
}

func TestSpeedOfSoundAirModelAndHumidDryLimit(t *testing.T) {
	for _, temp := range []float64{200, 293.15, 400} {
		c, _ := SpeedOfSoundAir(temp)
		h, _ := SpeedOfSoundHumidAir(temp, 0)
		wet, _ := SpeedOfSoundHumidAir(temp, 1)
		if !close(c, math.Sqrt(1.4*8.314462618*temp/0.0289645), 4) || !close(h, c, 8) || !(wet > h) {
			t.Error("speed model")
		}
		for _, p := range []float64{50000, 101325, 200000} {
			rho, _ := AirDensity(temp, p)
			dry, _ := HumidAirDensity(temp, p, 0)
			wet, _ := HumidAirDensity(temp, p, 1)
			z, _ := CharacteristicImpedanceAir(temp, p)
			if !close(rho, p*0.0289645/(8.314462618*temp), 4) || !close(dry, rho, 8) || !(wet < dry) || !close(z, rho*c, 8) {
				t.Error("density model")
			}
		}
	}
}
