# Methods of the functions of `whole_task`

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

## level_sum_and_distance

Level in dB of several close sources together, at a distance, in one record.

Equation: level_sum = 10 log10(sum 10^(L_i / 10)); attenuation = 20 log10(distance / reference_distance); level = level_sum - attenuation; above_loudest = level_sum - max L_i. All in dB; distances in m.

Derivation: the energy of incoherent sources adds, so the sum level is 10 log10(sum 10^(L_i / 10)) at the reference distance. A point source in a free field spreads its power over a sphere of area 4 pi r^2, so the intensity is proportional to 1 / r^2. The level falls by 10 log10((r / r0)^2) = 20 log10(r / r0).

Steps: check levels, reference_distance, distance in that order; level_sum = db_sum(levels); attenuation = db_from_amplitude_ratio(distance / reference_distance); level = level_sum - attenuation; loudest = first index of the largest level; above_loudest = level_sum - levels[loudest].

Range and errors: levels not empty and finite; both distances finite and > 0, else InvalidInput with the name `levels`, `reference_distance` or `distance`; NoValue when a result is not finite.

Not correct: near a large source, in a room, with a reflecting ground, a wall, wind, or air absorption over long distances, and for equal tones that are coherent.

Uncertain form: with independent inputs, d level_sum / d L_i = w_i = 10^(L_i / 10) / sum 10^(L_j / 10); d attenuation / d distance = 20 / (ln 10 distance); d attenuation / d reference_distance = -20 / (ln 10 reference_distance); the level is the sum minus the attenuation. The standard deviation is the root of the sum of the squared products.

Source: derived here from the definition of the decibel and spherical spreading.
