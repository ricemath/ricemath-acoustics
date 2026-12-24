package acoustics

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"
)

func mm(v, s float64) Measured[float64] { return Measured[float64]{v, s} }

// seamCases lists the functions with a formula seam or a stable-form switch (float64).
var seamCases = []smoothCase{
	{"mass_law_normal", func(v []float64) (float64, error) { return MassLawNormal(v[0], v[1], v[2]) }, MassLawNormalPropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) { return MassLawNormalU(m[0], m[1], m[2]) }},
	{"mass_law_diffuse", func(v []float64) (float64, error) { return MassLawDiffuse(v[0], v[1], v[2], v[3]) }, MassLawDiffusePropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) {
		return MassLawDiffuseU(m[0], m[1], m[2], m[3])
	}},
	{"eyring_reverberation_time", func(v []float64) (float64, error) { return EyringReverberationTime(v[0], v[1], v[2], v[3], v[4]) }, EyringReverberationTimePropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) {
		return EyringReverberationTimeU(m[0], m[1], m[2], m[3], m[4])
	}},
	{"sabine_absorption_area", func(v []float64) (float64, error) { return SabineAbsorptionArea(v[0], v[1], v[2], v[3]) }, SabineAbsorptionAreaPropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) {
		return SabineAbsorptionAreaU(m[0], m[1], m[2], m[3])
	}},
	{"eyring_mean_coefficient", func(v []float64) (float64, error) { return EyringMeanCoefficient(v[0], v[1], v[2], v[3], v[4]) }, EyringMeanCoefficientPropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) {
		return EyringMeanCoefficientU(m[0], m[1], m[2], m[3], m[4])
	}},
	{"direct_reverberant_level", func(v []float64) (float64, error) { return DirectReverberantLevel(v[0], v[1], v[2], v[3]) }, DirectReverberantLevelPropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) {
		return DirectReverberantLevelU(m[0], m[1], m[2], m[3])
	}},
	{"schroeder_frequency", func(v []float64) (float64, error) { return SchroederFrequency(v[0], v[1], v[2]) }, SchroederFrequencyPropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) {
		return SchroederFrequencyU(m[0], m[1], m[2])
	}},
	{"a_weighting", f1(AWeighting[float64]), AWeightingPropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) { return AWeightingU(m[0]) }},
	{"c_weighting", f1(CWeighting[float64]), CWeightingPropagate[float64], func(m []Measured[float64]) (Uncertain[float64], error) { return CWeightingU(m[0]) }},
}

// Scenarios: Complete Go uncertainty API; Replay the complete reference table.
// Every row of the table is replayed, and every name in the table has a Go case.
func TestSeamReplayCompleteTable(t *testing.T) {
	byName := map[string]smoothCase{}
	for _, c := range append(append([]smoothCase(nil), smoothCases...), seamCases...) {
		byName[c.name] = c
	}
	raw := must(os.ReadFile(repoPath(t, "tests/data/uncertain_reference.tsv")))
	rows, seamRows := 0, 0
	for _, line := range strings.Split(string(raw), "\n") {
		if line == "" || line[0] == '#' {
			continue
		}
		cols := strings.Split(line, "\t")
		c, ok := byName[cols[0]]
		if !ok {
			t.Fatalf("the reference table has %s and Go has no case for it", cols[0])
		}
		checkSmoothRow(t, c, parseSmoothList(cols[1]), parseSmoothList(cols[2]))
		rows++
		for _, s := range seamCases {
			if s.name == cols[0] {
				seamRows++
			}
		}
	}
	if rows < 70 || seamRows < 20 {
		t.Fatalf("only %d rows (%d seam rows) replayed", rows, seamRows)
	}
	// The weighting selector gives the same bits and the same gradient as A and C; Z has gradient 0.
	for _, w := range []struct {
		w     Weighting
		plain func(float64) (float64, error)
	}{{WeightingA, AWeighting[float64]}, {WeightingC, CWeighting[float64]}} {
		u, err := FrequencyWeightingU(w.w, mm(1000, 10))
		want := must(w.plain(1000))
		if err != nil || math.Float64bits(u.Value) != math.Float64bits(want) || u.StdDev <= 0 {
			t.Fatalf("frequency weighting %v: %+v %v", w.w, u, err)
		}
	}
	z, err := FrequencyWeightingPropagate(WeightingZ, []float64{1000}, []float64{10}, nil)
	if err != nil || z.Output.StdDev != 0 || z.Gradient[0] != 0 {
		t.Fatalf("Z weighting: %+v %v", z, err)
	}
}

func unavailable(t *testing.T, name string, u Uncertain[float64], err error) {
	t.Helper()
	var ue *UnavailableError
	if !errors.As(err, &ue) || !errors.As(u.Err, &ue) || !math.IsNaN(u.Value) || !math.IsNaN(u.StdDev) {
		t.Fatalf("%s: want unavailable, got %+v %v", name, u, err)
	}
}

func warns(t *testing.T, name, input string, u Uncertain[float64], err error) {
	t.Helper()
	if err != nil || u.Err != nil || u.Warning == nil || u.Warning.Kind != WarningNearLimit || u.Warning.Input != input || math.IsNaN(u.Value) || !(u.StdDev >= 0) {
		t.Fatalf("%s: want warning %s, got %+v %v", name, input, u, err)
	}
	if !strings.Contains(u.Warning.String(), input) {
		t.Fatalf("%s: warning text %q", name, u.Warning.String())
	}
}

// Scenario: All diagnostics match Rust. Each case is the Go copy of a Rust test of the same name.
func TestSeamDiagnosticsMatchRust(t *testing.T) {
	// near_limit names the input
	u, err := AWeightingU(mm(10, 6))
	warns(t, "a_weighting", "frequency", u, err)
	u, err = MassLawDiffuseU(mm(10, 0.5), mm(500, 5), mm(413, 4), mm(1.55, 0.02))
	warns(t, "mass_law_diffuse", "limit_angle", u, err)
	u, err = MassLawDiffuseU(mm(10, 0.5), mm(500, 5), mm(413, 4), mm(1, 0.02))
	if err != nil || u.Warning != nil {
		t.Fatalf("away from the seam: %+v %v", u, err)
	}

	// Eyring time at a coefficient of one
	exact := func(v float64) Measured[float64] { return mm(v, 0) }
	u, err = EyringReverberationTimeU(mm(200, 2), mm(190, 2), exact(1), mm(343, 1), mm(0.001, 0.0001))
	if err != nil || math.Float64bits(u.Value) != 0 || math.Float64bits(u.StdDev) != 0 {
		t.Fatalf("exact coefficient: %+v %v", u, err)
	}
	u, err = EyringReverberationTimeU(mm(200, 2), mm(190, 2), mm(1, 0.01), mm(343, 1), mm(0.001, 0.0001))
	unavailable(t, "uncertain coefficient", u, err)
	_, err = EyringReverberationTimePropagate([]float64{200, 190, 1, 343, 0.001}, make([]float64, 5), nil)
	var ue *UnavailableError
	if !errors.As(err, &ue) {
		t.Fatalf("propagate at 1: %v", err)
	}
	u, err = EyringReverberationTimeU(mm(200, 2), mm(190, 2), mm(0.99, 0.01), mm(343, 1), mm(0.001, 0.0001))
	warns(t, "eyring near edge", "mean_coefficient", u, err)
	if math.IsNaN(u.StdDev) || math.IsInf(u.StdDev, 0) {
		t.Fatalf("eyring near edge std_dev %v", u.StdDev)
	}

	// Diffuse clamp seam: corner then jump
	tiny := 1e-170
	u, err = MassLawDiffuseU(mm(tiny, tiny*100), mm(500, 5), mm(413, 4), mm(0.5, 0.01))
	if err != nil || u.Warning == nil || math.IsNaN(u.StdDev) || math.IsInf(u.StdDev, 0) {
		t.Fatalf("diffuse corner: %+v %v", u, err)
	}
	am := 413 / (math.Pi * 500)
	u, err = MassLawDiffuseU(mm(am, 0.01), mm(500, 5), mm(413, 4), mm(1e-200, 1e-200))
	unavailable(t, "diffuse jump", u, err)
	var jump *UnavailableError
	if !errors.As(err, &jump) || !strings.Contains(jump.Reason, "clamps") {
		t.Fatalf("jump reason: %v", err)
	}
	// s equal to 0.01 u is a corner: the boundary of cornerOrJump
	p := Propagated[float64]{Output: Uncertain[float64]{StdDev: 2}, Gradient: []float64{1, 2}}
	c, err := cornerOrJump(p, 0.02, "x", "r")
	if err != nil || c.Output.StdDev != 2.02 || c.Gradient[1] != 2*2.02/2 || c.Output.Warning == nil {
		t.Fatalf("corner at 0.01 u: %+v %v", c, err)
	}
	if _, err = cornerOrJump(Propagated[float64]{Output: Uncertain[float64]{StdDev: 2}, Gradient: []float64{1}}, 0.0201, "x", "r"); err == nil {
		t.Fatal("a step above 0.01 u must be a jump")
	}

	// Inverse room edge
	u, err = SabineAbsorptionAreaU(mm(200, 2), mm(40, 10), mm(343, 1), mm(0.0007, 0.00002))
	warns(t, "sabine_absorption_area", "reverberation_time", u, err)
	u, err = SabineAbsorptionAreaU(mm(200, 2), mm(0.1, 0.01), mm(343, 1), mm(1, 0))
	var ni *NoValueError
	if !errors.As(err, &ni) || !math.IsNaN(u.Value) || u.Err == nil {
		t.Fatalf("negative area: %+v %v", u, err)
	}
	// Errors of the plain call come back with no usable output, also for the weightings.
	var ie *InvalidInputError
	u, err = AWeightingU(mm(-1, 0.1))
	if !errors.As(err, &ie) || !errors.As(u.Err, &ie) || !math.IsNaN(u.Value) {
		t.Fatalf("a_weighting error: %+v %v", u, err)
	}
	if err := CheckOutputs(u); !errors.As(err, &ie) {
		t.Fatalf("CheckOutputs of a sole failed output: %v", err)
	}
}

// Scenario: Formula seam boundaries. Linked inputs: the corner rule uses the full gradient and the correlation.
func TestSeamBoundariesWithLinkedInputs(t *testing.T) {
	// Diffuse corner: the std_dev with the corner step is the plain std_dev plus the step, for linked inputs.
	vals := []float64{tiny(), 500, 413, 0.5}
	sds := []float64{tiny() * 100, 5, 4, 0.01}
	r := [][]float64{{1, 0, 0, 0}, {0, 1, 0.6, 0}, {0, 0.6, 1, 0}, {0, 0, 0, 1}}
	p, err := MassLawDiffusePropagate(vals, sds, r)
	if err != nil || p.Output.Warning == nil || p.Output.Warning.Input != "limit_angle" {
		t.Fatalf("linked corner: %+v %v", p, err)
	}
	var sum float64
	for i := range vals {
		for j := range vals {
			sum += p.Gradient[i] * p.Gradient[j] * sds[i] * sds[j] * r[i][j]
		}
	}
	if math.Abs(math.Sqrt(sum)-p.Output.StdDev) > 1e-9*p.Output.StdDev {
		t.Fatalf("scaled gradient gives %g, std_dev %g", math.Sqrt(sum), p.Output.StdDev)
	}
	// Sabine area: q = 0 at the time tq; the warning appears when q is within two std_devs of 0.
	tq := roomK * 200 / (343 * (4 * 0.0007 * 200)) // time where the area is 0
	for _, c := range []struct {
		t    float64
		want bool
	}{{tq * 0.5, false}, {tq * 1.00001, true}} {
		u, err := SabineAbsorptionAreaU(mm(200, 0), mm(c.t, tq*0.01), mm(343, 0), mm(0.0007, 0))
		if err != nil || (u.Warning != nil) != c.want {
			t.Fatalf("sabine boundary at t=%g: %+v %v", c.t, u, err)
		}
	}
}

func tiny() float64 { return 1e-170 }

// Scenario: Preserve plain Go behavior. float32 U forms keep the bits of the plain float32 call.
func TestSeamFloat32Bits(t *testing.T) {
	u, err := MassLawNormalU(Measured[float32]{10, 0.5}, Measured[float32]{500, 5}, Measured[float32]{413, 4})
	want := must(MassLawNormal(float32(10), 500, 413))
	if err != nil || math.Float32bits(u.Value) != math.Float32bits(want) || u.StdDev <= 0 {
		t.Fatalf("float32: %+v %v", u, err)
	}
	d, err := MassLawDiffuseU(Measured[float32]{10, 0.5}, Measured[float32]{500, 5}, Measured[float32]{413, 4}, Measured[float32]{1, 0.02})
	wantD := must(MassLawDiffuse(float32(10), 500, 413, 1))
	if err != nil || math.Float32bits(d.Value) != math.Float32bits(wantD) {
		t.Fatalf("float32 diffuse: %+v %v", d, err)
	}
}
