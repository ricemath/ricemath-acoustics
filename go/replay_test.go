package acoustics

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-acoustics-rust/go/internal/fixture"
)

func readTable[T Float](t *testing.T, name string) *fixture.Table {
	t.Helper()
	suffix := ""
	if is32[T]() {
		suffix = "_f32"
	}
	dir := "fixtures"
	if name == "humid_air" {
		dir = "data"
	}
	table, err := fixture.Read("../tests/" + dir + "/" + name + suffix + ".tsv")
	if err != nil {
		t.Fatal(err)
	}
	return table
}

func num(s string) float64 {
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		panic(err)
	}
	return v
}

func opt(s string) (float64, bool) {
	if s == "-" {
		return 0, false
	}
	return num(s), true
}

func args[T Float](s string) []T {
	if s == "-" {
		return nil
	}
	fields := strings.Split(s, ";")
	a := make([]T, len(fields))
	for i, s := range fields {
		a[i] = T(num(s))
	}
	return a
}
func within(err, bound float64) bool { return err <= bound }
func eps[T Float]() float64          { return float64(epsilon[T]()) }
func uintArg[T Float](v T) uint32 {
	n, err := strconv.ParseUint(strconv.FormatFloat(float64(v), 'f', -1, 64), 10, 32)
	if err != nil {
		panic(err)
	}
	return uint32(n)
}

func intArg[T Float](v T) int32 {
	n, err := strconv.ParseInt(strconv.FormatFloat(float64(v), 'f', -1, 64), 10, 32)
	if err != nil {
		panic(err)
	}
	return int32(n)
}

func signal[T Float](p []T) []T {
	out := make([]T, uintArg(p[3]))
	for i := range out {
		x := float64(i)
		out[i] = T(math.Sqrt(math.Pow(10, -6*x/float64(p[0])) + float64(float64(p[2])*math.Pow(10, -6*x/float64(p[1])))))
	}
	return out
}
func halves[T Float](a []T) ([]T, []T) { return a[:len(a)/2], a[len(a)/2:] }
func bandField[T Float](v string, b Band[T]) T {
	switch v {
	case "lower":
		return b.Lower
	case "centre":
		return b.Centre
	case "upper":
		return b.Upper
	default:
		panic("not a band field: " + v)
	}
}

func weighting(v string) Weighting {
	switch v {
	case "A":
		return WeightingA
	case "C":
		return WeightingC
	case "Z":
		return WeightingZ
	default:
		panic("not a weighting: " + v)
	}
}

func decayRange(v string) DecayRange {
	switch v {
	case "EarlyDecay":
		return DecayRangeEarlyDecay
	case "T20":
		return DecayRangeT20
	case "T30":
		return DecayRangeT30
	default:
		panic("not a decay range: " + v)
	}
}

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
type reporter interface {
	Errorf(string, ...any)
	Logf(string, ...any)
}

func finish(t reporter, failures []string) {
	if len(failures) > 0 {
		t.Errorf("failed rows: %s", strings.Join(failures, "\n"))
	}
}

// replay checks O: |y-o| <= k eps scale and X: |y-x| <= k eps scale + |x-o|.
// Zero scale requires exact equality. Error rows match the kind and input name.
// All failures are collected. A missing function is a failure, never a vacuous pass.
func replay[T Float](t reporter, table *fixture.Table, name string, f func(string, []T) (T, error)) report {
	r := report{}
	failures := make([]string, 0)
	for _, row := range table.Rows {
		field := func(key string) string { return row[table.Col(key)] }
		if field("function") != name {
			continue
		}
		r.Rows++
		a := replayArgs[T](name, field("args"))
		y, err := f(field("variant"), a)
		at := fmt.Sprintf("%s variant=%s args=%s", name, field("variant"), field("args"))
		if field("error") != "-" {
			r.ErrorRows++
			if !matchesError(err, field("error")) {
				failures = append(failures, fmt.Sprintf("%s: expected %s, got %v", at, field("error"), err))
			}
			continue
		}
		if err != nil {
			failures = append(failures, fmt.Sprintf("%s: unexpected %v", at, err))
			continue
		}
		o := num(field("o"))
		unit := eps[T]() * num(field("scale"))
		bound := num(field("k")) * unit
		delta := math.Abs(float64(y) - o)
		if unit > 0 {
			r.Worst = math.Max(r.Worst, delta/unit)
		}
		if !within(delta, bound) {
			failures = append(failures, fmt.Sprintf("%s: route O error %g bound %g", at, delta, bound))
		}
		if x, ok := opt(field("x")); ok {
			r.XRows++
			if !within(math.Abs(float64(y)-x), bound+math.Abs(x-o)) {
				failures = append(failures, at+": route X")
			}
		}
	}
	if r.Rows == 0 {
		failures = append(failures, "no rows of "+name)
	}
	finish(t, failures)
	t.Logf("%s: %+v", name, r)
	return r
}

func matchesError(err error, want string) bool {
	var invalid *InvalidInputError
	if strings.HasPrefix(want, "InvalidInput:") {
		return errors.As(err, &invalid) && invalid.Name == strings.TrimPrefix(want, "InvalidInput:")
	}
	return want == "NoValue" && errors.Is(err, ErrNoValue)
}

// Humid error rows omit arguments; use the same invalid fraction as the Rust replay.
func replayArgs[T Float](name, s string) []T {
	a := args[T](s)
	if s == "-" {
		switch name {
		case "molar_mass_humid_air", "heat_capacity_ratio_humid_air":
			return []T{fromF64[T](-0.01)}
		case "speed_of_sound_humid_air":
			return []T{200, fromF64[T](-0.01)}
		case "humid_air_density":
			return []T{200, 50000, fromF64[T](-0.01)}
		}
	}
	return a
}
