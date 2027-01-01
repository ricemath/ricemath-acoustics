package acoustics

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func nearRel(t *testing.T, row string, got, want, rel float64) {
	t.Helper()
	if math.Abs(got-want) > rel*math.Max(1, math.Abs(want)) {
		t.Errorf("%s: got %v, want %v", row, got, want)
	}
}

func recordingBandRow(t *testing.T, name string, a []float64) float64 {
	t.Helper()
	order := uint32(a[2])
	sos, st, out := make([][6]float64, order), make([][2]float64, order), make([]float64, 1)
	setup := Setup[float64]{SampleRate: a[3], Calibration: a[4], Reference: a[5]}
	if name == "band_bank_accumulate" {
		must(BandBankDesign(uint32(a[0]), int32(a[1]), order, a[3], sos))
		if err := BandBankAccumulate(order, sos, st, a[6:], a[4], out); err != nil {
			t.Fatal(err)
		}
	} else if err := RecordingBandLevels(uint32(a[0]), int32(a[1]), order, a[6:], setup, sos, st, out); err != nil {
		t.Fatal(err)
	}
	return out[0]
}

func recordingRow(t *testing.T, name string, a []float64) float64 {
	t.Helper()
	switch name {
	case "band_bank_design":
		sos := make([][6]float64, uint32(a[2]))
		must(BandBankDesign(uint32(a[0]), int32(a[1]), uint32(a[2]), a[3], sos))
		return sos[int(a[4])][int(a[5])]
	case "band_bank_accumulate", "recording_band_levels":
		return recordingBandRow(t, name, a)
	case "band_bank_levels":
		out := make([]float64, 1)
		if err := BandBankLevels([]float64{a[0]}, int(a[1]), a[2], out); err != nil {
			t.Fatal(err)
		}
		return out[0]
	case "weighted_energy_accumulate":
		e := 0.0
		if err := WeightedEnergyAccumulate(nil, nil, a[1:], a[0], &e); err != nil {
			t.Fatal(err)
		}
		return e
	case "recording_total_level":
		setup := Setup[float64]{SampleRate: a[0], Calibration: a[1], Reference: a[2]}
		return must(RecordingTotalLevel(WeightingZ, a[3:], setup, make([][6]float64, 3), make([][2]float64, 3)))
	case "recording_level_series":
		s, out := a[4:], make([]float64, len(a)-4)
		setup := Setup[float64]{SampleRate: a[0], Calibration: a[1], Reference: a[3]}
		if err := RecordingLevelSeries(WeightingZ, s, setup, a[2], make([][6]float64, 3), make([][2]float64, 3), out); err != nil {
			t.Fatal(err)
		}
		return out[len(s)-1]
	case "calibration_factor":
		return must(CalibrationFactor(a[1:], a[0]))
	case "calibration_level_u":
		return must(CalibrationLevelU(a[0], a[1]))
	case "highest_band_index":
		return float64(must(HighestBandIndex(uint32(a[0]), a[1])))
	}
	t.Fatalf("unknown function %s", name)
	return 0
}

func TestRecordingReplaysTheReferenceFile(t *testing.T) {
	table := repoTable(t, "tests/data/recording.tsv")
	if len(table.Rows) < 100 {
		t.Fatalf("only %d rows", len(table.Rows))
	}
	for _, row := range table.Rows {
		a := args[float64](row[1])
		rel := 1e-9
		if row[0] == "band_bank_design" {
			rel = 1e-12
		}
		nearRel(t, row[0]+" "+row[1][:min(30, len(row[1]))], recordingRow(t, row[0], a), num(row[2]), rel)
	}
}

func tone(f, amp float64, n int) []float64 {
	x := make([]float64, n)
	for i := range x {
		x[i] = amp * math.Sin(2*math.Pi*f*float64(i)/48000)
	}
	return x
}

func TestRecordingToneAndSplitsAndErrors(t *testing.T) {
	x := tone(1000, 1, 48000)
	setup := Setup[float64]{SampleRate: 48000, Calibration: 1, Reference: 1}
	out := make([]float64, 3)
	if err := RecordingBandLevels(1, -1, 4, x, setup, make([][6]float64, 12), make([][2]float64, 12), out); err != nil {
		t.Fatal(err)
	}
	if math.Abs(out[1]-10*math.Log10(0.5)) > 0.02 || out[1]-out[0] < 20 {
		t.Errorf("levels %v", out)
	}
	for _, w := range []Weighting{WeightingA, WeightingC, WeightingZ} {
		l := must(RecordingTotalLevel(w, x, setup, make([][6]float64, 3), make([][2]float64, 3)))
		if math.Abs(l-10*math.Log10(0.5)) > 0.05 {
			t.Errorf("%v: %v", w, l)
		}
	}
	// Two parts of a recording give the same bits as one.
	sos, whole := make([][6]float64, 8), make([]float64, 2)
	must(BandBankDesign(1, 0, 4, 48000, sos))
	st1, st2, e2 := make([][2]float64, 8), make([][2]float64, 8), make([]float64, 2)
	if err := BandBankAccumulate(4, sos, st1, x, 1, whole); err != nil {
		t.Fatal(err)
	}
	if err := BandBankAccumulate(4, sos, st2, x[:77], 1, e2); err != nil {
		t.Fatal(err)
	}
	if err := BandBankAccumulate(4, sos, st2, x[77:], 1, e2); err != nil {
		t.Fatal(err)
	}
	if math.Float64bits(whole[0]) != math.Float64bits(e2[0]) || math.Float64bits(whole[1]) != math.Float64bits(e2[1]) {
		t.Errorf("split differs: %v %v", whole, e2)
	}
	// One invalid input for each of the main errors.
	err := RecordingBandLevels(1, 0, 5, x, setup, make([][6]float64, 4), make([][2]float64, 4), out[:1])
	var bad *InvalidInputError
	if !errors.As(err, &bad) || bad.Name != "order" || !errors.Is(err, ErrInvalidInput) {
		t.Errorf("order: %v", err)
	}
	if _, err := CalibrationFactor(make([]float64, 3), 1); !errors.Is(err, ErrNoValue) {
		t.Errorf("zero samples: %v", err)
	}
	if err := RecordingLevelSeries(WeightingA, x, setup, 0, make([][6]float64, 3), make([][2]float64, 3), make([]float64, len(x))); err == nil || !strings.Contains(err.Error(), "time_constant") {
		t.Errorf("time constant: %v", err)
	}
	if _, err := HighestBandIndex(0, 48000.0); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("fraction: %v", err)
	}
}

func TestDocsGoHoldsTheRecordingExample(t *testing.T) {
	source, doc := string(repoFile(t, "go/recording_example_test.go")), string(repoFile(t, "docs/go.md"))
	_, rest, _ := strings.Cut(source, "// docs-recording:start\n")
	code, _, _ := strings.Cut(rest, "\n\n// docs-recording:end")
	if !strings.Contains(doc, "```go\n"+code+"\n```") {
		t.Errorf("docs/go.md does not hold the example:\n%s", code)
	}
}
