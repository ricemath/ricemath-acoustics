package acoustics

import "math"

func partitionParameter[T Float](surfaceMass, frequency, impedance T) (T, error) {
	if err := checkPositive("surface_mass", surfaceMass); err != nil {
		return 0, err
	}
	if err := checkPositive("frequency", frequency); err != nil {
		return 0, err
	}
	if err := checkPositive("impedance", impedance); err != nil {
		return 0, err
	}
	return 0, nil
}

// MassLawNormal returns 10 log10(1+(pi*frequency*surfaceMass/impedance)²) in dB, using kg/m², Hz and rayl.
// InvalidInputError rejects nonpositive/nonfinite surface_mass, frequency or impedance in order; NoValueError rejects a nonfinite parameter or result.
func MassLawNormal[T Float](surfaceMass T, frequency T, impedance T) (T, error) {
	if _, err := partitionParameter(surfaceMass, frequency, impedance); err != nil {
		return 0, err
	}
	a, err := out(T(T(T(math.Pi)*frequency)*surfaceMass) / impedance)
	if err != nil {
		return 0, err
	}
	k := T(10) / ln10[T]()
	if a <= 1 {
		return out(k * ln1p(a*a))
	}
	y := 1 / a
	return out(T(20*log10(a)) + T(k*ln1p(y*y)))
}

// MassLawDiffuse returns -10 log10(log1p(q/(1+y²))/q) in dB, with a=pi*f*m/Z, q=(a*sin(angle))² and y=a*cos(angle).
// Units are kg/m², Hz, rayl and radians. InvalidInputError rejects nonpositive/nonfinite inputs or limit_angle above pi/2; NoValueError rejects nonfinite a, q or result. Subnormal q returns zero.
func MassLawDiffuse[T Float](surfaceMass T, frequency T, impedance T, limitAngle T) (T, error) {
	if _, err := partitionParameter(surfaceMass, frequency, impedance); err != nil {
		return 0, err
	}
	if err := checkPositive("limit_angle", limitAngle); err != nil {
		return 0, err
	}
	if err := check(limitAngle <= T(math.Pi)*0.5, "limit_angle", "must be at most pi / 2"); err != nil {
		return 0, err
	}
	a, err := out(T(T(T(math.Pi)*frequency)*surfaceMass) / impedance)
	if err != nil {
		return 0, err
	}
	x, y := a*sin(limitAngle), a*cos(limitAngle)
	q, err := out(x * x)
	if err != nil {
		return 0, err
	}
	minimum := fromF64[T](pick(is32[T](), 0x1p-126, 0x1p-1022))
	if q < minimum {
		return 0, nil
	}
	u := q / (1 + T(y*y))
	tau := ln1p(u) / q
	return out(-10 * log10(tau))
}

// CriticalFrequency returns speed²/(2*pi*thickness)*sqrt(12*density*(1-poissonRatio²)/youngModulus) in Hz for SI inputs.
// InvalidInputError rejects nonpositive/nonfinite speed, thickness, young_modulus or density, then poisson_ratio outside [0,1); NoValueError rejects nonfinite results.
func CriticalFrequency[T Float](speed T, thickness T, youngModulus T, density T, poissonRatio T) (T, error) {
	if err := checkPositive("speed", speed); err != nil {
		return 0, err
	}
	if err := checkPositive("thickness", thickness); err != nil {
		return 0, err
	}
	if err := checkPositive("young_modulus", youngModulus); err != nil {
		return 0, err
	}
	if err := checkPositive("density", density); err != nil {
		return 0, err
	}
	if err := checkNonNegative("poisson_ratio", poissonRatio); err != nil {
		return 0, err
	}
	if err := check(poissonRatio < 1, "poisson_ratio", "must be less than 1"); err != nil {
		return 0, err
	}
	w := T(T(12*density)*T((1-poissonRatio)*(1+poissonRatio))) / youngModulus
	return out(T(T(speed*speed)/T(T(2)*T(math.Pi)*thickness)) * sqrt(w))
}
