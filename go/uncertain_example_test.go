package acoustics_test

import (
	"fmt"

	acoustics "ricemath.com/acoustics"
)

// The same code is in docs/go.md; the output line is checked here.
func ExampleAWeightingU() {
	plain, err := acoustics.AWeighting(1000.0)
	if err != nil {
		panic(err)
	}
	measured, err := acoustics.AWeightingU(acoustics.Measured[float64]{Value: 1000, StdDev: 10})
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6f %.6f %.6f\n", plain, measured.Value, measured.StdDev)
	// Output:
	// 0.000344 0.000344 0.030528
}
