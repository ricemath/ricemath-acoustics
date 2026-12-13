package acoustics

import (
	"errors"
	"fmt"
	"math"
	"slices"
	"strconv"
	"strings"
	"testing"

	"ricemath.com/acoustics/internal/fixture"
)

func readTable[T Float](t *testing.T, name string) *fixture.Table {
	t.Helper()
	if name == "humid_air" {
		return repoTable(t, "tests/data/"+name+pick(is32[T](), "_f32", "")+".tsv")
	}
	return must(fixture.Read("testdata/fixtures/" + name + pick(is32[T](), "_f32", "") + ".tsv"))
}

// readSet reads a table of levels: values from testdata, others from tests/data.
func readSet[T Float](t *testing.T, name string) *fixture.Table {
	t.Helper()
	if name == "values" {
		return readTable[T](t, name)
	}
	return repoTable(t, "tests/data/"+name+pick(is32[T](), "_f32", "")+".tsv")
}

func must[V any](v V, err error) V {
	if err != nil {
		panic(err)
	}
	return v
}
func num(s string) float64         { return must(strconv.ParseFloat(s, 64)) }
func opt(s string) (float64, bool) { return num(pick(s == "-", "0", s)), s != "-" }

// args rounds each parsed fixture argument to the tested precision.
func args[T Float](s string) []T {
	fields := must(fixture.Floats(s, ";"))
	a := make([]T, len(fields))
	for i, v := range fields {
		a[i] = T(v)
	}
	return a
}
func within(err, bound float64) bool { return err <= bound }
func eps[T Float]() float64          { return float64(epsilon[T]()) }

// Integer fixture arguments must round-trip exactly in the destination range.
func integer[T Float, I int32 | uint32](v T) I {
	n := I(v)
	if float64(n) != float64(v) || ^I(0) > 0 && v == 0 && math.Signbit(float64(v)) {
		panic("not an integer in range")
	}
	return n
}
func uintArg[T Float](v T) uint32 { return integer[T, uint32](v) }
func intArg[T Float](v T) int32   { return integer[T, int32](v) }
func signal[T Float](p []T) []T {
	out := make([]T, uintArg(p[3]))
	for i := range out {
		out[i] = T(math.Sqrt(math.Pow(10, -6*float64(i)/float64(p[0])) + float64(float64(p[2])*math.Pow(10, -6*float64(i)/float64(p[1])))))
	}
	return out
}
func halves[T Float](a []T) (first, second []T) { return a[:len(a)/2], a[len(a)/2:] }

func variantIndex(v string, names ...string) int {
	i := slices.Index(names, v)
	if i < 0 {
		panic("unknown variant: " + v)
	}
	return i
}

// centreVariant is the fixture variant name; the fixtures spell it as in the Band field.
const centreVariant = "cent" + "re"

func bandField[T Float](v string, b Band[T]) T {
	return [...]T{b.Lower, b.Centre, b.Upper}[variantIndex(v, "lower", centreVariant, "upper")]
}
func weighting(v string) Weighting   { return Weighting(variantIndex(v, "A", "C", "Z")) }
func decayRange(v string) DecayRange { return DecayRange(variantIndex(v, "EarlyDecay", "T20", "T30")) }

func near[T Float](a, b T, k float64) bool {
	return within(math.Abs(float64(a)-float64(b)), k*eps[T]()*math.Abs(float64(b)))
}

func unary[T Float](f func(T) (T, error)) func(string, []T) (T, error) {
	return func(_ string, a []T) (T, error) { return f(a[0]) }
}

func binary[T Float](f func(T, T) (T, error)) func(string, []T) (T, error) {
	return func(_ string, a []T) (T, error) { return f(a[0], a[1]) }
}

func ternary[T Float](f func(T, T, T) (T, error)) func(string, []T) (T, error) {
	return func(_ string, a []T) (T, error) { return f(a[0], a[1], a[2]) }
}

type report struct {
	Rows, ErrorRows, XRows int
	Worst                  float64
}

// replay checks O: |y-o| <= k eps scale; X: |y-x| <= k eps scale + |x-o|; zero scale is exact; errors match kind/name; failures include missing functions. Humid defaults match Rust's invalid fraction.
func replay[T Float](t interface{ Errorf(string, ...any) }, table *fixture.Table, name string, f func(string, []T) (T, error)) report {
	r, failures := report{}, &captureReplay{}
	defaults := map[string]string{"molar_mass_humid_air": "-0.01", "heat_capacity_ratio_humid_air": "-0.01", "speed_of_sound_humid_air": "200;-0.01", "humid_air_density": "200;50000;-0.01"}
	for _, row := range table.Rows {
		field := func(key string) string { return row[table.Col(key)] }
		if field("function") != name {
			continue
		}
		r.Rows++
		list := field("args")
		if fallback, ok := defaults[name]; list == "-" && ok {
			list = fallback
		}
		a := args[T](list)
		y, err := f(field("variant"), a)
		at := fmt.Sprintf("%s variant=%s args=%s", name, field("variant"), field("args"))
		if want := field("error"); want != "-" || err != nil {
			r.ErrorRows += pick(want != "-", 1, 0)
			require(failures, matchesError(err, want), "%s: expected %s, got %v", at, want, err)
			continue
		}
		o, unit := num(field("o")), eps[T]()*num(field("scale"))
		bound, delta := num(field("k"))*unit, math.Abs(float64(y)-o)
		if unit > 0 && delta/unit > r.Worst {
			r.Worst = delta / unit
		}
		require(failures, within(delta, bound), "%s: route O error %g bound %g", at, delta, bound)
		if x, ok := opt(field("x")); ok {
			r.XRows++
			require(failures, within(math.Abs(float64(y)-x), bound+math.Abs(x-o)), "%s: route X", at)
		}
	}
	require(failures, r.Rows > 0, "no rows of %s", name)
	require(t, len(failures.messages) == 0, "failed rows: %s", strings.Join(failures.messages, "\n"))
	return r
}

func matchesError(err error, want string) bool {
	var invalid *InvalidInputError
	kind, name, _ := strings.Cut(want, ":")
	return kind == "InvalidInput" && errors.As(err, &invalid) && invalid.Name == name || kind == "NoValue" && errors.Is(err, ErrNoValue)
}

// Scalar adapters preserve the fixture argument order.
func quaternary[T Float](f func(T, T, T, T) (T, error)) func(string, []T) (T, error) {
	return func(_ string, a []T) (T, error) { return f(a[0], a[1], a[2], a[3]) }
}

func quinary[T Float](f func(T, T, T, T, T) (T, error)) func(string, []T) (T, error) {
	return func(_ string, a []T) (T, error) { return f(a[0], a[1], a[2], a[3], a[4]) }
}

// Slice adapters keep the leading slice spread out and take scalars from its tail.
func sliceOnly[T Float](f func([]T) (T, error)) func(string, []T) (T, error) {
	return func(_ string, a []T) (T, error) { return f(a) }
}

func sliceUnary[T Float](f func([]T, T) (T, error)) func(string, []T) (T, error) {
	return func(_ string, a []T) (T, error) { n := len(a) - 1; return f(a[:n], a[n]) }
}

func sliceBinary[T Float](f func([]T, T, T) (T, error)) func(string, []T) (T, error) {
	return func(_ string, a []T) (T, error) { n := len(a) - 2; return f(a[:n], a[n], a[n+1]) }
}

func pairedSlices[T Float](f func([]T, []T) (T, error)) func(string, []T) (T, error) {
	return func(_ string, a []T) (T, error) { x, y := halves(a); return f(x, y) }
}

// Band adapters validate integer arguments before selecting the requested field.
func indexed[T Float](f func(uint32, int32) (T, error)) func(string, []T) (T, error) {
	return func(_ string, a []T) (T, error) { return f(uintArg(a[0]), intArg(a[1])) }
}

func bandEdges[T Float](f func(uint32, int32) (Band[T], error)) func(string, []T) (T, error) {
	return func(v string, a []T) (T, error) {
		b, err := f(uintArg(a[0]), intArg(a[1]))
		if err != nil {
			return 0, err
		}
		return bandField(v, b), nil
	}
}

func bandIndex[T Float](f func(uint32, T) (int32, error)) func(string, []T) (T, error) {
	return func(_ string, a []T) (T, error) { i, err := f(uintArg(a[0]), a[1]); return fromI32[T](i), err }
}

func weighted[T Float](f func(Weighting, T) (T, error)) func(string, []T) (T, error) {
	return func(v string, a []T) (T, error) { return f(weighting(v), a[0]) }
}

// Signal adapters construct h in f64 before rounding each sample to T.
func signalUnary[T Float](f func([]T, T) (T, error)) func(string, []T) (T, error) {
	return func(_ string, a []T) (T, error) { return f(signal(a[:4]), a[4]) }
}

func signalBinary[T Float](f func([]T, T, T) (T, error)) func(string, []T) (T, error) {
	return func(_ string, a []T) (T, error) { return f(signal(a[:4]), a[4], a[5]) }
}

func signalTernary[T Float](f func([]T, T, T, T) (T, error)) func(string, []T) (T, error) {
	return func(_ string, a []T) (T, error) { return f(signal(a[:4]), a[4], a[5], a[6]) }
}

func signalRange[T Float](f func([]T, T, DecayRange) (T, error)) func(string, []T) (T, error) {
	return func(v string, a []T) (T, error) { return f(signal(a[:4]), a[4], decayRange(v)) }
}

func signalOut[T Float](f func([]T, []T) error) func(string, []T) (T, error) {
	return func(_ string, a []T) (T, error) {
		h := signal(a[:4])
		out := make([]T, len(h))
		if err := f(h, out); err != nil {
			return 0, err
		}
		return out[uintArg(a[4])], nil
	}
}
