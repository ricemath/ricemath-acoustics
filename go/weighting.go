package acoustics

import "math"

const weightingF1, weightingF2, weightingF3, weightingF4 = 20.598997057568145, 107.65264864304628, 737.8622307362899, 12194.21714799801

func weightingTerm[T Float](x T) T {
	k := T(10) / ln10[T]()
	if x <= 1 {
		return k * ln1p(x*x)
	}
	y := 1 / x
	return T(20*log10(x)) + T(k*ln1p(y*y))
}

// AWeighting returns (((2-2L(f1/f))-L(f2/f))-L(f3/f))-2L(f/f4) dB for Hz, L(x)=10 log10(1+x*x). InvalidInputError rejects nonpositive/nonfinite frequency; NoValueError rejects overflow.
func AWeighting[T Float](frequency T) (T, error) {
	if err := checkPositive("frequency", frequency); err != nil {
		return 0, err
	}
	f := float64(frequency)
	l1, l2 := weightingTerm(weightingF1/f), weightingTerm(weightingF2/f)
	l3, l4 := weightingTerm(weightingF3/f), weightingTerm(f/weightingF4)
	return out(T((((2 - float64(2*l1)) - l2) - l3) - float64(2*l4)))
}

// CWeighting returns (0.062-2L(f1/f))-2L(f/f4) dB for Hz, with L as in AWeighting. InvalidInputError rejects nonpositive/nonfinite frequency; NoValueError rejects overflow.
func CWeighting[T Float](frequency T) (T, error) {
	if err := checkPositive("frequency", frequency); err != nil {
		return 0, err
	}
	f := float64(frequency)
	l1, l4 := weightingTerm(weightingF1/f), weightingTerm(f/weightingF4)
	return out(T((0.062 - float64(2*l1)) - float64(2*l4)))
}

// FrequencyWeighting returns AWeighting, CWeighting, or exactly zero dB (Z) at frequency Hz. InvalidInputError rejects invalid frequency or weighting; NoValueError rejects A/C overflow.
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

// WeightingFilter designs matched-pole [b0,b1,b2,1,a1,a2] rows with a three-point fitted last numerator, normalized at 1000 Hz in float64 and rounded once to T. Returns 3/2/0 rows for A/C/Z. InvalidInputError checks sample_rate (positive finite Hz, >2000 for A/C), then sos capacity. Invalid weighting returns InvalidInputError; unrepresentable coefficients return NoValueError.
// Poles are exp(-2 pi F / fs); the low numerators are [1,-2,1]. The last
// numerator is fitted at 0, 0.32 m and 0.45 m, m = min(fs,48000).
// Measured f64 maxima in dB from 10 Hz to min(20000,0.45 fs), rounded to 0.001:
// rate Hz:  8000         16000        22050        32000        44100        48000        96000     192000
// A / C:    0.069/0.081  0.130/0.131  0.156/0.156  0.181/0.181  0.196/0.196  0.199/0.199  <0.001    <0.001
// See tests/weighting_documentation.rs::measured_curve_error_table for the sweep.
// Between 0.45 fs and Nyquist, measured error is at most 0.75 dB at the listed
// rates through 32000 Hz. No class of IEC 61672-1 is claimed.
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
	fs := float64(sampleRate)
	rows := weightingDesign(weighting == WeightingA, fs)
	reference, err := FrequencyWeighting(weighting, 1000.0)
	if err != nil {
		return 0, err
	}
	// Normalize by the magnitude ratio, avoiding subtraction of rounded logarithms.
	w := 2 * math.Pi * (1000 / fs)
	c, sn := math.Cos(w), math.Sin(w)
	norm := func(v []float64) float64 {
		re, im := float64((v[0]+v[2])*c)+v[1], (v[0]-v[2])*sn
		return float64(re*re) + float64(im*im)
	}
	power := 1.0
	for _, row := range rows[:n] {
		power *= norm(row[:3]) / norm(row[3:])
	}
	gain, err := out(math.Pow(10, reference/20) / math.Sqrt(power))
	if err != nil {
		return 0, err
	}
	for i := range 3 {
		rows[0][i], err = out(rows[0][i] * gain)
		if err != nil {
			return 0, err
		}
	}
	for i := range n {
		for j, v := range rows[i] {
			sos[i][j] = T(v)
		}
	}
	return n, nil
}

// weightingPower evaluates a quadratic's squared magnitude at s=sin²(pi*f/fs).
func weightingPower(d [3]float64, s float64) float64 {
	p, m := d[0]+d[1]+d[2], d[0]-d[1]+d[2]
	return float64(p*p*(1-s)) + float64(m*m*s) - float64(16*d[0]*d[2]*s*(1-s))
}

// weightingDesign fits the last numerator at DC, 0.32*m and 0.45*m, m=min(fs,48000).
func weightingDesign(a bool, fs float64) [3][6]float64 {
	pole := func(f float64) float64 { return math.Exp(-2 * math.Pi * f / fs) }
	p1, p2, p3, p4 := pole(weightingF1), pole(weightingF2), pole(weightingF3), pole(weightingF4)
	low := [3]float64{1, -2, 1}
	d1, d2, d4 := [3]float64{1, -2 * p1, p1 * p1}, [3]float64{1, -(p2 + p3), p2 * p3}, [3]float64{1, -2 * p4, p4 * p4}
	lows := [2][3]float64{d1, d2}
	sq := func(v float64) float64 { return v * v }
	sinPower := func(f float64) float64 { return sq(math.Sin(math.Pi * f / fs)) }
	y := func(f float64) float64 {
		s := sinPower(f)
		h := func(c float64) float64 { return f * f / (float64(f*f) + float64(c*c)) }
		c := sq(h(weightingF1)) / sq(1+sq(f/weightingF4))
		if a {
			c *= h(weightingF2) * h(weightingF3)
		}
		l := 1.0
		for _, den := range lows[:pick(a, 2, 1)] {
			l *= weightingPower(low, s) / weightingPower(den, s)
		}
		return c / l * weightingPower(d4, s)
	}
	lim := sq(fs * fs * sq(1-p1) / (4 * sq(math.Pi) * weightingF1 * weightingF1))
	if a {
		lim *= sq(fs * fs * (1 - p2) * (1 - p3) / (4 * sq(math.Pi) * weightingF2 * weightingF3))
	}
	y0 := lim * sq(sq(1-p4))
	m := math.Min(fs, 48000)
	fa, fb := 0.32*m, 0.45*m
	sa, sb := sinPower(fa), sinPower(fb)
	ra, rb := (y(fa)-float64(y0*(1-sa)))/sa, (y(fb)-float64(y0*(1-sb)))/sb
	b2c := (ra - rb) / (4 * (sb - sa))
	b1c := math.Max(0, ra-float64(4*b2c*(1-sa)))
	w := (math.Sqrt(y0) + math.Sqrt(b1c)) / 2
	b0 := (w + math.Sqrt(math.Max(0, float64(w*w)+b2c))) / 2
	b1, b2 := (math.Sqrt(y0)-math.Sqrt(b1c))/2, -b2c/(4*b0)
	row := func(num, den [3]float64) [6]float64 {
		return [6]float64{num[0], num[1], num[2], den[0], den[1], den[2]}
	}
	last := row([3]float64{b0, b1, b2}, d4)
	if a {
		return [3][6]float64{row(low, d1), row(low, d2), last}
	}
	return [3][6]float64{row(low, d1), last, last}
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

// SosResponseDb returns 10 sum log10(|B|²/|A|²) dB. InvalidInputError checks finite sos with a0=1, positive finite frequency and sample_rate (Hz), then Nyquist. NoValueError rejects zero/nonfinite response.
func SosResponseDb[T Float](sos [][6]T, frequency, sampleRate T) (T, error) {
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
	c, s := cos(w), sin(w)
	norm := func(b0, b1, b2 T) T {
		re, im := T((b0+b2)*c)+b1, (b0-b2)*s
		return T(re*re) + T(im*im)
	}
	db := T(0)
	for _, r := range sos {
		db += T(10 * (log10(norm(r[0], r[1], r[2])) - log10(norm(r[3], r[4], r[5]))))
	}
	return out(db)
}

// SosFilter applies y=b0*x+s0, s0=b1*x-a1*y+s1, s1=b2*x-a2*y, retaining amplitude units. InvalidInputError checks normalized finite sos, active state, finite input, then out length. NoValueError rejects nonfinite arithmetic; completed samples/sections retain their updates.
func SosFilter[T Float](sos [][6]T, state [][2]T, input, output []T) error {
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
	if offset > math.MaxInt32 {
		return 0, &NoValueError{Reason: "band index overflow"}
	}
	index := int64(firstIndex) + int64(offset)
	if index < math.MinInt32 || index > math.MaxInt32 {
		return 0, &NoValueError{Reason: "band index overflow"}
	}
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

// WeightedBandLevels writes bandLevels[i]+FrequencyWeighting at successive exact band centers, in dB. InvalidInputError checks fraction, finite nonempty band_levels, then out capacity; NoValueError rejects index/center/result overflow.
func WeightedBandLevels[T Float](weighting Weighting, fraction uint32, firstIndex int32, bandLevels, output []T) error {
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

// WeightedTotalLevel returns m+10 log10(sum 10^((weightedLevel-m)/10)) dB, m the maximum weighted level. InvalidInputError checks fraction then finite nonempty band_levels; NoValueError rejects index/center/result overflow.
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
