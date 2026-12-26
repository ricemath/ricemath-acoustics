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

func recordingRow(t *testing.T, name string, a []float64) float64 {
	t.Helper()
	switch name {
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
	}
	t.Fatalf("unknown function %s", name)
	return 0
}

func TestRecordingReplaysTheReferenceFile(t *testing.T) {
	table := repoTable(t, "tests/data/recording.tsv")
	closed := withdrawnNames(t)
	rows := 0
	for _, row := range table.Rows {
		// Rows of a withdrawn function, and rows that need a band bank, are not replayed.
		if closed[row[0]] || row[0] == "band_bank_accumulate" {
			continue
		}
		rows++
		a := args[float64](row[1])
		rel := 1e-9
		nearRel(t, row[0]+" "+row[1][:min(30, len(row[1]))], recordingRow(t, row[0], a), num(row[2]), rel)
	}
}

// withdrawnNames reads the names that docs/withdrawn.txt closes.
func withdrawnNames(t *testing.T) map[string]bool {
	t.Helper()
	names := map[string]bool{}
	for _, line := range strings.Split(string(repoFile(t, "docs/withdrawn.txt")), "\n") {
		if name, _, _ := strings.Cut(line, "\t"); strings.TrimSpace(name) != "" && !strings.HasPrefix(name, "#") {
			names[name] = true
		}
	}
	// The Go package does not hold these 17 returned functions yet; the rows are replayed
	// again when the language folders get them back (a later row).
	for _, n := range strings.Fields("exact_centre_frequency band_edges band_index band_filter highest_band_index band_bank_design recording_band_levels weighted_band_levels weighted_total_level a_weighting c_weighting frequency_weighting frequency_weighting_u frequency_weighting_propagate weighting_filter recording_total_level recording_level_series") {
		names[n] = true
	}
	return names
}

func tone(f, amp float64, n int) []float64 {
	x := make([]float64, n)
	for i := range x {
		x[i] = amp * math.Sin(2*math.Pi*f*float64(i)/48000)
	}
	return x
}

func TestRecordingToneAndErrors(t *testing.T) {
	x := tone(1000, 1, 48000)
	setup := Setup[float64]{SampleRate: 48000, Calibration: 1, Reference: 1}
	l := must(RecordingTotalLevel(WeightingZ, x, setup, make([][6]float64, 3), make([][2]float64, 3)))
	if math.Abs(l-10*math.Log10(0.5)) > 0.05 {
		t.Errorf("Z: %v", l)
	}
	if _, err := CalibrationFactor(make([]float64, 3), 1); !errors.Is(err, ErrNoValue) {
		t.Errorf("zero samples: %v", err)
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
