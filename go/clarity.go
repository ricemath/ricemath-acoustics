package acoustics

type claritySum[T Float] struct{ sum, compensation T }

func (a *claritySum[T]) add(term T) {
	y := term - a.compensation
	total := a.sum + y
	a.compensation = (total - a.sum) - y
	a.sum = total
}

type impulseEnergies[T Float] struct{ early, late, energy, moment T }

func sumImpulse[T Float](impulse []T, limit T) (impulseEnergies[T], error) {
	peak := T(0)
	for _, sample := range impulse {
		peak = fmax(peak, abs(sample))
	}
	if peak <= 0 {
		return impulseEnergies[T]{}, &NoValueError{Reason: "the impulse is zero"}
	}
	early, late, energy, moment := claritySum[T]{}, claritySum[T]{}, claritySum[T]{}, claritySum[T]{}
	index := T(0)
	for _, sample := range impulse {
		scaled := sample / peak
		g := scaled * scaled
		if index+0.5 < limit {
			early.add(g)
		} else {
			late.add(g)
		}
		energy.add(g)
		moment.add(index * g)
		index = index + 1
	}
	return impulseEnergies[T]{early.sum, late.sum, energy.sum, moment.sum}, nil
}

func checkImpulse[T Float](impulse []T, sampleRate T) error {
	if err := checkSlice("impulse", impulse); err != nil {
		return err
	}
	return checkPositive("sample_rate", sampleRate)
}

func splitImpulse[T Float](impulse []T, sampleRate, earlyTime T) (impulseEnergies[T], error) {
	if err := checkImpulse(impulse, sampleRate); err != nil {
		return impulseEnergies[T]{}, err
	}
	if err := checkPositive("early_time", earlyTime); err != nil {
		return impulseEnergies[T]{}, err
	}
	return sumImpulse(impulse, earlyTime*sampleRate)
}

// Clarity returns 10*log10(Eearly/Elate) in dB, with sample i early when
// i+1/2 < earlyTime*sampleRate (seconds and Hz). The impulse starts at direct sound.
// InvalidInputError checks a nonempty finite impulse, positive finite sample_rate,
// then early_time. NoValueError rejects zero early/late energy or a nonfinite result.
func Clarity[T Float](impulse []T, sampleRate T, earlyTime T) (T, error) {
	sums, err := splitImpulse(impulse, sampleRate, earlyTime)
	if err != nil {
		return 0, err
	}
	if sums.early <= 0 || sums.late <= 0 {
		return 0, &NoValueError{Reason: "the early energy or the late energy is zero"}
	}
	return out(10 * log10(sums.early/sums.late))
}

// Definition returns Eearly/(Eearly+Elate), a dimensionless fraction, using
// i+1/2 < earlyTime*sampleRate (seconds and Hz) for early samples.
// InvalidInputError checks a nonempty finite impulse, positive finite sample_rate,
// then early_time. NoValueError rejects an all-zero impulse or a nonfinite result.
func Definition[T Float](impulse []T, sampleRate T, earlyTime T) (T, error) {
	sums, err := splitImpulse(impulse, sampleRate, earlyTime)
	if err != nil {
		return 0, err
	}
	return out(sums.early / (sums.early + sums.late))
}

// CentreTime returns sum(i*h_i^2)/(sampleRate*sum(h_i^2)) in seconds for Hz.
// InvalidInputError checks a nonempty finite impulse then positive finite
// sample_rate. NoValueError rejects an all-zero impulse or nonfinite result.
func CentreTime[T Float](impulse []T, sampleRate T) (T, error) {
	if err := checkImpulse(impulse, sampleRate); err != nil {
		return 0, err
	}
	sums, err := sumImpulse(impulse, sampleRate)
	if err != nil {
		return 0, err
	}
	return out(sums.moment / (sums.energy * sampleRate))
}
