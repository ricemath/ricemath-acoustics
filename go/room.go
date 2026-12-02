package acoustics

import "math"

// roomK is 24 ln 10, the 60 dB decay constant of a diffuse field.
const roomK = 55.262_042_231_857_095

func checkCoefficient[T Float](name string, v T) error {
	return check(isFinite(v) && v >= 0 && v <= 1, name, "must be finite and in [0, 1]")
}

func checkSurfaces[T Float](areas, coefficients []T) error {
	if err := checkSlice("areas", areas); err != nil {
		return err
	}
	for _, s := range areas {
		if err := checkNonNegative("areas", s); err != nil {
			return err
		}
	}
	if err := checkSlice("coefficients", coefficients); err != nil {
		return err
	}
	if err := check(len(coefficients) == len(areas), "coefficients", "must have the length of areas"); err != nil {
		return err
	}
	for _, a := range coefficients {
		if err := checkCoefficient("coefficients", a); err != nil {
			return err
		}
	}
	return nil
}

// firstError returns the first non-nil error, keeping the order of the checks.
func firstError(errs ...error) error {
	for _, err := range errs {
		if err != nil {
			return err
		}
	}
	return nil
}

func roomTime[T Float](volume, area, speed, attenuation T) (T, error) {
	denominator := speed * (area + T(T(fromF64[T](4)*attenuation)*volume))
	if denominator <= 0 {
		return 0, &NoValueError{Reason: "no absorption gives an infinite reverberation time"}
	}
	return out(fromF64[T](roomK) * volume / denominator)
}

// airTarget returns K V/(c T) - 4 m V, the absorption area that gives a target time.
func airTarget[T Float](volume, reverberationTime, speed, attenuation T) (T, error) {
	q := fromF64[T](roomK)*volume/(speed*reverberationTime) - T(T(fromF64[T](4)*attenuation)*volume)
	if q < 0 {
		return 0, &NoValueError{Reason: "air absorption alone gives a shorter reverberation time than the target"}
	}
	return q, nil
}

// AbsorptionArea returns the sum of S_i alpha_i in the unit of the areas.
// It returns InvalidInputError for areas then coefficients; NoValueError for a non-finite result.
func AbsorptionArea[T Float](areas []T, coefficients []T) (T, error) {
	if err := checkSurfaces(areas, coefficients); err != nil {
		return 0, err
	}
	var area T
	for i, s := range areas {
		area = area + T(s*coefficients[i])
	}
	return out(area)
}

// MeanAbsorptionCoefficient returns sum(S_i alpha_i)/sum(S_i), dimensionless.
// It returns InvalidInputError for areas then coefficients; NoValueError for a zero total area.
func MeanAbsorptionCoefficient[T Float](areas []T, coefficients []T) (T, error) {
	if err := checkSurfaces(areas, coefficients); err != nil {
		return 0, err
	}
	var absorption, total T
	for i, s := range areas {
		absorption = absorption + T(s*coefficients[i])
		total = total + s
	}
	if total <= 0 {
		return 0, &NoValueError{Reason: "the total surface area is zero"}
	}
	return out(absorption / total)
}

// SabineReverberationTime returns K V/(c (A + 4 m V)) in seconds, K = 24 ln 10.
// It returns InvalidInputError for volume, absorption_area, speed, attenuation; NoValueError for no absorption.
func SabineReverberationTime[T Float](volume T, absorptionArea T, speed T, attenuation T) (T, error) {
	if err := firstError(checkPositive("volume", volume), checkNonNegative("absorption_area", absorptionArea),
		checkPositive("speed", speed), checkNonNegative("attenuation", attenuation)); err != nil {
		return 0, err
	}
	return roomTime(volume, absorptionArea, speed, attenuation)
}

// EyringReverberationTime returns K V/(c (-S ln(1-alpha) + 4 m V)) in seconds.
// It returns InvalidInputError for volume, surface_area, mean_coefficient, speed, attenuation; NoValueError for no absorption.
func EyringReverberationTime[T Float](volume T, surfaceArea T, meanCoefficient T, speed T, attenuation T) (T, error) {
	if err := firstError(checkPositive("volume", volume), checkPositive("surface_area", surfaceArea),
		checkCoefficient("mean_coefficient", meanCoefficient), checkPositive("speed", speed),
		checkNonNegative("attenuation", attenuation)); err != nil {
		return 0, err
	}
	return roomTime(volume, -surfaceArea*ln1p(-meanCoefficient), speed, attenuation)
}

// SabineAbsorptionArea returns K V/(c T) - 4 m V, the absorption area for a target time.
// It returns InvalidInputError for volume, reverberation_time, speed, attenuation; NoValueError for a negative area.
func SabineAbsorptionArea[T Float](volume T, reverberationTime T, speed T, attenuation T) (T, error) {
	if err := firstError(checkPositive("volume", volume), checkPositive("reverberation_time", reverberationTime),
		checkPositive("speed", speed), checkNonNegative("attenuation", attenuation)); err != nil {
		return 0, err
	}
	q, err := airTarget(volume, reverberationTime, speed, attenuation)
	if err != nil {
		return 0, err
	}
	return out(q)
}

// EyringMeanCoefficient returns 1 - exp(-(K V/(c T) - 4 m V)/S), dimensionless.
// It returns InvalidInputError for volume, surface_area, reverberation_time, speed, attenuation; NoValueError for a negative exponent.
func EyringMeanCoefficient[T Float](volume T, surfaceArea T, reverberationTime T, speed T, attenuation T) (T, error) {
	if err := firstError(checkPositive("volume", volume), checkPositive("surface_area", surfaceArea),
		checkPositive("reverberation_time", reverberationTime), checkPositive("speed", speed),
		checkNonNegative("attenuation", attenuation)); err != nil {
		return 0, err
	}
	q, err := airTarget(volume, reverberationTime, speed, attenuation)
	if err != nil {
		return 0, err
	}
	return out(-expM1(-q / surfaceArea))
}

// MillingtonReverberationTime returns K V/(c (sum -S_i ln(1-alpha_i) + 4 m V)) in seconds.
// It returns InvalidInputError for volume, areas, coefficients, speed, attenuation; NoValueError for no absorption.
func MillingtonReverberationTime[T Float](volume T, areas []T, coefficients []T, speed T, attenuation T) (T, error) {
	if err := checkPositive("volume", volume); err != nil {
		return 0, err
	}
	if err := firstError(checkSurfaces(areas, coefficients), checkPositive("speed", speed),
		checkNonNegative("attenuation", attenuation)); err != nil {
		return 0, err
	}
	var area T
	for i, s := range areas {
		area = area + T(-s*ln1p(-coefficients[i]))
	}
	return roomTime(volume, area, speed, attenuation)
}

// RoomConstant returns A/(1 - alpha), the room constant in the unit of A.
// It returns InvalidInputError for absorption_area, mean_coefficient (also when 1); NoValueError for overflow.
func RoomConstant[T Float](absorptionArea T, meanCoefficient T) (T, error) {
	if err := firstError(checkPositive("absorption_area", absorptionArea), checkCoefficient("mean_coefficient", meanCoefficient),
		check(meanCoefficient < 1, "mean_coefficient", "must be less than 1")); err != nil {
		return 0, err
	}
	return out(absorptionArea / (1 - meanCoefficient))
}

// CriticalDistance returns sqrt(Q/(4 pi)) sqrt(R) in metres.
// It returns InvalidInputError for directivity, room_constant; NoValueError for overflow.
func CriticalDistance[T Float](directivity T, roomConstant T) (T, error) {
	if err := firstError(checkPositive("directivity", directivity), checkPositive("room_constant", roomConstant)); err != nil {
		return 0, err
	}
	return out((sqrt(directivity) / (fromF64[T](4) * sqrt(fromF64[T](math.Pi)))) * sqrt(roomConstant))
}

// DirectReverberantLevel returns Lw + 10 log10(Q/(4 pi r^2) + 4/R) in dB, by a log-sum.
// It returns InvalidInputError for power_level, directivity, distance, room_constant; NoValueError for overflow.
func DirectReverberantLevel[T Float](powerLevel T, directivity T, distance T, roomConstant T) (T, error) {
	if err := firstError(checkPositive("power_level", powerLevel), checkPositive("directivity", directivity),
		checkPositive("distance", distance), checkPositive("room_constant", roomConstant)); err != nil {
		return 0, err
	}
	four, ln10 := fromF64[T](4), fromF64[T](math.Ln10)
	direct := ln(directivity) - ln(four) - ln(fromF64[T](math.Pi)) - T(2*ln(distance))
	diffuse := ln(four) - ln(roomConstant)
	high := fmax(direct, diffuse)
	energy := high + ln1p(exp(fmin(direct, diffuse)-high))
	return out(powerLevel + T((10/ln10)*energy))
}

// SchroederFrequency returns c^(3/2) sqrt(T/V)/(2 sqrt(ln 10)) in Hz, with a log-domain fallback.
// It returns InvalidInputError for reverberation_time, volume, speed; NoValueError for overflow.
func SchroederFrequency[T Float](reverberationTime T, volume T, speed T) (T, error) {
	if err := firstError(checkPositive("reverberation_time", reverberationTime), checkPositive("volume", volume),
		checkPositive("speed", speed)); err != nil {
		return 0, err
	}
	ln10 := fromF64[T](math.Ln10)
	r := speed * sqrt(speed) * sqrt(reverberationTime) / sqrt(volume) / (2 * sqrt(ln10))
	if isFinite(r) && r > 0 {
		return r, nil
	}
	return out(exp((T(3*ln(speed)) + ln(reverberationTime) - ln(volume) - ln(fromF64[T](4)*ln10)) * fromF64[T](0.5)))
}

func modeComponent[T Float](speed, length T, order uint32) T {
	if order == 0 {
		return 0
	}
	n := fromU32[T](order)
	c := (speed / length) * (n * fromF64[T](0.5))
	if !isFinite(c) || c <= 0 {
		c = exp(ln(speed) - ln(length) + ln(n) - ln(fromF64[T](2)))
	}
	return c
}

// RectangularModeFrequency returns (c/2) sqrt(sum (n_i/L_i)^2) in Hz.
// It returns InvalidInputError for lengths, speed; NoValueError for the zero order or overflow.
func RectangularModeFrequency[T Float](lengths [3]T, orders [3]uint32, speed T) (T, error) {
	for _, l := range lengths {
		if err := checkPositive("lengths", l); err != nil {
			return 0, err
		}
	}
	if err := checkPositive("speed", speed); err != nil {
		return 0, err
	}
	if orders == [3]uint32{} {
		return 0, &NoValueError{Reason: "the zero order is not a mode"}
	}
	var parts [3]T
	var scale T
	for i := range parts {
		parts[i] = modeComponent(speed, lengths[i], orders[i])
		scale = fmax(scale, parts[i])
	}
	if scale <= 0 {
		return 0, nil
	}
	var sum T
	for _, b := range parts {
		sum = sum + T((b/scale)*(b/scale))
	}
	return out(scale * sqrt(sum))
}

func checkModal[T Float](volume, area, edge, frequency, speed T) error {
	return firstError(checkPositive("volume", volume), checkPositive("area", area), checkPositive("edge_length", edge),
		checkNonNegative("frequency", frequency), checkPositive("speed", speed))
}

// ModeCount returns the Weyl count of modes below f, dimensionless.
// It returns InvalidInputError for volume, area, edge_length, frequency, speed; NoValueError for overflow.
func ModeCount[T Float](volume T, area T, edgeLength T, frequency T, speed T) (T, error) {
	if err := checkModal(volume, area, edgeLength, frequency, speed); err != nil {
		return 0, err
	}
	pi, q := fromF64[T](math.Pi), frequency/speed
	cubic := T(T(T(fromF64[T](4.0/3.0)*pi)*volume) * q)
	inner := T((cubic + T(pi*area)/fromF64[T](4)) * q)
	return out(q * (inner + edgeLength/fromF64[T](8)))
}

// ModalDensity returns the derivative of ModeCount in modes per Hz.
// It returns InvalidInputError for volume, area, edge_length, frequency, speed; NoValueError for overflow.
func ModalDensity[T Float](volume T, area T, edgeLength T, frequency T, speed T) (T, error) {
	if err := checkModal(volume, area, edgeLength, frequency, speed); err != nil {
		return 0, err
	}
	pi, q := fromF64[T](math.Pi), frequency/speed
	cubic := T(T(T(fromF64[T](4)*pi)*volume) * q)
	inner := T((cubic + T(T(pi*area)*fromF64[T](0.5))) * q)
	return out((inner + edgeLength/fromF64[T](8)) / speed)
}

// MeanFreePath returns 4 V/S in metres.
// It returns InvalidInputError for volume, area; NoValueError for overflow.
func MeanFreePath[T Float](volume T, area T) (T, error) {
	if err := firstError(checkPositive("volume", volume), checkPositive("area", area)); err != nil {
		return 0, err
	}
	return out((volume / area) * fromF64[T](4))
}

// FitzroyReverberationTime returns (24 ln 10/c)(V/S) sum (S_i/S)/(-ln(1-alpha_i)) in seconds.
// It returns InvalidInputError for volume, areas, coefficients (each above 0), speed; NoValueError for overflow.
func FitzroyReverberationTime[T Float](volume T, areas [3]T, coefficients [3]T, speed T) (T, error) {
	if err := checkPositive("volume", volume); err != nil {
		return 0, err
	}
	for _, s := range areas {
		if err := checkPositive("areas", s); err != nil {
			return 0, err
		}
	}
	for _, a := range coefficients {
		if err := firstError(checkCoefficient("coefficients", a), checkPositive("coefficients", a)); err != nil {
			return 0, err
		}
	}
	if err := checkPositive("speed", speed); err != nil {
		return 0, err
	}
	total, err := out(areas[0] + areas[1] + areas[2])
	if err != nil {
		return 0, err
	}
	var sum T
	for i, s := range areas {
		if coefficients[i] < 1 {
			sum = sum + (s/total)/-ln1p(-coefficients[i])
		}
	}
	return out((fromF64[T](24) * fromF64[T](math.Ln10) / speed) * (volume / total) * sum)
}
