# Methods of the functions of `bands`

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

## exact_centre_frequency

Exact mid-band frequency of band x of a 1/b-octave series, Hz.

Equation: 1000 G^(x/b) for odd b, 1000 G^((2x + 1)/(2b)) for even b, G = 10^(3/10).

Steps: p = 3x/(10b) (odd) or 3(2x + 1)/(20b) (even); 1000 exp10(p).

Range and errors: fraction >= 1 (InvalidInput `fraction`); NoValue when not finite or below the smallest positive value.

Source: the rule is published in Martin and others 2021, eq. 2 and Table 1; it names IEC 61260-1 as its origin (read via that paper). Our own derivation: an octave has the ratio 10^(3/10); N equal parts have the ratio 10^(3/(10 N)); odd N has a centre at 1000 Hz, even N an edge at 1000 Hz; a band holds its lower edge.

## band_edges

Lower edge, centre and upper edge of a band, Hz.

Equation: centre times G^(-1/(2b)) and G^(1/(2b)).

Steps: h = 3/(20b); 1000 exp10(p - h), 1000 exp10(p), 1000 exp10(p + h).

Range and errors: as `exact_centre_frequency`; any field not finite or too small gives NoValue.

Source: the rule is published in Martin and others 2021, eq. 2 and Table 1; it names IEC 61260-1 as its origin (read via that paper). Our own derivation: an octave has the ratio 10^(3/10); N equal parts have the ratio 10^(3/(10 N)); odd N has a centre at 1000 Hz, even N an edge at 1000 Hz; a band holds its lower edge.

## band_index

Index of the band that holds a frequency.

Steps: t = (10b/3) log10(f / 1000); x0 = floor(t + 1/2) (odd b) or floor(t) (even b); compare f with the lower edges of bands x0 and x0 + 1: below the first gives x0 - 1, at or above the second gives x0 + 1, else x0. A band holds its own lower edge.

Range and errors: fraction >= 1; frequency finite and > 0; NoValue on an overflow of the i32 or on an edge with no value.

Source: as `exact_centre_frequency`.

## band_filter

Second-order sections of a band-pass filter for a band.

Steps: Butterworth band-pass by the bilinear transform, as the code does.

Source: none read (spec/band_filters.yaml: read none).
