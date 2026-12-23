package acoustics

import "math"

var posInf = math.Inf(1)

// smooth is the common body of the Propagate forms of functions without a formula seam. It checks
// the lengths, calls the plain function (its error is returned as it is), then builds the result
// with the gradient from grad, which works in float64 on the values like Rust does.
func smooth[T Float](values, stdDevs []T, correlation [][]T, limits []Limit, plain func([]T) (T, error),
	grad func([]float64) []float64, extra *Warning,
) (Propagated[T], error) {
	n := len(limits)
	if len(values) != n || len(stdDevs) != n {
		return Propagated[T]{}, &InvalidInputError{Name: "inputs", Reason: "lengths differ"}
	}
	value, err := plain(values)
	if err != nil {
		return Propagated[T]{}, err
	}
	in := make([]Measured[T], n)
	for i := range in {
		in[i] = Measured[T]{Value: values[i], StdDev: stdDevs[i]}
	}
	return Propagate(value, in, correlation, limits, grad(toF64s(values)), extra)
}

// smoothU turns a Propagate result into the result of a U form: NaN value and standard deviation with Err on failure.
func smoothU[T Float](p Propagated[T], err error) (Uncertain[T], error) {
	if err != nil {
		nan := fromF64[T](math.NaN())
		return Uncertain[T]{Value: nan, StdDev: nan, Err: err}, err
	}
	return p.Output, nil
}

// SpeedOfSoundAirU is SpeedOfSoundAir with the uncertainty of the temperature (kelvin).
func SpeedOfSoundAirU[T Float](temperature Measured[T]) (Uncertain[T], error) {
	return smoothU(SpeedOfSoundAirPropagate([]T{temperature.Value}, []T{temperature.StdDev}, nil))
}

// SpeedOfSoundAirPropagate takes values and std_devs in the order of SpeedOfSoundAir and returns the full gradient.
func SpeedOfSoundAirPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return smooth(values, stdDevs, correlation, []Limit{{"temperature", 0, posInf}},
		func(v []T) (T, error) { return SpeedOfSoundAir(v[0]) },
		func(x []float64) []float64 { return []float64{math.Sqrt(kC*x[0]) / (2 * x[0])} }, nil)
}

// AirDensityU is AirDensity with the uncertainty of the inputs (kelvin, pascal).
func AirDensityU[T Float](temperature, pressure Measured[T]) (Uncertain[T], error) {
	return smoothU(AirDensityPropagate([]T{temperature.Value, pressure.Value}, []T{temperature.StdDev, pressure.StdDev}, nil))
}

// AirDensityPropagate takes values and std_devs in the order of AirDensity and returns the full gradient.
func AirDensityPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return smooth(values, stdDevs, correlation, []Limit{{"temperature", 0, posInf}, {"pressure", 0, posInf}},
		func(v []T) (T, error) { return AirDensity(v[0], v[1]) },
		func(x []float64) []float64 { return []float64{-(x[1] * kRho / x[0]) / x[0], kRho / x[0]} }, nil)
}

// MolarMassHumidAirU is MolarMassHumidAir with the uncertainty of the vapour fraction.
func MolarMassHumidAirU[T Float](vapourFraction Measured[T]) (Uncertain[T], error) {
	return smoothU(MolarMassHumidAirPropagate([]T{vapourFraction.Value}, []T{vapourFraction.StdDev}, nil))
}

// MolarMassHumidAirPropagate takes values and std_devs in the order of MolarMassHumidAir and returns the full gradient.
func MolarMassHumidAirPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return smooth(values, stdDevs, correlation, []Limit{{"vapour_fraction", 0, 1}},
		func(v []T) (T, error) { return MolarMassHumidAir(v[0]) },
		func([]float64) []float64 { return []float64{massWater - massAir} }, nil)
}

// HeatCapacityRatioHumidAirU is HeatCapacityRatioHumidAir with the uncertainty of the vapour fraction.
func HeatCapacityRatioHumidAirU[T Float](vapourFraction Measured[T]) (Uncertain[T], error) {
	return smoothU(HeatCapacityRatioHumidAirPropagate([]T{vapourFraction.Value}, []T{vapourFraction.StdDev}, nil))
}

// HeatCapacityRatioHumidAirPropagate takes values and std_devs in the order of HeatCapacityRatioHumidAir and returns the full gradient.
func HeatCapacityRatioHumidAirPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return smooth(values, stdDevs, correlation, []Limit{{"vapour_fraction", 0, 1}},
		func(v []T) (T, error) { return HeatCapacityRatioHumidAir(v[0]) },
		func(x []float64) []float64 { return []float64{-2 / ((5 + x[0]) * (5 + x[0]))} }, nil)
}

// SpeedOfSoundHumidAirU is SpeedOfSoundHumidAir with the uncertainty of the inputs (kelvin, fraction).
func SpeedOfSoundHumidAirU[T Float](temperature, vapourFraction Measured[T]) (Uncertain[T], error) {
	return smoothU(SpeedOfSoundHumidAirPropagate([]T{temperature.Value, vapourFraction.Value}, []T{temperature.StdDev, vapourFraction.StdDev}, nil))
}

// SpeedOfSoundHumidAirPropagate takes values and std_devs in the order of SpeedOfSoundHumidAir and returns the full gradient.
func SpeedOfSoundHumidAirPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return smooth(values, stdDevs, correlation, []Limit{{"temperature", 0, posInf}, {"vapour_fraction", 0, 1}},
		func(v []T) (T, error) { return SpeedOfSoundHumidAir(v[0], v[1]) },
		func(x []float64) []float64 {
			gamma := 1 + 2/(5+x[1])
			dm := massWater - massAir
			mass := massAir + x[1]*dm
			c := math.Sqrt(gamma * gasConstant * x[0] / mass)
			dgamma := -2 / ((5 + x[1]) * (5 + x[1]))
			return []float64{c / (2 * x[0]), 0.5 * c * (dgamma/gamma - dm/mass)}
		}, nil)
}

// HumidAirDensityU is HumidAirDensity with the uncertainty of the inputs (kelvin, pascal, fraction).
func HumidAirDensityU[T Float](temperature, pressure, vapourFraction Measured[T]) (Uncertain[T], error) {
	return smoothU(HumidAirDensityPropagate([]T{temperature.Value, pressure.Value, vapourFraction.Value},
		[]T{temperature.StdDev, pressure.StdDev, vapourFraction.StdDev}, nil))
}

// HumidAirDensityPropagate takes values and std_devs in the order of HumidAirDensity and returns the full gradient.
func HumidAirDensityPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return smooth(values, stdDevs, correlation, []Limit{{"temperature", 0, posInf}, {"pressure", 0, posInf}, {"vapour_fraction", 0, 1}},
		func(v []T) (T, error) { return HumidAirDensity(v[0], v[1], v[2]) },
		func(x []float64) []float64 {
			dm := massWater - massAir
			mass := massAir + x[2]*dm
			rt := gasConstant * x[0]
			return []float64{-x[1] * mass / (rt * x[0]), mass / rt, x[1] * dm / rt}
		}, nil)
}

// CharacteristicImpedanceAirU is CharacteristicImpedanceAir with the uncertainty of the inputs (kelvin, pascal).
func CharacteristicImpedanceAirU[T Float](temperature, pressure Measured[T]) (Uncertain[T], error) {
	return smoothU(CharacteristicImpedanceAirPropagate([]T{temperature.Value, pressure.Value}, []T{temperature.StdDev, pressure.StdDev}, nil))
}

// CharacteristicImpedanceAirPropagate takes values and std_devs in the order of CharacteristicImpedanceAir and returns the full gradient.
func CharacteristicImpedanceAirPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return smooth(values, stdDevs, correlation, []Limit{{"temperature", 0, posInf}, {"pressure", 0, posInf}},
		func(v []T) (T, error) { return CharacteristicImpedanceAir(v[0], v[1]) },
		func(x []float64) []float64 {
			k := math.Sqrt(kZ / x[0])
			return []float64{-x[1] * k / (2 * x[0]), k}
		}, nil)
}

// WavelengthU is Wavelength with the uncertainty of the speed (m/s) and the frequency (Hz).
func WavelengthU[T Float](speed, frequency Measured[T]) (Uncertain[T], error) {
	return smoothU(WavelengthPropagate([]T{speed.Value, frequency.Value}, []T{speed.StdDev, frequency.StdDev}, nil))
}

// WavelengthPropagate takes values and std_devs in the order of Wavelength and returns the full gradient.
func WavelengthPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return smooth(values, stdDevs, correlation, []Limit{{"speed", 0, posInf}, {"frequency", 0, posInf}},
		func(v []T) (T, error) { return Wavelength(v[0], v[1]) },
		func(x []float64) []float64 { return []float64{1 / x[1], -x[0] / (x[1] * x[1])} }, nil)
}

// DbFromPowerRatioU is DbFromPowerRatio with the uncertainty of the ratio.
func DbFromPowerRatioU[T Float](ratio Measured[T]) (Uncertain[T], error) {
	return smoothU(DbFromPowerRatioPropagate([]T{ratio.Value}, []T{ratio.StdDev}, nil))
}

// DbFromPowerRatioPropagate takes values and std_devs in the order of DbFromPowerRatio and returns the full gradient.
func DbFromPowerRatioPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return smooth(values, stdDevs, correlation, []Limit{{"ratio", 0, posInf}},
		func(v []T) (T, error) { return DbFromPowerRatio(v[0]) },
		func(x []float64) []float64 { return []float64{10 / (x[0] * math.Ln10)} }, nil)
}

// DbFromAmplitudeRatioU is DbFromAmplitudeRatio with the uncertainty of the ratio.
func DbFromAmplitudeRatioU[T Float](ratio Measured[T]) (Uncertain[T], error) {
	return smoothU(DbFromAmplitudeRatioPropagate([]T{ratio.Value}, []T{ratio.StdDev}, nil))
}

// DbFromAmplitudeRatioPropagate takes values and std_devs in the order of DbFromAmplitudeRatio and returns the full gradient.
func DbFromAmplitudeRatioPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return smooth(values, stdDevs, correlation, []Limit{{"ratio", 0, posInf}},
		func(v []T) (T, error) { return DbFromAmplitudeRatio(v[0]) },
		func(x []float64) []float64 { return []float64{20 / (x[0] * math.Ln10)} }, nil)
}

// PowerRatioFromDbU is PowerRatioFromDb with the uncertainty of the level (dB).
func PowerRatioFromDbU[T Float](level Measured[T]) (Uncertain[T], error) {
	return smoothU(PowerRatioFromDbPropagate([]T{level.Value}, []T{level.StdDev}, nil))
}

// PowerRatioFromDbPropagate takes values and std_devs in the order of PowerRatioFromDb and returns the full gradient.
func PowerRatioFromDbPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return smooth(values, stdDevs, correlation, []Limit{NoLimit("level")},
		func(v []T) (T, error) { return PowerRatioFromDb(v[0]) },
		func(x []float64) []float64 { return []float64{math.Exp(x[0]*math.Ln10/10) * math.Ln10 / 10} }, nil)
}

// AmplitudeRatioFromDbU is AmplitudeRatioFromDb with the uncertainty of the level (dB).
func AmplitudeRatioFromDbU[T Float](level Measured[T]) (Uncertain[T], error) {
	return smoothU(AmplitudeRatioFromDbPropagate([]T{level.Value}, []T{level.StdDev}, nil))
}

// AmplitudeRatioFromDbPropagate takes values and std_devs in the order of AmplitudeRatioFromDb and returns the full gradient.
func AmplitudeRatioFromDbPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return smooth(values, stdDevs, correlation, []Limit{NoLimit("level")},
		func(v []T) (T, error) { return AmplitudeRatioFromDb(v[0]) },
		func(x []float64) []float64 { return []float64{math.Exp(x[0]*math.Ln10/20) * math.Ln10 / 20} }, nil)
}

// DbDifferenceU is DbDifference with the uncertainty of the levels (dB).
func DbDifferenceU[T Float](total, background Measured[T]) (Uncertain[T], error) {
	return smoothU(DbDifferencePropagate([]T{total.Value, background.Value}, []T{total.StdDev, background.StdDev}, nil))
}

// DbDifferencePropagate takes values and std_devs in the order of DbDifference and returns the full gradient.
// It warns near_limit for total when the level difference is within two standard deviations of zero.
func DbDifferencePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	var extra *Warning
	if len(values) == 2 && len(stdDevs) == 2 {
		st, sb, r := toF64(stdDevs[0]), toF64(stdDevs[1]), 0.0
		if len(correlation) == 2 && len(correlation[0]) == 2 {
			r = toF64(correlation[0][1])
		}
		sd := math.Sqrt(math.Max(st*st+sb*sb-2*r*st*sb, 0))
		if sd > 0 && toF64(values[0])-toF64(values[1])-2*sd < 0 {
			extra = &Warning{Kind: WarningNearLimit, Input: "total"}
		}
	}
	return smooth(values, stdDevs, correlation, []Limit{NoLimit("total"), NoLimit("background")},
		func(v []T) (T, error) { return DbDifference(v[0], v[1]) },
		func(x []float64) []float64 {
			om := -math.Expm1(-(x[0] - x[1]) * math.Ln10 / 10)
			return []float64{1 / om, -(1 - om) / om}
		}, extra)
}

// ExposureLevelFromLeqU is ExposureLevelFromLeq with the uncertainty of the inputs (dB, seconds).
func ExposureLevelFromLeqU[T Float](leq, duration Measured[T]) (Uncertain[T], error) {
	return smoothU(ExposureLevelFromLeqPropagate([]T{leq.Value, duration.Value}, []T{leq.StdDev, duration.StdDev}, nil))
}

// ExposureLevelFromLeqPropagate takes values and std_devs in the order of ExposureLevelFromLeq and returns the full gradient.
func ExposureLevelFromLeqPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return smooth(values, stdDevs, correlation, []Limit{NoLimit("leq"), {"duration", 0, posInf}},
		func(v []T) (T, error) { return ExposureLevelFromLeq(v[0], v[1]) },
		func(x []float64) []float64 { return []float64{1, 10 / (x[1] * math.Ln10)} }, nil)
}

// AllowedDurationU is AllowedDuration with the uncertainty of the inputs (dB, dB, time, dB per doubling).
func AllowedDurationU[T Float](level, criterionLevel, criterionDuration, exchangeRate Measured[T]) (Uncertain[T], error) {
	return smoothU(AllowedDurationPropagate([]T{level.Value, criterionLevel.Value, criterionDuration.Value, exchangeRate.Value},
		[]T{level.StdDev, criterionLevel.StdDev, criterionDuration.StdDev, exchangeRate.StdDev}, nil))
}

// AllowedDurationPropagate takes values and std_devs in the order of AllowedDuration and returns the full gradient.
func AllowedDurationPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return smooth(values, stdDevs, correlation,
		[]Limit{NoLimit("level"), NoLimit("criterion_level"), {"criterion_duration", 0, posInf}, {"exchange_rate", 0, posInf}},
		func(v []T) (T, error) { return AllowedDuration(v[0], v[1], v[2], v[3]) },
		func(x []float64) []float64 {
			o := x[2] * math.Exp(-(x[0]-x[1])/x[3]*math.Ln2)
			return []float64{-o * math.Ln2 / x[3], o * math.Ln2 / x[3], o / x[2], o * math.Ln2 * (x[0] - x[1]) / (x[3] * x[3])}
		}, nil)
}

// DoseToTwaU is DoseToTwa with the uncertainty of the inputs (percent, dB, dB per doubling).
func DoseToTwaU[T Float](dose, criterionLevel, exchangeRate Measured[T]) (Uncertain[T], error) {
	return smoothU(DoseToTwaPropagate([]T{dose.Value, criterionLevel.Value, exchangeRate.Value},
		[]T{dose.StdDev, criterionLevel.StdDev, exchangeRate.StdDev}, nil))
}

// DoseToTwaPropagate takes values and std_devs in the order of DoseToTwa and returns the full gradient.
func DoseToTwaPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return smooth(values, stdDevs, correlation, []Limit{{"dose", 0, posInf}, NoLimit("criterion_level"), {"exchange_rate", 0, posInf}},
		func(v []T) (T, error) { return DoseToTwa(v[0], v[1], v[2]) },
		func(x []float64) []float64 {
			return []float64{x[2] / (x[0] * math.Ln2), 1, math.Log2(x[0]) - math.Log2(100)}
		}, nil)
}

// CriticalFrequencyU is CriticalFrequency with the uncertainty of the inputs (m/s, m, Pa, kg/m³, ratio).
func CriticalFrequencyU[T Float](speed, thickness, youngModulus, density, poissonRatio Measured[T]) (Uncertain[T], error) {
	return smoothU(CriticalFrequencyPropagate([]T{speed.Value, thickness.Value, youngModulus.Value, density.Value, poissonRatio.Value},
		[]T{speed.StdDev, thickness.StdDev, youngModulus.StdDev, density.StdDev, poissonRatio.StdDev}, nil))
}

// CriticalFrequencyPropagate takes values and std_devs in the order of CriticalFrequency and returns the full gradient.
func CriticalFrequencyPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return smooth(values, stdDevs, correlation,
		[]Limit{{"speed", 0, posInf}, {"thickness", 0, posInf}, {"young_modulus", 0, posInf}, {"density", 0, posInf}, {"poisson_ratio", 0, 1}},
		func(v []T) (T, error) { return CriticalFrequency(v[0], v[1], v[2], v[3], v[4]) },
		func(x []float64) []float64 {
			fc := x[0] * x[0] / (2 * math.Pi * x[1]) * math.Sqrt(12*x[3]*(1-x[4])*(1+x[4])/x[2])
			return []float64{2 * fc / x[0], -fc / x[1], -0.5 * fc / x[2], 0.5 * fc / x[3], -fc * x[4] / ((1 - x[4]) * (1 + x[4]))}
		}, nil)
}

// SabineReverberationTimeU is SabineReverberationTime with the uncertainty of the inputs (m³, m², m/s, 1/m).
func SabineReverberationTimeU[T Float](volume, absorptionArea, speed, attenuation Measured[T]) (Uncertain[T], error) {
	return smoothU(SabineReverberationTimePropagate([]T{volume.Value, absorptionArea.Value, speed.Value, attenuation.Value},
		[]T{volume.StdDev, absorptionArea.StdDev, speed.StdDev, attenuation.StdDev}, nil))
}

// SabineReverberationTimePropagate takes values and std_devs in the order of SabineReverberationTime and returns the full gradient.
func SabineReverberationTimePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return smooth(values, stdDevs, correlation,
		[]Limit{{"volume", 0, posInf}, {"absorption_area", 0, posInf}, {"speed", 0, posInf}, {"attenuation", 0, posInf}},
		func(v []T) (T, error) { return SabineReverberationTime(v[0], v[1], v[2], v[3]) },
		func(x []float64) []float64 {
			g := x[1] + 4*x[3]*x[0]
			t := roomK * x[0] / (x[2] * g)
			return []float64{t/x[0] - t*4*x[3]/g, -t / g, -t / x[2], -t * 4 * x[0] / g}
		}, nil)
}

// RoomConstantU is RoomConstant with the uncertainty of the absorption area (m²) and the mean coefficient.
func RoomConstantU[T Float](absorptionArea, meanCoefficient Measured[T]) (Uncertain[T], error) {
	return smoothU(RoomConstantPropagate([]T{absorptionArea.Value, meanCoefficient.Value}, []T{absorptionArea.StdDev, meanCoefficient.StdDev}, nil))
}

// RoomConstantPropagate takes values and std_devs in the order of RoomConstant and returns the full gradient.
func RoomConstantPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return smooth(values, stdDevs, correlation, []Limit{{"absorption_area", 0, posInf}, {"mean_coefficient", 0, 1}},
		func(v []T) (T, error) { return RoomConstant(v[0], v[1]) },
		func(x []float64) []float64 { d := 1 - x[1]; return []float64{1 / d, x[0] / (d * d)} }, nil)
}

// CriticalDistanceU is CriticalDistance with the uncertainty of the directivity and the room constant (m²).
func CriticalDistanceU[T Float](directivity, roomConstant Measured[T]) (Uncertain[T], error) {
	return smoothU(CriticalDistancePropagate([]T{directivity.Value, roomConstant.Value}, []T{directivity.StdDev, roomConstant.StdDev}, nil))
}

// CriticalDistancePropagate takes values and std_devs in the order of CriticalDistance and returns the full gradient.
func CriticalDistancePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return smooth(values, stdDevs, correlation, []Limit{{"directivity", 0, posInf}, {"room_constant", 0, posInf}},
		func(v []T) (T, error) { return CriticalDistance(v[0], v[1]) },
		func(x []float64) []float64 {
			dc := math.Sqrt(x[0]) / (4 * math.Sqrt(math.Pi)) * math.Sqrt(x[1])
			return []float64{0.5 * dc / x[0], 0.5 * dc / x[1]}
		}, nil)
}

var modeLimits = []Limit{{"volume", 0, posInf}, {"area", 0, posInf}, {"edge_length", 0, posInf}, {"frequency", 0, posInf}, {"speed", 0, posInf}}

// ModeCountU is ModeCount with the uncertainty of the inputs (m³, m², m, Hz, m/s).
func ModeCountU[T Float](volume, area, edgeLength, frequency, speed Measured[T]) (Uncertain[T], error) {
	return smoothU(ModeCountPropagate([]T{volume.Value, area.Value, edgeLength.Value, frequency.Value, speed.Value},
		[]T{volume.StdDev, area.StdDev, edgeLength.StdDev, frequency.StdDev, speed.StdDev}, nil))
}

// ModeCountPropagate takes values and std_devs in the order of ModeCount and returns the full gradient.
func ModeCountPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return smooth(values, stdDevs, correlation, modeLimits,
		func(v []T) (T, error) { return ModeCount(v[0], v[1], v[2], v[3], v[4]) },
		func(x []float64) []float64 {
			q := x[3] / x[4]
			slope := 4*math.Pi*x[0]*q*q + 0.5*math.Pi*x[1]*q + x[2]/8
			return []float64{4.0 / 3.0 * math.Pi * q * q * q, 0.25 * math.Pi * q * q, q / 8, slope / x[4], -slope * q / x[4]}
		}, nil)
}

// ModalDensityU is ModalDensity with the uncertainty of the inputs (m³, m², m, Hz, m/s).
func ModalDensityU[T Float](volume, area, edgeLength, frequency, speed Measured[T]) (Uncertain[T], error) {
	return smoothU(ModalDensityPropagate([]T{volume.Value, area.Value, edgeLength.Value, frequency.Value, speed.Value},
		[]T{volume.StdDev, area.StdDev, edgeLength.StdDev, frequency.StdDev, speed.StdDev}, nil))
}

// ModalDensityPropagate takes values and std_devs in the order of ModalDensity and returns the full gradient.
func ModalDensityPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return smooth(values, stdDevs, correlation, modeLimits,
		func(v []T) (T, error) { return ModalDensity(v[0], v[1], v[2], v[3], v[4]) },
		func(x []float64) []float64 {
			q, c := x[3]/x[4], x[4]
			p := 4*math.Pi*x[0]*q*q + 0.5*math.Pi*x[1]*q + x[2]/8
			dp := 8*math.Pi*x[0]*q + 0.5*math.Pi*x[1]
			return []float64{4 * math.Pi * q * q / c, 0.5 * math.Pi * q / c, 1 / (8 * c), dp / (c * c), -dp*q/(c*c) - p/(c*c)}
		}, nil)
}

// MeanFreePathU is MeanFreePath with the uncertainty of the volume (m³) and the area (m²).
func MeanFreePathU[T Float](volume, area Measured[T]) (Uncertain[T], error) {
	return smoothU(MeanFreePathPropagate([]T{volume.Value, area.Value}, []T{volume.StdDev, area.StdDev}, nil))
}

// MeanFreePathPropagate takes values and std_devs in the order of MeanFreePath and returns the full gradient.
func MeanFreePathPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return smooth(values, stdDevs, correlation, []Limit{{"volume", 0, posInf}, {"area", 0, posInf}},
		func(v []T) (T, error) { return MeanFreePath(v[0], v[1]) },
		func(x []float64) []float64 { return []float64{4 / x[1], -4 * x[0] / (x[1] * x[1])} }, nil)
}
