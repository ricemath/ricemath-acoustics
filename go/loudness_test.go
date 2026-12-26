package acoustics

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func loudnessList(field string) []float64 {
	parts := strings.Split(field, ":")
	v := make([]float64, 0, len(parts))
	for _, s := range parts {
		v = append(v, num(s))
	}
	return v
}

func loudnessLayout(code float64) Layout { return Layout(int(code)) }

func loudnessChans(fs float64, n int, f float64, amps, gains []float64) [][]float64 {
	seg := must(SegmentLength(fs))
	x := make([][]float64, n)
	for c := range x {
		x[c] = make([]float64, seg*len(gains))
		for i := range x[c] {
			x[c][i] = amps[c] * gains[i/seg] * math.Sin(2*math.Pi*(f+137*float64(c))*float64(i)/fs)
		}
	}
	return x
}

func loudnessSegments(x [][]float64, layout Layout, fs float64) []float64 {
	w := make([]float64, 6)
	n := must(ChannelWeights(layout, w))
	out := make([]float64, len(x[0])/must(SegmentLength(fs)))
	k := must(SegmentPowers(x, w[:n], fs, make([][2][2]float64, 6), out))
	return out[:k]
}

func loudnessSeriesRow(name string, a []string, nums func(int) []float64, out []float64) float64 {
	switch name {
	case "windowed_loudness":
		must(WindowedLoudness(nums(2), int(num(a[0])), out))
		return out[int(num(a[1]))]
	case "momentary_loudness_series":
		must(MomentaryLoudnessSeries(nums(1), out))
	default:
		must(ShortTermLoudnessSeries(nums(1), out))
	}
	return out[int(num(a[0]))]
}

func loudnessRow(t *testing.T, name, field string) float64 {
	t.Helper()
	a := strings.Split(field, ";")
	chain := func() (float64, Layout, []float64) {
		fs, layout := num(a[0]), loudnessLayout(num(a[1]))
		x := loudnessChans(fs, layout.Channels(), num(a[2]), loudnessList(a[3]), loudnessList(a[4]))
		return fs, layout, loudnessSegments(x, layout, fs)
	}
	nums := func(from int) []float64 {
		v := make([]float64, 0, len(a[from:]))
		for _, s := range a[from:] {
			v = append(v, num(s))
		}
		return v
	}
	out := make([]float64, 64)
	var got float64
	switch name {
	case "channel_weights":
		w := make([]float64, 6)
		must(ChannelWeights(loudnessLayout(num(a[0])), w))
		got = w[int(num(a[1]))]
	case "segment_length":
		got = float64(must(SegmentLength(num(a[0]))))
	case "k_weighting_design":
		got = must(KWeightingDesign(num(a[0])))[int(num(a[1]))][int(num(a[2]))]
	case "segment_powers":
		_, _, s := chain()
		got = s[int(num(a[5]))]
	case "programme_loudness":
		fs, layout, _ := chain()
		x := loudnessChans(fs, layout.Channels(), num(a[2]), loudnessList(a[3]), loudnessList(a[4]))
		got = must(ProgrammeLoudness(x, layout, fs, out))
	case "loudness_from_power":
		got = must(LoudnessFromPower(num(a[0])))
	case "loudness_from_power_u":
		got = must(LoudnessFromPowerU(num(a[0]), num(a[1])))
	case "windowed_loudness", "momentary_loudness_series", "short_term_loudness_series":
		got = loudnessSeriesRow(name, a, nums, out)
	case "integrated_loudness":
		got = must(IntegratedLoudness(nums(0)))
	default:
		t.Fatalf("unknown function %s", name)
	}
	return got
}

func TestLoudnessReplaysTheReferenceFile(t *testing.T) {
	table := repoTable(t, "tests/data/loudness.tsv")
	if len(table.Rows) < 90 {
		t.Fatalf("only %d rows", len(table.Rows))
	}
	for _, row := range table.Rows {
		got := loudnessRow(t, row[0], row[1])
		nearRel(t, row[0]+" "+row[1][:min(30, len(row[1]))], got, num(row[2]), 1e-9)
	}
}

func TestLoudnessMeterMatchesTheOneCallFormAndErrors(t *testing.T) {
	const fs = 48000.0
	n := int(fs * 8)
	x := make([]float64, n)
	for i := range x {
		x[i] = 0.1 * math.Sin(2*math.Pi*997*float64(i)/fs) * (1 + 0.5*math.Sin(2*math.Pi*0.3*float64(i)/fs))
	}
	whole := must(ProgrammeLoudness([][]float64{x}, LayoutMono, fs, make([]float64, 80)))
	m := must(NewLoudnessMeter[float64](LayoutMono, fs))
	for _, cut := range [][2]int{{0, 12345}, {12345, n}} {
		if err := m.Process([][]float64{x[cut[0]:cut[1]]}); err != nil {
			t.Fatal(err)
		}
	}
	if got := must(m.Integrated()); math.Abs(got-whole) > 0.02 {
		t.Errorf("meter %v, call %v", got, whole)
	}
	if _, err := m.Momentary(); err != nil {
		t.Error(err)
	}
	if _, err := m.ShortTerm(); err != nil {
		t.Error(err)
	}
	// Invalid inputs.
	if _, err := ProgrammeLoudness([][]float64{x}, LayoutStereo, fs, make([]float64, 80)); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("layout: %v", err)
	}
	if _, err := KWeightingDesign(-1.0); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("rate: %v", err)
	}
	if _, err := IntegratedLoudness([]float64{1, 1}); !errors.Is(err, ErrNoValue) {
		t.Errorf("short: %v", err)
	}
	if err := m.Process([][]float64{{math.NaN()}}); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("nan: %v", err)
	}
}

// Given 8000 Hz, when the design is made, then the coefficients agree with the worked example within 1e-12.
func TestKWeightingDesign8000(t *testing.T) {
	want := [2][6]float64{
		{1.313369770197917, -0.9208657706981261, 0.2995001309196531, 1.0, -0.4624421239323054, 0.1544462543517489},
		{0.9754775667613648, -1.95095513352273, 0.9754775667613648, 1.0, -1.941021768682247, 0.9418924809008541},
	}
	got, err := KWeightingDesign(8000.0)
	if err != nil {
		t.Fatal(err)
	}
	for k := range want {
		for j := range want[k] {
			if math.Abs(got[k][j]-want[k][j]) > 1e-12 {
				t.Errorf("section %d coefficient %d: got %v want %v", k, j, got[k][j], want[k][j])
			}
		}
	}
}
