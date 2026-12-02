package acoustics

type kahan[T Float] struct{ sum, compensation T }

func (a *kahan[T]) add(v T) {
	y := v - a.compensation
	total := a.sum + y
	a.compensation, a.sum = (total-a.sum)-y, total
}

// SchroederDecay writes the backward-integrated energy curve 10*log10(E(i)/E(0)) in dB to out[:len(impulse)].
// InvalidInputError checks impulse then out (at least as long as impulse); NoValueError rejects a zero impulse.
func SchroederDecay[T Float](impulse []T, out []T) error {
	if err := checkSlice("impulse", impulse); err != nil {
		return err
	}
	if len(out) < len(impulse) {
		return &InvalidInputError{Name: "out", Reason: "must be at least as long as the impulse"}
	}
	maximum := T(0)
	for _, s := range impulse {
		maximum = fmax(maximum, abs(s))
	}
	if maximum <= 0 {
		return &NoValueError{Reason: "the impulse is zero"}
	}
	var energy kahan[T]
	for i := len(impulse) - 1; i >= 0; i-- {
		scaled := impulse[i] / maximum
		energy.add(scaled * scaled)
		out[i] = energy.sum
	}
	for i := range impulse {
		out[i] = 10 * log10(out[i]/energy.sum)
	}
	return nil
}

// DecayTime returns 60 dB divided by the fitted decay slope, in seconds, over the dB window of decayRange (Hz sample rate).
// Errors are those of DecayTimeBetween.
func DecayTime[T Float](impulse []T, sampleRate T, decayRange DecayRange, scratch []T) (T, error) {
	start, end := decayRange.LevelsDB()
	return DecayTimeBetween(impulse, sampleRate, fromF64[T](start), fromF64[T](end), scratch)
}

// DecayTimeBetween returns -60/slope in seconds, with slope the least-squares dB per sample of the Schroeder curve
// between startDb and endDb, and sampleRate in Hz. InvalidInputError checks impulse, sample_rate, start_db, end_db, scratch;
// NoValueError rejects a zero impulse, a curve that stays above endDb, fewer than 2 points, a slope that is not negative, or a nonfinite result.
func DecayTimeBetween[T Float](impulse []T, sampleRate T, startDb T, endDb T, scratch []T) (T, error) {
	if err := checkSlice("impulse", impulse); err != nil {
		return 0, err
	}
	if err := checkPositive("sample_rate", sampleRate); err != nil {
		return 0, err
	}
	if !isFinite(startDb) || startDb > 0 {
		return 0, &InvalidInputError{Name: "start_db", Reason: "must be finite and at most 0"}
	}
	if !isFinite(endDb) || endDb >= startDb {
		return 0, &InvalidInputError{Name: "end_db", Reason: "must be finite and less than start_db"}
	}
	if len(scratch) < len(impulse) {
		return 0, &InvalidInputError{Name: "scratch", Reason: "must be at least as long as the impulse"}
	}
	if err := SchroederDecay(impulse, scratch); err != nil {
		return 0, err
	}
	return reverberationTime(scratch[:len(impulse)], sampleRate, startDb, endDb)
}

// fitSums returns the point count and the Kahan sums of x and level over the window.
func fitSums[T Float](curve []T, startDb, endDb T) (count T, sumX, sumLevel kahan[T]) {
	x := T(0)
	for _, level := range curve {
		if endDb <= level && level <= startDb {
			sumX.add(x)
			sumLevel.add(level)
			count++
		}
		x++
	}
	return count, sumX, sumLevel
}

func reverberationTime[T Float](curve []T, sampleRate, startDb, endDb T) (T, error) {
	if curve[len(curve)-1] > endDb {
		return 0, &NoValueError{Reason: "the decay does not reach end_db"}
	}
	count, sumX, sumLevel := fitSums(curve, startDb, endDb)
	if count < 2 {
		return 0, &NoValueError{Reason: "fewer than 2 points in the range"}
	}
	xMean, levelMean := sumX.sum/count, sumLevel.sum/count
	var cross, square kahan[T]
	x := T(0)
	for _, level := range curve {
		if endDb <= level && level <= startDb {
			dx := x - xMean
			cross.add(dx * (level - levelMean))
			square.add(dx * dx)
		}
		x++
	}
	slope := cross.sum / square.sum
	if slope >= 0 || isNaN(slope) {
		return 0, &NoValueError{Reason: "the slope is not negative"}
	}
	return out(-fromF64[T](60) / (slope * sampleRate))
}
