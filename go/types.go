package acoustics

// Band holds lower, centre, and upper frequencies in Hz; it performs no validation.
type (
	Band[T Float] struct{ Lower, Centre, Upper T }
	// Weighting selects a dimensionless frequency weighting; declaration cannot fail.
	Weighting int
)

// WeightingA, WeightingC and WeightingZ select the A, C and zero curves in dB; no errors.
const WeightingA, WeightingC, WeightingZ Weighting = 0, 1, 2

// String returns A, C, or Z. An unknown weighting panics.
func (w Weighting) String() string { return [...]string{"A", "C", "Z"}[w] }

// DecayRange selects the fit bounds in dB; declaration cannot fail.
type DecayRange int

// DecayRangeEarlyDecay, DecayRangeT20 and DecayRangeT30 fit [0,-10], [-5,-25] and [-5,-35] dB; no errors.
const DecayRangeEarlyDecay, DecayRangeT20, DecayRangeT30 DecayRange = 0, 1, 2

// String returns the range name. An unknown range panics.
func (d DecayRange) String() string { return [...]string{"EarlyDecay", "T20", "T30"}[d] }

// LevelsDB returns (start, end) in dB. An unknown range panics.
func (d DecayRange) LevelsDB() (float64, float64) {
	return [...]float64{0, -5, -5}[d], [...]float64{-10, -25, -35}[d]
}
