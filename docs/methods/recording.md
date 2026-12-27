# Methods of the functions of `recording`

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

Samples are pressure in the unit of the calibration: pressure = filtered sample x calibration. Levels are in dB re `reference` (Pa).

## highest_band_index

Index of the highest fractional-octave band whose upper edge is below the Nyquist frequency.

Steps: check fraction >= 1 and sample_rate > 0; nyquist = fs / 2; start at band_index(fraction, nyquist); while band_edges(fraction, i).upper >= nyquist step i down by 1; NoValue when i would go below -200 or overflow.

Range and errors: InvalidInput "fraction" or "sample_rate"; NoValue when no band is below the Nyquist frequency.

Source: the definition is this section; it uses the band rule of bands (band_index, band_edges).

## calibration_factor

Factor that turns the samples of a calibrator recording into pressure.

Equation: k = p_rms / rms(x), rms(x) = sqrt((1/n) sum x_i^2).

Steps: check samples not empty and finite, known_rms > 0; m = max |x_i|; NoValue when m = 0; sum of (x_i / m)^2 in order; k = known_rms / (m sqrt(sum / n)). The scale m keeps the squares from overflowing.

Range and errors: InvalidInput "samples" or "known_rms"; NoValue for all samples zero or a result not finite.

Source: the definition of the RMS value is this section.

## calibration_level_u

Standard uncertainty in dB of a level that comes from the calibration factor.

Equation: L = 20 log10(c), so u_L = (20 / ln 10) (u_c / c).

Derivation: dL/dc = 20 / (c ln 10); the first-order propagation of one input is u_L = |dL/dc| u_c.

Steps: check calibration > 0 and calibration_u finite >= 0; (20 / ln 10) (u_c / c).

Range and errors: InvalidInput "calibration" or "calibration_u"; NoValue when not finite.

## band_bank_design

Fills the filter sections of a bank of fractional-octave band filters.

Steps: check order 1 to 4 and sos holds at least order sections; bands = sos.len() / order; for band k call band_filter(fraction, first_index + k, order, sample_rate, rows) on its own chunk of `order` rows (index overflow gives NoValue). Returns the number of bands.

Range and errors: InvalidInput "order" or "sos"; errors of band_filter.

Source: the design is that of band_filter, which has no source read.

## band_bank_accumulate

Adds the energy of each band of the bank for a block of samples; the filter state is kept between calls.

Equation: E_b += sum over the block of (p_b[n])^2, p_b = calibration x the output of the sections of band b.

Steps: check order 1 to 4, sos a multiple of order, state one entry for each section, energy one value for each band, calibration > 0; for each band call weighted_energy_accumulate on its sections, its state and its energy.

Range and errors: InvalidInput "order", "sos", "state", "energy", "calibration"; errors of weighted_energy_accumulate.

Source: the energy sum of a filtered signal is a definition; this section is the definition.

## band_bank_levels

Band levels in dB from the accumulated energies.

Equation: L_b = 10 log10((E_b / n) / reference^2), n the number of samples.

Steps: check energy not empty and finite, count >= 1, reference > 0, out at least as long as energy; for each band NoValue if E <= 0; q = (E / n) / (reference reference); L = 10 log10(q).

Range and errors: InvalidInput "energy", "count", "reference", "out"; NoValue for a band with no energy or a result not finite.

Source: the definition of a level in dB (db) is this section.

## recording_band_levels

Band levels of a whole recording in one call.

Steps: check samples, calibration, reference, order; out holds one slot for each band, sos and state at least out.len() x order entries; band_bank_design; set the state and out to 0; band_bank_accumulate; divide each energy by the number of samples; NoValue for a band with no energy; L = 10 log10(E / reference^2).

Range and errors: as band_bank_design, band_bank_accumulate and band_bank_levels.

Source: depends on band_filter, which has no source read.

## weighted_energy_accumulate

Adds the energy of the output of second-order sections to an energy that already exists.

Equation: E += sum (calibration y[n])^2, y = the output of the sections (sos_filter).

Steps: check calibration > 0 and energy finite; for each sample one call of sos_filter for one value, p = y calibration, acc = acc + p p, every value checked finite; the state is kept.

Range and errors: InvalidInput "calibration", "energy"; errors of sos_filter; NoValue on overflow.

Source: a definition of the energy of a signal; this section is the definition.

## recording_total_level

Total level of a recording with a frequency weighting.

Equation: L = 10 log10((1/n) sum p_i^2 / reference^2), p = calibration x the weighted signal.

Steps: check samples, reference > 0; weighting_filter at the sample rate (sets the sections and zeroes the state; sos and state hold 3 entries); Z has no section (the signal is not filtered); weighted_energy_accumulate; NoValue when the energy is 0; mean = energy / n.

Range and errors: InvalidInput "sos", "state", "samples", "reference"; errors of weighting_filter; NoValue for no energy.

Derivation: take the signal that the weighting filter gives (the filter is the function weighting_filter; its own source is separate) and scale it by the calibration, p_i = calibration y_i. The level of the mean square is the definition of the equivalent level (see equivalent_level): L = 10 log10((1 / n) sum p_i^2 / reference^2). The code adds p_i^2 in weighted_energy_accumulate to the energy E and divides E by n; the Z weighting has no section, so y = x. NoValue when E = 0 (the level is minus infinity).

## recording_level_series

Level in dB at each sample with an exponential time weighting.

Equation: m[n] = m[n-1] + g (p[n]^2 - m[n-1]), g = 1 - exp(-1 / (fs tau)); L[n] = 10 log10(m[n] / reference^2); L = -infinity while m = 0.

Steps: check samples, calibration, time_constant, reference, out at least as long as samples; weighting_filter; g = -expm1(-1 / (fs tau)); for each sample one call of sos_filter, p = y calibration, update m, write the level.

Range and errors: InvalidInput with the name; errors of weighting_filter; NoValue on overflow.

Derivation: p[n] = calibration y[n], with y the output of the weighting sections. The mean square follows the first-order low-pass of exponential_mean_squares (its derivation gives the exact step for a held p^2): m[n] = m[n-1] + g (p[n]^2 - m[n-1]), g = 1 - exp(-1 / (fs tau)) = -expm1(-1 / (fs tau)), m[-1] = 0. The level is the definition of a level: L[n] = 10 log10(m[n] / reference^2), minus infinity while m = 0.
