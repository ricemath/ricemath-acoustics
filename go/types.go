package acoustics

// Band holds lower, center, and upper frequencies in Hz; it performs no validation.
type Band[T Float] struct {
	// Lower is the lower band edge in Hz.
	Lower T
	// Centre is the exact mid-band frequency in Hz.
	Centre T
	// Upper is the upper band edge in Hz.
	Upper T
}

// Weighting selects a dimensionless frequency weighting; declaration cannot fail.
type Weighting int

// WeightingA selects the A curve in dB.
const (
	WeightingA Weighting = 0
	// WeightingC selects the C curve in dB.
	WeightingC Weighting = 1
	// WeightingZ gives zero dB at every frequency.
	WeightingZ Weighting = 2
)

// String returns A, C, or Z. An unknown weighting panics.
func (w Weighting) String() string { return [...]string{"A", "C", "Z"}[w] }

// DecayRange selects the fit bounds in dB; declaration cannot fail.
type DecayRange int

// DecayRangeEarlyDecay fits 0 to -10 dB.
const (
	DecayRangeEarlyDecay DecayRange = 0
	// DecayRangeT20 fits -5 to -25 dB.
	DecayRangeT20 DecayRange = 1
	// DecayRangeT30 fits -5 to -35 dB.
	DecayRangeT30 DecayRange = 2
)

// String returns the range name. An unknown range panics.
func (d DecayRange) String() string { return [...]string{"EarlyDecay", "T20", "T30"}[d] }

// LevelsDB returns (start, end) in dB. An unknown range panics.
func (d DecayRange) LevelsDB() (start, end float64) {
	return [...]float64{0, -5, -5}[d], [...]float64{-10, -25, -35}[d]
}
