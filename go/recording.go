package acoustics

import "math"

// Setup holds the sample rate (Hz), the calibration factor (pascal per sample unit)
// and the reference pressure (Pa) of a recording.
type Setup[T Float] struct {
	SampleRate, Calibration, Reference T
}

func checkOrder(order uint32) (int, error) {
	if err := check(order >= 1 && order <= 4, "order", "must be 1 to 4"); err != nil {
		return 0, err
	}
	return int(order), nil
}

// HighestBandIndex returns the highest band index of the fraction whose upper edge is below
// sampleRate/2. InvalidInputError rejects zero fraction and a sample rate that is not positive and finite;
// NoValueError when no band lies below the Nyquist frequency.
func HighestBandIndex[T Float](fraction uint32, sampleRate T) (int32, error) {
	if err := check(fraction > 0, "fraction", "must be at least 1"); err != nil {
		return 0, err
	}
	if err := checkPositive("sample_rate", sampleRate); err != nil {
		return 0, err
	}
	nyquist := T(sampleRate * 0.5)
	i, err := BandIndex(fraction, nyquist)
	if err != nil {
		return 0, err
	}
	for {
		band, err := BandEdges[T](fraction, i)
		if err != nil {
			return 0, err
		}
		if band.Upper < nyquist {
			return i, nil
		}
		i--
		if i < -200 {
			return 0, &NoValueError{Reason: "no band below the Nyquist frequency"}
		}
	}
}

// CalibrationFactor returns knownRMS divided by the root mean square of samples: the factor from
// sample units to pascal. InvalidInputError rejects empty or nonfinite samples and a knownRMS that is not
// positive and finite; NoValueError when all samples are zero.
func CalibrationFactor[T Float](samples []T, knownRMS T) (T, error) {
	if err := checkSlice("samples", samples); err != nil {
		return 0, err
	}
	if err := checkPositive("known_rms", knownRMS); err != nil {
		return 0, err
	}
	m := T(0)
	for _, s := range samples {
		m = fmax(m, abs(s))
	}
	if m == 0 {
		return 0, &NoValueError{Reason: "all samples are zero"}
	}
	sum := T(0)
	for _, s := range samples {
		r := s / m
		sum = T(r*r) + sum
	}
	return out(knownRMS / T(m*sqrt(sum/T(len(samples)))))
}

// CalibrationLevelU returns the standard uncertainty in dB of a level from the standard uncertainty
// calibrationU of the calibration factor: 20/ln(10) * calibrationU/calibration.
// InvalidInputError rejects a calibration that is not positive and finite and a negative calibrationU.
func CalibrationLevelU[T Float](calibration, calibrationU T) (T, error) {
	if err := checkPositive("calibration", calibration); err != nil {
		return 0, err
	}
	if err := checkNonNegative("calibration_u", calibrationU); err != nil {
		return 0, err
	}
	return out(T(20/ln(T(10))) * (calibrationU / calibration))
}

// BandBankDesign writes order sections for each band into sos, starting at firstIndex, and returns the
// number of bands. InvalidInputError checks order (1 to 4) and the length of sos; errors of BandFilter follow.
func BandBankDesign[T Float](fraction uint32, firstIndex int32, order uint32, sampleRate T, sos [][6]T) (int, error) {
	n, err := checkOrder(order)
	if err != nil {
		return 0, err
	}
	if err := check(len(sos) >= n, "sos", "must hold order sections"); err != nil {
		return 0, err
	}
	bands := len(sos) / n
	for k := range bands {
		if _, err := BandFilter(fraction, firstIndex+int32(k), order, sampleRate, sos[k*n:(k+1)*n]); err != nil {
			return 0, err
		}
	}
	return bands, nil
}

// WeightedEnergyAccumulate filters each sample through sos (state is kept between calls), scales it by
// calibration and adds the square to energy. A split of a recording gives the same bits as one call.
// InvalidInputError checks calibration and energy; NoValueError rejects a nonfinite sum.
func WeightedEnergyAccumulate[T Float](sos [][6]T, state [][2]T, samples []T, calibration T, energy *T) error {
	if err := checkPositive("calibration", calibration); err != nil {
		return err
	}
	if err := checkFinite("energy", *energy); err != nil {
		return err
	}
	acc := *energy
	y := make([]T, 1)
	for _, x := range samples {
		if err := SosFilter(sos, state, []T{x}, y); err != nil {
			return err
		}
		p, err := out(T(y[0] * calibration))
		if err != nil {
			return err
		}
		if acc, err = out(T(p*p) + acc); err != nil {
			return err
		}
	}
	*energy = acc
	return nil
}

// BandBankAccumulate adds the calibrated energy of samples in each band to energy, one value for each band
// of order sections in sos. InvalidInputError checks order, sos, state, energy and calibration.
func BandBankAccumulate[T Float](order uint32, sos [][6]T, state [][2]T, samples []T, calibration T, energy []T) error {
	n, err := checkOrder(order)
	if err != nil {
		return err
	}
	if err := check(len(sos)%n == 0, "sos", "must hold a multiple of order sections"); err != nil {
		return err
	}
	bands := len(sos) / n
	if err := check(len(state) >= len(sos), "state", "must hold one entry for each section"); err != nil {
		return err
	}
	if err := check(len(energy) >= bands, "energy", "must hold one value for each band"); err != nil {
		return err
	}
	if err := checkPositive("calibration", calibration); err != nil {
		return err
	}
	for k := range bands {
		if err := WeightedEnergyAccumulate(sos[k*n:(k+1)*n], state[k*n:(k+1)*n], samples, calibration, &energy[k]); err != nil {
			return err
		}
	}
	return nil
}

// BandBankLevels converts the summed energies to levels 10*log10(energy/count/reference^2) in dB.
// InvalidInputError checks energy, count (at least 1), reference and the length of output;
// NoValueError when a band has no energy.
func BandBankLevels[T Float](energy []T, count int, reference T, output []T) error {
	if err := checkSlice("energy", energy); err != nil {
		return err
	}
	if err := check(count >= 1, "count", "must be at least 1"); err != nil {
		return err
	}
	if err := checkPositive("reference", reference); err != nil {
		return err
	}
	if err := check(len(output) >= len(energy), "out", "must not be shorter than energy"); err != nil {
		return err
	}
	n := T(count)
	for i, e := range energy {
		if e <= 0 {
			return &NoValueError{Reason: "a band has no energy"}
		}
		q := (e / n) / T(reference*reference)
		v, err := out(10 * log10(q))
		if err != nil {
			return err
		}
		output[i] = v
	}
	return nil
}

// RecordingBandLevels returns in output the level in dB of each of len(output) bands of the fraction, from
// firstIndex, of the calibrated samples. sos and state are work memory of len(output)*order entries.
// InvalidInputError checks samples, calibration, reference, order, output and the work memory;
// NoValueError when a band has no energy.
func RecordingBandLevels[T Float](fraction uint32, firstIndex int32, order uint32, samples []T, setup Setup[T], sos [][6]T, state [][2]T, output []T) error {
	if err := checkSlice("samples", samples); err != nil {
		return err
	}
	if err := checkPositive("calibration", setup.Calibration); err != nil {
		return err
	}
	if err := checkPositive("reference", setup.Reference); err != nil {
		return err
	}
	n, err := checkOrder(order)
	if err != nil {
		return err
	}
	if err := check(len(output) > 0, "out", "must hold at least one band"); err != nil {
		return err
	}
	need := len(output) * n
	if err := check(len(sos) >= need, "sos", "must hold out.len() * order"); err != nil {
		return err
	}
	if err := check(len(state) >= need, "state", "must hold out.len() * order"); err != nil {
		return err
	}
	sos, state = sos[:need], state[:need]
	if _, err := BandBankDesign(fraction, firstIndex, order, setup.SampleRate, sos); err != nil {
		return err
	}
	clear(state)
	clear(output)
	if err := BandBankAccumulate(order, sos, state, samples, setup.Calibration, output); err != nil {
		return err
	}
	count := T(len(samples))
	r2 := T(setup.Reference * setup.Reference)
	for i := range output {
		output[i] /= count
		if output[i] <= 0 {
			return &NoValueError{Reason: "a band has no energy"}
		}
		v, err := out(10 * log10(output[i]/r2))
		if err != nil {
			return err
		}
		output[i] = v
	}
	return nil
}

func designWeighting[T Float](weighting Weighting, sampleRate T, sos [][6]T, state [][2]T) (int, error) {
	if err := check(len(sos) >= 3, "sos", "must hold 3 sections"); err != nil {
		return 0, err
	}
	if err := check(len(state) >= 3, "state", "must hold 3 entries"); err != nil {
		return 0, err
	}
	n, err := WeightingFilter(weighting, sampleRate, sos)
	if err != nil {
		return 0, err
	}
	clear(state)
	return n, nil
}

// RecordingTotalLevel returns the level in dB of the whole recording through the A, C or Z weighting.
// sos and state are work memory of 3 entries. InvalidInputError checks samples, reference, calibration,
// the work memory and the sample rate; NoValueError when the recording has no energy.
func RecordingTotalLevel[T Float](weighting Weighting, samples []T, setup Setup[T], sos [][6]T, state [][2]T) (T, error) {
	if err := checkSlice("samples", samples); err != nil {
		return 0, err
	}
	if err := checkPositive("reference", setup.Reference); err != nil {
		return 0, err
	}
	n, err := designWeighting(weighting, setup.SampleRate, sos, state)
	if err != nil {
		return 0, err
	}
	energy := T(0)
	if err := WeightedEnergyAccumulate(sos[:n], state, samples, setup.Calibration, &energy); err != nil {
		return 0, err
	}
	if energy <= 0 {
		return 0, &NoValueError{Reason: "the recording has no energy"}
	}
	mean := energy / T(len(samples))
	return out(10 * log10(mean/T(setup.Reference*setup.Reference)))
}

// RecordingLevelSeries writes in output the time-weighted level in dB after each sample
// (timeConstant 0.125 s is Fast, 1 s is Slow); silence gives negative infinity. sos and state are work
// memory of 3 entries. InvalidInputError checks samples, calibration, timeConstant, reference, output and
// the work memory; NoValueError rejects a nonfinite value.
func RecordingLevelSeries[T Float](weighting Weighting, samples []T, setup Setup[T], timeConstant T, sos [][6]T, state [][2]T, output []T) error {
	if err := checkSlice("samples", samples); err != nil {
		return err
	}
	if err := checkPositive("calibration", setup.Calibration); err != nil {
		return err
	}
	if err := checkPositive("time_constant", timeConstant); err != nil {
		return err
	}
	if err := checkPositive("reference", setup.Reference); err != nil {
		return err
	}
	if err := check(len(output) >= len(samples), "out", "must not be shorter than samples"); err != nil {
		return err
	}
	n, err := designWeighting(weighting, setup.SampleRate, sos, state)
	if err != nil {
		return err
	}
	g := -expM1(-1 / T(setup.SampleRate*timeConstant))
	r2 := T(setup.Reference * setup.Reference)
	m := T(0)
	y := make([]T, 1)
	for i, x := range samples {
		if err := SosFilter(sos[:n], state, []T{x}, y); err != nil {
			return err
		}
		p, err := out(T(y[0] * setup.Calibration))
		if err != nil {
			return err
		}
		if m, err = out(T(g*(T(p*p)-m)) + m); err != nil {
			return err
		}
		if m == 0 {
			output[i] = T(math.Inf(-1))
			continue
		}
		if output[i], err = out(10 * log10(m/r2)); err != nil {
			return err
		}
	}
	return nil
}
