package acoustics

type claritySum[T Float] struct{ sum, compensation T }

func (a *claritySum[T]) add(term T) {
	y := term - a.compensation
	total := a.sum + y
	a.compensation = (total - a.sum) - y
	a.sum = total
}

func sumImpulse[T Float](impulse []T, limit T) ([4]T, error) {
	peak := T(0)
	for _, sample := range impulse {
		peak = fmax(peak, abs(sample))
	}
	if peak <= 0 {
		return [4]T{}, &NoValueError{Reason: "the impulse is zero"}
	}
	var sums [4]claritySum[T]
	index := T(0)
	for _, sample := range impulse {
		scaled := sample / peak
		g := scaled * scaled
		pick(index+0.5 < limit, &sums[0], &sums[1]).add(g)
		sums[2].add(g)
		sums[3].add(index * g)
		index++
	}
	return [4]T{sums[0].sum, sums[1].sum, sums[2].sum, sums[3].sum}, nil
}

// impulseMetric checks arguments before summing; metric 0/1/2 selects C/D/Ts.
func impulseMetric[T Float](impulse []T, sampleRate, earlyTime T, metric int) (T, error) {
	for _, err := range []error{checkSlice("impulse", impulse), checkPositive("sample_rate", sampleRate), checkPositive("early_time", earlyTime)} {
		if err != nil {
			return 0, err
		}
	}
	sums, err := sumImpulse(impulse, earlyTime*sampleRate)
	if err != nil {
		return 0, err
	}
	switch metric {
	case 0:
		if sums[0] <= 0 || sums[1] <= 0 {
			return 0, &NoValueError{Reason: "the early energy or the late energy is zero"}
		}
		return out(10 * log10(sums[0]/sums[1]))
	case 1:
		return out(sums[0] / (sums[0] + sums[1]))
	default:
		return out(sums[3] / (sums[2] * sampleRate))
	}
}

// Clarity returns 10*log10(E_early/E_late) in dB, with sample i early when
// i+1/2 < earlyTime*sampleRate (seconds and Hz). The impulse starts at direct sound.
// InvalidInputError checks impulse, sample_rate, early_time; NoValueError rejects zero energies or nonfinite results.
func Clarity[T Float](impulse []T, sampleRate T, earlyTime T) (T, error) {
	return impulseMetric(impulse, sampleRate, earlyTime, 0)
}

// Definition returns E_early/(E_early+E_late), a dimensionless fraction, using
// i+1/2 < earlyTime*sampleRate (seconds and Hz) for early samples.
// InvalidInputError checks impulse, sample_rate, early_time; NoValueError rejects zero impulses or nonfinite results.
func Definition[T Float](impulse []T, sampleRate T, earlyTime T) (T, error) {
	return impulseMetric(impulse, sampleRate, earlyTime, 1)
}

// CentreTime returns sum(i*h_i^2)/(sampleRate*sum(h_i^2)) in seconds for Hz.
// InvalidInputError checks impulse then sample_rate; NoValueError rejects zero impulses or nonfinite results.
func CentreTime[T Float](impulse []T, sampleRate T) (T, error) {
	return impulseMetric(impulse, sampleRate, T(1), 2)
}
