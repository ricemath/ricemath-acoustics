package acoustics

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"
)

type smoothCase struct {
	name  string
	plain func([]float64) (float64, error)
	prop  func(v, s []float64, r [][]float64) (Propagated[float64], error)
	u     func([]Measured[float64]) (Uncertain[float64], error)
}

var f1 = func(f func(float64) (float64, error)) func([]float64) (float64, error) {
	return func(v []float64) (float64, error) { return f(v[0]) }
}

// smoothCases lists every group function with its plain, Propagate and U form (float64).
var smoothCases = []smoothCase{
	{"speed_of_sound_air", f1(SpeedOfSoundAir[float64]), SpeedOfSoundAirPropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) { return SpeedOfSoundAirU(m[0]) }},
	{"air_density", func(v []float64) (float64, error) { return AirDensity(v[0], v[1]) }, AirDensityPropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) { return AirDensityU(m[0], m[1]) }},
	{"molar_mass_humid_air", f1(MolarMassHumidAir[float64]), MolarMassHumidAirPropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) { return MolarMassHumidAirU(m[0]) }},
	{"heat_capacity_ratio_humid_air", f1(HeatCapacityRatioHumidAir[float64]), HeatCapacityRatioHumidAirPropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) { return HeatCapacityRatioHumidAirU(m[0]) }},
	{"speed_of_sound_humid_air", func(v []float64) (float64, error) { return SpeedOfSoundHumidAir(v[0], v[1]) }, SpeedOfSoundHumidAirPropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) { return SpeedOfSoundHumidAirU(m[0], m[1]) }},
	{"humid_air_density", func(v []float64) (float64, error) { return HumidAirDensity(v[0], v[1], v[2]) }, HumidAirDensityPropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) { return HumidAirDensityU(m[0], m[1], m[2]) }},
	{"characteristic_impedance_air", func(v []float64) (float64, error) { return CharacteristicImpedanceAir(v[0], v[1]) }, CharacteristicImpedanceAirPropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) {
		return CharacteristicImpedanceAirU(m[0], m[1])
	}},
	{"wavelength", func(v []float64) (float64, error) { return Wavelength(v[0], v[1]) }, WavelengthPropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) { return WavelengthU(m[0], m[1]) }},
	{"db_from_power_ratio", f1(DbFromPowerRatio[float64]), DbFromPowerRatioPropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) { return DbFromPowerRatioU(m[0]) }},
	{"db_from_amplitude_ratio", f1(DbFromAmplitudeRatio[float64]), DbFromAmplitudeRatioPropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) { return DbFromAmplitudeRatioU(m[0]) }},
	{"power_ratio_from_db", f1(PowerRatioFromDb[float64]), PowerRatioFromDbPropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) { return PowerRatioFromDbU(m[0]) }},
	{"amplitude_ratio_from_db", f1(AmplitudeRatioFromDb[float64]), AmplitudeRatioFromDbPropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) { return AmplitudeRatioFromDbU(m[0]) }},
	{"db_difference", func(v []float64) (float64, error) { return DbDifference(v[0], v[1]) }, DbDifferencePropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) { return DbDifferenceU(m[0], m[1]) }},
	{"exposure_level_from_leq", func(v []float64) (float64, error) { return ExposureLevelFromLeq(v[0], v[1]) }, ExposureLevelFromLeqPropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) { return ExposureLevelFromLeqU(m[0], m[1]) }},
	{"allowed_duration", func(v []float64) (float64, error) { return AllowedDuration(v[0], v[1], v[2], v[3]) }, AllowedDurationPropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) {
		return AllowedDurationU(m[0], m[1], m[2], m[3])
	}},
	{"dose_to_twa", func(v []float64) (float64, error) { return DoseToTwa(v[0], v[1], v[2]) }, DoseToTwaPropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) { return DoseToTwaU(m[0], m[1], m[2]) }},
	{"critical_frequency", func(v []float64) (float64, error) { return CriticalFrequency(v[0], v[1], v[2], v[3], v[4]) }, CriticalFrequencyPropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) {
		return CriticalFrequencyU(m[0], m[1], m[2], m[3], m[4])
	}},
	{"sabine_reverberation_time", func(v []float64) (float64, error) { return SabineReverberationTime(v[0], v[1], v[2], v[3]) }, SabineReverberationTimePropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) {
		return SabineReverberationTimeU(m[0], m[1], m[2], m[3])
	}},
	{"room_constant", func(v []float64) (float64, error) { return RoomConstant(v[0], v[1]) }, RoomConstantPropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) { return RoomConstantU(m[0], m[1]) }},
	{"critical_distance", func(v []float64) (float64, error) { return CriticalDistance(v[0], v[1]) }, CriticalDistancePropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) { return CriticalDistanceU(m[0], m[1]) }},
	{"mode_count", func(v []float64) (float64, error) { return ModeCount(v[0], v[1], v[2], v[3], v[4]) }, ModeCountPropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) {
		return ModeCountU(m[0], m[1], m[2], m[3], m[4])
	}},
	{"modal_density", func(v []float64) (float64, error) { return ModalDensity(v[0], v[1], v[2], v[3], v[4]) }, ModalDensityPropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) {
		return ModalDensityU(m[0], m[1], m[2], m[3], m[4])
	}},
	{"mean_free_path", func(v []float64) (float64, error) { return MeanFreePath(v[0], v[1]) }, MeanFreePathPropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) { return MeanFreePathU(m[0], m[1]) }},
}

// Scenarios: Plain and measured calls agree; Replay smooth reference rows; Measurement units and
// correlations; Smooth function diagnostics match Rust.
func TestSmoothUncertainForms(t *testing.T) {
	checkSmoothReplay(t)
	checkSmoothPlainError(t)
	checkSmoothWarnings(t)
	checkSmoothFloat32(t)
}

// checkSmoothReplay replays every reference row of the group and requires one row per function.
func checkSmoothReplay(t *testing.T) {
	t.Helper()
	byName := map[string]smoothCase{}
	for _, c := range smoothCases {
		byName[c.name] = c
	}
	raw := must(os.ReadFile(repoPath(t, "tests/data/uncertain_reference.tsv")))
	rows := map[string]int{}
	for _, line := range strings.Split(string(raw), "\n") {
		cols := strings.Split(line, "\t")
		c, ok := byName[cols[0]]
		if line == "" || line[0] == '#' || !ok {
			continue
		}
		rows[c.name]++
		checkSmoothRow(t, c, parseSmoothList(cols[1]), parseSmoothList(cols[2]))
	}
	for _, c := range smoothCases {
		if rows[c.name] == 0 {
			t.Fatalf("no reference row for %s", c.name)
		}
	}
}

func parseSmoothList(s string) (out []float64) {
	for _, f := range strings.Split(s, ",") {
		out = append(out, num(f))
	}
	return out
}

// checkSmoothRow runs the replay, correlation and diagnostic checks for one reference row.
func checkSmoothRow(t *testing.T, c smoothCase, x, want []float64) {
	t.Helper()
	sds, exact, linked := make([]float64, len(x)), make([]Measured[float64], len(x)), make([]Measured[float64], len(x))
	corr := make([][]float64, len(x))
	for i := range x {
		sds[i] = 0.001 * math.Abs(x[i])
		exact[i], linked[i] = Exact(x[i]), Measured[float64]{x[i], sds[i]}
		corr[i] = make([]float64, len(x))
		for j := range x {
			corr[i][j] = pick(i == j, 1.0, 0.3)
		}
	}
	plain, err := c.plain(x)
	if err != nil {
		t.Fatalf("%s %v: %v", c.name, x, err)
	}
	// Plain and measured calls agree: bit-identical nominal value in plain-call order.
	u, err := c.u(linked)
	if err != nil || math.Float64bits(u.Value) != math.Float64bits(plain) {
		t.Fatalf("%s %v: U %v, plain %v, %v", c.name, x, u.Value, plain, err)
	}
	// Replay: every gradient component agrees with the reference; all-exact inputs give zero.
	p, err := c.prop(x, make([]float64, len(x)), nil)
	if err != nil || len(p.Gradient) != len(want) || p.Output.StdDev != 0 {
		t.Fatalf("%s %v: %v %v", c.name, x, p, err)
	}
	for i, w := range want {
		if math.Abs(p.Gradient[i]-w) > 1e-9*math.Max(math.Abs(w), 1e-300) {
			t.Fatalf("%s %v: gradient %d is %g, want %g", c.name, x, i, p.Gradient[i], w)
		}
	}
	e, errExact := c.u(exact)
	if errExact != nil {
		t.Fatalf("%s: exact inputs fail: %v", c.name, errExact)
	}
	if e.StdDev != 0 || math.Float64bits(e.Value) != math.Float64bits(plain) {
		t.Fatalf("%s: exact inputs give std_dev %v", c.name, e.StdDev)
	}
	checkSmoothCorrelation(t, c, x, sds, corr, p, u)
	checkSmoothShapeErrors(t, c, x, sds)
}

// checkSmoothCorrelation: omitted matrix equals identity; a supplied one follows g^T C g.
func checkSmoothCorrelation(t *testing.T, c smoothCase, x, sds []float64, corr [][]float64, p Propagated[float64], u Uncertain[float64]) {
	t.Helper()
	ind, err1 := c.prop(x, sds, nil)
	id := make([][]float64, len(x))
	variance := 0.0
	for i := range x {
		id[i] = make([]float64, len(x))
		id[i][i] = 1
		for j := range x {
			variance += p.Gradient[i] * p.Gradient[j] * sds[i] * sds[j] * corr[i][j]
		}
	}
	ide, err2 := c.prop(x, sds, id)
	lin, err3 := c.prop(x, sds, corr)
	if err1 != nil || err2 != nil || err3 != nil || ind.Output.StdDev != ide.Output.StdDev || ind.Output.StdDev != u.StdDev {
		t.Fatalf("%s: identity differs: %v %v %v %v", c.name, err1, err2, err3, ide.Output.StdDev)
	}
	if math.Abs(lin.Output.StdDev-math.Sqrt(variance)) > 1e-12*math.Sqrt(variance) {
		t.Fatalf("%s: correlated std_dev %g, want %g", c.name, lin.Output.StdDev, math.Sqrt(variance))
	}
}

// checkSmoothShapeErrors: typed errors name the input; a bad shape is rejected.
func checkSmoothShapeErrors(t *testing.T, c smoothCase, x, sds []float64) {
	t.Helper()
	bad := append([]float64(nil), sds...)
	bad[len(bad)-1] = math.NaN()
	var be *BadStdDevError
	if _, err := c.prop(x, bad, nil); !errors.As(err, &be) || be.Input == "" {
		t.Fatalf("%s: bad std_dev: %v", c.name, err)
	}
	if len(x) < 2 {
		return
	}
	var ie *InvalidInputError
	if _, err := c.prop(x[:1], sds[:1], nil); !errors.As(err, &ie) {
		t.Fatalf("%s: lengths: %v", c.name, err)
	}
	var bc *BadCorrelationError
	if _, err := c.prop(x, sds, [][]float64{{1}}); !errors.As(err, &bc) {
		t.Fatalf("%s: matrix: %v", c.name, err)
	}
}

// checkSmoothPlainError: plain errors come back as typed errors; the U form also sets Err and NaN.
func checkSmoothPlainError(t *testing.T) {
	t.Helper()
	var ie *InvalidInputError
	r, err := SpeedOfSoundAirU(Measured[float64]{-1, 0.1})
	if !errors.As(err, &ie) || ie.Name != "temperature" || r.Err == nil || !math.IsNaN(r.Value) {
		t.Fatalf("plain error: %v %v", r, err)
	}
}

// checkSmoothWarnings: near_limit is a visible warning with a nil error and a complete result.
func checkSmoothWarnings(t *testing.T) {
	t.Helper()
	a, errA := SpeedOfSoundAirU(Measured[float64]{1, 0.6})
	b, errB := MolarMassHumidAirU(Measured[float64]{0.99, 0.01})
	d, errD := DbDifferenceU(Measured[float64]{65, 1}, Measured[float64]{64, 0.5})
	for _, w := range []struct {
		u    Uncertain[float64]
		err  error
		name string
	}{{a, errA, "temperature"}, {b, errB, "vapour_fraction"}, {d, errD, "total"}} {
		if w.err != nil || w.u.Warning == nil || w.u.Warning.Kind != WarningNearLimit || w.u.Warning.Input != w.name || w.u.StdDev <= 0 || math.IsNaN(w.u.Value) {
			t.Fatalf("warning %s: %+v %v", w.name, w.u, w.err)
		}
	}
}

// checkSmoothFloat32: a float32 call gives the bits of the plain float32 call.
func checkSmoothFloat32(t *testing.T) {
	t.Helper()
	f, err := AirDensityU(Measured[float32]{293.15, 0.5}, Measured[float32]{101325, 200})
	want := must(AirDensity(float32(293.15), float32(101325)))
	if err != nil || math.Float32bits(f.Value) != math.Float32bits(want) || f.StdDev <= 0 {
		t.Fatalf("float32: %+v %v", f, err)
	}
}
