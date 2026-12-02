package acoustics

const (
	kC          = 401.87980683940685
	kRho        = 0.0034836286276992436
	kZ          = 0.004877080078778941
	massAir     = 0.0289645
	massWater   = 0.01801528
	gasConstant = 8.314462618
)

// SpeedOfSoundAir returns sqrt(gamma R temperature/M) in m/s for kelvin.
// InvalidInputError rejects nonpositive/nonfinite temperature; NoValueError rejects overflow.
func SpeedOfSoundAir[T Float](temperature T) (T, error) {
	return checked(sqrt(fromF64[T](kC)*temperature), checkPositive("temperature", temperature))
}

// AirDensity returns pressure M/(R temperature) in kg/m³ for kelvin and pascal.
// InvalidInputError checks positive finite temperature then pressure; NoValueError rejects overflow.
func AirDensity[T Float](temperature, pressure T) (T, error) {
	return checked(pressure*fromF64[T](kRho)/temperature, checkAir(temperature, pressure))
}

// MolarMassHumidAir returns Mair + fraction (Mwater-Mair) in kg/mol.
// InvalidInputError rejects nonfinite fractions outside [0,1]; NoValueError rejects nonfinite results.
func MolarMassHumidAir[T Float](vapourFraction T) (T, error) {
	return checked(mixtureMass(vapourFraction), checkFraction(vapourFraction))
}

// HeatCapacityRatioHumidAir returns dimensionless 1+2/(5+fraction).
// InvalidInputError rejects nonfinite fractions outside [0,1]; NoValueError rejects nonfinite results.
func HeatCapacityRatioHumidAir[T Float](vapourFraction T) (T, error) {
	return checked(1+2/(fromF64[T](5)+vapourFraction), checkFraction(vapourFraction))
}

// SpeedOfSoundHumidAir returns sqrt(gamma R temperature/M) in m/s for kelvin.
// InvalidInputError checks positive finite temperature then fraction in [0,1]; NoValueError rejects overflow.
func SpeedOfSoundHumidAir[T Float](temperature, vapourFraction T) (T, error) {
	gamma := 1 + 2/(fromF64[T](5)+vapourFraction)
	return checked(sqrt(gamma*fromF64[T](gasConstant)*temperature/mixtureMass(vapourFraction)), checkPositive("temperature", temperature), checkFraction(vapourFraction))
}

// HumidAirDensity returns pressure M/(R temperature) in kg/m³ for kelvin and pascal.
// InvalidInputError checks temperature, pressure, then fraction; NoValueError rejects overflow.
func HumidAirDensity[T Float](temperature, pressure, vapourFraction T) (T, error) {
	return checked(pressure*mixtureMass(vapourFraction)/(fromF64[T](gasConstant)*temperature), checkAir(temperature, pressure), checkFraction(vapourFraction))
}

// CharacteristicImpedanceAir returns pressure sqrt(gamma M/(R temperature)) in rayl.
// InvalidInputError checks positive finite kelvin then pascal; NoValueError rejects overflow.
func CharacteristicImpedanceAir[T Float](temperature, pressure T) (T, error) {
	return checked(pressure*sqrt(fromF64[T](kZ)/temperature), checkAir(temperature, pressure))
}

// Wavelength returns speed/frequency in metres for m/s and Hz.
// InvalidInputError checks positive finite speed then frequency; NoValueError rejects overflow.
func Wavelength[T Float](speed, frequency T) (T, error) {
	return checked(speed/frequency, checkPositive("speed", speed), checkPositive("frequency", frequency))
}

func checkAir[T Float](temperature, pressure T) error {
	if err := checkPositive("temperature", temperature); err != nil {
		return err
	}
	return checkPositive("pressure", pressure)
}

func checkFraction[T Float](v T) error {
	return check(isFinite(v) && v >= 0 && v <= 1, "vapour_fraction", "must be finite and in [0, 1]")
}
func mixtureMass[T Float](v T) T { return fromF64[T](massAir) + T(v*fromF64[T](massWater-massAir)) }

// checked preserves input-error priority before checking the computed result.
func checked[T Float](v T, checks ...error) (T, error) {
	for _, err := range checks {
		if err != nil {
			return 0, err
		}
	}
	return value(v)
}
