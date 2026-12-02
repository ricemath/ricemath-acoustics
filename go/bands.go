package acoustics

import "math"

func checkBandFraction(fraction uint32) error {
	return check(fraction > 0, "fraction", "must be at least 1")
}

func bandExponent[T Float](fraction uint32, index int32) T {
	bf, xf := T(fraction), T(index)
	if fraction%2 == 1 {
		return (3 * xf) / (10 * bf)
	}
	return (3 * (T(2*xf) + 1)) / (20 * bf)
}

func normalFrequency[T Float](f T) (T, error) {
	if _, err := out(f); err != nil {
		return 0, err
	}
	minimum := pick(is32[T](), float64(0x1p-126), float64(0x1p-1022))
	if float64(f) < minimum {
		return 0, &NoValueError{Reason: "the frequency is below the smallest normal value of the type"}
	}
	return f, nil
}

// ExactCentreFrequency returns 1000*10^p in Hz, where p=3*index/(10*fraction)
// for odd fractions and 3*(2*index+1)/(20*fraction) for even fractions.
// InvalidInputError rejects zero fraction; NoValueError rejects nonfinite or subnormal results.
func ExactCentreFrequency[T Float](fraction uint32, index int32) (T, error) {
	if err := checkBandFraction(fraction); err != nil {
		return 0, err
	}
	return normalFrequency(1000 * exp10(bandExponent[T](fraction, index)))
}

// BandEdges returns 1000*10^(p-h), 1000*10^p, 1000*10^(p+h) in Hz,
// with p as in ExactCentreFrequency and h=3/(20*fraction).
// InvalidInputError rejects zero fraction; NoValueError rejects nonfinite or subnormal fields.
func BandEdges[T Float](fraction uint32, index int32) (Band[T], error) {
	if err := checkBandFraction(fraction); err != nil {
		return Band[T]{}, err
	}
	p, h := bandExponent[T](fraction, index), T(3)/(20*T(fraction))
	lower, err := normalFrequency(1000 * exp10(p-h))
	if err != nil {
		return Band[T]{}, err
	}
	centre, err := normalFrequency(1000 * exp10(p))
	if err != nil {
		return Band[T]{}, err
	}
	upper, err := normalFrequency(1000 * exp10(p+h))
	if err != nil {
		return Band[T]{}, err
	}
	return Band[T]{Lower: lower, Centre: centre, Upper: upper}, nil
}

// BandIndex returns the band containing frequency in Hz, correcting the logarithmic
// estimate ((10*fraction)/3)*log10(frequency/1000) against adjacent lower edges.
// InvalidInputError checks fraction then positive finite frequency; NoValueError
// rejects indices outside int32 or edges outside the normal finite range.
func BandIndex[T Float](fraction uint32, frequency T) (int32, error) {
	if err := checkBandFraction(fraction); err != nil {
		return 0, err
	}
	if err := checkPositive("frequency", frequency); err != nil {
		return 0, err
	}
	t := ((10 * T(fraction)) / 3) * log10(frequency/1000)
	if fraction%2 == 1 {
		t += 0.5
	}
	index, ok := floorToI32(t)
	rangeError := &NoValueError{Reason: "the band index is outside the range of i32"}
	if !ok || index == math.MaxInt32 {
		return 0, rangeError
	}
	lower, err := BandEdges[T](fraction, index)
	if err != nil {
		return 0, err
	}
	next, err := BandEdges[T](fraction, index+1)
	if err != nil {
		return 0, err
	}
	if frequency < lower.Lower {
		if index == math.MinInt32 {
			return 0, rangeError
		}
		return index - 1, nil
	}
	if frequency >= next.Lower {
		return index + 1, nil
	}
	return index, nil
}

type bandComplex[T Float] struct{ re, im T }

func bandMul[T Float](a, b bandComplex[T]) bandComplex[T] {
	return bandComplex[T]{T(a.re*b.re) - T(a.im*b.im), T(a.re*b.im) + T(a.im*b.re)}
}

func bandDiv[T Float](a, b bandComplex[T]) bandComplex[T] {
	d := T(b.re*b.re) + T(b.im*b.im)
	return bandComplex[T]{(T(a.re*b.re) + T(a.im*b.im)) / d, (T(a.im*b.re) - T(a.re*b.im)) / d}
}

func bandSqrt[T Float](a bandComplex[T]) bandComplex[T] {
	m := sqrt(T(a.re*a.re) + T(a.im*a.im))
	if m <= 0 {
		return bandComplex[T]{}
	}
	if a.re >= 0 {
		r := sqrt((m + a.re) * 0.5)
		return bandComplex[T]{r, a.im / (2 * r)}
	}
	i := sqrt((m - a.re) * 0.5)
	return bandComplex[T]{a.im / (2 * i), i}
}

// BandFilter designs order Butterworth band-pass SOS rows [b0,b1,b2,1,a1,a2]
// using prewarped BandEdges in Hz and a bilinear transform, normalized at the centre.
// InvalidInputError checks fraction, order (1..4), positive finite sample_rate,
// Nyquist upper edge, then sos capacity. NoValueError rejects unrepresentable
// edges or coefficients. Returns order; later output rows remain untouched.
func BandFilter[T Float](fraction uint32, index int32, order uint32, sampleRate T, sos [][6]T) (int, error) {
	if err := checkBandFraction(fraction); err != nil {
		return 0, err
	}
	if err := check(order >= 1 && order <= 4, "order", "must be 1 to 4"); err != nil {
		return 0, err
	}
	if err := checkPositive("sample_rate", sampleRate); err != nil {
		return 0, err
	}
	band, err := BandEdges[T](fraction, index)
	if err != nil {
		return 0, err
	}
	if err = check(band.Upper < sampleRate*0.5, "sample_rate", "must exceed twice the upper band edge"); err != nil {
		return 0, err
	}
	n := int(order)
	if err = check(len(sos) >= n, "sos", "must hold order sections"); err != nil {
		return 0, err
	}
	twoFS := 2 * sampleRate
	warp := func(f T) T { x := T(math.Pi) * (f / sampleRate); return T(twoFS*sin(x)) / cos(x) }
	w1, w2 := warp(band.Lower), warp(band.Upper)
	w0, halfBW := sqrt(w1*w2), (w2-w1)*0.5
	t := w0 / twoFS
	c, s := (1-T(t*t))/(1+T(t*t)), 2*t/(1+T(t*t))
	gain := T(1)
	for k := uint32(1); k <= order; k++ {
		angle := T(math.Pi) * T(2*k+order-1) / (2 * T(order))
		q := bandComplex[T]{cos(angle) * halfBW, sin(angle) * halfBW}
		d := bandMul(q, q)
		r := bandSqrt(bandComplex[T]{d.re - T(w0*w0), d.im})
		s1, s2 := bandComplex[T]{q.re + r.re, q.im + r.im}, bandComplex[T]{q.re - r.re, q.im - r.im}
		pole := pick(s1.im > s2.im, s1, s2)
		z := bandDiv(bandComplex[T]{twoFS + pole.re, pole.im}, bandComplex[T]{twoFS - pole.re, -pole.im})
		a1, a2 := -2*z.re, T(z.re*z.re)+T(z.im*z.im)
		re, im := T((1+a2)*c)+a1, (1-a2)*s
		gain = T(gain*sqrt(T(re*re)+T(im*im))) / (2 * s)
		sos[k-1] = [6]T{1, 0, -1, 1, a1, a2}
	}
	sos[0][0], sos[0][2] = gain, -gain
	if err = checkBandSOS(sos[:n]); err != nil {
		return 0, err
	}
	return n, nil
}

func checkBandSOS[T Float](sos [][6]T) error {
	for _, row := range sos {
		for _, v := range row {
			if _, err := out(v); err != nil {
				return err
			}
		}
	}
	return nil
}
