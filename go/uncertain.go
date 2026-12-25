package acoustics

import (
	"fmt"
	"math"
)

// Measured is a number with a standard deviation in the unit of Value.
// StdDev 0 means an exact input.
type Measured[T Float] struct {
	Value, StdDev T
}

// NewMeasured returns a Measured number. It returns *BadStdDevError when
// stdDev is negative, infinite or NaN.
func NewMeasured[T Float](value, stdDev T) (Measured[T], error) {
	m := Measured[T]{Value: value, StdDev: stdDev}
	return m, m.Validate("")
}

// Exact returns a Measured number with standard deviation 0.
func Exact[T Float](value T) Measured[T] { return Measured[T]{Value: value} }

// Validate returns *BadStdDevError naming input when StdDev is negative,
// infinite or NaN. The value is not checked here.
func (m Measured[T]) Validate(input string) error {
	if !isFinite(m.StdDev) || m.StdDev < 0 {
		return &BadStdDevError{Input: input}
	}
	return nil
}

// WarningKind is the kind of a Warning.
type WarningKind string

// WarningNearLimit means an input within two standard deviations leaves its range.
const WarningNearLimit WarningKind = "near_limit"

// Warning is attached to a complete result and names an input.
type Warning struct {
	Kind  WarningKind
	Input string
}

// String returns "near_limit: input".
func (w Warning) String() string { return string(w.Kind) + ": " + w.Input }

// Uncertain is a result with a standard deviation, an optional warning and an
// optional error. A result with a non-nil Err has NaN Value and StdDev.
type Uncertain[T Float] struct {
	Value, StdDev T
	Warning       *Warning
	Err           error
}

// String formats "value +/- std_dev (warning: kind: input)", or the error.
func (u Uncertain[T]) String() string {
	if u.Err != nil {
		return fmt.Sprintf("%v +/- %v (%v)", u.Value, u.StdDev, u.Err)
	}
	s := fmt.Sprintf("%v +/- %v", u.Value, u.StdDev)
	if u.Warning != nil {
		s += " (warning: " + u.Warning.String() + ")"
	}
	return s
}

// Propagated is an Uncertain output with the full gradient (also for exact inputs).
type Propagated[T Float] struct {
	Output   Uncertain[T]
	Gradient []T
}

// BadStdDevError reports a negative, infinite or NaN std_dev.
type BadStdDevError struct{ Input string }

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input `" + e.Input + "` is negative, infinite or NaN"
}

// BadCorrelationError reports a correlation matrix that is not valid.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// UnavailableError reports an output that has no correct standard deviation.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// Limit is the range of one input. Use -Inf or +Inf for no bound.
type Limit struct {
	Name   string
	Lo, Hi float64
}

// NoLimit returns a Limit with no bounds.
func NoLimit(name string) Limit { return Limit{Name: name, Lo: math.Inf(-1), Hi: math.Inf(1)} }

func checkCorrelation(r [][]float64, n int) error {
	bad := func(reason string) error { return &BadCorrelationError{Reason: reason} }
	if len(r) != n {
		return bad("has the wrong size")
	}
	for i := range r {
		if len(r[i]) != n {
			return bad("has the wrong size")
		}
		for j, v := range r[i] {
			switch {
			case math.IsNaN(v) || math.IsInf(v, 0):
				return bad("has a value that is not finite")
			case i == j && v != 1:
				return bad("has a diagonal other than 1")
			case j < i && v != r[j][i]:
				return bad("is not symmetric")
			}
		}
	}
	return checkSemidefinite(r)
}

// checkSemidefinite runs a Cholesky factorisation that tolerates a zero pivot.
func checkSemidefinite(r [][]float64) error {
	n := len(r)
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for i := 0; i < n; i++ {
		for j := 0; j <= i; j++ {
			s := r[i][j]
			for k := 0; k < j; k++ {
				s -= l[i][k] * l[j][k]
			}
			switch {
			case i == j && s < -1e-10:
				return &BadCorrelationError{Reason: "is not positive semidefinite"}
			case i == j:
				l[i][i] = math.Sqrt(math.Max(s, 0))
			case l[j][j] > 1e-8:
				l[i][j] = s / l[j][j]
			case math.Abs(s) > 1e-8:
				return &BadCorrelationError{Reason: "is not positive semidefinite"}
			}
		}
	}
	return nil
}

// combine returns sqrt(sum g[i] g[j] u[i] u[j] r[i][j]); r nil means identity.
// ok is false when the result is not finite.
func combine(g, u []float64, r [][]float64) (sd float64, ok bool) {
	v := 0.0
	for i := range g {
		for j := range g {
			rij := 0.0
			switch {
			case r != nil:
				rij = r[i][j]
			case i == j:
				rij = 1
			}
			if rij != 0 {
				v += g[i] * g[j] * u[i] * u[j] * rij
			}
		}
	}
	sd = math.Sqrt(math.Max(v, 0))
	return sd, !math.IsNaN(sd) && !math.IsInf(sd, 0)
}

func toF64s[T Float](v []T) []float64 {
	out := make([]float64, len(v))
	for i, x := range v {
		out[i] = toF64(x)
	}
	return out
}

func fromF64s[T Float](v []float64) []T {
	out := make([]T, len(v))
	for i, x := range v {
		out[i] = fromF64[T](x)
	}
	return out
}

func matrixF64[T Float](m [][]T) [][]float64 {
	if m == nil {
		return nil
	}
	r := make([][]float64, len(m))
	for i, row := range m {
		r[i] = toF64s(row)
	}
	return r
}

// checkRanges returns *InvalidInputError for a nominal value outside its range
// and the near_limit warning when only the two-standard-deviation interval is.
func checkRanges(values, u []float64, limits []Limit) (*Warning, error) {
	var w *Warning
	for i, lim := range limits {
		v := values[i]
		if v < lim.Lo || v > lim.Hi {
			return nil, &InvalidInputError{Name: lim.Name, Reason: "out of range"}
		}
		if w == nil && u[i] > 0 && (v-2*u[i] < lim.Lo || v+2*u[i] > lim.Hi) {
			w = &Warning{Kind: WarningNearLimit, Input: lim.Name}
		}
	}
	return w, nil
}

// Propagate builds the result of a propagate call. value is the plain result,
// gradient holds the partial derivatives, correlation is nil for independent
// inputs, extra is a warning found by the caller or nil. in, limits and
// gradient have the same length.
func Propagate[T Float](value T, in []Measured[T], correlation [][]T, limits []Limit, gradient []float64, extra *Warning) (Propagated[T], error) {
	n := len(limits)
	if len(in) != n || len(gradient) != n {
		return Propagated[T]{}, &InvalidInputError{Name: "inputs", Reason: "lengths differ"}
	}
	values, u := make([]float64, n), make([]float64, n)
	for i, m := range in {
		if err := m.Validate(limits[i].Name); err != nil {
			return Propagated[T]{}, err
		}
		values[i], u[i] = toF64(m.Value), toF64(m.StdDev)
	}
	r := matrixF64(correlation)
	if r != nil {
		if err := checkCorrelation(r, n); err != nil {
			return Propagated[T]{}, err
		}
	}
	w, err := checkRanges(values, u, limits)
	if err != nil {
		return Propagated[T]{}, err
	}
	for _, g := range gradient {
		if math.IsNaN(g) || math.IsInf(g, 0) {
			return Propagated[T]{}, &UnavailableError{Reason: "the derivative is not finite at this point"}
		}
	}
	sd, ok := combine(gradient, u, r)
	if !ok {
		return Propagated[T]{}, &UnavailableError{Reason: "the standard deviation is not finite at this point"}
	}
	if extra != nil {
		w = extra
	}
	return Propagated[T]{
		Output:   Uncertain[T]{Value: value, StdDev: fromF64[T](sd), Warning: w},
		Gradient: fromF64s[T](gradient),
	}, nil
}

// Side is one formula branch at a seam: the output value and the complete
// gradient of that branch for all inputs.
type Side struct {
	Value    float64
	Gradient []float64
}

// Seam is a place where the formula changes branch. Decision is the decision
// quantity (zero on the seam) and DecisionGradient its gradient for all inputs.
// Sides lists the branches that can apply near the seam.
type Seam struct {
	Name             string
	Reason           string
	Decision         float64
	DecisionGradient []float64
	Sides            []Side
}

func (s *Seam) near(u []float64, r [][]float64) bool {
	sd, ok := combine(s.DecisionGradient, u, r)
	return len(s.Sides) > 0 && (!ok || math.Abs(s.Decision) <= 2*sd)
}

// ApplySeams applies the corner and jump rule to p. in and correlation are as
// given to Propagate. Nearby seams are those whose decision quantity is within
// two standard deviations. Every combination of one side per nearby seam is
// compared by its complete gradient; the largest standard deviation U wins.
// With s the spread of the output values over the combinations: s <= 0.01 U
// gives U+s, the winning gradient scaled by (U+s)/U (not scaled when U is 0)
// and the near_limit warning naming the first nearby seam. A larger s gives
// NaN and an Err (*UnavailableError). With no nearby seam p is unchanged.
func ApplySeams[T Float](p Propagated[T], in []Measured[T], correlation [][]T, seams []Seam) Propagated[T] {
	u := make([]float64, len(in))
	for i, m := range in {
		u[i] = toF64(m.StdDev)
	}
	r := matrixF64(correlation)
	var nearby []Seam
	for _, s := range seams {
		if s.near(u, r) {
			nearby = append(nearby, s)
		}
	}
	if len(nearby) == 0 {
		return p
	}
	best, bu, step := winner(nearby, u, r)
	if best == nil || step > 0.01*bu {
		nan := fromF64[T](math.NaN())
		p.Output = Uncertain[T]{Value: nan, StdDev: nan, Err: &UnavailableError{Reason: nearby[0].Reason}}
		return p
	}
	total := bu + step
	for i, x := range best {
		if bu > 0 {
			best[i] = x * total / bu
		}
	}
	p.Gradient = fromF64s[T](best)
	p.Output.StdDev = fromF64[T](total)
	if p.Output.Warning == nil {
		p.Output.Warning = &Warning{Kind: WarningNearLimit, Input: nearby[0].Name}
	}
	return p
}

// winner compares the complete gradient of every combination of one side per
// nearby seam. A combination takes the first seam's side and adds, for every
// other seam, the difference between its chosen side and its first side. It
// returns the winning gradient, its standard deviation and the spread of the
// combination values.
func winner(nearby []Seam, u []float64, r [][]float64) (grad []float64, bu, step float64) {
	idx := make([]int, len(nearby))
	lo, hi := math.Inf(1), math.Inf(-1)
	for {
		g := append([]float64(nil), nearby[0].Sides[idx[0]].Gradient...)
		v := nearby[0].Sides[idx[0]].Value
		for k := 1; k < len(nearby); k++ {
			s, s0 := nearby[k].Sides[idx[k]], nearby[k].Sides[0]
			v += s.Value - s0.Value
			for i := range g {
				g[i] += s.Gradient[i] - s0.Gradient[i]
			}
		}
		lo, hi = math.Min(lo, v), math.Max(hi, v)
		if sd, ok := combine(g, u, r); ok && (grad == nil || sd > bu) {
			grad, bu = g, sd
		}
		if !advance(idx, nearby) {
			return grad, bu, hi - lo
		}
	}
}

func advance(idx []int, seams []Seam) bool {
	for k := len(idx) - 1; k >= 0; k-- {
		idx[k]++
		if idx[k] < len(seams[k].Sides) {
			return true
		}
		idx[k] = 0
	}
	return false
}

// CheckOutputs returns the first Err when every output has an Err (this
// includes a sole output); otherwise nil, and unaffected outputs stay usable.
func CheckOutputs[T Float](out ...Uncertain[T]) error {
	var first error
	bad := 0
	for _, o := range out {
		if o.Err != nil {
			if first == nil {
				first = o.Err
			}
			bad++
		}
	}
	if bad > 0 && bad == len(out) {
		return first
	}
	return nil
}
