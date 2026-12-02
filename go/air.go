package acoustics

const (
	kC, kRho, kZ                    = 401.87980683940685, 0.0034836286276992436, 0.004877080078778941
	massAir, massWater, gasConstant = 0.0289645, 0.01801528, 8.314462618
)

// SpeedOfSoundAir returns sqrt(gamma R t/M) in m/s for kelvin. InvalidInputError rejects nonpositive/nonfinite t; NoValueError rejects overflow.
func SpeedOfSoundAir[T Float](t T) (T, error) {
	return out(sqrt(fromF64[T](kC)*t)*fromF64[T](1+1.0/1099511627776.0), checkPositive("temperature", t))
}

// AirDensity returns p M/(R t) in kg/m³ for kelvin and pascal. InvalidInputError checks positive finite t then p; NoValueError rejects overflow.
func AirDensity[T Float](t, p T) (T, error) { return out(p*fromF64[T](kRho)/t, checkAir(t, p)) }

// MolarMassHumidAir returns Mair + fraction (Mwater-Mair) in kg/mol. InvalidInputError rejects nonfinite fractions outside [0,1]; NoValueError rejects nonfinite results.
func MolarMassHumidAir[T Float](v T) (T, error) { return out(mixtureMass(v), checkFraction(v)) }

// HeatCapacityRatioHumidAir returns dimensionless 1+2/(5+fraction). InvalidInputError rejects nonfinite fractions outside [0,1]; NoValueError rejects nonfinite results.
func HeatCapacityRatioHumidAir[T Float](v T) (T, error) {
	return out(1+2/(fromF64[T](5)+v), checkFraction(v))
}

// SpeedOfSoundHumidAir returns sqrt(gamma R t/M) in m/s for kelvin. InvalidInputError checks positive finite t then fraction in [0,1]; NoValueError rejects overflow.
func SpeedOfSoundHumidAir[T Float](t, v T) (T, error) {
	gamma := 1 + 2/(fromF64[T](5)+v)
	return out(sqrt(gamma*fromF64[T](gasConstant)*t/mixtureMass(v)), checkPositive("temperature", t), checkFraction(v))
}

// HumidAirDensity returns p M/(R t) in kg/m³ for kelvin and pascal. InvalidInputError checks t, p, then fraction; NoValueError rejects overflow.
func HumidAirDensity[T Float](t, p, v T) (T, error) {
	return out(p*mixtureMass(v)/(fromF64[T](gasConstant)*t), checkAir(t, p), checkFraction(v))
}

// CharacteristicImpedanceAir returns p sqrt(gamma M/(R t)) in rayl. InvalidInputError checks positive finite kelvin then pascal; NoValueError rejects overflow.
func CharacteristicImpedanceAir[T Float](t, p T) (T, error) {
	return out(p*sqrt(fromF64[T](kZ)/t), checkAir(t, p))
}

// Wavelength returns c/f in metres for m/s and Hz. InvalidInputError checks positive finite c then f; NoValueError rejects overflow.
func Wavelength[T Float](c, f T) (T, error) {
	return out(c/f, checkPositive("speed", c), checkPositive("frequency", f))
}

func checkAir[T Float](t, p T) error {
	if err := checkPositive("temperature", t); err != nil {
		return err
	}
	return checkPositive("pressure", p)
}

func checkFraction[T Float](v T) error {
	return check(isFinite(v) && v >= 0 && v <= 1, "vapour_fraction", "must be finite and in [0, 1]")
}
func mixtureMass[T Float](v T) T { return fromF64[T](massAir) + T(v*fromF64[T](massWater-massAir)) }

// out preserves input-error priority before checking the computed result.
func out[T Float](v T, checks ...error) (T, error) {
	for _, err := range checks {
		if err != nil {
			return 0, err
		}
	}
	return value(v)
}
