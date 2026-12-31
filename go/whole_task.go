package acoustics

// LevelAtDistance holds the combined source level and its free-field distance correction.
type LevelAtDistance[T Float] struct {
	LevelSum     T
	Attenuation  T
	Level        T
	Loudest      int
	AboveLoudest T
}

// LevelSumAndDistance sums incoherent source levels measured at referenceDistance
// and gives their level at distance, both distances in metres. Loudest is the
// zero-based index of the first largest source. Inputs are checked in argument
// order; empty or nonfinite levels and nonpositive or nonfinite distances fail
// with InvalidInputError. Nonfinite results give NoValueError.
func LevelSumAndDistance[T Float](levels []T, referenceDistance, distance T) (LevelAtDistance[T], error) {
	var result LevelAtDistance[T]
	if err := checkSlice("levels", levels); err != nil {
		return result, err
	}
	if err := checkPositive("reference_distance", referenceDistance); err != nil {
		return result, err
	}
	if err := checkPositive("distance", distance); err != nil {
		return result, err
	}
	sum, err := DbSum(levels)
	if err != nil {
		return result, err
	}
	ratio, err := out(distance / referenceDistance)
	if err != nil {
		return result, err
	}
	attenuation, err := DbFromAmplitudeRatio(ratio)
	if err != nil {
		return result, err
	}
	level, err := out(sum - attenuation)
	if err != nil {
		return result, err
	}
	loudest := 0
	for i, value := range levels {
		if value > levels[loudest] {
			loudest = i
		}
	}
	above, err := out(sum - levels[loudest])
	if err != nil {
		return result, err
	}
	return LevelAtDistance[T]{LevelSum: sum, Attenuation: attenuation, Level: level, Loudest: loudest, AboveLoudest: above}, nil
}
