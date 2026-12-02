package acoustics

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-acoustics-rust/go/internal/fixture"
)

func TestVersion(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	for _, line := range strings.Split(string(data), "\n") {
		if strings.HasPrefix(line, "version = ") {
			if got := strings.Trim(strings.TrimPrefix(line, "version = "), "\""); got != Version {
				t.Fatalf("Cargo version %q differs from Go %q", got, Version)
			}
			return
		}
	}
	t.Fatal("Cargo version not found")
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "ratio", Reason: "must be finite"}
	noValue := &NoValueError{Reason: "no finite result"}
	for _, tc := range []struct {
		err, sentinel, other error
		text                 string
	}{
		{invalid, ErrInvalidInput, ErrNoValue, "invalid input ratio: must be finite"},
		{noValue, ErrNoValue, ErrInvalidInput, "no value: no finite result"},
	} {
		wrapped := fmt.Errorf("context: %w", tc.err)
		if !errors.Is(wrapped, tc.sentinel) || errors.Is(wrapped, tc.other) || errors.Is(wrapped, nil) {
			t.Fatalf("sentinel mismatch for %v", wrapped)
		}
		if tc.err.Error() != tc.text {
			t.Fatalf("error text: %q", tc.err.Error())
		}
	}
	var gotInvalid *InvalidInputError
	if !errors.As(fmt.Errorf("context: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("InvalidInputError fields lost")
	}
	var gotNoValue *NoValueError
	if !errors.As(fmt.Errorf("context: %w", noValue), &gotNoValue) || *gotNoValue != *noValue {
		t.Fatal("NoValueError fields lost")
	}
}

func TestFixtureTables(t *testing.T) {
	columns := strings.Split("function\tvariant\targs\terror\to\to_dec\tscale\tk\tx", "\t")
	for _, tc := range []struct {
		file string
		rows int
	}{{"values.tsv", 1072}, {"values_f32.tsv", 1063}} {
		table, err := fixture.Read("../tests/fixtures/" + tc.file)
		if err != nil {
			t.Fatal(err)
		}
		if len(table.Rows) != tc.rows || !reflect.DeepEqual(table.Columns, columns) {
			t.Fatalf("%s: rows=%d columns=%v", tc.file, len(table.Rows), table.Columns)
		}
		for index, name := range columns {
			if table.Col(name) != index {
				t.Fatalf("column %s", name)
			}
		}
		if table.Col("absent") != -1 {
			t.Fatal("absent column found")
		}
	}
}

func TestFixtureMalformed(t *testing.T) {
	for _, contents := range []string{"a\tb\nonly-one\n", "a\tb\n1\t2\t3\n", "", "# comment\n"} {
		path := filepath.Join(t.TempDir(), "bad.tsv")
		if err := os.WriteFile(path, []byte(contents), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("accepted %q", contents)
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "missing.tsv")); err == nil {
		t.Fatal("missing file accepted")
	}
}

func TestFixtureParsing(t *testing.T) {
	for _, tc := range []struct {
		field string
		bits  uint64
	}{
		{"-0", math.Float64bits(math.Copysign(0, -1))},
		{"1.25", math.Float64bits(1.25)},
		{"inf", math.Float64bits(math.Inf(1))},
		{"-inf", math.Float64bits(math.Inf(-1))},
	} {
		got, ok, err := fixture.Float(tc.field)
		if err != nil || !ok || math.Float64bits(got) != tc.bits {
			t.Fatalf("parse %q: %v %v %v", tc.field, got, ok, err)
		}
	}
	if got, ok, err := fixture.Float("nan"); err != nil || !ok || !math.IsNaN(got) {
		t.Fatal("nan parse")
	}
	if _, ok, err := fixture.Float("-"); err != nil || ok {
		t.Fatal("missing parse")
	}
	if _, _, err := fixture.Float("bad"); err == nil {
		t.Fatal("bad float accepted")
	}
	got, err := fixture.Floats("1;2;3", ";")
	if err != nil || !reflect.DeepEqual(got, []float64{1, 2, 3}) {
		t.Fatalf("list: %v %v", got, err)
	}
	if got, err := fixture.Floats("-", ";"); err != nil || len(got) != 0 {
		t.Fatal("missing list")
	}
	for _, field := range []string{"1;bad", "1;-", ""} {
		if _, err := fixture.Floats(field, ";"); err == nil {
			t.Fatalf("bad list accepted: %q", field)
		}
	}
}
