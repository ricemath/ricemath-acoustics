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
	return map[string]func(string, []T) (T, error){
		"absorption_area":              pairedSlices(AbsorptionArea[T]),
		"mean_absorption_coefficient":  pairedSlices(MeanAbsorptionCoefficient[T]),
		"sabine_reverberation_time":    quaternary(SabineReverberationTime[T]),
		"eyring_reverberation_time":    quinary(EyringReverberationTime[T]),
		"sabine_absorption_area":       quaternary(SabineAbsorptionArea[T]),
		"eyring_mean_coefficient":      quinary(EyringMeanCoefficient[T]),
		"room_constant":                binary(RoomConstant[T]),
		"critical_distance":            binary(CriticalDistance[T]),
		"direct_reverberant_level":     quaternary(DirectReverberantLevel[T]),
		"schroeder_frequency":          ternary(SchroederFrequency[T]),
		"mode_count":                   quinary(ModeCount[T]),
		"modal_density":                quinary(ModalDensity[T]),
		"mean_free_path":               binary(MeanFreePath[T]),
		"millington_reverberation_time": func(_ string, a []T) (T, error) {
			n := len(a)
			s, c := halves(a[1 : n-2])
			return MillingtonReverberationTime(a[0], s, c, a[n-2], a[n-1])
		},
		"rectangular_mode_frequency": func(_ string, a []T) (T, error) {
			orders := [3]uint32{uintArg(a[3]), uintArg(a[4]), uintArg(a[5])}
			return RectangularModeFrequency(triple(a[0:3]), orders, a[6])
		},
		"fitzroy_reverberation_time": func(_ string, a []T) (T, error) {
			return FitzroyReverberationTime(a[0], triple(a[1:4]), triple(a[4:7]), a[7])
		},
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

func roomReplay[T Float](t *testing.T, table *fixture.Table, name string) report {
	r := replay(t, table, name, roomCalls[T]()[name])
	t.Logf("float32=%v %s: %+v", is32[T](), name, r)
	return r
}

func TestAbsorptionAreaMeanAbsorptionCoefficientEyringReverberationTimeRoomReplay(t *testing.T) {
	roomValuesReplay[float64](t)
	roomValuesReplay[float32](t)
}

func roomValuesReplay[T Float](t *testing.T) {
	table, total := readTable[T]("values"), 0
	for name, want := range map[string][2]int{"absorption_area": {10, 5}, "mean_absorption_coefficient": {10, 5},
		"sabine_reverberation_time": {20, 15}, "eyring_reverberation_time": {25, 19}, "millington_reverberation_time": {18, 13}} {
		r := roomReplay[T](t, table, name)
		require(t, r.Rows == want[0] && r.ErrorRows == want[1], "%s rows %d errors %d", name, r.Rows, r.ErrorRows)
		total += r.Rows
	}
	require(t, total == 83, "values rows %d", total)
}

func TestCriticalDistanceDirectReverberantLevelRoomFieldReplay(t *testing.T) {
	roomFieldReplay[float64](t)
	roomFieldReplay[float32](t)
	roomFieldProperties[float64](t)
	roomFieldProperties[float32](t)
}

func roomFieldReplay[T Float](t *testing.T) {
	table := roomCases[T]("room_field")
	for i, name := range []string{"room_constant", "critical_distance", "direct_reverberant_level", "schroeder_frequency"} {
		r := roomReplay[T](t, table, name)
		require(t, r.Rows == []int{42, 42, 52, 48}[i] && r.ErrorRows == []int{12, 11, 21, 17}[i] && r.XRows >= 30, "%s: %+v", name, r)
	}
}

func roomFieldProperties[T Float](t *testing.T) {
	area, q, lw := fromF64[T](40), fromF64[T](2), fromF64[T](90)
	require(t, near(must(RoomConstant(area, 0)), area, 0), "room constant of alpha 0")
	r := must(RoomConstant(area, fromF64[T](0.5)))
	rc := must(CriticalDistance(q, r))
	level := func(d T) T { return must(DirectReverberantLevel(lw, q, d, r)) }
	diffuse := func(f float64) T { return T(T(10)*log10(fromF64[T](f)/r)) + lw }
	require(t, near(level(rc), diffuse(8), 16), "level at the critical distance")
	require(t, near(level(rc*fromF64[T](1e8)), diffuse(4), 128), "level far away")
	frequency := func(time T) T { return must(SchroederFrequency(time, area, fromF64[T](343))) }
	require(t, near(frequency(4), 2*frequency(1), 16), "Schroeder scaling")
}

func TestEyringMeanCoefficientRoomInverseReplay(t *testing.T) {
	roomInverseReplay[float64](t)
	roomInverseReplay[float32](t)
	roomInverseProperties[float64](t)
	roomInverseProperties[float32](t)
}

func roomInverseReplay[T Float](t *testing.T) {
	table := roomCases[T]("room_inverse")
	for _, name := range []string{"sabine_absorption_area", "eyring_mean_coefficient"} {
		roomReplay[T](t, table, name)
	}
}

func roomInverseProperties[T Float](t *testing.T) {
	f := fromF64[T]
	v, s, c, m := f(300), f(420), f(343), f(0.002)
	previousA, previousAlpha := f(math.Inf(1)), f(1)
	for _, target := range []float64{0.3, 0.7, 1.5, 3, 8} {
		a, alpha := must(SabineAbsorptionArea(v, f(target), c, m)), must(EyringMeanCoefficient(v, s, f(target), c, m))
		require(t, near(must(SabineReverberationTime(v, a, c, m)), f(target), 64), "Sabine round trip %g", target)
		require(t, near(must(EyringReverberationTime(v, s, alpha, c, m)), f(target), 64), "Eyring round trip %g", target)
		require(t, a < previousA && alpha < previousAlpha && alpha < a/s, "monotone %g", target)
		previousA, previousAlpha = a, alpha
	}
}

func TestFitzroyReverberationTimeMeanFreePathRoomModesReplay(t *testing.T) {
	roomModesReplay[float64](t)
	roomModesReplay[float32](t)
	roomModeProperties[float64](t)
	roomModeProperties[float32](t)
}

func roomModesReplay[T Float](t *testing.T) {
	table := roomCases[T]("room_modes")
	for _, name := range []string{"rectangular_mode_frequency", "mode_count", "modal_density", "mean_free_path", "fitzroy_reverberation_time"} {
		r := roomReplay[T](t, table, name)
		require(t, r.Rows >= 40 && r.XRows >= 40 && r.ErrorRows >= 10, "%s: %+v", name, r)
	}
}

func roomModeProperties[T Float](t *testing.T) {
	f := fromF64[T]
	v, s, edge, c := f(105), f(142), f(60), f(343)
	for _, a := range []float64{1e-9, 0.2, 0.9, 1} {
		fit := must(FitzroyReverberationTime(v, [3]T{f(30), f(42), f(70)}, [3]T{f(a), f(a), f(a)}, c))
		require(t, near(fit, must(EyringReverberationTime(v, s, f(a), c, 0)), 32), "Fitzroy equals Eyring %g", a)
	}
	count := func(hz T) T { return must(ModeCount(v, s, edge, hz, c)) }
	h := f(0.5)
	slope := (count(f(500)+h) - count(f(500)-h)) / (2 * h)
	require(t, near(slope, must(ModalDensity(v, s, edge, f(500), c)), 1e-5/eps[T]()+128), "density is the slope of the count")
	limit, exact := math.Pow(1000.0/343.0, 2), -1.0
	for x := 0; x < 22; x++ {
		for y := 0; y < 16; y++ {
			for z := 0; z < 10; z++ {
				q := math.Pow(float64(x)/7, 2) + math.Pow(float64(y)/5, 2) + math.Pow(float64(z)/3, 2)
				exact += pick(q <= limit, 1.0, 0.0)
			}
		}
	}
	require(t, math.Abs(float64(count(f(500)))-exact) <= 0.05*exact, "mode count %g against %g", count(f(500)), exact)
	require(t, near(must(MeanFreePath(v, s)), f(420.0/142.0), 32), "mean free path")
	tiny := f(pick(is32[T](), 1.1754944e-38, 2.2250738585072014e-308))
	require(t, near(must(RectangularModeFrequency([3]T{tiny, tiny, tiny}, [3]uint32{1, 0, 0}, tiny)), f(0.5), 32), "tiny axial mode")
}

func TestAbsorptionAreaRoomPropertiesBothTypes(t *testing.T) {
	roomProperties[float64](t)
	roomProperties[float32](t)
}

func roomProperties[T Float](t *testing.T) {
	f := fromF64[T]
	v, s, c, small := f(100), f(150), f(343), f(1e-6)
	sabine := must(SabineReverberationTime(v, s*small, c, 0))
	for _, x := range []T{must(EyringReverberationTime(v, s, small, c, 0)), must(MillingtonReverberationTime(v, []T{s}, []T{small}, c, 0))} {
		require(t, abs(x/sabine-1) <= f(1e-5), "small coefficient limit")
	}
	for i := 1; i <= 18; i++ {
		alpha, m := f(float64(i)*0.05), f(1e-3)
		ts, te := must(SabineReverberationTime(v, s*alpha, c, 0)), must(EyringReverberationTime(v, s, alpha, c, 0))
		tm := must(MillingtonReverberationTime(v, []T{s}, []T{alpha}, c, 0))
		require(t, te <= ts && abs(tm/te-1) <= f(pick(is32[T](), 1e-6, 1e-14)), "order of the times %d", i)
		require(t, must(SabineReverberationTime(v, s*alpha, c, m)) < ts && must(EyringReverberationTime(v, s, alpha, c, m)) < te &&
			must(MillingtonReverberationTime(v, []T{s}, []T{alpha}, c, m)) < tm, "air absorption shortens the time %d", i)
		require(t, near(must(SabineReverberationTime(v*2, s*alpha, c, 0)), 2*ts, 4), "volume scaling %d", i)
	}
	roomDomain[T](t)
}

func roomDomain[T Float](t *testing.T) {
	f := fromF64[T]
	v, s, c, small, nan := f(100), f(150), f(343), f(1e-6), f(math.NaN())
	zero := []T{must(EyringReverberationTime(v, s, 1, c, 0)), must(MillingtonReverberationTime(v, []T{s}, []T{1}, c, 0))}
	for _, z := range zero {
		require(t, math.Float64bits(float64(z)) == 0, "full absorption gives time 0")
	}
	pairs := map[string][]error{
		"NoValue": {discard(SabineReverberationTime(v, 0, c, 0)), discard(EyringReverberationTime(v, s, 0, c, 0)),
			discard(MillingtonReverberationTime(v, []T{s}, []T{0}, c, 0)), discard(MeanAbsorptionCoefficient([]T{0}, []T{0}))},
		"InvalidInput:coefficients": {discard(AbsorptionArea([]T{s, s}, []T{small})), discard(MeanAbsorptionCoefficient([]T{s, s}, []T{small})),
			discard(MillingtonReverberationTime(v, []T{s, s}, []T{small}, c, 0))},
		"InvalidInput:volume": {discard(MillingtonReverberationTime(f(0), []T(nil), []T(nil), f(0), f(-1)))},
		"InvalidInput:areas":  {discard(AbsorptionArea([]T{-1}, []T{nan}))},
	}
	for want, errs := range pairs {
		for _, err := range errs {
			require(t, matchesError(err, want), "want %s, got %v", want, err)
		}
	}
}

func discard[T Float](_ T, err error) error { return err }

func TestAbsorptionAreaErrorType(t *testing.T) {
	var invalid *InvalidInputError
	_, err := AbsorptionArea([]float64{-1}, []float64{0.5})
	require(t, errors.As(err, &invalid) && invalid.Name == "areas" && errors.Is(err, ErrInvalidInput), "areas: %v", err)
	_, err = AbsorptionArea([]float32{1}, []float32{1.5})
	require(t, errors.As(err, &invalid) && invalid.Name == "coefficients", "coefficients: %v", err)
	_, err = AbsorptionArea[float64](nil, nil)
	require(t, errors.As(err, &invalid) && invalid.Name == "areas", "empty: %v", err)
}
