package acoustics

var (
	kC, kRho, kZ                    float64 = 401.87980683940685, 0.0034836286276992436, 0.004877080078778941
	massAir, massWater, gasConstant float64 = 0.0289645, 0.01801528, 8.314462618
)

// SpeedOfSoundAir returns sqrt(gamma R t/M) in m/s for kelvin. InvalidInputError rejects nonpositive/nonfinite t; NoValueError rejects overflow.
func SpeedOfSoundAir[T Float](t T) (T, error) {
	return out(sqrt(T(kC)*t), checkPositive("temperature", t))
}

// AirDensity returns p M/(R t) in kg/m³ for kelvin and pascal. InvalidInputError checks positive finite t then p; NoValueError rejects overflow.
func AirDensity[T Float](t, p T) (T, error) {
	return out(p*T(kRho)/t, checkPositive("temperature", t), checkPositive("pressure", p))
}

// MolarMassHumidAir returns Mair + fraction (Mwater-Mair) in kg/mol. InvalidInputError rejects nonfinite fractions outside [0,1]; NoValueError rejects nonfinite results.
func MolarMassHumidAir[T Float](v T) (T, error) { return out(mixtureMass(v), checkFraction(v)) }

// HeatCapacityRatioHumidAir returns dimensionless 1+2/(5+fraction). InvalidInputError rejects nonfinite fractions outside [0,1]; NoValueError rejects nonfinite results.
func HeatCapacityRatioHumidAir[T Float](v T) (T, error) {
	return out(1+2/(fromF64[T](5)+v), checkFraction(v))
}

// SpeedOfSoundHumidAir returns sqrt(gamma R t/M) in m/s for kelvin. InvalidInputError checks positive finite t then fraction in [0,1]; NoValueError rejects overflow.
func SpeedOfSoundHumidAir[T Float](t, v T) (T, error) {
	gamma := 1 + 2/(fromF64[T](5)+v)
	return out(sqrt(gamma*T(gasConstant)*t/mixtureMass(v)), checkPositive("temperature", t), checkFraction(v))
}

// HumidAirDensity returns p M/(R t) in kg/m³ for kelvin and pascal. InvalidInputError checks t, p, then fraction; NoValueError rejects overflow.
func HumidAirDensity[T Float](t, p, v T) (T, error) {
	return out(p*mixtureMass(v)/(T(gasConstant)*t), checkPositive("temperature", t), checkPositive("pressure", p), checkFraction(v))
}

// CharacteristicImpedanceAir returns p sqrt(gamma M/(R t)) in rayl. InvalidInputError checks positive finite kelvin then pascal; NoValueError rejects overflow.
func CharacteristicImpedanceAir[T Float](t, p T) (T, error) {
	return out(p*sqrt(T(kZ)/t), checkPositive("temperature", t), checkPositive("pressure", p))
}

// Wavelength returns c/f in metres for m/s and Hz. InvalidInputError checks positive finite c then f; NoValueError rejects overflow.
func Wavelength[T Float](c, f T) (T, error) {
	return out(c/f, checkPositive("speed", c), checkPositive("frequency", f))
}

func checkFraction[T Float](v T) error {
	return check(isFinite(v) && v >= 0 && v <= 1, "vapour_fraction", "must be finite and in [0, 1]")
}
func mixtureMass[T Float](v T) T { return T(massAir) + T(v*fromF64[T](massWater-massAir)) }

// out preserves input-error priority before checking the computed result.
func out[T Float](v T, checks ...error) (T, error) {
	for _, err := range checks {
		if err != nil {
			return 0, err
		}
	}
	if !isFinite(v) {
		return 0, &NoValueError{Reason: "the result is not a finite value of the type"}
	}
	return v, nil
}
