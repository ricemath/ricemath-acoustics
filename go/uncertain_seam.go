package acoustics

import "math"

// This file holds the U and Propagate forms of the functions whose calculation has a formula seam or
// a stable-form switch. The derivatives are those of the formula of the plain function, in float64.

const seamK10 = 10 / math.Ln10

// seamSmooth is smooth plus a step that runs on a successful result: post checks the seams that are
// within two standard deviations of the inputs. x holds the values in float64.
func seamSmooth[T Float](values, stdDevs []T, correlation [][]T, limits []Limit, plain func([]T) (T, error),
	grad func([]float64) []float64, post func(p Propagated[T], x []float64) (Propagated[T], error),
) (Propagated[T], error) {
	p, err := smooth(values, stdDevs, correlation, limits, plain, grad, nil)
	if err != nil || post == nil {
		return p, err
	}
	return post(p, toF64s(values))
}

// cornerOrJump applies the corner or jump rule: step is the step of the output across the seam. A step of at
// most 0.01 times the standard deviation u gives u+step, the gradient scaled by (u+step)/u and the near_limit
// warning for input; a larger step gives *UnavailableError with reason.
func cornerOrJump[T Float](p Propagated[T], step float64, input, reason string) (Propagated[T], error) {
	u := toF64(p.Output.StdDev)
	if step > 0.01*u {
		return Propagated[T]{}, &UnavailableError{Reason: reason}
	}
	total := u + step
	if u > 0 {
		scale := total / u
		for i, g := range p.Gradient {
			p.Gradient[i] = fromF64[T](toF64(g) * scale)
		}
	}
	p.Output.StdDev = fromF64[T](total)
	if p.Output.Warning == nil {
		p.Output.Warning = &Warning{Kind: WarningNearLimit, Input: input}
	}
	return p, nil
}

// qNearZero adds the near_limit warning for reverberation_time when q is within two standard deviations of 0.
func qNearZero[T Float](p Propagated[T], q float64, qGrad []float64, stdDevs []T, correlation [][]T) Propagated[T] {
	sd, ok := combine(qGrad, toF64s(stdDevs), matrixF64(correlation))
	if !ok {
		sd = 0
	}
	if p.Output.Warning == nil && sd > 0 && q-2*sd < 0 {
		p.Output.Warning = &Warning{Kind: WarningNearLimit, Input: "reverberation_time"}
	}
	return p
}

func measuredSplit[T Float](m ...Measured[T]) (v, s []T) {
	for _, x := range m {
		v, s = append(v, x.Value), append(s, x.StdDev)
	}
	return v, s
}

func lim(name string, hi float64) Limit { return Limit{Name: name, Lo: 0, Hi: hi} }

func positive(names ...string) []Limit {
	out := make([]Limit, len(names))
	for i, n := range names {
		out[i] = lim(n, posInf)
	}
	return out
}

// MassLawNormalU is MassLawNormal with the uncertainty of the inputs (kg/m², Hz, rayl).
func MassLawNormalU[T Float](surfaceMass, frequency, impedance Measured[T]) (Uncertain[T], error) {
	v, s := measuredSplit(surfaceMass, frequency, impedance)
	return smoothU(MassLawNormalPropagate(v, s, nil))
}

// MassLawNormalPropagate takes values and std_devs in the order of MassLawNormal and returns the full gradient.
// The two forms of the plain function are the same real function, so there is no seam at a = 1.
func MassLawNormalPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return smooth(values, stdDevs, correlation, positive("surface_mass", "frequency", "impedance"),
		func(v []T) (T, error) { return MassLawNormal(v[0], v[1], v[2]) },
		func(x []float64) []float64 {
			a := math.Pi * x[1] * x[0] / x[2]
			aa := a * a
			w := 1 / (1 + 1/aa)
			if a <= 1 {
				w = aa / (1 + aa)
			}
			g := 2 * seamK10 * w
			return []float64{g / x[0], g / x[1], -g / x[2]}
		}, nil)
}

// diffuseTau returns tau of the diffuse field, its derivative for A = a² and its derivative for the limit angle.
func diffuseTau(a2, theta float64) (tau, dA, dTheta float64) {
	s, c := math.Sin(theta), math.Cos(theta)
	cc := c * c
	if a2 < 1e-3 {
		var dC float64
		power, prev, sign := 1.0, 0.0, 1.0
		for n := 1; n <= 14; n++ {
			nf := float64(n)
			sn, dsn, cj := 0.0, 0.0, 1.0
			for j := 0; j < n; j++ {
				sn += cj
				if j+1 < n {
					dsn += float64(j+1) * cj
				}
				cj *= cc
			}
			tau += sign * power * sn / nf
			dC += sign * power * dsn / nf
			if n >= 2 {
				dA += sign * (nf - 1) * prev * sn / nf
			}
			prev = power
			power *= a2
			sign = -sign
		}
		return tau, dA, dC * (-2 * s * c)
	}
	big := math.Log1p(a2 * (s * s) / (1 + a2*cc))
	tau = big / (a2 * s * s)
	dA = 1/(a2*(1+a2)*(1+a2*cc)) - tau/a2
	dTheta = (2 * c / s) * (1/(1+a2*cc) - tau)
	return tau, dA, dTheta
}

// MassLawDiffuseU is MassLawDiffuse with the uncertainty of the inputs (kg/m², Hz, rayl, radians).
func MassLawDiffuseU[T Float](surfaceMass, frequency, impedance, limitAngle Measured[T]) (Uncertain[T], error) {
	v, s := measuredSplit(surfaceMass, frequency, impedance, limitAngle)
	return smoothU(MassLawDiffusePropagate(v, s, nil))
}

// MassLawDiffusePropagate takes values and std_devs in the order of MassLawDiffuse and returns the full gradient.
// The plain function gives 0 when q = (a sin(angle))² is below the smallest positive number. When q is clamped or
// within two standard deviations of that seam, the corner or jump rule applies to the step 10 log10(1+y²) of the loss.
func MassLawDiffusePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	limits := append(positive("surface_mass", "frequency", "impedance"), lim("limit_angle", math.Pi/2))
	return seamSmooth(values, stdDevs, correlation, limits,
		func(v []T) (T, error) { return MassLawDiffuse(v[0], v[1], v[2], v[3]) },
		func(x []float64) []float64 {
			a := math.Pi * x[1] * x[0] / x[2]
			a2 := a * a
			tau, dA2, dTheta := diffuseTau(a2, x[3])
			dl := -seamK10 / tau * dA2
			return []float64{dl * 2 * a2 / x[0], dl * 2 * a2 / x[1], -dl * 2 * a2 / x[2], -seamK10 / tau * dTheta}
		},
		func(p Propagated[T], x []float64) (Propagated[T], error) {
			if p.Output.StdDev <= 0 {
				return p, nil
			}
			m, f, z, theta := x[0], x[1], x[2], x[3]
			a := math.Pi * f * m / z
			a2 := a * a
			s := math.Sin(theta)
			q := a2 * s * s
			qGrad := []float64{2 * q / m, 2 * q / f, -2 * q / z, 2 * a2 * s * math.Cos(theta)}
			sdQ, ok := combine(qGrad, toF64s(stdDevs), matrixF64(correlation))
			if !ok {
				sdQ = math.Inf(1)
			}
			minimum := pick(is32[T](), 0x1p-126, 0x1p-1022)
			if !(q < minimum) && q > 2*sdQ {
				return p, nil
			}
			y := a * math.Cos(theta)
			return cornerOrJump(p, seamK10*math.Log1p(y*y), "limit_angle",
				"the formula clamps the loss to 0 for a tiny angle and the real loss is not 0 there")
		})
}

// EyringReverberationTimeU is EyringReverberationTime with the uncertainty of the inputs (m³, m², 1, m/s, 1/m).
// A mean_coefficient of 1 with no uncertainty is accepted: its derivative, which is not finite there, is not used.
func EyringReverberationTimeU[T Float](volume, surfaceArea, meanCoefficient, speed, attenuation Measured[T]) (Uncertain[T], error) {
	v, s := measuredSplit(volume, surfaceArea, meanCoefficient, speed, attenuation)
	return smoothU(eyringTimeCore(v, s, nil, true))
}

// EyringReverberationTimePropagate takes values and std_devs in the order of EyringReverberationTime and returns the full gradient.
// At mean_coefficient 1 the time is 0 and the slope is minus infinity, so the result is *UnavailableError.
func EyringReverberationTimePropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return eyringTimeCore(values, stdDevs, correlation, false)
}

func eyringTimeCore[T Float](values, stdDevs []T, correlation [][]T, exactUnused bool) (Propagated[T], error) {
	limits := []Limit{lim("volume", posInf), lim("surface_area", posInf), lim("mean_coefficient", 1), lim("speed", posInf), lim("attenuation", posInf)}
	if len(values) != 5 || len(stdDevs) != 5 {
		return Propagated[T]{}, &InvalidInputError{Name: "inputs", Reason: "lengths differ"}
	}
	value, err := EyringReverberationTime(values[0], values[1], values[2], values[3], values[4])
	if err != nil {
		return Propagated[T]{}, err
	}
	x := toF64s(values)
	v, s, alpha, c, b := x[0], x[1], x[2], x[3], x[4]
	l := math.Log1p(-alpha)
	g := -s*l + 4*b*v
	t := roomK * v / (c * g)
	grad := []float64{t/v - t*4*b/g, t / g * l, -t / g * s / (1 - alpha), -t / c, -t * 4 * v / g}
	if alpha >= 1 {
		grad = []float64{0, 0, math.Inf(-1), 0, 0}
	}
	if exactUnused && (math.IsInf(grad[2], 0) || math.IsNaN(grad[2])) {
		if stdDevs[2] > 0 {
			return Propagated[T]{}, &UnavailableError{Reason: "mean_coefficient has no finite derivative at 1"}
		}
		grad[2] = 0
	}
	in := make([]Measured[T], 5)
	for i := range in {
		in[i] = Measured[T]{Value: values[i], StdDev: stdDevs[i]}
	}
	return Propagate(value, in, correlation, limits, grad, nil)
}

// SabineAbsorptionAreaU is SabineAbsorptionArea with the uncertainty of the inputs (m³, s, m/s, 1/m).
func SabineAbsorptionAreaU[T Float](volume, reverberationTime, speed, attenuation Measured[T]) (Uncertain[T], error) {
	v, s := measuredSplit(volume, reverberationTime, speed, attenuation)
	return smoothU(SabineAbsorptionAreaPropagate(v, s, nil))
}

// SabineAbsorptionAreaPropagate takes values and std_devs in the order of SabineAbsorptionArea and returns the full gradient.
// It warns near_limit for reverberation_time when the area is within two standard deviations of 0, where the plain function fails.
func SabineAbsorptionAreaPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	var grad []float64
	var q float64
	return seamSmooth(values, stdDevs, correlation, positive("volume", "reverberation_time", "speed", "attenuation"),
		func(v []T) (T, error) { return SabineAbsorptionArea(v[0], v[1], v[2], v[3]) },
		func(x []float64) []float64 {
			v, t, c, b := x[0], x[1], x[2], x[3]
			q = roomK*v/(c*t) - 4*b*v
			grad = []float64{roomK/(c*t) - 4*b, -roomK * v / (c * t * t), -roomK * v / (c * c * t), -4 * v}
			return grad
		},
		func(p Propagated[T], _ []float64) (Propagated[T], error) {
			return qNearZero(p, q, grad, stdDevs, correlation), nil
		})
}

// EyringMeanCoefficientU is EyringMeanCoefficient with the uncertainty of the inputs (m³, m², s, m/s, 1/m).
func EyringMeanCoefficientU[T Float](volume, surfaceArea, reverberationTime, speed, attenuation Measured[T]) (Uncertain[T], error) {
	v, s := measuredSplit(volume, surfaceArea, reverberationTime, speed, attenuation)
	return smoothU(EyringMeanCoefficientPropagate(v, s, nil))
}

// EyringMeanCoefficientPropagate takes values and std_devs in the order of EyringMeanCoefficient and returns the full gradient.
// It warns near_limit for reverberation_time when the exponent is within two standard deviations of 0, where the plain function fails.
func EyringMeanCoefficientPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	var dq []float64
	var q float64
	return seamSmooth(values, stdDevs, correlation, positive("volume", "surface_area", "reverberation_time", "speed", "attenuation"),
		func(v []T) (T, error) { return EyringMeanCoefficient(v[0], v[1], v[2], v[3], v[4]) },
		func(x []float64) []float64 {
			v, s, t, c, b := x[0], x[1], x[2], x[3], x[4]
			q = roomK*v/(c*t) - 4*b*v
			e := math.Exp(-q / s)
			dq = []float64{roomK/(c*t) - 4*b, 0, -roomK * v / (c * t * t), -roomK * v / (c * c * t), -4 * v}
			return []float64{e / s * dq[0], -e * q / (s * s), e / s * dq[2], e / s * dq[3], e / s * dq[4]}
		},
		func(p Propagated[T], _ []float64) (Propagated[T], error) {
			return qNearZero(p, q, dq, stdDevs, correlation), nil
		})
}

// DirectReverberantLevelU is DirectReverberantLevel with the uncertainty of the inputs (dB, 1, m, m²).
func DirectReverberantLevelU[T Float](powerLevel, directivity, distance, roomConstant Measured[T]) (Uncertain[T], error) {
	v, s := measuredSplit(powerLevel, directivity, distance, roomConstant)
	return smoothU(DirectReverberantLevelPropagate(v, s, nil))
}

// DirectReverberantLevelPropagate takes values and std_devs in the order of DirectReverberantLevel and returns the full gradient.
// The swap of the direct and the diffuse term in the plain function is smooth, so the gradient weights both terms.
func DirectReverberantLevelPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return smooth(values, stdDevs, correlation, positive("power_level", "directivity", "distance", "room_constant"),
		func(v []T) (T, error) { return DirectReverberantLevel(v[0], v[1], v[2], v[3]) },
		func(x []float64) []float64 {
			q, d, r := x[1], x[2], x[3]
			direct := math.Log(q) - math.Log(4) - math.Log(math.Pi) - 2*math.Log(d)
			diffuse := math.Log(4) - math.Log(r)
			wd := 1 / (1 + math.Exp(diffuse-direct))
			we := 1 / (1 + math.Exp(direct-diffuse))
			return []float64{1, seamK10 * wd / q, -2 * seamK10 * wd / d, -seamK10 * we / r}
		}, nil)
}

// SchroederFrequencyU is SchroederFrequency with the uncertainty of the inputs (s, m³, m/s).
func SchroederFrequencyU[T Float](reverberationTime, volume, speed Measured[T]) (Uncertain[T], error) {
	v, s := measuredSplit(reverberationTime, volume, speed)
	return smoothU(SchroederFrequencyPropagate(v, s, nil))
}

// SchroederFrequencyPropagate takes values and std_devs in the order of SchroederFrequency and returns the full gradient.
// The direct and the logarithmic form of the plain function are the same real function, so there is no seam.
func SchroederFrequencyPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return smooth(values, stdDevs, correlation, positive("reverberation_time", "volume", "speed"),
		func(v []T) (T, error) { return SchroederFrequency(v[0], v[1], v[2]) },
		func(x []float64) []float64 {
			t, v, c := x[0], x[1], x[2]
			f := math.Exp(0.5 * (3*math.Log(c) + math.Log(t) - math.Log(v) - math.Log(4*math.Ln10)))
			return []float64{0.5 * f / t, -0.5 * f / v, 1.5 * f / c}
		}, nil)
}

func poleWeight(x float64) float64 {
	xx := x * x
	if x <= 1 {
		return xx / (1 + xx)
	}
	return 1 / (1 + 1/xx)
}

const weightingSlopeK = 2 * 10 / math.Ln10

func aSlope(f float64) float64 {
	return (weightingSlopeK / f) * (2*poleWeight(weightingF1/f) + poleWeight(weightingF2/f) + poleWeight(weightingF3/f) - 2*poleWeight(f/weightingF4))
}

func cSlope(f float64) float64 {
	return (weightingSlopeK / f) * (2*poleWeight(weightingF1/f) - 2*poleWeight(f/weightingF4))
}

// AWeightingU is AWeighting with the uncertainty of the frequency (Hz).
func AWeightingU[T Float](frequency Measured[T]) (Uncertain[T], error) {
	return smoothU(AWeightingPropagate([]T{frequency.Value}, []T{frequency.StdDev}, nil))
}

// AWeightingPropagate takes values and std_devs in the order of AWeighting and returns the full gradient.
// The two forms of the plain function are the same real function, so there is no seam at the poles.
func AWeightingPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return smooth(values, stdDevs, correlation, positive("frequency"),
		func(v []T) (T, error) { return AWeighting(v[0]) },
		func(x []float64) []float64 { return []float64{aSlope(x[0])} }, nil)
}

// CWeightingU is CWeighting with the uncertainty of the frequency (Hz).
func CWeightingU[T Float](frequency Measured[T]) (Uncertain[T], error) {
	return smoothU(CWeightingPropagate([]T{frequency.Value}, []T{frequency.StdDev}, nil))
}

// CWeightingPropagate takes values and std_devs in the order of CWeighting and returns the full gradient.
func CWeightingPropagate[T Float](values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return smooth(values, stdDevs, correlation, positive("frequency"),
		func(v []T) (T, error) { return CWeighting(v[0]) },
		func(x []float64) []float64 { return []float64{cSlope(x[0])} }, nil)
}

// FrequencyWeightingU is FrequencyWeighting with the uncertainty of the frequency (Hz).
func FrequencyWeightingU[T Float](weighting Weighting, frequency Measured[T]) (Uncertain[T], error) {
	return smoothU(FrequencyWeightingPropagate(weighting, []T{frequency.Value}, []T{frequency.StdDev}, nil))
}

// FrequencyWeightingPropagate takes the weighting, then values and std_devs in the order of FrequencyWeighting.
// The Z weighting has the gradient 0.
func FrequencyWeightingPropagate[T Float](weighting Weighting, values, stdDevs []T, correlation [][]T) (Propagated[T], error) {
	return smooth(values, stdDevs, correlation, positive("frequency"),
		func(v []T) (T, error) { return FrequencyWeighting(weighting, v[0]) },
		func(x []float64) []float64 {
			switch weighting {
			case WeightingA:
				return []float64{aSlope(x[0])}
			case WeightingC:
				return []float64{cSlope(x[0])}
			case WeightingZ:
				return []float64{0}
			}
			return []float64{0}
		}, nil)
}
