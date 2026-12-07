//go:build cgo

package acousticscgo

import (
	"errors"
	"math"
	"reflect"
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

// step moves every argument of a by one representable value of T towards dir.
func step[T acoustics.Float](a []T, dir float64) []T {
	b := make([]T, len(a))
	for i, x := range a {
		if _, isF32 := any(x).(float32); isF32 {
			b[i] = T(math.Nextafter32(float32(x), float32(dir)))
		} else {
			b[i] = T(math.Nextafter(float64(x), dir))
		}
	}
	return b
}

// neighbours returns the point itself and its neighbours one and two values away in T.
func neighbours[T acoustics.Float](a []T) [][]T {
	up, down := step(a, math.Inf(1)), step(a, math.Inf(-1))
	return [][]T{a, up, down, step(up, math.Inf(1)), step(down, math.Inf(-1))}
}

// badInput makes the bad input number n from a fresh point: a NaN in a real argument, or an
// empty impulse response for schroeder_decay, whose only real argument is the output index.
func badInput[T acoustics.Float](fn any, name string, base []T, n int) []T {
	a := append([]T{}, base...)
	if name == "schroeder_decay" {
		a[3] = 0
		return a
	}
	var floats []int
	for i := range a {
		if signalFunction(name) && i < 4 {
			continue
		}
		switch name {
		case "exact_centre_frequency", "band_edges", "band_index":
			if k := reflect.TypeOf(fn).In(i).Kind(); k != reflect.Float32 && k != reflect.Float64 {
				continue
			}
		}
		floats = append(floats, i)
	}
	if len(floats) == 0 {
		// Integer arguments only: fraction 0 and extreme band indices.
		bad := [][2]int{{0, 0}, {1, 1 << 20}, {1, -(1 << 20)}, {1, 1 << 30}, {1, -(1 << 30)}}[n%5]
		a[bad[0]] = T(bad[1])
		return a
	}
	a[floats[n%len(floats)]] = T(math.NaN())
	return a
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
		points, bad, findings := 0, 0, 0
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
				if freshCompare(t, typ, c.name, a, y, g, e, ge, number(field("k")), number(field("scale"))) {
					findings++
				}
			}
			if bad >= 5 {
				continue
			}
			a := badInput(rust, c.name, base, bad)
			_, e := fixtureCall(rust, c.name, v, append([]T{}, a...))
			_, ge := fixtureCall(pure, c.name, v, append([]T{}, a...))
			bad++
			if e == nil || errorKey(e) != errorKey(ge) {
				t.Errorf("%s %s bad %v: Rust %v Go %v", typ, c.name, a, errorKey(e), errorKey(ge))
			}
		}
		if findings > 16 {
			t.Errorf("%s %s: %d pinned band-edge findings, want at most 16", typ, c.name, findings)
		}
		if points < 20 || bad < 5 {
			t.Errorf("%s %s: %d fresh points and %d bad inputs, want at least 20 and 5", typ, c.name, points, bad)
		}
	}
}

// freshCompare checks the Rust result y (error e) against the Go result g (error ge) at the
// point a: the same error, or values within twice the route O bound of the table,
// k * eps * scale. The scale is the generator's scale column, because |y| is near 0 at the
// switch points of the table. It returns true for a pinned finding.
func freshCompare[T acoustics.Float](t *testing.T, typ, name string, a []T, y, g T, e, ge error, k, scale float64) bool {
	t.Helper()
	if errorKey(e) != errorKey(ge) {
		t.Errorf("%s %s %v: Rust %v Go %v", typ, name, a, e, ge)
		return false
	}
	if e != nil {
		return false
	}
	diff := math.Abs(float64(y) - float64(g))
	if name == "band_index" && diff == 1 {
		// Pinned finding (docs/sverif/report.md, F4 fix round 2): at 1 ulp from a rounded
		// band edge the index can be the neighbour.
		return true
	}
	if diff > 2*k*math.Max(math.Abs(float64(y)), scale)*eps[T]() {
		t.Errorf("%s %s %v: Rust %g Go %g", typ, name, a, y, g)
	}
	return false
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
