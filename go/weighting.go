package acoustics

import "math"

const (
	weightingF1 = 20.598997057568145
	weightingF2 = 107.65264864304628
	weightingF3 = 737.8622307362899
	weightingF4 = 12194.21714799801
)

// weightingTerm computes 10 log10(1+x*x) without squaring a large x.
func weightingTerm[T Float](x T) T {
	k := T(10) / ln10[T]()
	if x <= 1 {
		return k * ln1p(x*x)
	}
	y := 1 / x
	return T(20*log10(x)) + T(k*ln1p(y*y))
}

// AWeighting returns (((2-2L(f1/f))-L(f2/f))-L(f3/f))-2L(f/f4) dB for Hz, L(x)=10 log10(1+x*x).
// InvalidInputError rejects nonpositive/nonfinite frequency; NoValueError rejects overflow.
func AWeighting[T Float](frequency T) (T, error) {
	if err := checkPositive("frequency", frequency); err != nil {
		return 0, err
	}
	l1, l2 := weightingTerm(T(weightingF1)/frequency), weightingTerm(T(weightingF2)/frequency)
	l3, l4 := weightingTerm(T(weightingF3)/frequency), weightingTerm(frequency/T(weightingF4))
	return out((((2 - T(2*l1)) - l2) - l3) - T(2*l4))
}

// CWeighting returns (0.062-2L(f1/f))-2L(f/f4) dB for Hz, with L as in AWeighting.
// InvalidInputError rejects nonpositive/nonfinite frequency; NoValueError rejects overflow.
func CWeighting[T Float](frequency T) (T, error) {
	if err := checkPositive("frequency", frequency); err != nil {
		return 0, err
	}
	l1, l4 := weightingTerm(T(weightingF1)/frequency), weightingTerm(frequency/T(weightingF4))
	return out((T(0.062) - T(2*l1)) - T(2*l4))
}

// FrequencyWeighting returns AWeighting, CWeighting, or exactly zero dB (Z) at frequency Hz.
// InvalidInputError rejects invalid frequency or weighting; NoValueError rejects A/C overflow.
func FrequencyWeighting[T Float](weighting Weighting, frequency T) (T, error) {
	switch weighting {
	case WeightingA:
		return AWeighting(frequency)
	case WeightingC:
		return CWeighting(frequency)
	case WeightingZ:
		return 0, checkPositive("frequency", frequency)
	default:
		return 0, &InvalidInputError{Name: "weighting", Reason: "must be A, C or Z"}
	}
}

// WeightingFilter writes bilinear [b0,b1,b2,1,a1,a2] rows with p=(1-q)/(1+q), q=pi*f/sampleRate, normalized at 1000 Hz.
// Returns 3/2/0 rows for A/C/Z. InvalidInputError checks sample_rate (positive finite Hz, >2000 for A/C), then sos capacity.
// Invalid weighting returns InvalidInputError; unrepresentable coefficients return NoValueError.
func WeightingFilter[T Float](weighting Weighting, sampleRate T, sos [][6]T) (int, error) {
	if err := checkPositive("sample_rate", sampleRate); err != nil {
		return 0, err
	}
	n := 0
	switch weighting {
	case WeightingA:
		n = 3
	case WeightingC:
		n = 2
	case WeightingZ:
		return 0, nil
	default:
		return 0, &InvalidInputError{Name: "weighting", Reason: "must be A, C or Z"}
	}
	if err := check(sampleRate > 2000, "sample_rate", "must exceed 2000 Hz"); err != nil {
		return 0, err
	}
	if err := check(len(sos) >= n, "sos", "too short"); err != nil {
		return 0, err
	}
	pole := func(f float64) T { q := T(T(math.Pi)*T(f)) / sampleRate; return (1 - q) / (1 + q) }
	p1, p2, p3, p4 := pole(weightingF1), pole(weightingF2), pole(weightingF3), pole(weightingF4)
	section := func(p, q, z T) [6]T { return [6]T{1, z, 1, 1, -(p + q), p * q} }
	rows := [3][6]T{section(p1, p1, -2), section(p4, p4, 2), section(p4, p4, 2)}
	if n == 3 {
		rows[1] = section(p2, p3, -2)
	}
	reference, err := FrequencyWeighting(weighting, T(1000))
	if err != nil {
		return 0, err
	}
	response, err := SosResponseDb(rows[:n], T(1000), sampleRate)
	if err != nil {
		return 0, err
	}
	gain, err := out(weightingExp10((reference - response) / 20))
	if err != nil {
		return 0, err
	}
	for i := range 3 {
		rows[0][i], err = out(rows[0][i] * gain)
		if err != nil {
			return 0, err
		}
	}
	copy(sos, rows[:n])
	return n, nil
}

func checkWeightingSOS[T Float](sos [][6]T) error {
	for _, row := range sos {
		for _, v := range row {
			if err := checkFinite("sos", v); err != nil {
				return err
			}
		}
		if err := check(abs(row[3]-1) <= 0, "sos", "a0 must be 1"); err != nil {
			return err
		}
	}
	return nil
}

// weightingCos uses a small-angle Taylor series to limit SOS cancellation error.
func weightingCos[T Float](x T) T {
	if is32[T]() || abs(x) >= 0.5 {
		return cos(x)
	}
	y := x * x
	p := T(1.0 / 20922789888000.0)
	for _, denominator := range [...]float64{87178291200, 479001600, 3628800, 40320, 720, 24} {
		p = T(1/denominator) - y*p
	}
	return 1 - y*(0.5-y*p)
}

// SosResponseDb returns 10 sum log10(|B|²/|A|²) dB. InvalidInputError checks finite sos with a0=1,
// positive finite frequency and sample_rate (Hz), then Nyquist. NoValueError rejects zero/nonfinite response.
func SosResponseDb[T Float](sos [][6]T, frequency T, sampleRate T) (T, error) {
	if err := checkWeightingSOS(sos); err != nil {
		return 0, err
	}
	if err := checkPositive("frequency", frequency); err != nil {
		return 0, err
	}
	if err := checkPositive("sample_rate", sampleRate); err != nil {
		return 0, err
	}
	if err := check(frequency < sampleRate*0.5, "frequency", "must be below Nyquist"); err != nil {
		return 0, err
	}
	w := T(2*T(math.Pi)) * (frequency / sampleRate)
	c, s := weightingCos(w), sin(w)
	norm := func(b0, b1, b2 T) T { re, im := T((b0+b2)*c)+b1, (b0-b2)*s; return T(re*re) + T(im*im) }
	db := T(0)
	for _, r := range sos {
		db += T(10 * (weightingLog10(norm(r[0], r[1], r[2])) - weightingLog10(norm(r[3], r[4], r[5]))))
	}
	return out(db)
}

// SosFilter applies y=b0*x+s0, s0=b1*x-a1*y+s1, s1=b2*x-a2*y, retaining amplitude units.
// InvalidInputError checks normalized finite sos, active state, finite input, then out length.
// NoValueError rejects nonfinite arithmetic; completed samples/sections retain their updates.
func SosFilter[T Float](sos [][6]T, state [][2]T, input []T, output []T) error {
	if err := checkWeightingSOS(sos); err != nil {
		return err
	}
	valid := len(state) >= len(sos)
	for _, st := range state[:min(len(state), len(sos))] {
		valid = valid && isFinite(st[0]) && isFinite(st[1])
	}
	if err := check(valid, "state", "too short or nonfinite"); err != nil {
		return err
	}
	for _, v := range input {
		if err := checkFinite("input", v); err != nil {
			return err
		}
	}
	if err := check(len(output) >= len(input), "out", "too short"); err != nil {
		return err
	}
	for i, v := range input {
		x := v
		for j, r := range sos {
			y := T(r[0]*x) + state[j][0]
			s0 := (T(r[1]*x) - T(r[4]*y)) + state[j][1]
			s1 := T(r[2]*x) - T(r[5]*y)
			if !isFinite(y) || !isFinite(s0) || !isFinite(s1) {
				_, err := out(T(math.NaN()))
				return err
			}
			state[j], x = [2]T{s0, s1}, y
		}
		output[i] = x
	}
	return nil
}

func checkWeightedBands[T Float](fraction uint32, bandLevels []T) error {
	if fraction == 0 {
		return check(false, "fraction", "must be at least 1")
	}
	return checkSlice("band_levels", bandLevels)
}

func weightedBand[T Float](weighting Weighting, fraction uint32, firstIndex int32, offset int, level T) (T, error) {
	if offset > math.MaxInt32 || int64(firstIndex)+int64(offset) > math.MaxInt32 {
		return 0, &NoValueError{Reason: "band index overflow"}
	}
	index := int64(firstIndex) + int64(offset)
	frequency, err := ExactCentreFrequency[T](fraction, int32(index))
	if err != nil {
		return 0, err
	}
	correction, err := FrequencyWeighting(weighting, frequency)
	if err != nil {
		return 0, err
	}
	return level + correction, nil
}

// WeightedBandLevels writes bandLevels[i]+FrequencyWeighting at successive exact band centres, in dB.
// InvalidInputError checks fraction, finite nonempty band_levels, then out capacity; NoValueError rejects index/centre/result overflow.
func WeightedBandLevels[T Float](weighting Weighting, fraction uint32, firstIndex int32, bandLevels []T, output []T) error {
	if err := checkWeightedBands(fraction, bandLevels); err != nil {
		return err
	}
	if err := check(len(output) >= len(bandLevels), "out", "must be at least as long as band_levels"); err != nil {
		return err
	}
	for i, level := range bandLevels {
		v, err := weightedBand(weighting, fraction, firstIndex, i, level)
		if err != nil {
			return err
		}
		output[i], err = out(v)
		if err != nil {
			return err
		}
	}
	return nil
}

// WeightedTotalLevel returns m+10 log10(sum 10^((weightedLevel-m)/10)) dB, m the maximum weighted level.
// InvalidInputError checks fraction then finite nonempty band_levels; NoValueError rejects index/centre/result overflow.
func WeightedTotalLevel[T Float](weighting Weighting, fraction uint32, firstIndex int32, bandLevels []T) (T, error) {
	if err := checkWeightedBands(fraction, bandLevels); err != nil {
		return 0, err
	}
	maximum := T(math.Inf(-1))
	for i, level := range bandLevels {
		v, err := weightedBand(weighting, fraction, firstIndex, i, level)
		if err != nil {
			return 0, err
		}
		maximum = fmax(maximum, v)
	}
	sum := T(0)
	for i, level := range bandLevels {
		v, err := weightedBand(weighting, fraction, firstIndex, i, level)
		if err != nil {
			return 0, err
		}
		sum += exp10((v - maximum) / 10)
	}
	return out(maximum + T(10*log10(sum)))
}

// Base-two log/exp reduce normalization error: log10(x)=log2(x)*log10(2), 10^x=2^(x*log2(10)).
func weightingLog10[T Float](x T) T { return T(math.Log2(float64(x)) * math.Log10(2)) }
func weightingExp10[T Float](x T) T { return T(math.Exp2(float64(x) * math.Log2(10))) }
