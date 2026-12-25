package acoustics_test

import (
	"fmt"

	acoustics "ricemath.com/acoustics"
)

// docs-recording:start
func Example_recordingLevels() {
	samples := []float64{2, 2, 2, 2, 2, 2, 2, 2}
	setup := acoustics.Setup[float64]{SampleRate: 48000, Calibration: 1, Reference: 1}
	sos, state := make([][6]float64, 3), make([][2]float64, 3)
	level, err := acoustics.RecordingTotalLevel(acoustics.WeightingZ, samples, setup, sos, state)
	if err != nil {
		panic(err)
	}
	loudness, err := acoustics.LoudnessFromPower(1.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.4f dB\n%.3f LKFS\n", level, loudness)
	// Output:
	// 6.0206 dB
	// -0.691 LKFS
}

// docs-recording:end
