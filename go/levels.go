package acoustics

import (
	"math"
	"slices"
)

func scaledSquares[T Float](pressures []T) (T, T, T, error) {
	maximum := T(0)
	for _, p := range pressures {
		maximum = fmax(maximum, abs(p))
	}
	if maximum <= 0 {
		return 0, 0, 0, &NoValueError{Reason: "all pressures are zero"}
	}
	sum, count := T(0), T(0)
	for _, p := range pressures {
		s := p / maximum
		sum = T(s*s) + sum
		count++
	}
	return maximum, sum, count, nil
}

// EquivalentLevel returns 10 log10(mean(p²)/reference²) in dB for pressures and reference in the same unit.
// InvalidInputError rejects empty/nonfinite pressures or a nonpositive/nonfinite reference; NoValueError rejects zero energy or nonfinite results.
func EquivalentLevel[T Float](pressures []T, reference T) (T, error) {
	if err := checkSlice("pressures", pressures); err != nil {
		return 0, err
	}
	if err := checkPositive("reference", reference); err != nil {
		return 0, err
	}
	m, s, n, err := scaledSquares(pressures)
	if err != nil {
		return 0, err
	}
	return out(T(20*log10(m/reference)) + T(10*log10(s/n)))
}

// ExposureLevel returns 10 log10(sum(p²)/sampleRate/reference²) in dB referenced to one second; sampleRate is in Hz.
// InvalidInputError rejects empty/nonfinite pressures and nonpositive/nonfinite sample_rate or reference; NoValueError rejects zero energy or nonfinite results.
func ExposureLevel[T Float](pressures []T, sampleRate T, reference T) (T, error) {
	if err := checkSlice("pressures", pressures); err != nil {
		return 0, err
	}
	if err := checkPositive("sample_rate", sampleRate); err != nil {
		return 0, err
	}
	if err := checkPositive("reference", reference); err != nil {
		return 0, err
	}
	m, s, _, err := scaledSquares(pressures)
	if err != nil {
		return 0, err
	}
	return out(T(20*log10(m/reference)) + T(10*log10(s/sampleRate)))
}

// ExposureLevelFromLeq returns leq+10 log10(duration) in dB for duration in seconds.
// InvalidInputError rejects nonfinite leq or nonpositive/nonfinite duration; NoValueError rejects a nonfinite result.
func ExposureLevelFromLeq[T Float](leq T, duration T) (T, error) {
	if err := checkFinite("leq", leq); err != nil {
		return 0, err
	}
	if err := checkPositive("duration", duration); err != nil {
		return 0, err
	}
	return out(T(10*log10(duration)) + leq)
}

// ExceedanceLevel returns the dB level at rank max(1,ceil(percent*n/100)), sorting levels largest first in place.
// InvalidInputError rejects empty/nonfinite levels or percent outside [0,100]; invalid inputs leave levels unchanged.
func ExceedanceLevel[T Float](levels []T, percent T) (T, error) {
	if err := checkSlice("levels", levels); err != nil {
		return 0, err
	}
	if err := checkFinite("percent", percent); err != nil {
		return 0, err
	}
	if err := check(percent >= 0 && percent <= 100, "percent", "must be between 0 and 100"); err != nil {
		return 0, err
	}
	slices.SortFunc(levels, func(a, b T) int {
		if a > b {
			return -1
		}
		if a < b {
			return 1
		}
		if math.Signbit(float64(a)) != math.Signbit(float64(b)) {
			return pick(math.Signbit(float64(a)), 1, -1)
		}
		return 0
	})
	count := T(0)
	for range levels {
		count++
	}
	target, rank, selected := percent*count, T(0), T(0)
	for _, level := range levels {
		rank++
		selected = level
		if 100*rank >= target {
			break
		}
	}
	return out(selected)
}

func timeGain[T Float](sampleRate, timeConstant T) T { return -expM1(-1 / T(sampleRate*timeConstant)) }

// ExponentialMeanSquares writes y[n]=y[n-1]+g*(p[n]²-y[n-1]), starting at zero, with g=1-exp(-1/(sampleRate*timeConstant)).
// Output has squared pressure units; sampleRate is Hz and timeConstant seconds. InvalidInputError rejects invalid pressures, nonpositive/nonfinite rate or constant, or short out before writing. NoValueError stops before writing a nonfinite sample; the unused tail stays unchanged.
func ExponentialMeanSquares[T Float](pressures []T, sampleRate T, timeConstant T, out []T) error {
	if err := checkSlice("pressures", pressures); err != nil {
		return err
	}
	if err := checkPositive("sample_rate", sampleRate); err != nil {
		return err
	}
	if err := checkPositive("time_constant", timeConstant); err != nil {
		return err
	}
	if err := check(len(out) >= len(pressures), "out", "must not be shorter than pressures"); err != nil {
		return err
	}
	g, y := timeGain(sampleRate, timeConstant), T(0)
	for i, p := range pressures {
		next, err := finiteMeanSquare(y, g, p)
		if err != nil {
			return err
		}
		y = next
		out[i] = y
	}
	return nil
}
func finiteMeanSquare[T Float](y, g, p T) (T, error) { return out(T(g*(T(p*p)-y)) + y) }

// MaxTimeWeightedLevel returns 10 log10(max(y)/reference²) in dB, using exponential mean squares and scaled pressures.
// sampleRate is Hz, timeConstant seconds, reference in pressure units. InvalidInputError rejects invalid pressures or nonpositive/nonfinite scalars in argument order; NoValueError rejects zero energy or nonfinite results.
func MaxTimeWeightedLevel[T Float](pressures []T, sampleRate T, timeConstant T, reference T) (T, error) {
	if err := checkSlice("pressures", pressures); err != nil {
		return 0, err
	}
	if err := checkPositive("sample_rate", sampleRate); err != nil {
		return 0, err
	}
	if err := checkPositive("time_constant", timeConstant); err != nil {
		return 0, err
	}
	if err := checkPositive("reference", reference); err != nil {
		return 0, err
	}
	m, _, _, err := scaledSquares(pressures)
	if err != nil {
		return 0, err
	}
	g, y, largest := timeGain(sampleRate, timeConstant), T(0), T(0)
	for _, p := range pressures {
		s := p / m
		y = T(g*(T(s*s)-y)) + y
		largest = fmax(largest, y)
	}
	return out(T(20*log10(m/reference)) + T(10*log10(largest)))
}

// PeakLevel returns 20 log10(max|p|/reference) in dB for matching pressure units.
// InvalidInputError rejects empty/nonfinite pressures or nonpositive/nonfinite reference; NoValueError rejects zero energy or nonfinite results.
func PeakLevel[T Float](pressures []T, reference T) (T, error) {
	if err := checkSlice("pressures", pressures); err != nil {
		return 0, err
	}
	if err := checkPositive("reference", reference); err != nil {
		return 0, err
	}
	m, _, _, err := scaledSquares(pressures)
	if err != nil {
		return 0, err
	}
	return out(20 * log10(m/reference))
}

func checkIntervals[T Float](levels, durations []T) error {
	for _, l := range levels {
		if err := checkFinite("levels", l); err != nil {
			return err
		}
	}
	if err := check(len(durations) > 0 && len(durations) == len(levels), "durations", "must be nonempty and match levels"); err != nil {
		return err
	}
	for _, t := range durations {
		if err := checkNonNegative("durations", t); err != nil {
			return err
		}
	}
	return nil
}

func intervalLogSum[T Float](levels, times []T, origin, step, threshold T) T {
	largest := T(math.Inf(-1))
	for i, l := range levels {
		if times[i] > 0 && l >= threshold {
			largest = fmax(largest, (l-origin)/step+log10(times[i]))
		}
	}
	sum := T(0)
	for i, l := range levels {
		if times[i] > 0 && l >= threshold {
			e := (l-origin)/step + log10(times[i])
			sum += exp10(e - largest)
		}
	}
	return largest + log10(sum)
}

func positiveLevelResult[T Float](v T) (T, error) {
	if !isFinite(v) || v <= 0 {
		return 0, &NoValueError{Reason: "the positive result is not representable"}
	}
	return v, nil
}

// DailyExposureLevel returns 10 log10(sum(duration*10^(level/10))/referenceDuration) in dB; times share a unit.
// InvalidInputError rejects nonfinite levels, empty/mismatched/negative/nonfinite durations, or nonpositive/nonfinite reference_duration. NoValueError rejects zero energy or nonfinite results.
func DailyExposureLevel[T Float](levels []T, durations []T, referenceDuration T) (T, error) {
	if err := checkIntervals(levels, durations); err != nil {
		return 0, err
	}
	if err := checkPositive("reference_duration", referenceDuration); err != nil {
		return 0, err
	}
	l := intervalLogSum(levels, durations, T(0), T(10), T(math.Inf(-1)))
	return out(10 * (l - log10(referenceDuration)))
}

// NoiseDose returns 100 sum(t/Tallowed) percent for levels >= threshold, where Tallowed=criterionDuration*2^(-(level-criterionLevel)/exchangeRate).
// Levels are dB and durations share a unit. InvalidInputError rejects invalid intervals, nonfinite criterion_level/threshold, or nonpositive/nonfinite criterion_duration/exchange_rate, in that order. NoValueError rejects unrepresentable positive dose.
func NoiseDose[T Float](levels []T, durations []T, criterionLevel T, criterionDuration T, exchangeRate T, threshold T) (T, error) {
	if err := checkIntervals(levels, durations); err != nil {
		return 0, err
	}
	if err := checkFinite("criterion_level", criterionLevel); err != nil {
		return 0, err
	}
	if err := checkPositive("criterion_duration", criterionDuration); err != nil {
		return 0, err
	}
	if err := checkPositive("exchange_rate", exchangeRate); err != nil {
		return 0, err
	}
	if err := checkFinite("threshold", threshold); err != nil {
		return 0, err
	}
	step := exchangeRate / log10(T(2))
	l := intervalLogSum(levels, durations, criterionLevel, step, threshold)
	return positiveLevelResult(exp10(2 + l - log10(criterionDuration)))
}

// AllowedDuration returns criterionDuration*2^(-(level-criterionLevel)/exchangeRate) in the criterion duration's unit, with levels in dB.
// InvalidInputError rejects nonfinite level/criterion_level or nonpositive/nonfinite criterion_duration/exchange_rate; NoValueError rejects unrepresentable positive duration.
func AllowedDuration[T Float](level T, criterionLevel T, criterionDuration T, exchangeRate T) (T, error) {
	if err := checkFinite("level", level); err != nil {
		return 0, err
	}
	if err := checkFinite("criterion_level", criterionLevel); err != nil {
		return 0, err
	}
	if err := checkPositive("criterion_duration", criterionDuration); err != nil {
		return 0, err
	}
	if err := checkPositive("exchange_rate", exchangeRate); err != nil {
		return 0, err
	}
	return positiveLevelResult(exp10(log10(criterionDuration) - T((level-criterionLevel)/exchangeRate*log10(T(2)))))
}

// DoseToTwa returns criterionLevel+exchangeRate*log2(dose/100) in dB for percent dose.
// InvalidInputError rejects negative/nonfinite dose, nonfinite criterion_level or nonpositive/nonfinite exchange_rate; NoValueError rejects zero dose or nonfinite results.
func DoseToTwa[T Float](dose T, criterionLevel T, exchangeRate T) (T, error) {
	if err := checkNonNegative("dose", dose); err != nil {
		return 0, err
	}
	if err := checkFinite("criterion_level", criterionLevel); err != nil {
		return 0, err
	}
	if err := checkPositive("exchange_rate", exchangeRate); err != nil {
		return 0, err
	}
	return out(T(T(exchangeRate*(log10(dose)-2))/log10(T(2))) + criterionLevel)
}
