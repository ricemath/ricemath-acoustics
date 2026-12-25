package acoustics

import "testing"

func TestBandEdgesClarityDefinitionCentreTimeReplay(t *testing.T) {
	bandsReplay[float64](t)
	bandsReplay[float32](t)
}

func bandsReplay[T Float](t *testing.T) {
	table := readTable[T](t, "values")
	cases := []struct {
		name      string
		call      func(string, []T) (T, error)
		rows, bad int
	}{
		{"clarity", signalBinary(Clarity[T]), 39, 23},
		{"definition", signalBinary(Definition[T]), 39, 9},
		{"centre_time", signalUnary(CentreTime[T]), 11, 5},
	}
	for _, c := range cases {
		r := replay(t, table, c.name, c.call)
		t.Logf("float32=%v %s: %+v", is32[T](), c.name, r)
		require(t, r.Rows == c.rows && r.ErrorRows == c.bad, "counts: %+v", r)
	}
}
