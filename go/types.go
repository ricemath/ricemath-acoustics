package acoustics

import "strconv"

// Band holds lower, centre, and upper frequencies in Hz; it performs no validation.
type (
	Band[T Float] struct{ Lower, Centre, Upper T }
	// Weighting selects a dimensionless frequency weighting; declaration cannot fail.
	Weighting int
)

const (
	// WeightingA selects the A curve in dB.
	WeightingA Weighting = iota
	// WeightingC selects the C curve in dB.
	WeightingC
	// WeightingZ gives zero dB at every frequency.
	WeightingZ
)

// String returns A, C, or Z, or the numeric value for an unknown weighting.
func (w Weighting) String() string {
	if w >= WeightingA && w <= WeightingZ {
		return []string{"A", "C", "Z"}[w]
	}
	return "Weighting(" + strconv.Itoa(int(w)) + ")"
}

// DecayRange selects the fit bounds in dB; declaration cannot fail.
type DecayRange int

const (
	// DecayRangeEarlyDecay fits 0 to -10 dB.
	DecayRangeEarlyDecay DecayRange = iota
	// DecayRangeT20 fits -5 to -25 dB.
	DecayRangeT20
	// DecayRangeT30 fits -5 to -35 dB.
	DecayRangeT30
)

// String returns the range name, or its numeric value for an unknown range.
func (d DecayRange) String() string {
	if d >= DecayRangeEarlyDecay && d <= DecayRangeT30 {
		return []string{"EarlyDecay", "T20", "T30"}[d]
	}
	return "DecayRange(" + strconv.Itoa(int(d)) + ")"
}

// LevelsDB returns (start, end) in dB. An unknown range panics.
func (d DecayRange) LevelsDB() (float64, float64) {
	if d < DecayRangeEarlyDecay || d > DecayRangeT30 {
		panic("invalid decay range")
	}
	bounds := [...][2]float64{{0, -10}, {-5, -25}, {-5, -35}}[d]
	return bounds[0], bounds[1]
}
