package acoustics

import "math"

const (
	loudnessBlock    = 4
	loudnessShort    = 30
	loudnessBins     = 1100
	loudnessChannels = 6
)

var (
	loudnessShelf    = [6]float64{1.53512485958697, -2.69169618940638, 1.19839281085285, 1.0, -1.69065929318241, 0.73248077421585}
	loudnessHighPass = [6]float64{1.0, -2.0, 1.0, 1.0, -1.99004745483398, 0.99007225036621}
)

// Layout selects the channels of a programme.
type Layout int

const (
	// LayoutMono is one channel.
	LayoutMono Layout = iota
	// LayoutStereo is L, R.
	LayoutStereo
	// LayoutSurround51 is L, R, C, LFE, Ls, Rs.
	LayoutSurround51
)

// Channels returns the number of channels of the layout.
func (l Layout) Channels() int {
	switch l {
	case LayoutMono:
		return 1
	case LayoutStereo:
		return 2
	case LayoutSurround51:
		return loudnessChannels
	}
	return loudnessChannels
}

// ChannelWeights writes the channel gains of the layout (1, 1.41 for Ls and Rs, 0 for LFE) into weights
// and returns the channel count. InvalidInputError when weights is shorter than the channel count.
func ChannelWeights[T Float](layout Layout, weights []T) (int, error) {
	n := layout.Channels()
	if err := check(len(weights) >= n, "weights", "shorter than the number of channels"); err != nil {
		return 0, err
	}
	table := [loudnessChannels]float64{1, 1, 1, 0, 1.41, 1.41}
	switch layout {
	case LayoutMono:
		table = [loudnessChannels]float64{1}
	case LayoutStereo:
		table = [loudnessChannels]float64{1, 1}
	case LayoutSurround51:
	}
	for i := range n {
		weights[i] = T(table[i])
	}
	return n, nil
}

func loudnessRetarget[T Float](p0, p1, p2, cFrom, cTo T) [3]T {
	s2 := (p0 - p1) + p2
	s1 := T(2*cFrom) * (p0 - p2)
	s0 := T(cFrom*cFrom) * ((p0 + p1) + p2)
	k := T(s2*cTo) * cTo
	return [3]T{T(k+T(s1*cTo)) + s0, 2 * (s0 - k), T(k-T(s1*cTo)) + s0}
}

func loudnessStage[T Float](table [6]float64, sampleRate T) [6]T {
	cFrom, cTo := T(96000), T(2*sampleRate)
	n := loudnessRetarget(T(table[0]), T(table[1]), T(table[2]), cFrom, cTo)
	d := loudnessRetarget(T(table[3]), T(table[4]), T(table[5]), cFrom, cTo)
	return [6]T{n[0] / d[0], n[1] / d[0], n[2] / d[0], 1, d[1] / d[0], d[2] / d[0]}
}

// KWeightingDesign returns the two K-weighting sections (shelf, high-pass) for the sample rate in Hz.
// At 48 kHz the table values are used. InvalidInputError rejects a rate that is not positive and finite;
// NoValueError rejects a coefficient that is not finite.
func KWeightingDesign[T Float](sampleRate T) ([2][6]T, error) {
	if err := checkPositive("sample_rate", sampleRate); err != nil {
		return [2][6]T{}, err
	}
	var result [2][6]T
	for k, table := range [2][6]float64{loudnessShelf, loudnessHighPass} {
		if sampleRate == 48000 {
			for j, v := range table {
				result[k][j] = T(v)
			}
		} else {
			result[k] = loudnessStage(table, sampleRate)
		}
		for _, v := range result[k] {
			if _, err := out(v); err != nil {
				return [2][6]T{}, err
			}
		}
	}
	return result, nil
}

// SegmentLength returns the number of samples of 100 ms, round(0.1*sampleRate).
// InvalidInputError when the rate is outside 5 Hz to 2e9 Hz.
func SegmentLength[T Float](sampleRate T) (int, error) {
	if err := checkPositive("sample_rate", sampleRate); err != nil {
		return 0, err
	}
	n, ok := floorToI32(T(sampleRate*0.1) + 0.5)
	if err := check(ok && n >= 1, "sample_rate", "must be from 5 Hz to 2e9 Hz"); err != nil {
		return 0, err
	}
	return int(n), nil
}

func loudnessStep[T Float](sos *[2][6]T, st *[2][2]T, x T) T {
	v := x
	for j := range sos {
		r, s := sos[j], &st[j]
		y := T(r[0]*v) + s[0]
		s0 := (T(r[1]*v) - T(r[4]*y)) + s[1]
		s1 := T(r[2]*v) - T(r[5]*y)
		s[0], s[1] = s0, s1
		v = y
	}
	return v
}

func checkSegmentInputs[T Float](channels [][]T, weights []T, state [][2][2]T) error {
	if err := check(len(channels) > 0, "channels", "must not be empty"); err != nil {
		return err
	}
	if err := check(len(weights) == len(channels) && len(state) >= len(channels), "weights", "one weight and one state per channel"); err != nil {
		return err
	}
	for _, w := range weights {
		if err := checkNonNegative("weights", w); err != nil {
			return err
		}
	}
	for _, ch := range channels {
		if err := checkSlice("channels", ch); err != nil {
			return err
		}
		if err := check(len(ch) == len(channels[0]), "channels", "all channels need the same length"); err != nil {
			return err
		}
	}
	for _, s := range state {
		if err := check(isFinite(s[0][0]) && isFinite(s[0][1]) && isFinite(s[1][0]) && isFinite(s[1][1]), "state", "must be finite"); err != nil {
			return err
		}
	}
	return nil
}

// SegmentPowers writes into output the weighted mean power of each complete 100 ms segment of the K-weighted
// channels and returns the number of segments. state holds the filter memory of each channel.
// InvalidInputError checks channels, weights, state and output; NoValueError for less than one segment.
func SegmentPowers[T Float](channels [][]T, weights []T, sampleRate T, state [][2][2]T, output []T) (int, error) {
	if err := checkSegmentInputs(channels, weights, state); err != nil {
		return 0, err
	}
	seg, err := SegmentLength(sampleRate)
	if err != nil {
		return 0, err
	}
	n := len(channels[0]) / seg
	if n == 0 {
		return 0, &NoValueError{Reason: "fewer samples than one segment of 100 ms"}
	}
	if err := check(len(output) >= n, "out", "too short"); err != nil {
		return 0, err
	}
	sos, err := KWeightingDesign(sampleRate)
	if err != nil {
		return 0, err
	}
	segF := T(seg)
	acc := T(0)
	k := 0
	for i := range n * seg {
		for c, ch := range channels {
			if weights[c] > 0 {
				y := loudnessStep(&sos, &state[c], ch[i])
				acc = T(T(weights[c]*y)*y) + acc
			}
		}
		if (i+1)%seg == 0 {
			if output[k], err = out(acc / segF); err != nil {
				return 0, err
			}
			acc = 0
			k++
		}
	}
	return n, nil
}

// LoudnessFromPower returns -0.691 + 10*log10(power) in LKFS.
// InvalidInputError rejects a power that is not finite and at least 0; NoValueError for zero.
func LoudnessFromPower[T Float](power T) (T, error) {
	if err := checkNonNegative("power", power); err != nil {
		return 0, err
	}
	if power <= 0 {
		return 0, &NoValueError{Reason: "silence has no loudness"}
	}
	return out(T(-0.691) + 10*log10(power))
}

// LoudnessFromPowerU returns the standard uncertainty in LU of the loudness for the standard
// uncertainty powerU of the power: 10/ln(10) * powerU/power.
// InvalidInputError rejects a power that is not positive and finite and a negative powerU.
func LoudnessFromPowerU[T Float](power, powerU T) (T, error) {
	if err := checkPositive("power", power); err != nil {
		return 0, err
	}
	if err := checkNonNegative("power_u", powerU); err != nil {
		return 0, err
	}
	return out(T(10/ln(T(10))) * (powerU / power))
}

// WindowedLoudness writes into output the loudness of each window of window segments, sliding by one
// segment, and returns the count. A silent window gives negative infinity.
// InvalidInputError checks window, segments and output; NoValueError for fewer segments than the window.
func WindowedLoudness[T Float](segments []T, window int, output []T) (int, error) {
	if err := check(window >= 1, "window", "must be at least 1"); err != nil {
		return 0, err
	}
	for _, s := range segments {
		if err := checkNonNegative("segments", s); err != nil {
			return 0, err
		}
	}
	if len(segments) < window {
		return 0, &NoValueError{Reason: "fewer segments than the window"}
	}
	n := len(segments) - window + 1
	if err := check(len(output) >= n, "out", "too short"); err != nil {
		return 0, err
	}
	for i := range n {
		sum := T(0)
		for _, s := range segments[i : i+window] {
			sum += s
		}
		p := sum / T(window)
		if p <= 0 {
			output[i] = T(math.Inf(-1))
			continue
		}
		v, err := LoudnessFromPower(p)
		if err != nil {
			return 0, err
		}
		output[i] = v
	}
	return n, nil
}

// MomentaryLoudnessSeries is WindowedLoudness with a window of 4 segments (400 ms).
func MomentaryLoudnessSeries[T Float](segments, output []T) (int, error) {
	return WindowedLoudness(segments, loudnessBlock, output)
}

// ShortTermLoudnessSeries is WindowedLoudness with a window of 30 segments (3 s).
func ShortTermLoudnessSeries[T Float](segments, output []T) (int, error) {
	return WindowedLoudness(segments, loudnessShort, output)
}

func loudnessBlockPower[T Float](segments []T, j int) T {
	sum := T(0)
	for _, s := range segments[j : j+loudnessBlock] {
		sum += s
	}
	return sum / T(loudnessBlock)
}

func loudnessAbsoluteGate[T Float]() T { return exp10(T(-6.9309)) }

// IntegratedLoudness returns the gated loudness in LKFS of the 100 ms segment powers: blocks of 4 segments,
// the gate at -70 LKFS, then the gate at 10 LU below the loudness of the kept blocks.
// InvalidInputError rejects a negative or nonfinite segment; NoValueError for fewer than 4 segments or no block above a gate.
func IntegratedLoudness[T Float](segments []T) (T, error) {
	for _, s := range segments {
		if err := checkNonNegative("segments", s); err != nil {
			return 0, err
		}
	}
	if len(segments) < loudnessBlock {
		return 0, &NoValueError{Reason: "fewer than 4 segments (400 ms)"}
	}
	n := len(segments) - loudnessBlock + 1
	gate := loudnessAbsoluteGate[T]()
	sum, count := T(0), 0
	for j := range n {
		if z := loudnessBlockPower(segments, j); z > gate {
			sum += z
			count++
		}
	}
	if count == 0 {
		return 0, &NoValueError{Reason: "no block above -70 LKFS"}
	}
	relative := sum / T(count) / 10
	sum, count = 0, 0
	for j := range n {
		if z := loudnessBlockPower(segments, j); z > gate && z > relative {
			sum += z
			count++
		}
	}
	mean, err := out(sum / T(count))
	if err != nil {
		return 0, err
	}
	return LoudnessFromPower(mean)
}

// ProgrammeLoudness returns the integrated loudness in LKFS of the channels (one slice for each channel of the
// layout). segments is work memory for one value of each 100 ms. InvalidInputError checks the channel count
// and the inputs of SegmentPowers; NoValueError when no loudness exists.
func ProgrammeLoudness[T Float](channels [][]T, layout Layout, sampleRate T, segments []T) (T, error) {
	if err := check(len(channels) == layout.Channels(), "channels", "the count differs from the layout"); err != nil {
		return 0, err
	}
	var weights [loudnessChannels]T
	count, err := ChannelWeights(layout, weights[:])
	if err != nil {
		return 0, err
	}
	state := make([][2][2]T, loudnessChannels)
	n, err := SegmentPowers(channels, weights[:count], sampleRate, state, segments)
	if err != nil {
		return 0, err
	}
	return IntegratedLoudness(segments[:n])
}

// LoudnessMeter measures a programme that arrives in pieces. Any split gives the same bits.
type LoudnessMeter[T Float] struct {
	sos       [2][6]T
	weights   [loudnessChannels]T
	channels  int
	segLen    int
	state     [loudnessChannels][2][2]T
	inSegment int
	acc       T
	ring      [loudnessShort]T
	head      int
	seen      int
	binCount  [loudnessBins]uint64
	binPower  [loudnessBins]T
}

// NewLoudnessMeter makes a meter for the layout and the sample rate in Hz.
// InvalidInputError rejects an unusable rate; NoValueError for a nonfinite coefficient.
func NewLoudnessMeter[T Float](layout Layout, sampleRate T) (*LoudnessMeter[T], error) {
	segLen, err := SegmentLength(sampleRate)
	if err != nil {
		return nil, err
	}
	m := &LoudnessMeter[T]{segLen: segLen}
	if m.channels, err = ChannelWeights(layout, m.weights[:]); err != nil {
		return nil, err
	}
	if m.sos, err = KWeightingDesign(sampleRate); err != nil {
		return nil, err
	}
	return m, nil
}

// Process adds one piece: one slice for each channel, all of one length.
// InvalidInputError for a wrong channel count, unequal lengths or a nonfinite value.
func (m *LoudnessMeter[T]) Process(channels [][]T) error {
	if err := check(len(channels) == m.channels, "channels", "the count differs from the layout"); err != nil {
		return err
	}
	size := len(channels[0])
	for _, ch := range channels {
		if err := check(len(ch) == size, "channels", "all channels need the same length"); err != nil {
			return err
		}
		for _, v := range ch {
			if err := check(isFinite(v), "channels", "each value must be finite"); err != nil {
				return err
			}
		}
	}
	for i := range size {
		for c, ch := range channels {
			if m.weights[c] > 0 {
				y := loudnessStep(&m.sos, &m.state[c], ch[i])
				m.acc = T(T(m.weights[c]*y)*y) + m.acc
			}
		}
		m.inSegment++
		if m.inSegment == m.segLen {
			power, err := out(m.acc / T(m.segLen))
			if err != nil {
				return err
			}
			m.inSegment, m.acc = 0, 0
			m.finishSegment(power)
		}
	}
	return nil
}

func (m *LoudnessMeter[T]) recent(n int) T {
	sum := T(0)
	for k := n - 1; k >= 0; k-- {
		sum += m.ring[(m.head+loudnessShort-1-k)%loudnessShort]
	}
	return sum / T(n)
}

func (m *LoudnessMeter[T]) finishSegment(power T) {
	m.ring[m.head] = power
	m.head = (m.head + 1) % loudnessShort
	m.seen++
	if m.seen < loudnessBlock {
		return
	}
	z := m.recent(loudnessBlock)
	if z > loudnessAbsoluteGate[T]() {
		l := T(-0.691) + 10*log10(z)
		idx := 0
		if v, ok := floorToI32(T((l + 70) * 10)); ok && v > 0 {
			idx = min(int(v), loudnessBins-1)
		}
		m.binCount[idx]++
		m.binPower[idx] += z
	}
}

func (m *LoudnessMeter[T]) windowLoudness(window int) (T, error) {
	if m.seen < window {
		return 0, &NoValueError{Reason: "not enough segments yet"}
	}
	p := m.recent(window)
	if p <= 0 {
		return T(math.Inf(-1)), nil
	}
	return LoudnessFromPower(p)
}

// Momentary returns the loudness of the last 400 ms in LKFS; NoValueError before 4 segments.
func (m *LoudnessMeter[T]) Momentary() (T, error) { return m.windowLoudness(loudnessBlock) }

// ShortTerm returns the loudness of the last 3 s in LKFS; NoValueError before 30 segments.
func (m *LoudnessMeter[T]) ShortTerm() (T, error) { return m.windowLoudness(loudnessShort) }

func (m *LoudnessMeter[T]) totals(floor T, useFloor bool) (T, uint64) {
	sum, count := T(0), uint64(0)
	for k := range loudnessBins {
		centre := T(-70) + T(0.1)*(T(k)+0.5)
		if !useFloor || centre > floor {
			sum += m.binPower[k]
			count += m.binCount[k]
		}
	}
	return sum, count
}

// Integrated returns the gated loudness in LKFS of everything processed.
// NoValueError when no block is above the absolute or the relative gate.
func (m *LoudnessMeter[T]) Integrated() (T, error) {
	sum, count := m.totals(0, false)
	if count == 0 {
		return 0, &NoValueError{Reason: "no block above -70 LKFS"}
	}
	first, err := LoudnessFromPower(sum / T(count))
	if err != nil {
		return 0, err
	}
	sum, count = m.totals(first-10, true)
	if count == 0 {
		return 0, &NoValueError{Reason: "no block above the relative gate"}
	}
	mean, err := out(sum / T(count))
	if err != nil {
		return 0, err
	}
	return LoudnessFromPower(mean)
}
