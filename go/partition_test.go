package acoustics

import (
	"math"
	"testing"
)

func TestCriticalFrequencyMassLawReplay(t *testing.T) {
	partitionReplay[float64](t)
	partitionReplay[float32](t)
}

func partitionReplay[T Float](t *testing.T) {
	table := readTable[T]("values")
	cases := []struct {
		name      string
		call      func(string, []T) (T, error)
		rows, bad int
	}{
		{"mass_law_normal", ternary(MassLawNormal[T]), 29, 12},
		{"mass_law_diffuse", quaternary(MassLawDiffuse[T]), 67, 16},
		{"critical_frequency", quinary(CriticalFrequency[T]), 25, 19},
	}
	for _, c := range cases {
		r := replay(t, table, c.name, c.call)
		t.Logf("float32=%v %s: %+v", is32[T](), c.name, r)
		require(t, r.Rows == c.rows && r.ErrorRows == c.bad, "counts: %+v", r)
	}
}

func TestMassLawNormalDoubling(t *testing.T) {
	base := must(MassLawNormal(1e6, 1000, 400))
	for _, loss := range []float64{must(MassLawNormal(2e6, 1000, 400)), must(MassLawNormal(1e6, 2000, 400))} {
		require(t, math.Abs(loss-base-20*math.Log10(2)) < 1e-6, "doubling")
	}
}

func TestMassLawDiffuseHemisphere(t *testing.T) {
	diffuseProperties[float64](t)
	diffuseProperties[float32](t)
}

func diffuseProperties[T Float](t *testing.T) {
	normal := must(MassLawNormal(T(10), 500, 400))
	for _, angle := range []T{0.5, 1, T(math.Pi) * 0.5} {
		require(t, must(MassLawDiffuse(T(10), 500, 400, angle)) < normal, "diffuse")
	}
	a := T(T(T(math.Pi)*500)*10) / 400
	q := a * a
	require(t, near(must(MassLawDiffuse(T(10), 500, 400, T(math.Pi)*0.5)), -10*log10(ln1p(q)/q), 8), "hemisphere")
}

func TestCriticalFrequencyThicknessAndDomains(t *testing.T) {
	base := must(CriticalFrequency(343.0, 0.01, 2e11, 7800, 0.3))
	doubled := must(CriticalFrequency(343.0, 0.02, 2e11, 7800, 0.3))
	require(t, math.Abs(doubled/(base*0.5)-1) < 1e-14, "thickness")
	_, err := CriticalFrequency(float32(343), 0.01, 2e11, 7800, 0)
	require(t, err == nil, "zero poisson")
	for _, c := range []struct {
		call func() (float64, error)
		want string
	}{
		{func() (float64, error) { return MassLawDiffuse(10.0, 500, 400, 2) }, "InvalidInput:limit_angle"},
		{func() (float64, error) { return CriticalFrequency(343.0, 0.01, 2e11, 7800, 1) }, "InvalidInput:poisson_ratio"},
		{func() (float64, error) { return MassLawNormal(math.MaxFloat64, 2, 0) }, "InvalidInput:impedance"},
		{func() (float64, error) { return MassLawDiffuse(math.MaxFloat64, 2, 400, 2) }, "InvalidInput:limit_angle"},
		{func() (float64, error) { return CriticalFrequency(math.MaxFloat64, 0.01, 2e11, 7800, 1) }, "InvalidInput:poisson_ratio"},
	} {
		_, err := c.call()
		require(t, matchesError(err, c.want), "%s: %v", c.want, err)
	}
	require(t, math.Float64bits(must(MassLawDiffuse(1e-200, 1, 1, 1))) == 0, "tiny limit")
}
