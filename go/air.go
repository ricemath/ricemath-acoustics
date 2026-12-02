package acoustics

var kC, kRho, kZ, massAir, massWater, gasConstant float64 = 401.87980683940685, 0.0034836286276992436, 0.004877080078778941, 0.0289645, 0.01801528, 8.314462618

// SpeedOfSoundAir returns sqrt(gamma R t/M) in m/s for kelvin. InvalidInputError rejects nonpositive/nonfinite t; NoValueError rejects overflow.
func SpeedOfSoundAir[T Float](t T) (T, error) {
	if err := checkPositive("temperature", t); err != nil {
		return 0, err
	}
	return out(sqrt(fromF64[T](kC) * t))
}

// AirDensity returns p M/(R t) in kg/m³ for kelvin and pascal. InvalidInputError checks positive finite t then p; NoValueError rejects overflow.
func AirDensity[T Float](t, p T) (T, error) {
	if err := checkAir(t, p); err != nil {
		return 0, err
	}
	return out(p * fromF64[T](kRho) / t)
}

// MolarMassHumidAir returns Mair + fraction (Mwater-Mair) in kg/mol. InvalidInputError rejects nonfinite fractions outside [0,1]; NoValueError rejects nonfinite results.
func MolarMassHumidAir[T Float](v T) (T, error) {
	if err := checkFraction(v); err != nil {
		return 0, err
	}
	return out(mixtureMass(v))
}

// HeatCapacityRatioHumidAir returns dimensionless 1+2/(5+fraction). InvalidInputError rejects nonfinite fractions outside [0,1]; NoValueError rejects nonfinite results.
func HeatCapacityRatioHumidAir[T Float](v T) (T, error) {
	if err := checkFraction(v); err != nil {
		return 0, err
	}
	return out(gamma(v))
}

// SpeedOfSoundHumidAir returns sqrt(gamma R t/M) in m/s for kelvin. InvalidInputError checks positive finite t then fraction in [0,1]; NoValueError rejects overflow.
func SpeedOfSoundHumidAir[T Float](t, v T) (T, error) {
	if err := checkPositive("temperature", t); err != nil {
		return 0, err
	}
	if err := checkFraction(v); err != nil {
		return 0, err
	}
	return out(sqrt(gamma(v) * fromF64[T](gasConstant) * t / mixtureMass(v)))
}

// HumidAirDensity returns p M/(R t) in kg/m³ for kelvin and pascal. InvalidInputError checks t, p, then fraction; NoValueError rejects overflow.
func HumidAirDensity[T Float](t, p, v T) (T, error) {
	if err := checkAir(t, p); err != nil {
		return 0, err
	}
	if err := checkFraction(v); err != nil {
		return 0, err
	}
	return out(p * mixtureMass(v) / (fromF64[T](gasConstant) * t))
}

// CharacteristicImpedanceAir returns p sqrt(gamma M/(R t)) in rayl. InvalidInputError checks positive finite kelvin then pascal; NoValueError rejects overflow.
func CharacteristicImpedanceAir[T Float](t, p T) (T, error) {
	if err := checkAir(t, p); err != nil {
		return 0, err
	}
	return out(p * sqrt(fromF64[T](kZ)/t))
}

// Wavelength returns c/f in metres for m/s and Hz. InvalidInputError checks positive finite c then f; NoValueError rejects overflow.
func Wavelength[T Float](c, f T) (T, error) {
	if err := checkPositive("speed", c); err != nil {
		return 0, err
	}
	if err := checkPositive("frequency", f); err != nil {
		return 0, err
	}
	return out(c / f)
}

func checkFraction[T Float](v T) error {
	return check(isFinite(v) && v >= 0 && v <= 1, "vapour_fraction", "must be finite and in [0, 1]")
}
func gamma[T Float](v T) T       { return 1 + 2/(fromF64[T](5)+v) }
func mixtureMass[T Float](v T) T { return T(v*fromF64[T](massWater-massAir)) + fromF64[T](massAir) }

func checkAir[T Float](t, p T) error {
	if err := checkPositive("temperature", t); err != nil {
		return err
	}
	return checkPositive("pressure", p)
}

func out[T Float](v T) (T, error) {
	if !isFinite(v) {
		return 0, &NoValueError{Reason: "the result is not a finite value of the type"}
	}
	return v, nil
}
