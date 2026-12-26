# Methods of the functions of `decay`

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

## schroeder_decay

Backward integral of the squared impulse response in dB (the energy decay curve), from 0 dB.

Equation: EDC_i = 10 log10( sum_{j>=i} h_j^2 / sum_j h_j^2 ), dB.

Steps: scale by the largest |h|; Kahan sum from the last sample back, out[i] = running sum; divide by out[0]; take 10 log10. A tail of zeros gives negative infinity.

Range and errors: impulse not empty and finite; out at least as long as impulse (InvalidInput `out`); NoValue for zeros.

Source: the formula is published in Hak, Wenmaekers and van Luxemburg 2012, Table I, p. 909, and in Goswami eq. 2 to 4. Schroeder 1965 is the origin of the integral; it was not read (see-also, read: none).

## decay_time_between

Reverberation time from the least-squares slope of the decay curve between two levels, in seconds.

Equation: T = -60 / slope, slope in dB per second.

Steps: build the curve in scratch (`schroeder_decay`); take the samples with end_db <= EDC_i <= start_db; Kahan means of the index and of the level; slope = sxy / sxx per sample; T = -60 / (slope sample_rate).

Range and errors: start_db finite and <= 0; end_db finite and < start_db; scratch at least as long as impulse; NoValue when the decay does not reach end_db, fewer than 2 samples are in range, or the slope is not negative.

Source: the fit and T = -60/slope are published in Goswami eq. 7.
