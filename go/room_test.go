package acoustics

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-acoustics-rust/go/internal/fixture"
)

func roomCalls[T Float]() map[string]func(string, []T) (T, error) {
	triple := func(a []T) [3]T { return [3]T{a[0], a[1], a[2]} }
	millington := func(_ string, a []T) (T, error) {
		n := len(a)
		s, c := halves(a[1 : n-2])
		return MillingtonReverberationTime(a[0], s, c, a[n-2], a[n-1])
	}
	modes := func(_ string, a []T) (T, error) {
		return RectangularModeFrequency(triple(a[0:3]), [3]uint32{uintArg(a[3]), uintArg(a[4]), uintArg(a[5])}, a[6])
	}
	fitzroy := func(_ string, a []T) (T, error) {
		return FitzroyReverberationTime(a[0], triple(a[1:4]), triple(a[4:7]), a[7])
	}
	return map[string]func(string, []T) (T, error){
		"absorption_area":               pairedSlices(AbsorptionArea[T]),
		"mean_absorption_coefficient":   pairedSlices(MeanAbsorptionCoefficient[T]),
		"sabine_reverberation_time":     quaternary(SabineReverberationTime[T]),
		"eyring_reverberation_time":     quinary(EyringReverberationTime[T]),
		"sabine_absorption_area":        quaternary(SabineAbsorptionArea[T]),
		"eyring_mean_coefficient":       quinary(EyringMeanCoefficient[T]),
		"room_constant":                 binary(RoomConstant[T]),
		"critical_distance":             binary(CriticalDistance[T]),
		"direct_reverberant_level":      quaternary(DirectReverberantLevel[T]),
		"schroeder_frequency":           ternary(SchroederFrequency[T]),
		"mode_count":                    quinary(ModeCount[T]),
		"modal_density":                 quinary(ModalDensity[T]),
		"mean_free_path":                binary(MeanFreePath[T]),
		"millington_reverberation_time": millington,
		"rectangular_mode_frequency":    modes,
		"fitzroy_reverberation_time":    fitzroy,
	}
}

// roomCases reads a cell-per-case table of tests/data into one row per case.
func roomCases[T Float](name string) *fixture.Table {
	data := must(os.ReadFile("../tests/data/" + name + pick(is32[T](), "_f32", "") + ".tsv"))
	table := &fixture.Table{Columns: []string{"function", "variant", "args", "error", "o", "o_dec", "scale", "k", "x"}}
	header := false
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		if !header {
			header = true
			continue
		}
		cells := strings.Split(line, "\t")
		for _, cell := range cells[1:] {
			table.Rows = append(table.Rows, append([]string{cells[0]}, strings.Split(cell, "|")...))
		}
	}
	return table
}

// roomSet names a replayed function with its expected rows and error rows; rows 0 means any positive count.
type roomSet struct {
	table, name string
	rows, errs  int
}

func roomReplays[T Float](t *testing.T) {
	values, total := readTable[T]("values"), 0
	for _, c := range []roomSet{{"values", "absorption_area", 10, 5}, {"values", "mean_absorption_coefficient", 10, 5},
		{"values", "sabine_reverberation_time", 20, 15}, {"values", "eyring_reverberation_time", 25, 19},
		{"values", "millington_reverberation_time", 18, 13}, {"room_field", "room_constant", 42, 12},
		{"room_field", "critical_distance", 42, 11}, {"room_field", "direct_reverberant_level", 52, 21},
		{"room_field", "schroeder_frequency", 48, 17}, {"room_inverse", "sabine_absorption_area", 0, 0},
		{"room_inverse", "eyring_mean_coefficient", 0, 0}, {"room_modes", "rectangular_mode_frequency", 0, 0},
		{"room_modes", "mode_count", 0, 0}, {"room_modes", "modal_density", 0, 0}, {"room_modes", "mean_free_path", 0, 0},
		{"room_modes", "fitzroy_reverberation_time", 0, 0}} {
		table := values
		if c.table != "values" {
			table = roomCases[T](c.table)
		}
		r := replay(t, table, c.name, roomCalls[T]()[c.name])
		t.Logf("float32=%v %s: %+v", is32[T](), c.name, r)
		require(t, r.Rows > 0 && (c.rows == 0 || r.Rows == c.rows && r.ErrorRows == c.errs), "%s: %+v", c.name, r)
		if c.table == "values" {
			total += r.Rows
		}
	}
	require(t, total == 83, "values rows %d", total)
}

func TestRoomReplayBothTypes(t *testing.T) {
	roomReplays[float64](t)
	roomReplays[float32](t)
}

func TestRoomPropertiesBothTypes(t *testing.T) {
	roomProperties[float64](t)
	roomProperties[float32](t)
}

func roomProperties[T Float](t *testing.T) {
	f := fromF64[T]
	v, s, c, m, area := f(300), f(420), f(343), f(0.002), f(40)
	r := must(RoomConstant(area, f(0.5)))
	rc := must(CriticalDistance(f(2), r))
	level := func(d T) T { return must(DirectReverberantLevel(90, 2, d, r)) }
	require(t, near(must(RoomConstant(area, 0)), area, 0), "room constant of alpha 0")
	require(t, near(level(rc*f(1e8)), T(T(10)*log10(f(4)/r))+90, 128), "level far away")
	freq := func(time T) T { return must(SchroederFrequency(time, area, c)) }
	require(t, near(freq(4), 2*freq(1), 16), "Schroeder scaling")
	prevA, prevAlpha := f(math.Inf(1)), f(1)
	for _, target := range []float64{0.3, 0.7, 1.5, 3, 8} {
		a, alpha := must(SabineAbsorptionArea(v, f(target), c, m)), must(EyringMeanCoefficient(v, s, f(target), c, m))
		require(t, near(must(SabineReverberationTime(v, a, c, m)), f(target), 64), "Sabine round trip %g", target)
		require(t, near(must(EyringReverberationTime(v, s, alpha, c, m)), f(target), 64), "Eyring round trip %g", target)
		require(t, a < prevA && alpha < prevAlpha, "monotone %g", target)
		prevA, prevAlpha = a, alpha
	}
	for _, a := range []float64{1e-9, 0.2, 0.9, 1} {
		fit := must(FitzroyReverberationTime(f(105), [3]T{30, 42, 70}, [3]T{f(a), f(a), f(a)}, c))
		require(t, near(fit, must(EyringReverberationTime(f(105), f(142), f(a), c, 0)), 32), "Fitzroy equals Eyring %g", a)
	}
	count := func(hz T) T { return must(ModeCount(f(105), f(142), f(60), hz, c)) }
	h := f(0.5)
	require(t, near((count(500+h)-count(500-h))/(2*h), must(ModalDensity(f(105), f(142), f(60), 500, c)), 1e-5/eps[T]()+128), "density slope")
	require(t, near(must(MeanFreePath(f(105), f(142))), f(420.0/142.0), 32), "mean free path")
	sabine := must(SabineReverberationTime(v, s*f(1e-6), c, 0))
	require(t, abs(must(EyringReverberationTime(v, s, f(1e-6), c, 0))/sabine-1) <= f(1e-5), "small coefficient limit")
}

func TestAbsorptionAreaErrorType(t *testing.T) {
	var invalid *InvalidInputError
	_, err := AbsorptionArea([]float64{-1}, []float64{0.5})
	require(t, errors.As(err, &invalid) && invalid.Name == "areas" && errors.Is(err, ErrInvalidInput), "areas: %v", err)
	_, err = AbsorptionArea([]float32{1}, []float32{1.5})
	require(t, errors.As(err, &invalid) && invalid.Name == "coefficients", "coefficients: %v", err)
}
