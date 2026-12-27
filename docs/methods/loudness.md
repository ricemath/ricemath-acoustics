# Methods of the functions of `loudness`

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

## channel_weights

Channel weights G of a layout.

Steps: mono and stereo give 1 each; 5.1 gives 1, 1, 1, 0, 1.41, 1.41 (low-frequency channel 0).

Source: Recommendation ITU-R BS.1770-6, Annex 1, tables 1 to 3, equations 2 to 7 (facts in our words).

## k_weighting_design

The two K-weighting sections (shelf, high-pass) for a sample rate.

Steps: at 48000 Hz the digits of the standard tables; at another rate the poles keep their time response (exact poles) and the numerator is fitted at three points (shelf) or one point (high-pass), so that the response is the same as at 48 kHz. The largest error is 0.025 dB at 8000 Hz and 0.24 dB at 4000 Hz. Below 4000 Hz the filter is less exact. Below about 100 Hz it is not usable, because the high-pass is near half the rate.

Range and errors: sample_rate finite and > 0.

Above 48 kHz: for a sample rate above 48 kHz the library uses K-weighting sections for that rate and no low-pass filter; if the recording can have content above 24 kHz, change it to 48 kHz first.

Source: ITU-R BS.1770-6, Annex 1, tables 1 to 3, equations 2 to 7 for 48 kHz. The conversion to other rates is our choice.

## segment_length

Samples in a segment of 100 ms.

Equation: round(0.1 sample_rate).

Steps: the equation.

Range and errors: sample_rate finite and > 0.

Source: our own design of the segments.

## segment_powers

Weighted mean power of each whole 100 ms segment.

Equation: segment k = sum_c G_c mean(y_c^2) over its samples, y_c the K-weighted channel.

Steps: filter each channel with the two sections; add the weighted mean squares; samples after the last whole segment are not used; returns the count.

Source: ITU-R BS.1770-6, Annex 1, tables 1 to 3, equations 2 to 7; the 100 ms segment is our own design.

## loudness_from_power

Loudness in LKFS of a mean power.

Equation: L = -0.691 + 10 log10(power).

Range and errors: power finite and > 0 as the code checks.

Source: ITU-R BS.1770-6, Annex 1, tables 1 to 3, equations 2 to 7.

## windowed_loudness

Loudness of each window of successive segments, step one segment.

Steps: the mean power of a window, then `loudness_from_power`; a window with power 0 gives negative infinity; returns segments.len() - window + 1 values.

Source: ITU-R BS.1770-6, Annex 1, tables 1 to 3, equations 2 to 7 (the 400 ms and 3 s windows).

## momentary_loudness_series

Momentary loudness (400 ms, 4 segments) from the fourth segment on.

Steps: `windowed_loudness` with window 4.

Source: ITU-R BS.1770-6, Annex 1, tables 1 to 3, equations 2 to 7.

## short_term_loudness_series

Short-term loudness (3 s, 30 segments) from the thirtieth segment on.

Steps: `windowed_loudness` with window 30.

Source: ITU-R BS.1770-6, Annex 1, tables 1 to 3, equations 2 to 7.

## integrated_loudness

Gated integrated loudness from segment powers.

Steps: blocks of 4 segments (400 ms, 75 percent overlap); drop blocks at or below -70 LKFS; drop blocks at or below the loudness of the kept blocks minus 10 LU; average the powers of the rest; incomplete blocks are not used.

Source: ITU-R BS.1770-6, Annex 1, tables 1 to 3, equations 2 to 7.

## programme_loudness

Integrated loudness of a programme in one call.

Steps: `segment_powers` into the caller's segments, then `integrated_loudness`.

Source: ITU-R BS.1770-6, Annex 1, tables 1 to 3, equations 2 to 7.

## layout::channels

Number of channels of a layout: 1, 2 or 6.

Source: a simple helper.

## loudnessmeter::new

Makes a meter for a layout and a sample rate.

Source: none read for the stream form; the loudness equation and gating are those of `integrated_loudness`.

## loudnessmeter::process

Takes the next piece of the programme, one slice per channel; the result does not depend on the split.

Source: none read for the stream form; the loudness equation and gating are those of `integrated_loudness`.

## loudnessmeter::momentary

Momentary loudness (last 400 ms) in LKFS; negative infinity for silence.

Source: none read for the stream form; the loudness equation and gating are those of `integrated_loudness`.

## loudnessmeter::short_term

Short-term loudness (last 3 s) in LKFS.

Source: none read for the stream form; the loudness equation and gating are those of `integrated_loudness`.

## loudnessmeter::integrated

Gated integrated loudness of all the meter has taken, with a bin rule (see the type doc).

Source: none read for the stream form; the loudness equation and gating are those of `integrated_loudness`.
