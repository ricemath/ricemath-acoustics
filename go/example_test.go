package acoustics_test

import (
	"errors"
	"fmt"

	acoustics "github.com/ricemath/ricemath-acoustics-rust/go"
)

func ExampleSpeedOfSoundAir() {
	// docs:start
	speed, err := acoustics.SpeedOfSoundAir(0.001) // temperature in kelvin
	if err != nil {
		panic(err)
	}
	fmt.Printf("Sound speed: %.10g m/s\n", speed)
	// docs:end

	// Output:
	// Sound speed: 0.6339399079 m/s
}

func ExampleExactCentreFrequency() {
	frequency, err := acoustics.ExactCentreFrequency[float64](1, -30)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Band centre: %.10g Hz\n", frequency)
	// Output:
	// Band centre: 1e-06 Hz
}

func ExampleDbFromPowerRatio() {
	level, err := acoustics.DbFromPowerRatio(1e-30)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Power level: %.10g dB\n", level)
	// Output:
	// Power level: -300 dB
}

func ExampleEquivalentLevel() {
	level, err := acoustics.EquivalentLevel([]float64{1, -1, 1, -1}, 2e-5)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Equivalent level: %.10g dB\n", level)
	// Output:
	// Equivalent level: 93.97940009 dB
}

func Example_errors() {
	// docs:start
	_, err := acoustics.DbFromPowerRatio(0.0)
	fmt.Printf("No value: %t\n", errors.Is(err, acoustics.ErrNoValue))
	var detail *acoustics.NoValueError
	if errors.As(err, &detail) {
		fmt.Printf("Reason: %s\n", detail.Reason)
	}
	fmt.Printf("Error: %v\n", err)
	// docs:end

	// Output:
	// No value: true
	// Reason: the result is not a finite value of the type
	// Error: no value: the result is not a finite value of the type
}
