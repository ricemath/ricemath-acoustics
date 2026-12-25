package acoustics

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func closeTo(a, b float64) bool { return math.Abs(a-b) <= 1e-12*(1+math.Abs(b)) }

func twoInputs() ([]Measured[float64], []Limit) {
	return []Measured[float64]{{Value: 1, StdDev: 0.5}, {Value: 2, StdDev: 0.25}},
		[]Limit{NoLimit("a"), NoLimit("b")}
}

// Scenario: Correlated and exact inputs.
func TestPropagateCorrelatedAndExact(t *testing.T) {
	in, lim := twoInputs()
	g := []float64{2, -3}
	p, err := Propagate(5.0, in, nil, lim, g, nil)
	if err != nil || !closeTo(p.Output.StdDev, math.Sqrt(1+0.5625)) {
		t.Fatalf("omitted: %v %v", p.Output, err)
	}
	ident := [][]float64{{1, 0}, {0, 1}}
	q := propOK(t, 5.0, in, ident, lim, g, nil)
	if q.Output.StdDev != p.Output.StdDev {
		t.Fatal("identity differs from omitted")
	}
	r := [][]float64{{1, 0.5}, {0.5, 1}}
	c, err := Propagate(5.0, in, r, lim, g, nil)
	want := 1 + 0.5625 + 2*2*-3*0.5*0.25*0.5
	if err != nil || !closeTo(c.Output.StdDev, math.Sqrt(want)) {
		t.Fatalf("correlated: %v %v", c.Output, err)
	}
	in[0].StdDev = 0
	e := propOK(t, 5.0, in, r, lim, g, nil)
	if !closeTo(e.Output.StdDev, 0.75) || e.Gradient[0] != 2 {
		t.Fatalf("exact: %v", e)
	}
	in[1].StdDev = 0
	z := propOK(t, 5.0, in, r, lim, g, nil)
	if z.Output.StdDev != 0 {
		t.Fatal("all exact must give 0")
	}
	bad := [][]float64{{1, 2}, {2, 1}}
	var bc *BadCorrelationError
	if _, err := Propagate(5.0, in, bad, lim, g, nil); !errors.As(err, &bc) {
		t.Fatalf("matrix: %v", err)
	}
	for _, m := range [][][]float64{{{2, 0}, {0, 1}}, {{1, 0.1}, {0.2, 1}}, {{1, math.NaN()}, {math.NaN(), 1}}, {{1}}} {
		if _, err := Propagate(5.0, in, m, lim, g, nil); !errors.As(err, &bc) {
			t.Fatalf("matrix %v: %v", m, err)
		}
	}
	if x := propOK(t, float32(5), []Measured[float32]{{1, 0.5}}, nil, lim[:1], g[:1], nil); x.Output.StdDev != 1 {
		t.Fatal("float32")
	}
}

// Scenario: Invalid standard deviations.
func TestInvalidStdDev(t *testing.T) {
	for _, s := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := NewMeasured(1.0, s)
		var e *BadStdDevError
		if !errors.As(err, &e) || !strings.Contains(err.Error(), "std_dev") {
			t.Fatalf("%v: %v", s, err)
		}
		in, lim := twoInputs()
		in[1].StdDev = s
		_, err = Propagate(1.0, in, nil, lim, []float64{1, 1}, nil)
		if !errors.As(err, &e) || e.Input != "b" || !strings.Contains(err.Error(), "std_dev") {
			t.Fatalf("propagate %v: %v", s, err)
		}
	}
	if m := Exact(2.0); m.StdDev != 0 {
		t.Fatal("exact")
	}
}

// Scenario: Nominal and interval range checks.
func TestRangeChecks(t *testing.T) {
	lim := []Limit{{Name: "t", Lo: 0, Hi: 10}}
	g := []float64{1}
	var ie *InvalidInputError
	for _, v := range []float64{-0.1, 10.1} {
		_, err := Propagate(1.0, []Measured[float64]{{v, 0.1}}, nil, lim, g, nil)
		if !errors.As(err, &ie) || ie.Name != "t" {
			t.Fatalf("%v: %v", v, err)
		}
	}
	p, err := Propagate(1.0, []Measured[float64]{{0.5, 0.4}}, nil, lim, g, nil)
	if err != nil || p.Output.Err != nil || p.Output.Warning == nil || p.Output.Warning.Kind != WarningNearLimit {
		t.Fatalf("interval: %v %v", p, err)
	}
	if s := p.Output.String(); !strings.Contains(s, "near_limit") || !strings.Contains(s, "t") || p.Output.Warning.Input != "t" {
		t.Fatal(s)
	}
	q := propOK(t, 1.0, []Measured[float64]{{5, 0.4}}, nil, lim, g, nil)
	if q.Output.Warning != nil || strings.Contains(q.Output.String(), "warning") {
		t.Fatal("unexpected warning")
	}
	if r := propOK(t, 1.0, []Measured[float64]{{0, 0}}, nil, lim, g, nil); r.Output.Warning != nil {
		t.Fatal("exact input at a bound warns")
	}
}

// propOK calls Propagate and stops the test when it returns an error.
func propOK[T Float](t *testing.T, value T, in []Measured[T], correlation [][]T, limits []Limit, gradient []float64, extra *Warning) Propagated[T] {
	t.Helper()
	p, err := Propagate(value, in, correlation, limits, gradient, extra)
	if err != nil {
		t.Fatal(err)
	}
	return p
}

func seam(decision float64, sides ...Side) Seam {
	return Seam{Name: "k", Reason: "jump near k", Decision: decision, DecisionGradient: []float64{1, 1}, Sides: sides}
}

// Scenario: Corners with linked inputs.
func TestSeamCorners(t *testing.T) {
	in, lim := twoInputs()
	corr := [][]float64{{1, 1}, {1, 1}}
	base := propOK(t, 1.0, in, corr, lim, []float64{1, 1}, nil)
	// Side A: gradient (1,1), side B: (1,-1). Linked inputs: A gives u=0.75, B gives 0.25.
	a := Side{Value: 1, Gradient: []float64{1, 1}}
	b := Side{Value: 1.001, Gradient: []float64{1, -1}}
	p := ApplySeams(base, in, corr, []Seam{seam(0.1, a, b)})
	if p.Output.Err != nil || !closeTo(p.Output.StdDev, 0.75+0.001) || p.Output.Warning == nil {
		t.Fatalf("%v", p.Output)
	}
	if !closeTo(p.Gradient[0], (0.75+0.001)/0.75) {
		t.Fatalf("gradient %v", p.Gradient)
	}
	// Far seam: unchanged.
	if f := ApplySeams(base, in, corr, []Seam{seam(5, a, b)}); f.Output != base.Output {
		t.Fatal("far seam changed result")
	}
	// Two seams: combination (a2, b2) wins with a larger gradient.
	c := Side{Value: 1, Gradient: []float64{2, 2}}
	m := ApplySeams(base, in, corr, []Seam{seam(0, a, b), seam(0, a, c)})
	if m.Output.Err != nil || !closeTo(m.Output.StdDev, 1.5+0.001) {
		t.Fatalf("two seams %v", m.Output)
	}
	// Exact inputs: no division by zero.
	ex := []Measured[float64]{Exact(1.0), Exact(2.0)}
	be := propOK(t, 1.0, ex, corr, lim, []float64{1, 1}, nil)
	x := ApplySeams(be, ex, corr, []Seam{seam(0, a, a)})
	if x.Output.Err != nil || x.Output.StdDev != 0 || math.IsNaN(float64(x.Gradient[0])) {
		t.Fatalf("exact %v", x)
	}
}

// Scenario: Discontinuous outputs.
func TestSeamJumps(t *testing.T) {
	in, lim := twoInputs()
	base := propOK(t, 1.0, in, nil, lim, []float64{1, 1}, nil)
	a := Side{Value: 1, Gradient: []float64{1, 1}}
	b := Side{Value: 2, Gradient: []float64{1, 1}}
	j := ApplySeams(base, in, nil, []Seam{seam(0, a, b)})
	var ue *UnavailableError
	if !errors.As(j.Output.Err, &ue) || !math.IsNaN(j.Output.Value) || !math.IsNaN(j.Output.StdDev) {
		t.Fatalf("%v", j.Output)
	}
	if !strings.Contains(j.Output.String(), "jump near k") {
		t.Fatal(j.Output.String())
	}
	ok := base.Output
	if err := CheckOutputs(j.Output, ok); err != nil {
		t.Fatalf("unaffected output must stay usable: %v", err)
	}
	if err := CheckOutputs(j.Output); !errors.As(err, &ue) {
		t.Fatalf("sole: %v", err)
	}
	if err := CheckOutputs(j.Output, j.Output); !errors.As(err, &ue) {
		t.Fatalf("all: %v", err)
	}
	// step just under 0.01 u is a corner, not a jump.
	u := base.Output.StdDev
	edge := Side{Value: 1 + 0.009*u, Gradient: []float64{1, 1}}
	if e := ApplySeams(base, in, nil, []Seam{seam(0, a, edge)}); e.Output.Err != nil {
		t.Fatalf("edge: %v", e.Output)
	}
}

// Scenario: Shared propagation checks.
func TestPropagateLengthsAndGradient(t *testing.T) {
	in, lim := twoInputs()
	var ie *InvalidInputError
	if _, err := Propagate(1.0, in, nil, lim, []float64{1}, nil); !errors.As(err, &ie) {
		t.Fatal(err)
	}
	var ue *UnavailableError
	if _, err := Propagate(1.0, in, nil, lim, []float64{math.Inf(1), 1}, nil); !errors.As(err, &ue) {
		t.Fatal(err)
	}
	w := &Warning{Kind: WarningNearLimit, Input: "x"}
	if p := propOK(t, 1.0, in, nil, lim, []float64{1, 1}, w); p.Output.Warning != w {
		t.Fatal("extra warning dropped")
	}
}
