package acoustics_test

import (
	"fmt"

	acoustics "ricemath.com/acoustics"
)

// The same code is in docs/go.md; the output line is checked here.
func ExampleSabineReverberationTimeU() {
	plain, err := acoustics.SabineReverberationTime(200.0, 40, 343, 0.001)
	if err != nil {
		panic(err)
	}
	measured, err := acoustics.SabineReverberationTimeU(
		acoustics.Measured[float64]{Value: 200, StdDev: 2}, acoustics.Measured[float64]{Value: 40, StdDev: 1},
		acoustics.Measured[float64]{Value: 343, StdDev: 1}, acoustics.Measured[float64]{Value: 0.001, StdDev: 0.0001})
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6f %.6f %.6f\n", plain, measured.Value, measured.StdDev)
	// Output:
	// 0.789774 0.789774 0.021032
}
