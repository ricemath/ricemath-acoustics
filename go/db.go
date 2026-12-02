package acoustics

import "math"

func ln10[T Float]() T { return fromF64[T](math.Ln10) }

// DbFromPowerRatio returns the level 10*log10(ratio) in dB of a power ratio.
// InvalidInputError "ratio" rejects negative or nonfinite values; NoValueError rejects zero.
func DbFromPowerRatio[T Float](ratio T) (T, error) {
	if err := checkNonNegative("ratio", ratio); err != nil {
		return 0, err
	}
	return out(10 * log10(ratio))
}

// DbFromAmplitudeRatio returns the level 20*log10(ratio) in dB of an amplitude ratio.
// InvalidInputError "ratio" rejects negative or nonfinite values; NoValueError rejects zero.
func DbFromAmplitudeRatio[T Float](ratio T) (T, error) {
	if err := checkNonNegative("ratio", ratio); err != nil {
		return 0, err
	}
	return out(T(10*2) * log10(ratio))
}

// PowerRatioFromDb returns the dimensionless power ratio 10^(level/10) of a level in dB.
// InvalidInputError "level" rejects nonfinite values; NoValueError rejects overflow.
func PowerRatioFromDb[T Float](level T) (T, error) {
	if err := checkFinite("level", level); err != nil {
		return 0, err
	}
	return out(exp10(level / 10))
}

// AmplitudeRatioFromDb returns the dimensionless amplitude ratio 10^(level/20) of a level in dB.
// InvalidInputError "level" rejects nonfinite values; NoValueError rejects overflow.
func AmplitudeRatioFromDb[T Float](level T) (T, error) {
	if err := checkFinite("level", level); err != nil {
		return 0, err
	}
	return out(exp10(level / T(10*2)))
}

func largest[T Float](levels []T) T {
	m := T(math.Inf(-1))
	for _, l := range levels {
		m = fmax(m, l)
	}
	return m
}

// DbSum returns the energy sum m+10*log10(sum 10^((L-m)/10)) in dB, with m the largest level.
// InvalidInputError "levels" rejects an empty slice or a nonfinite level; NoValueError rejects nonfinite results.
func DbSum[T Float](levels []T) (T, error) {
	if err := checkSlice("levels", levels); err != nil {
		return 0, err
	}
	m, s := largest(levels), T(0)
	for _, l := range levels {
		s += exp10((l - m) / 10)
	}
	return out(m + T(10*log10(s)))
}

// DbMean returns the energy mean m+(10/ln 10)*ln(1+e/n) in dB, with e the sum of expm1((L-m) ln 10/10) and m the largest level.
// InvalidInputError "levels" rejects an empty slice or a nonfinite level; NoValueError rejects nonfinite results.
func DbMean[T Float](levels []T) (T, error) {
	if err := checkSlice("levels", levels); err != nil {
		return 0, err
	}
	m, e, n := largest(levels), T(0), T(0)
	for _, l := range levels {
		e += expM1(T((l-m)*ln10[T]()) / 10)
		n++
	}
	return out(m + T(T(10)/ln10[T]()*ln1p(e/n)))
}

// DbDifference returns total+10*log10(-expm1(-d ln 10/10)) in dB, with d = total-background.
// InvalidInputError rejects nonfinite "total" then "background"; NoValueError rejects total <= background or nonfinite results.
func DbDifference[T Float](total T, background T) (T, error) {
	if err := checkFinite("total", total); err != nil {
		return 0, err
	}
	if err := checkFinite("background", background); err != nil {
		return 0, err
	}
	d := total - background
	if isNaN(d) || d <= 0 {
		return 0, &NoValueError{Reason: "the total level must be greater than the background level"}
	}
	r := -expM1(-T(d*ln10[T]()) / 10)
	return out(total + T(10*log10(r)))
}
