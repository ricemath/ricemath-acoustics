package acoustics

import (
    "math"
    "testing"
)

// Given generated whole-task rows, when composed, then every result field meets the oracle bound.
func TestLevelSumAndDistanceReplay(t *testing.T) {
    table := repoTable(t, "tests/data/whole_task.tsv")
    for _, row := range table.Rows {
        field := func(name string) string { return row[table.Col(name)] }
        levels := args[float64](field("levels"))
        before := append([]float64(nil), levels...)
        got, err := LevelSumAndDistance(levels, num(field("reference_distance")), num(field("distance")))
        if err != nil { t.Fatal(err) }
        for name, value := range map[string]float64{"level_sum": got.LevelSum, "attenuation": got.Attenuation, "level": got.Level, "above_loudest": got.AboveLoudest} {
            want := num(field(name))
            require(t, math.Abs(value-want) <= 1e-9*math.Max(1, math.Abs(want)), "%s: got %g want %g", name, value, want)
        }
        require(t, got.Loudest == int(num(field("loudest"))), "first loudest index")
        for i := range levels { require(t, math.Float64bits(levels[i]) == math.Float64bits(before[i]), "input preserved") }
    }
}

// Given invalid inputs, when composed, then validation follows the argument order.
func TestLevelSumAndDistanceErrors(t *testing.T) {
    cases := []struct { levels []float64; reference, distance float64; want string }{
        {nil, 0, 0, "InvalidInput:levels"},
        {[]float64{math.NaN()}, 0, 0, "InvalidInput:levels"},
        {[]float64{60}, 0, 0, "InvalidInput:reference_distance"},
        {[]float64{60}, 1, math.Inf(1), "InvalidInput:distance"},
        {[]float64{60}, math.SmallestNonzeroFloat64, math.MaxFloat64, "NoValue"},
        {[]float64{60}, math.MaxFloat64, math.SmallestNonzeroFloat64, "NoValue"},
    }
    for _, c := range cases {
        _, err := LevelSumAndDistance(c.levels, c.reference, c.distance)
        require(t, matchesError(err, c.want), "want %s, got %v", c.want, err)
    }
    got, err := LevelSumAndDistance([]float32{60}, float32(1), float32(1))
    require(t, err == nil && got.Loudest == 0 && math.Float32bits(got.Level) == math.Float32bits(60), "float32 singleton")
}
