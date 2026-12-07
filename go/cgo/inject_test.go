//go:build cgo

package acousticscgo

import (
	"errors"
	"math"
	"strings"
	"testing"

	acoustics "github.com/ricemath/ricemath-acoustics-rust/go"
	"github.com/ricemath/ricemath-acoustics-rust/go/internal/fixture"
)

// put writes s into a C char array of a detail record.
func put[E ~int8 | ~uint8](dst []E, s string) {
	for i := range len(s) {
		dst[i] = E(s[i])
	}
}

// TestStatusInjectionSixKinds injects each of the six C status kinds, with and without a
// position flag, and checks the Go error that the cgo binding makes from it.
func TestStatusInjectionSixKinds(t *testing.T) {
	kinds := []struct {
		kind int32
		want string
	}{
		{0, "-"},
		{1, "InvalidInput:pressure"},
		{2, "NoValue"},
		{3, "null_pointer"},
		{4, "panic"},
		{5, "unknown_error"},
		{6, "unknown"},
	}
	for _, k := range kinds {
		for _, position := range []int32{0, 1, 3} {
			code := k.kind | position<<8
			var d detail
			put(d.field[:], "pressure")
			put(d.reason[:], "injected")
			err := statusError(status(code), &d)
			got := errorKey(err)
			switch k.kind {
			case 0, 1, 2:
				if got != k.want {
					t.Errorf("status %d: got %q want %q", code, got, k.want)
				}
			default:
				var invalid *acoustics.InvalidInputError
				var noValue *acoustics.NoValueError
				if err == nil || errors.As(err, &invalid) || errors.As(err, &noValue) {
					t.Errorf("status %d: got %v, want a %s error", code, err, k.want)
					continue
				}
				if !strings.Contains(err.Error(), "acousticscgo: "+k.want+" (status ") {
					t.Errorf("status %d: message %q does not name kind %s", code, err.Error(), k.want)
				}
			}
			if k.kind == 1 && err != nil {
				var invalid *acoustics.InvalidInputError
				if errors.As(err, &invalid) && invalid.Reason != "injected" {
					t.Errorf("status %d: reason %q", code, invalid.Reason)
				}
			}
			if k.kind == 2 && !errors.Is(err, acoustics.ErrNoValue) {
				t.Errorf("status %d: %v is not ErrNoValue", code, err)
			}
			if k.kind == 1 && !errors.Is(err, acoustics.ErrInvalidInput) {
				t.Errorf("status %d: %v is not ErrInvalidInput", code, err)
			}
		}
	}
}

// signalFunction reports whether the first four arguments of a fixture row build a signal.
func signalFunction(name string) bool {
	switch name {
	case "schroeder_decay", "decay_time", "decay_time_between", "clarity", "definition", "centre_time":
		return true
	}
	return false
}

// neighbours returns the point itself and its next representable neighbours in T.
func neighbours[T acoustics.Float](a []T) [][]T {
	out := [][]T{a}
	for _, dir := range []float64{math.Inf(1), math.Inf(-1)} {
		b := make([]T, len(a))
		for i, x := range a {
			if _, isF32 := any(x).(float32); isF32 {
				b[i] = T(math.Nextafter32(float32(x), float32(dir)))
			} else {
				b[i] = T(math.Nextafter(float64(x), dir))
			}
		}
		out = append(out, b)
	}
	return out
}

// freshReplay replays the fresh points table, its neighbours and five bad inputs per function
// through the cgo binding (the Rust crate) and the pure-Go binding.
func freshReplay[T acoustics.Float](t *testing.T, typ string, cases []pair) {
	t.Helper()
	table, err := fixture.Read("../../tests/sverif/generated/fresh_points.tsv")
	if err != nil {
		t.Skipf("SKIPPED: fresh points table: %v", err)
	}
	for _, c := range cases {
		rust, pure := c.rust64, c.pure64
		if typ == "float32" {
			rust, pure = c.rust32, c.pure32
		}
		points, bad := 0, 0
		for _, row := range table.Rows {
			field := func(k string) string { return row[table.Col(k)] }
			if field("type") != typ || field("function") != c.name {
				continue
			}
			v := field("variant")
			base := arguments[T](field("args"))
			for _, a := range neighbours(base) {
				if signalFunction(c.name) {
					a = append(append([]T{}, base[:4]...), a[4:]...)
				}
				y, e := fixtureCall(rust, c.name, v, append([]T{}, a...))
				g, ge := fixtureCall(pure, c.name, v, append([]T{}, a...))
				points++
				if errorKey(e) != errorKey(ge) {
					t.Errorf("%s %s %v: Rust %v Go %v", typ, c.name, a, e, ge)
					continue
				}
				if e == nil {
					bound := number(field("k")) * math.Abs(float64(y)) * float64(eps[T]())
					if math.Abs(float64(y)-float64(g)) > 2*bound {
						t.Errorf("%s %s %v: Rust %g Go %g", typ, c.name, a, y, g)
					}
				}
			}
			if bad >= 5 {
				continue
			}
			first := 0
			if signalFunction(c.name) {
				first = 4
			}
			position := first + bad%(len(base)-first)
			a := append([]T{}, base...)
			a[position] = T(math.NaN())
			_, e := fixtureCall(rust, c.name, v, append([]T{}, a...))
			_, ge := fixtureCall(pure, c.name, v, append([]T{}, a...))
			bad++
			if e == nil || errorKey(e) != errorKey(ge) {
				t.Errorf("%s %s bad %v: Rust %v Go %v", typ, c.name, a, errorKey(e), errorKey(ge))
			}
		}
		if points < 20 || bad < 5 {
			t.Errorf("%s %s: %d fresh points and %d bad inputs, want at least 20 and 5", typ, c.name, points, bad)
		}
	}
}

func eps[T acoustics.Float]() float64 {
	var x T
	if _, isF32 := any(x).(float32); isF32 {
		return math.Ldexp(1, -23)
	}
	return math.Ldexp(1, -52)
}

func TestFreshPointsReplay(t *testing.T) {
	freshReplay[float64](t, "float64", pairs())
	freshReplay[float32](t, "float32", pairs())
}
