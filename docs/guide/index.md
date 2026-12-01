# Acoustics how-to guides

Compute sound levels (dB), band frequencies (Hz), room reverberation times (s) and sound insulation with the Rust functions in `ricemath-acoustics`.
Choose a task below; each guide gives a runnable example, input units and ranges, errors, validation results and pitfalls.

## What you can compute

These task groups follow the [README](../../README.md) order.

- [Combine decibel levels and remove background noise](combine-decibel-levels.md): Convert power and amplitude ratios, then compute energy sums, means and differences.
- [Compute sound speed, density and wavelength in dry air](sound-speed-in-dry-air.md): Compute ideal-gas sound speed, density, characteristic impedance and wavelength in SI units.
- [Find fractional-octave band frequencies](fractional-octave-band-frequencies.md): Find exact IEC 61260-1 centres, edges and the band containing a frequency.
- [Compute A, C and Z frequency weightings](a-c-z-frequency-weightings.md): Compute IEC 61672-1 frequency-domain corrections in dB.
- [Compute Leq, SEL and exceedance levels](leq-sel-and-exceedance-levels.md): Compute average pressure energy, sound exposure and nearest-rank Ln statistics.
- [Estimate room reverberation from absorption](room-reverberation-from-absorption.md): Compare Sabine, Eyring and Millington formulas with air attenuation.
- [Measure EDT, T20 and T30 from an impulse response](schroeder-decay-and-reverberation-time.md): Integrate a Schroeder energy decay curve and fit a reverberation time.
- [Compute C50, C80, D50 and centre time](clarity-definition-and-centre-time.md): Split early and late impulse-response energy and find its time centroid.
- [Estimate partition transmission loss and critical frequency](mass-law-and-critical-frequency.md): Compute normal or diffuse mass law and thin-plate coincidence frequency.

## Which function do I need?

| Question or search terms | Functions | Guide |
|---|---|---|
| How do I add dB, average sound levels, or subtract background noise? Power ratio, amplitude ratio, incoherent sources | `db_sum`, `db_mean`, `db_difference`, `db_from_power_ratio`, `db_from_amplitude_ratio`, `power_ratio_from_db`, `amplitude_ratio_from_db` | [Decibel arithmetic](combine-decibel-levels.md) |
| What is the speed of sound at a temperature? Air density, acoustic impedance, wavelength | `speed_of_sound_air`, `air_density`, `characteristic_impedance_air`, `wavelength` | [Dry-air properties](sound-speed-in-dry-air.md) |
| Which octave or third-octave band contains this frequency? Exact mid-band centre and band edges | `band_index`, `band_edges`, `exact_centre_frequency` | [Fractional-octave frequencies](fractional-octave-band-frequencies.md) |
| How do I calculate dB(A), dB(C) or Z weighting at a frequency? A-weighting, C-weighting | `a_weighting`, `c_weighting`, `frequency_weighting` | [Weighting corrections](a-c-z-frequency-weightings.md) |
| How do I get equivalent continuous level, sound exposure level, L10 or L90? Leq, SEL, exceedance percentile | `equivalent_level`, `exposure_level`, `exposure_level_from_leq`, `exceedance_level` | [Levels and exposure](leq-sel-and-exceedance-levels.md) |
| How do I predict room RT60 from surface absorption? Sabine, Eyring, Millington, equivalent absorption area | `absorption_area`, `mean_absorption_coefficient`, `sabine_reverberation_time`, `eyring_reverberation_time`, `millington_reverberation_time` | [Room formulas](room-reverberation-from-absorption.md) |
| How do I measure reverberation from an impulse response? Schroeder integration, energy decay curve, EDT, T20, T30, RT60 | `schroeder_decay`, `decay_time`, `decay_time_between` | [Decay fits](schroeder-decay-and-reverberation-time.md) |
| How do I calculate speech clarity or definition? Music clarity, C50, C80, D50, centre time, center time, energy centroid | `clarity`, `definition`, `centre_time` | [Impulse energy metrics](clarity-definition-and-centre-time.md) |
| How much sound does a wall transmit? Mass law, transmission loss, sound reduction, diffuse incidence, critical or coincidence frequency | `mass_law_normal`, `mass_law_diffuse`, `critical_frequency` | [Partition estimates](mass-law-and-critical-frequency.md) |

All README task groups have pages. For the API inventory, see the [README function index](../../README.md#function-index).
For release limits and excluded methods, see [PLAN.md](../../PLAN.md).
