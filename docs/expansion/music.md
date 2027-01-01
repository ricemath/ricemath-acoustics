# Music arithmetic: function list

This is a catalogue for later implementation, not an implemented API. It contains 60
proposed functions in five parts. All pitches are numbers, not melodies or scores.
Note numbers are caller-defined coordinates, not a claim of MIDI conformance.
No pitch reference is built in. Numerical examples using 440 Hz supply it as input.

## Conventions and independent checks

Every real input must be finite. Positive means strictly greater than zero. Integer
inputs have the stated bounds; real-valued note coordinates permit fractional notes.
SI units are used. Ratios, cents, counts and note coordinates are dimensionless unless
a musical unit is explicitly named. log2(x) = ln(x)/ln(2); floor is toward negative
infinity. An octave is defined here as a frequency ratio of 2; a cent is 1/1200 octave.
The integers 12 and 1200 in examples are choices of coordinate system, not fitted data.

For every block, Errors includes all nonfinite inputs, every violation of an input
range or a cross-input condition, and an unrepresentable result. A positive result
rounded to zero is unrepresentable. An exact zero is permitted where stated. Inputs
are checked in the listed order. Later implementations use InvalidInput for argument
errors and NoValue for an unrepresentable result, following the existing core API.
Arithmetic should avoid intermediate overflow when the final result is representable.

Each worked value below was evaluated in Python binary64 arithmetic and independently
with mpmath 1.3.0 at 60 decimal digits. The check expression is algebraically rearranged
where useful; powers and logarithms use the exponential and natural logarithm route.
The printed results and check results are rounded to 12 significant digits; integers
are exact when the stated operations are exact. No generated fixture is introduced.
Example inputs use the parameter order and names printed in each block. Tuple results
use that same printed order. Each check expression uses the same input values.

The definitions and derivations below are written here; no external source, table,
historical claim or fitted constant is needed for the admitted functions. The ideal
wave models are explicit mathematical assumptions, not empirical instrument models.

## Already here

- `air::wavelength(speed, frequency)` in `src/air.rs`: speed/frequency in metres.
- `air::speed_of_sound_air` and `air::speed_of_sound_humid_air` supply sound speed;
  the pipe functions below take speed from the caller and do not repeat these models.
- `bands::exact_centre_frequency`, `band_edges` and `band_index` in `src/bands.rs`
  already provide acoustic fractional-octave bands. Their base-10 band convention is
  distinct from the exact factor-of-two octave used for musical pitch here.
- `db::db_from_power_ratio`, `db_from_amplitude_ratio`, `power_ratio_from_db` and
  `amplitude_ratio_from_db` in `src/db.rs` already handle level/ratio conversions.
- `room::rectangular_mode_frequency` in `src/room.rs` handles rectangular room modes;
  no duplicate room-mode function is proposed here.
- `levels::equivalent_level`, `exposure_level`, `exposure_level_from_leq` and
  `loudness::programme_loudness` already measure level or loudness, not musical pitch.

These names were checked against `src/` and `docs/pages/functions.md`. Existing numeric
forms and uncertainty forms remain attached to their existing functions.

## Part 1: Note coordinates and equal temperament

### equal_temperament_ratio

- Input: distance; unit: steps; range: any finite real.
- Input: steps; unit: steps/octave; range: integer in [1, 2147483647].

Result: positive frequency ratio.
Formula: ratio = 2^(distance/steps).
Errors: common errors above; none beyond the common errors.
Derivation: By definition steps equal intervals multiply to 2; taking a steps-th root and raising it to distance gives the ratio.

- Worked: distance=0, steps=12 -> 1; check: exp(ln(2)*distance/steps) = 1.0.
- Worked: distance=12, steps=12 -> 2; check: exp(ln(2)*distance/steps) = 2.0.
- Worked: distance=-12, steps=12 -> 0.5; check: exp(ln(2)*distance/steps) = 0.5.

### equal_temperament_steps

- Input: ratio; unit: dimensionless; range: finite > 0.
- Input: steps; unit: steps/octave; range: integer in [1, 2147483647].

Result: signed distance in steps.
Formula: distance = steps*log2(ratio).
Errors: common errors above; none beyond the common errors.
Derivation: Take logarithms of ratio = 2^(distance/steps) and solve for distance.

- Worked: ratio=1, steps=12 -> 0; check: ln(ratio)/(ln(2)/steps) = 0.0.
- Worked: ratio=2, steps=12 -> 12; check: ln(ratio)/(ln(2)/steps) = 12.0.
- Worked: ratio=0.5, steps=24 -> -24; check: ln(ratio)/(ln(2)/steps) = -24.0.

### note_frequency

- Input: note; unit: note coordinates; range: any finite real.
- Input: reference_note; unit: note coordinates; range: any finite real.
- Input: reference; unit: Hz; range: finite > 0.
- Input: steps; unit: steps/octave; range: integer in [1, 2147483647].

Result: positive frequency in Hz.
Formula: frequency = reference*2^((note-reference_note)/steps).
Errors: common errors above; none beyond the common errors.
Derivation: An equal-temperament step multiplies frequency by 2^(1/steps); multiply the reference by the required step ratio.

- Worked: note=69, reference_note=69, reference=440, steps=12 -> 440; check: exp(ln(reference)+(note-reference_note)*ln(2)/steps) = 440.0.
- Worked: note=81, reference_note=69, reference=440, steps=12 -> 880; check: exp(ln(reference)+(note-reference_note)*ln(2)/steps) = 880.0.
- Worked: note=57, reference_note=69, reference=440, steps=12 -> 220; check: exp(ln(reference)+(note-reference_note)*ln(2)/steps) = 220.0.

### frequency_note_number

- Input: frequency; unit: Hz; range: finite > 0.
- Input: reference_note; unit: note coordinates; range: any finite real.
- Input: reference; unit: Hz; range: finite > 0.
- Input: steps; unit: steps/octave; range: integer in [1, 2147483647].

Result: real note coordinate.
Formula: note = reference_note + steps*log2(frequency/reference).
Errors: common errors above; none beyond the common errors.
Derivation: Divide by the reference and take logarithms to invert note_frequency.

- Worked: frequency=440, reference_note=69, reference=440, steps=12 -> 69; check: reference_note+(ln(frequency)-ln(reference))/(ln(2)/steps) = 69.0.
- Worked: frequency=880, reference_note=69, reference=440, steps=12 -> 81; check: reference_note+(ln(frequency)-ln(reference))/(ln(2)/steps) = 81.0.
- Worked: frequency=220, reference_note=69, reference=440, steps=12 -> 57; check: reference_note+(ln(frequency)-ln(reference))/(ln(2)/steps) = 57.0.

### transpose_frequency

- Input: frequency; unit: Hz; range: finite > 0.
- Input: distance; unit: steps; range: any finite real.
- Input: steps; unit: steps/octave; range: integer in [1, 2147483647].

Result: positive transposed frequency in Hz.
Formula: result = frequency*2^(distance/steps).
Errors: common errors above; none beyond the common errors.
Derivation: Frequency ratios multiply on transposition; use distance equal steps above the supplied frequency.

- Worked: frequency=440, distance=12, steps=12 -> 880; check: exp(ln(frequency)+ln(2)*distance/steps) = 880.0.
- Worked: frequency=440, distance=-12, steps=12 -> 220; check: exp(ln(frequency)+ln(2)*distance/steps) = 220.0.
- Worked: frequency=300, distance=0, steps=19 -> 300; check: exp(ln(frequency)+ln(2)*distance/steps) = 300.0.

### nearest_note_number

- Input: frequency; unit: Hz; range: finite > 0.
- Input: reference_note; unit: note coordinates; range: any finite real.
- Input: reference; unit: Hz; range: finite > 0.
- Input: steps; unit: steps/octave; range: integer in [1, 2147483647].

Result: integer-valued note coordinate as a real number.
Formula: x = reference_note + steps*log2(frequency/reference); result = floor(x+1/2).
Errors: common errors above; none beyond the common errors.
Derivation: Select the closest integer grid point; adding one half before floor makes exact ties go toward positive infinity.

- Worked: frequency=440, reference_note=69, reference=440, steps=12 -> 69; check: floor(reference_note+steps*(ln(frequency)-ln(reference))/ln(2)+1/2) = 69.0.
- Worked: frequency=880, reference_note=69, reference=440, steps=12 -> 81; check: floor(reference_note+steps*(ln(frequency)-ln(reference))/ln(2)+1/2) = 81.0.
- Worked: frequency=220, reference_note=69, reference=440, steps=12 -> 57; check: floor(reference_note+steps*(ln(frequency)-ln(reference))/ln(2)+1/2) = 57.0.

### note_detuning_cents

- Input: frequency; unit: Hz; range: finite > 0.
- Input: reference_note; unit: note coordinates; range: any finite real.
- Input: reference; unit: Hz; range: finite > 0.
- Input: steps; unit: steps/octave; range: integer in [1, 2147483647].

Result: signed cents above the nearest note.
Formula: x = reference_note + steps*log2(frequency/reference); result = (x-floor(x+1/2))*1200/steps.
Errors: common errors above; none beyond the common errors.
Derivation: One grid step is 1200/steps cents; multiply the residual from the nearest integer by this amount. Exact ties select the upper note and return negative detuning.

- Worked: frequency=440, reference_note=69, reference=440, steps=12 -> 0; check: 100*((69+12*(ln(440)-ln(440))/ln(2))-floor((69+12*(ln(440)-ln(440))/ln(2))+1/2)) = 0.0.
- Worked: frequency=445, reference_note=69, reference=440, steps=12 -> 19.5621747949; check: 100*((69+12*(ln(445)-ln(440))/ln(2))-floor((69+12*(ln(445)-ln(440))/ln(2))+1/2)) = 19.5621747949.
- Worked: frequency=435, reference_note=69, reference=440, steps=12 -> -19.7857473463; check: 100*((69+12*(ln(435)-ln(440))/ln(2))-floor((69+12*(ln(435)-ln(440))/ln(2))+1/2)) = -19.7857473463.

### pitch_class

- Input: note; unit: integer note coordinate; range: integer in [-2147483648, 2147483647].
- Input: steps; unit: steps/octave; range: integer in [1, 2147483647].
- Input: origin; unit: integer note coordinate; range: integer in [-2147483648, 2147483647].

Result: integer class in [0, steps-1].
Formula: class = note-origin-steps*floor((note-origin)/steps).
Errors: common errors above; none beyond the common errors.
Derivation: Euclidean division leaves a nonnegative remainder, including for notes below origin; class zero begins each octave.

- Worked: note=60, steps=12, origin=0 -> 0; check: note-origin-steps*floor((note-origin)/steps) = 0.0.
- Worked: note=-1, steps=12, origin=0 -> 11; check: note-origin-steps*floor((note-origin)/steps) = 11.0.
- Worked: note=70, steps=12, origin=1 -> 9; check: note-origin-steps*floor((note-origin)/steps) = 9.0.

### note_octave

- Input: note; unit: integer note coordinate; range: integer in [-2147483648, 2147483647].
- Input: steps; unit: steps/octave; range: integer in [1, 2147483647].
- Input: origin; unit: integer note coordinate; range: integer in [-2147483648, 2147483647].

Result: integer octave coordinate.
Formula: octave = floor((note-origin)/steps).
Errors: common errors above; none beyond the common errors.
Derivation: Euclidean division counts complete octaves relative to origin. Origin is the first note of octave zero; no instrument numbering convention is implied.

- Worked: note=60, steps=12, origin=0 -> 5; check: floor((note-origin)*(1/steps)) = 5.0.
- Worked: note=-1, steps=12, origin=0 -> -1; check: floor((note-origin)*(1/steps)) = -1.0.
- Worked: note=70, steps=12, origin=1 -> 5; check: floor((note-origin)*(1/steps)) = 5.0.

### octave_note_number

- Input: octave; unit: octaves; range: integer in [-2147483648, 2147483647].
- Input: class_index; unit: steps; range: integer in [0, steps-1].
- Input: steps; unit: steps/octave; range: integer in [1, 2147483647].
- Input: origin; unit: integer note coordinate; range: integer in [-2147483648, 2147483647].

Result: integer-valued note coordinate as a real number.
Formula: note = origin + octave*steps + class_index.
Errors: common errors above; none beyond the common errors.
Derivation: Invert the quotient and remainder decomposition used by pitch_class and note_octave.

- Worked: octave=5, class_index=0, steps=12, origin=0 -> 60; check: (origin+class_index)+steps*octave = 60.0.
- Worked: octave=-1, class_index=11, steps=12, origin=0 -> -1; check: (origin+class_index)+steps*octave = -1.0.
- Worked: octave=5, class_index=9, steps=12, origin=1 -> 70; check: (origin+class_index)+steps*octave = 70.0.

### reference_pitch_frequency

- Input: frequency; unit: Hz; range: finite > 0.
- Input: note; unit: note coordinates; range: any finite real.
- Input: reference_note; unit: note coordinates; range: any finite real.
- Input: steps; unit: steps/octave; range: integer in [1, 2147483647].

Result: positive reference frequency in Hz.
Formula: reference = frequency*2^((reference_note-note)/steps).
Errors: common errors above; none beyond the common errors.
Derivation: Solve the note_frequency equation for its reference, so a measured note can calibrate a tuning grid.

- Worked: frequency=440, note=69, reference_note=69, steps=12 -> 440; check: exp(ln(frequency)-(note-reference_note)*ln(2)/steps) = 440.0.
- Worked: frequency=880, note=81, reference_note=69, steps=12 -> 440; check: exp(ln(frequency)-(note-reference_note)*ln(2)/steps) = 440.0.
- Worked: frequency=220, note=57, reference_note=69, steps=12 -> 440; check: exp(ln(frequency)-(note-reference_note)*ln(2)/steps) = 440.0.

### equal_temperament_step_cents

- Input: steps; unit: steps/octave; range: integer in [1, 2147483647].

Result: positive size of one step in cents.
Formula: result = 1200/steps.
Errors: common errors above; none beyond the common errors.
Derivation: The steps equal intervals partition one octave of 1200 cents.

- Worked: steps=12 -> 100; check: (12/steps)*100 = 100.0.
- Worked: steps=24 -> 50; check: (12/steps)*100 = 50.0.
- Worked: steps=19 -> 63.1578947368; check: (12/steps)*100 = 63.1578947368.

## Part 2: Harmonic, just, Pythagorean and meantone ratios

### harmonic_frequency

- Input: fundamental; unit: Hz; range: finite > 0.
- Input: harmonic; unit: count; range: integer in [1, 2147483647].

Result: positive harmonic frequency in Hz.
Formula: frequency = harmonic*fundamental.
Errors: common errors above; none beyond the common errors.
Derivation: A harmonic is defined to complete an integer harmonic cycles per fundamental period.

- Worked: fundamental=100, harmonic=1 -> 100; check: harmonic/(1/fundamental) = 100.0.
- Worked: fundamental=100, harmonic=3 -> 300; check: harmonic/(1/fundamental) = 300.0.
- Worked: fundamental=220, harmonic=2 -> 440; check: harmonic/(1/fundamental) = 440.0.

### harmonic_interval_ratio

- Input: upper; unit: harmonic count; range: integer in [1, 2147483647].
- Input: lower; unit: harmonic count; range: integer in [1, 2147483647].

Result: positive frequency ratio, possibly below 1.
Formula: ratio = upper/lower.
Errors: common errors above; none beyond the common errors.
Derivation: Divide two harmonic frequencies of the same fundamental; the fundamental cancels. Upper and lower label the numerator and denominator, not an ordering constraint.

- Worked: upper=3, lower=2 -> 1.5; check: (upper*2)/(lower*2) = 1.5.
- Worked: upper=5, lower=4 -> 1.25; check: (upper*2)/(lower*2) = 1.25.
- Worked: upper=2, lower=3 -> 0.666666666667; check: (upper*2)/(lower*2) = 0.666666666667.

### just_interval_ratio

- Input: numerator; unit: count; range: integer in [1, 2147483647].
- Input: denominator; unit: count; range: integer in [1, 2147483647].

Result: positive rational frequency ratio.
Formula: ratio = numerator/denominator.
Errors: common errors above; none beyond the common errors.
Derivation: A just interval is defined here by a caller-supplied pair of positive harmonic counts. No named-interval lookup table is implied.

- Worked: numerator=3, denominator=2 -> 1.5; check: 1/(denominator/numerator) = 1.5.
- Worked: numerator=5, denominator=4 -> 1.25; check: 1/(denominator/numerator) = 1.25.
- Worked: numerator=6, denominator=5 -> 1.2; check: 1/(denominator/numerator) = 1.2.

### just_interval_frequency

- Input: fundamental; unit: Hz; range: finite > 0.
- Input: numerator; unit: count; range: integer in [1, 2147483647].
- Input: denominator; unit: count; range: integer in [1, 2147483647].

Result: positive tuned frequency in Hz.
Formula: frequency = fundamental*numerator/denominator.
Errors: common errors above; none beyond the common errors.
Derivation: Multiply the base frequency by the supplied rational interval; common factors may be cancelled before evaluation.

- Worked: fundamental=440, numerator=3, denominator=2 -> 660; check: fundamental/(denominator/numerator) = 660.0.
- Worked: fundamental=440, numerator=5, denominator=4 -> 550; check: fundamental/(denominator/numerator) = 550.0.
- Worked: fundamental=300, numerator=6, denominator=5 -> 360; check: fundamental/(denominator/numerator) = 360.0.

### pythagorean_interval_ratio

- Input: fifths; unit: count; range: integer in [-2147483648, 2147483647].
- Input: octaves_down; unit: count; range: integer in [-2147483648, 2147483647].

Result: positive interval ratio.
Formula: ratio = (3/2)^fifths / 2^octaves_down.
Errors: common errors above; none beyond the common errors.
Derivation: Define a pure fifth by harmonics 3 and 2. Stack fifths by multiplication and lower by the caller-specified number of octaves. Negative counts reverse either operation.

- Worked: fifths=1, octaves_down=0 -> 1.5; check: exp(fifths*ln(3)-(fifths+octaves_down)*ln(2)) = 1.5.
- Worked: fifths=2, octaves_down=1 -> 1.125; check: exp(fifths*ln(3)-(fifths+octaves_down)*ln(2)) = 1.125.
- Worked: fifths=-1, octaves_down=-1 -> 1.33333333333; check: exp(fifths*ln(3)-(fifths+octaves_down)*ln(2)) = 1.33333333333.

### pythagorean_frequency

- Input: fundamental; unit: Hz; range: finite > 0.
- Input: fifths; unit: count; range: integer in [-2147483648, 2147483647].
- Input: octaves_down; unit: count; range: integer in [-2147483648, 2147483647].

Result: positive tuned frequency in Hz.
Formula: frequency = fundamental*(3/2)^fifths / 2^octaves_down.
Errors: common errors above; none beyond the common errors.
Derivation: Apply the defined pure-fifth stack to the caller reference; octave placement remains an explicit input.

- Worked: fundamental=440, fifths=1, octaves_down=0 -> 660; check: exp(ln(fundamental)+fifths*ln(3)-(fifths+octaves_down)*ln(2)) = 660.0.
- Worked: fundamental=440, fifths=2, octaves_down=1 -> 495; check: exp(ln(fundamental)+fifths*ln(3)-(fifths+octaves_down)*ln(2)) = 495.0.
- Worked: fundamental=300, fifths=-1, octaves_down=-1 -> 400; check: exp(ln(fundamental)+fifths*ln(3)-(fifths+octaves_down)*ln(2)) = 400.0.

### pythagorean_comma_ratio

- Input: commas; unit: signed comma count; range: any finite real.

Result: positive interval ratio.
Formula: ratio = (531441/524288)^commas.
Errors: common errors above; none beyond the common errors.
Derivation: Twelve pure fifths relative to seven octaves leave (3/2)^12/2^7 = 3^12/2^19 = 531441/524288. Repeating this closure multiplies its ratio; a signed fractional number of closures is defined by interpolation in logarithmic pitch.

- Worked: commas=-1 -> 0.986540368545; check: exp(commas*ln(531441/524288)) = 0.986540368545.
- Worked: commas=0 -> 1; check: exp(commas*ln(531441/524288)) = 1.0.
- Worked: commas=1 -> 1.01364326477; check: exp(commas*ln(531441/524288)) = 1.01364326477.

### syntonic_comma_ratio

- Input: commas; unit: signed comma count; range: any finite real.

Result: positive interval ratio.
Formula: ratio = (81/80)^commas.
Errors: common errors above; none beyond the common errors.
Derivation: Four pure fifths lowered two octaves give 81/64. Dividing this by the just third 5/4 gives 81/80. Stacking commas multiplies this ratio; fractional commas are defined by interpolation in logarithmic pitch.

- Worked: commas=-1 -> 0.987654320988; check: exp(commas*ln(81/80)) = 0.987654320988.
- Worked: commas=0 -> 1; check: exp(commas*ln(81/80)) = 1.0.
- Worked: commas=1 -> 1.0125; check: exp(commas*ln(81/80)) = 1.0125.

### meantone_fifth_ratio

- Input: tempering; unit: fraction of syntonic comma; range: finite in [0, 1].

Result: positive tempered fifth ratio.
Formula: fifth = (3/2)*(81/80)^(-tempering).
Errors: common errors above; none beyond the common errors.
Derivation: Remove the chosen fraction of the syntonic comma in logarithmic pitch from a pure fifth. At tempering=1/4, four fifths lowered two octaves give 5/4 exactly; this defines the meantone family used here.

- Worked: tempering=0 -> 1.5; check: exp(ln(3/2)-tempering*ln(81/80)) = 1.5.
- Worked: tempering=0.25 -> 1.49534878122; check: exp(ln(3/2)-tempering*ln(81/80)) = 1.49534878122.
- Worked: tempering=0.5 -> 1.490711985; check: exp(ln(3/2)-tempering*ln(81/80)) = 1.490711985.

### meantone_interval_ratio

- Input: fifths; unit: count; range: integer in [-2147483648, 2147483647].
- Input: octaves_down; unit: count; range: integer in [-2147483648, 2147483647].
- Input: tempering; unit: fraction of syntonic comma; range: finite in [0, 1].

Result: positive interval ratio.
Formula: ratio = ((3/2)*(81/80)^(-tempering))^fifths / 2^octaves_down.
Errors: common errors above; none beyond the common errors.
Derivation: Stack the defined tempered fifth and apply explicit octave displacement. No wolf-interval assignment or note spelling is supplied.

- Worked: fifths=1, octaves_down=0, tempering=0 -> 1.5; check: exp(fifths*(ln(3/2)-tempering*ln(81/80))-octaves_down*ln(2)) = 1.5.
- Worked: fifths=4, octaves_down=2, tempering=0.25 -> 1.25; check: exp(fifths*(ln(3/2)-tempering*ln(81/80))-octaves_down*ln(2)) = 1.25.
- Worked: fifths=0, octaves_down=1, tempering=0.5 -> 0.5; check: exp(fifths*(ln(3/2)-tempering*ln(81/80))-octaves_down*ln(2)) = 0.5.

### meantone_frequency

- Input: fundamental; unit: Hz; range: finite > 0.
- Input: fifths; unit: count; range: integer in [-2147483648, 2147483647].
- Input: octaves_down; unit: count; range: integer in [-2147483648, 2147483647].
- Input: tempering; unit: fraction of syntonic comma; range: finite in [0, 1].

Result: positive tuned frequency in Hz.
Formula: frequency = fundamental*((3/2)*(81/80)^(-tempering))^fifths / 2^octaves_down.
Errors: common errors above; none beyond the common errors.
Derivation: Multiply the reference by the meantone stack; the caller chooses the chain position and octave instead of a hidden tuning table.

- Worked: fundamental=440, fifths=1, octaves_down=0, tempering=0 -> 660; check: exp(ln(fundamental)+fifths*(ln(3/2)-tempering*ln(81/80))-octaves_down*ln(2)) = 660.0.
- Worked: fundamental=440, fifths=4, octaves_down=2, tempering=0.25 -> 550; check: exp(ln(fundamental)+fifths*(ln(3/2)-tempering*ln(81/80))-octaves_down*ln(2)) = 550.0.
- Worked: fundamental=300, fifths=0, octaves_down=1, tempering=0.5 -> 150; check: exp(ln(fundamental)+fifths*(ln(3/2)-tempering*ln(81/80))-octaves_down*ln(2)) = 150.0.

### octave_reduced_ratio

- Input: ratio; unit: dimensionless; range: finite > 0.

Result: ratio in [1, 2).
Formula: result = ratio / 2^floor(log2(ratio)).
Errors: common errors above; none beyond the common errors.
Derivation: Choose the integer octave displacement whose removal leaves a ratio from unison inclusive to octave exclusive. Exact powers of two map to 1.

- Worked: ratio=3 -> 1.5; check: exp(ln(ratio)-floor(ln(ratio)/ln(2))*ln(2)) = 1.5.
- Worked: ratio=0.75 -> 1.5; check: exp(ln(ratio)-floor(ln(ratio)/ln(2))*ln(2)) = 1.5.
- Worked: ratio=4 -> 1; check: exp(ln(ratio)-floor(ln(ratio)/ln(2))*ln(2)) = 1.0.

## Part 3: Intervals in cents

### cents_from_ratio

- Input: ratio; unit: dimensionless; range: finite > 0.

Result: signed interval in cents.
Formula: cents = 1200*log2(ratio).
Errors: common errors above; none beyond the common errors.
Derivation: Take the octave logarithm of a ratio and multiply by the defined 1200 cents per octave.

- Worked: ratio=1 -> 0; check: ln(ratio)/(ln(2)/1200) = 0.0.
- Worked: ratio=2 -> 1200; check: ln(ratio)/(ln(2)/1200) = 1200.0.
- Worked: ratio=1.5 -> 701.955000865; check: ln(ratio)/(ln(2)/1200) = 701.955000865.

### ratio_from_cents

- Input: cents; unit: cents; range: any finite real.

Result: positive frequency ratio.
Formula: ratio = 2^(cents/1200).
Errors: common errors above; none beyond the common errors.
Derivation: Invert cents_from_ratio by exponentiation; negative cents produce ratios below 1.

- Worked: cents=0 -> 1; check: exp(cents*ln(2)/1200) = 1.0.
- Worked: cents=1200 -> 2; check: exp(cents*ln(2)/1200) = 2.0.
- Worked: cents=-1200 -> 0.5; check: exp(cents*ln(2)/1200) = 0.5.

### frequency_interval_cents

- Input: frequency; unit: Hz; range: finite > 0.
- Input: reference; unit: Hz; range: finite > 0.

Result: signed interval in cents.
Formula: cents = 1200*log2(frequency/reference).
Errors: common errors above; none beyond the common errors.
Derivation: Form the frequency ratio and express its octave logarithm in cents. This measures pitch distance rather than sound level.

- Worked: frequency=440, reference=440 -> 0; check: 1200*(ln(frequency)-ln(reference))/ln(2) = 0.0.
- Worked: frequency=880, reference=440 -> 1200; check: 1200*(ln(frequency)-ln(reference))/ln(2) = 1200.0.
- Worked: frequency=660, reference=440 -> 701.955000865; check: 1200*(ln(frequency)-ln(reference))/ln(2) = 701.955000865.

### shift_frequency_cents

- Input: frequency; unit: Hz; range: finite > 0.
- Input: cents; unit: cents; range: any finite real.

Result: positive shifted frequency in Hz.
Formula: result = frequency*2^(cents/1200).
Errors: common errors above; none beyond the common errors.
Derivation: A cent offset specifies a multiplicative ratio; apply that ratio to the supplied frequency.

- Worked: frequency=440, cents=0 -> 440; check: exp(ln(frequency)+cents*ln(2)/1200) = 440.0.
- Worked: frequency=440, cents=1200 -> 880; check: exp(ln(frequency)+cents*ln(2)/1200) = 880.0.
- Worked: frequency=440, cents=-1200 -> 220; check: exp(ln(frequency)+cents*ln(2)/1200) = 220.0.

### interval_fraction_cents

- Input: cents; unit: cents; range: any finite real.
- Input: divisions; unit: count; range: integer in [1, 2147483647].

Result: signed size of one equal subdivision in cents.
Formula: result = cents/divisions.
Errors: common errors above; none beyond the common errors.
Derivation: Equal pitch subdivisions have equal logarithmic distances; divide the total cents by the number of subdivisions.

- Worked: cents=1200, divisions=12 -> 100; check: cents*(1/divisions) = 100.0.
- Worked: cents=700, divisions=2 -> 350; check: cents*(1/divisions) = 350.0.
- Worked: cents=-1200, divisions=3 -> -400; check: cents*(1/divisions) = -400.0.

### octave_reduced_cents

- Input: cents; unit: cents; range: any finite real.

Result: interval in [0, 1200) cents.
Formula: result = cents-1200*floor(cents/1200).
Errors: common errors above; none beyond the common errors.
Derivation: Subtract complete octaves using Euclidean reduction; negative intervals are lifted into the first octave.

- Worked: cents=1300 -> 100; check: 1200*(cents/1200-floor(cents/1200)) = 100.0.
- Worked: cents=-100 -> 1100; check: 1200*(cents/1200-floor(cents/1200)) = 1100.0.
- Worked: cents=2400 -> 0; check: 1200*(cents/1200-floor(cents/1200)) = 0.0.

### interval_octave_displacement

- Input: cents; unit: cents; range: any finite real.

Result: integer-valued octave count as a real number.
Formula: result = floor(cents/1200).
Errors: common errors above; none beyond the common errors.
Derivation: The quotient in the octave reduction gives the number of full octaves removed; floor preserves the half-open remainder convention for negative intervals.

- Worked: cents=1300 -> 1; check: floor(cents*(1/1200)) = 1.0.
- Worked: cents=-100 -> -1; check: floor(cents*(1/1200)) = -1.0.
- Worked: cents=2400 -> 2; check: floor(cents*(1/1200)) = 2.0.

### equal_steps_from_cents

- Input: cents; unit: cents; range: any finite real.
- Input: steps; unit: steps/octave; range: integer in [1, 2147483647].

Result: signed distance in equal-temperament steps.
Formula: distance = cents*steps/1200.
Errors: common errors above; none beyond the common errors.
Derivation: Each equal step occupies 1200/steps cents; divide the interval by this step size.

- Worked: cents=100, steps=12 -> 1; check: cents/(1200/steps) = 1.0.
- Worked: cents=1200, steps=19 -> 19; check: cents/(1200/steps) = 19.0.
- Worked: cents=-50, steps=24 -> -1; check: cents/(1200/steps) = -1.0.

### cents_from_equal_steps

- Input: distance; unit: steps; range: any finite real.
- Input: steps; unit: steps/octave; range: integer in [1, 2147483647].

Result: signed interval in cents.
Formula: cents = distance*1200/steps.
Errors: common errors above; none beyond the common errors.
Derivation: Multiply the number of equal steps by 1200/steps cents per step.

- Worked: distance=1, steps=12 -> 100; check: (distance/steps)*1200 = 100.0.
- Worked: distance=19, steps=19 -> 1200; check: (distance/steps)*1200 = 1200.0.
- Worked: distance=-1, steps=24 -> -50; check: (distance/steps)*1200 = -50.0.

### tuning_error_cents

- Input: actual_ratio; unit: dimensionless; range: finite > 0.
- Input: target_ratio; unit: dimensionless; range: finite > 0.

Result: signed tuning error in cents.
Formula: error = 1200*log2(actual_ratio/target_ratio).
Errors: common errors above; none beyond the common errors.
Derivation: Subtract the target logarithmic interval from the actual interval; logarithm subtraction equals the logarithm of their quotient.

- Worked: actual_ratio=1.5, target_ratio=1.5 -> 0; check: 1200*(ln(actual_ratio)-ln(target_ratio))/ln(2) = 0.0.
- Worked: actual_ratio=2, target_ratio=1 -> 1200; check: 1200*(ln(actual_ratio)-ln(target_ratio))/ln(2) = 1200.0.
- Worked: actual_ratio=1.265625, target_ratio=1.25 -> 21.5062895967; check: 1200*(ln(actual_ratio)-ln(target_ratio))/ln(2) = 21.5062895967.

## Part 4: Tempo, note durations and delay times

### beat_duration

- Input: tempo; unit: beats/minute; range: finite > 0.

Result: positive duration in seconds.
Formula: seconds = 60/tempo.
Errors: common errors above; none beyond the common errors.
Derivation: A minute is 60 seconds by unit definition; divide by beats per minute to get seconds per beat.

- Worked: tempo=60 -> 1; check: 1/(tempo/60) = 1.0.
- Worked: tempo=120 -> 0.5; check: 1/(tempo/60) = 0.5.
- Worked: tempo=90 -> 0.666666666667; check: 1/(tempo/60) = 0.666666666667.

### tempo_from_beat_duration

- Input: seconds; unit: seconds/beat; range: finite > 0.

Result: positive tempo in beats/minute.
Formula: tempo = 60/seconds.
Errors: common errors above; none beyond the common errors.
Derivation: Invert seconds per beat and multiply by 60 seconds per minute.

- Worked: seconds=1 -> 60; check: (1/seconds)*60 = 60.0.
- Worked: seconds=0.5 -> 120; check: (1/seconds)*60 = 120.0.
- Worked: seconds=2 -> 30; check: (1/seconds)*60 = 30.0.

### note_duration

- Input: tempo; unit: beats/minute; range: finite > 0.
- Input: beat_denominator; unit: inverse whole-note fraction; range: integer in [1, 2147483647].
- Input: note_denominator; unit: inverse whole-note fraction; range: integer in [1, 2147483647].

Result: positive duration in seconds.
Formula: seconds = (60/tempo)*(beat_denominator/note_denominator).
Errors: common errors above; none beyond the common errors.
Derivation: A note is 1/note_denominator whole note and a tempo beat is 1/beat_denominator whole note; their quotient counts tempo beats.

- Worked: tempo=120, beat_denominator=4, note_denominator=4 -> 0.5; check: (60*beat_denominator)/(tempo*note_denominator) = 0.5.
- Worked: tempo=120, beat_denominator=4, note_denominator=8 -> 0.25; check: (60*beat_denominator)/(tempo*note_denominator) = 0.25.
- Worked: tempo=60, beat_denominator=8, note_denominator=4 -> 2; check: (60*beat_denominator)/(tempo*note_denominator) = 2.0.

### dotted_note_duration

- Input: tempo; unit: beats/minute; range: finite > 0.
- Input: beat_denominator; unit: inverse whole-note fraction; range: integer in [1, 2147483647].
- Input: note_denominator; unit: inverse whole-note fraction; range: integer in [1, 2147483647].
- Input: dots; unit: count; range: integer in [0, 31].

Result: positive duration in seconds.
Formula: seconds = (60/tempo)*(beat_denominator/note_denominator)*(2-2^(-dots)).
Errors: common errors above; none beyond the common errors.
Derivation: Define each dot as half of the preceding added duration. The finite geometric sum 1+1/2+...+1/2^dots is 2-2^(-dots); zero dots leave the note unchanged.

- Worked: tempo=120, beat_denominator=4, note_denominator=4, dots=0 -> 0.5; check: (60*beat_denominator/(tempo*note_denominator))*(2-exp(-dots*ln(2))) = 0.5.
- Worked: tempo=120, beat_denominator=4, note_denominator=4, dots=1 -> 0.75; check: (60*beat_denominator/(tempo*note_denominator))*(2-exp(-dots*ln(2))) = 0.75.
- Worked: tempo=120, beat_denominator=4, note_denominator=4, dots=2 -> 0.875; check: (60*beat_denominator/(tempo*note_denominator))*(2-exp(-dots*ln(2))) = 0.875.

### tuplet_note_duration

- Input: tempo; unit: beats/minute; range: finite > 0.
- Input: beat_denominator; unit: inverse whole-note fraction; range: integer in [1, 2147483647].
- Input: note_denominator; unit: inverse whole-note fraction; range: integer in [1, 2147483647].
- Input: played; unit: note count; range: integer in [1, 2147483647].
- Input: normal; unit: note count; range: integer in [1, 2147483647].

Result: positive duration of one tuplet member in seconds.
Formula: seconds = (60/tempo)*(beat_denominator/note_denominator)*normal/played.
Errors: common errors above; none beyond the common errors.
Derivation: Define played equal notes to occupy normal ordinary-note durations; dividing that span by played gives each member duration.

- Worked: tempo=120, beat_denominator=4, note_denominator=8, played=3, normal=2 -> 0.166666666667; check: 60*beat_denominator*normal/(tempo*note_denominator*played) = 0.166666666667.
- Worked: tempo=120, beat_denominator=4, note_denominator=8, played=5, normal=4 -> 0.2; check: 60*beat_denominator*normal/(tempo*note_denominator*played) = 0.2.
- Worked: tempo=60, beat_denominator=4, note_denominator=4, played=2, normal=3 -> 1.5; check: 60*beat_denominator*normal/(tempo*note_denominator*played) = 1.5.

### duration_in_beats

- Input: seconds; unit: s; range: finite >= 0.
- Input: tempo; unit: beats/minute; range: finite > 0.

Result: nonnegative count of tempo beats.
Formula: beats = seconds*tempo/60.
Errors: common errors above; none beyond the common errors.
Derivation: Multiply elapsed seconds by beats per second; exact zero duration gives zero beats.

- Worked: seconds=0, tempo=120 -> 0; check: seconds/(60/tempo) = 0.0.
- Worked: seconds=1, tempo=120 -> 2; check: seconds/(60/tempo) = 2.0.
- Worked: seconds=3, tempo=60 -> 3; check: seconds/(60/tempo) = 3.0.

### beats_to_duration

- Input: beats; unit: tempo beats; range: finite >= 0.
- Input: tempo; unit: beats/minute; range: finite > 0.

Result: nonnegative duration in seconds.
Formula: seconds = beats*60/tempo.
Errors: common errors above; none beyond the common errors.
Derivation: Multiply beat count by seconds per beat; zero beats have zero duration.

- Worked: beats=0, tempo=120 -> 0; check: beats/(tempo/60) = 0.0.
- Worked: beats=4, tempo=120 -> 2; check: beats/(tempo/60) = 2.0.
- Worked: beats=3, tempo=90 -> 2; check: beats/(tempo/60) = 2.0.

### bar_duration

- Input: tempo; unit: beats/minute; range: finite > 0.
- Input: beat_denominator; unit: inverse whole-note fraction; range: integer in [1, 2147483647].
- Input: meter_numerator; unit: notes/bar; range: integer in [1, 2147483647].
- Input: meter_denominator; unit: inverse whole-note fraction; range: integer in [1, 2147483647].

Result: positive bar duration in seconds.
Formula: seconds = (60/tempo)*meter_numerator*beat_denominator/meter_denominator.
Errors: common errors above; none beyond the common errors.
Derivation: A bar contains meter_numerator/meter_denominator whole notes; divide by the tempo beat fraction before converting to seconds. A compound meter needs its actual tempo beat, supplied by the caller.

- Worked: tempo=120, beat_denominator=4, meter_numerator=4, meter_denominator=4 -> 2; check: 60*meter_numerator*beat_denominator/(tempo*meter_denominator) = 2.0.
- Worked: tempo=120, beat_denominator=4, meter_numerator=3, meter_denominator=4 -> 1.5; check: 60*meter_numerator*beat_denominator/(tempo*meter_denominator) = 1.5.
- Worked: tempo=60, beat_denominator=8, meter_numerator=6, meter_denominator=8 -> 6; check: 60*meter_numerator*beat_denominator/(tempo*meter_denominator) = 6.0.

### bars_to_duration

- Input: bars; unit: bars; range: finite >= 0.
- Input: tempo; unit: beats/minute; range: finite > 0.
- Input: beat_denominator; unit: inverse whole-note fraction; range: integer in [1, 2147483647].
- Input: meter_numerator; unit: notes/bar; range: integer in [1, 2147483647].
- Input: meter_denominator; unit: inverse whole-note fraction; range: integer in [1, 2147483647].

Result: nonnegative duration in seconds.
Formula: seconds = bars*(60/tempo)*meter_numerator*beat_denominator/meter_denominator.
Errors: common errors above; none beyond the common errors.
Derivation: For constant meter and tempo, multiply the bar duration by the number of bars. Fractional bars are allowed; no tempo-map integration is implied.

- Worked: bars=0, tempo=120, beat_denominator=4, meter_numerator=4, meter_denominator=4 -> 0; check: (bars*meter_numerator*beat_denominator)/(tempo*meter_denominator/60) = 0.0.
- Worked: bars=2, tempo=120, beat_denominator=4, meter_numerator=4, meter_denominator=4 -> 4; check: (bars*meter_numerator*beat_denominator)/(tempo*meter_denominator/60) = 4.0.
- Worked: bars=0.5, tempo=60, beat_denominator=8, meter_numerator=6, meter_denominator=8 -> 3; check: (bars*meter_numerator*beat_denominator)/(tempo*meter_denominator/60) = 3.0.

### delay_frequency_from_tempo

- Input: tempo; unit: beats/minute; range: finite > 0.
- Input: beats; unit: tempo beats per delay; range: finite > 0.

Result: positive repetition frequency in Hz.
Formula: frequency = tempo/(60*beats).
Errors: common errors above; none beyond the common errors.
Derivation: A delay lasts beats*60/tempo seconds; invert that duration to get repetitions per second.

- Worked: tempo=120, beats=1 -> 2; check: 1/(beats*60/tempo) = 2.0.
- Worked: tempo=120, beats=0.5 -> 4; check: 1/(beats*60/tempo) = 4.0.
- Worked: tempo=60, beats=2 -> 0.5; check: 1/(beats*60/tempo) = 0.5.

### tempo_from_delay

- Input: seconds; unit: seconds per delay; range: finite > 0.
- Input: beats; unit: tempo beats per delay; range: finite > 0.

Result: positive tempo in beats/minute.
Formula: tempo = 60*beats/seconds.
Errors: common errors above; none beyond the common errors.
Derivation: Solve delay duration = beats*60/tempo for tempo.

- Worked: seconds=0.5, beats=1 -> 120; check: beats/(seconds/60) = 120.0.
- Worked: seconds=0.25, beats=0.5 -> 120; check: beats/(seconds/60) = 120.0.
- Worked: seconds=2, beats=2 -> 60; check: beats/(seconds/60) = 60.0.

### swing_pair_durations

- Input: tempo; unit: beats/minute; range: finite > 0.
- Input: pair_beats; unit: tempo beats per pair; range: finite > 0.
- Input: long_to_short; unit: dimensionless ratio; range: finite >= 1.

Result: tuple (first, second) of positive durations in seconds.
Formula: total = 60*pair_beats/tempo; second = total/(1+long_to_short); first = total-second.
Errors: common errors above; none beyond the common errors.
Derivation: Define swing here as a long then short pair of the given ratio occupying pair_beats. Solving first/second = long_to_short and first+second = total determines the pair; no stylistic swing preset is supplied.

- Worked: tempo=120, pair_beats=1, long_to_short=1 -> (0.25, 0.25); check: (60*pair_beats/(tempo*(1+1/long_to_short)),60*pair_beats/(tempo*(1+long_to_short))) = (0.25, 0.25).
- Worked: tempo=120, pair_beats=1, long_to_short=2 -> (0.333333333333, 0.166666666667); check: (60*pair_beats/(tempo*(1+1/long_to_short)),60*pair_beats/(tempo*(1+long_to_short))) = (0.333333333333, 0.166666666667).
- Worked: tempo=60, pair_beats=2, long_to_short=3 -> (1.5, 0.5); check: (60*pair_beats/(tempo*(1+1/long_to_short)),60*pair_beats/(tempo*(1+long_to_short))) = (1.5, 0.5).

## Part 5: Beats between tones and ideal strings and pipes

### beat_frequency

- Input: first; unit: Hz; range: finite > 0.
- Input: second; unit: Hz; range: finite > 0.

Result: nonnegative beat rate in Hz.
Formula: beat_rate = abs(first-second).
Errors: common errors above; none beyond the common errors.
Derivation: The identity cos(2*pi*first*t)+cos(2*pi*second*t) = 2*cos(pi*(first-second)*t)*cos(pi*(first+second)*t) gives an absolute-envelope repetition rate abs(first-second). The sign changes of the envelope do not halve this rate.

- Worked: first=440, second=442 -> 2; check: abs(second-first) = 2.0.
- Worked: first=442, second=440 -> 2; check: abs(second-first) = 2.0.
- Worked: first=440, second=440 -> 0; check: abs(second-first) = 0.0.

### beat_period

- Input: first; unit: Hz; range: finite > 0.
- Input: second; unit: Hz; range: finite > 0.

Result: positive beat period in seconds.
Formula: period = 1/abs(first-second).
Errors: common errors above; equal tone frequencies give NoValue because the period is not finite.
Derivation: Invert the nonzero absolute-envelope repetition rate; identical frequencies have no finite beat period.

- Worked: first=440, second=442 -> 0.5; check: 1/abs(second-first) = 0.5.
- Worked: first=442, second=440 -> 0.5; check: 1/abs(second-first) = 0.5.
- Worked: first=100, second=100.5 -> 2; check: 1/abs(second-first) = 2.0.

### upper_tone_from_beats

- Input: reference; unit: Hz; range: finite > 0.
- Input: beat_rate; unit: Hz; range: finite >= 0.

Result: positive upper-tone frequency in Hz.
Formula: frequency = reference+beat_rate.
Errors: common errors above; none beyond the common errors.
Derivation: Solve abs(frequency-reference)=beat_rate with frequency >= reference. Zero beat rate returns the reference.

- Worked: reference=440, beat_rate=2 -> 442; check: reference-(-beat_rate) = 442.0.
- Worked: reference=440, beat_rate=0 -> 440; check: reference-(-beat_rate) = 440.0.
- Worked: reference=100, beat_rate=0.5 -> 100.5; check: reference-(-beat_rate) = 100.5.

### lower_tone_from_beats

- Input: reference; unit: Hz; range: finite > 0.
- Input: beat_rate; unit: Hz; range: finite in [0, reference).

Result: positive lower-tone frequency in Hz.
Formula: frequency = reference-beat_rate.
Errors: common errors above; beat_rate >= reference is InvalidInput.
Derivation: Solve abs(frequency-reference)=beat_rate on the lower branch. A beat rate at or above the reference would give a nonpositive tone.

- Worked: reference=440, beat_rate=2 -> 438; check: reference*(1-beat_rate/reference) = 438.0.
- Worked: reference=440, beat_rate=0 -> 440; check: reference*(1-beat_rate/reference) = 440.0.
- Worked: reference=100, beat_rate=0.5 -> 99.5; check: reference*(1-beat_rate/reference) = 99.5.

### harmonic_beat_frequency

- Input: first; unit: Hz; range: finite > 0.
- Input: first_harmonic; unit: count; range: integer in [1, 2147483647].
- Input: second; unit: Hz; range: finite > 0.
- Input: second_harmonic; unit: count; range: integer in [1, 2147483647].

Result: nonnegative harmonic beat rate in Hz.
Formula: beat_rate = abs(first_harmonic*first-second_harmonic*second).
Errors: common errors above; none beyond the common errors.
Derivation: Use the harmonic frequencies as the two tones in beat_frequency. This reports the selected pair only and does not model audibility or a complex spectrum.

- Worked: first=220, first_harmonic=2, second=147, second_harmonic=3 -> 1; check: abs(second_harmonic*second-first_harmonic*first) = 1.0.
- Worked: first=220, first_harmonic=2, second=110, second_harmonic=4 -> 0; check: abs(second_harmonic*second-first_harmonic*first) = 0.0.
- Worked: first=100, first_harmonic=3, second=149, second_harmonic=2 -> 2; check: abs(second_harmonic*second-first_harmonic*first) = 2.0.

### string_fundamental_frequency

- Input: length; unit: m; range: finite > 0.
- Input: tension; unit: N; range: finite > 0.
- Input: linear_density; unit: kg/m; range: finite > 0.

Result: positive fundamental frequency in Hz.
Formula: frequency = sqrt(tension/linear_density)/(2*length).
Errors: common errors above; none beyond the common errors.
Derivation: Assume the ideal transverse wave equation linear_density*y_tt = tension*y_xx and two fixed ends. Its traveling speed squared is tension/linear_density; the lowest nonzero standing wave has half a wavelength along length, giving frequency = speed/(2*length).

- Worked: length=1, tension=100, linear_density=0.01 -> 50; check: exp((ln(tension)-ln(linear_density))/2-ln(2)-ln(length)) = 50.0.
- Worked: length=0.5, tension=100, linear_density=0.01 -> 100; check: exp((ln(tension)-ln(linear_density))/2-ln(2)-ln(length)) = 100.0.
- Worked: length=1, tension=400, linear_density=0.01 -> 100; check: exp((ln(tension)-ln(linear_density))/2-ln(2)-ln(length)) = 100.0.

### string_length

- Input: frequency; unit: Hz; range: finite > 0.
- Input: tension; unit: N; range: finite > 0.
- Input: linear_density; unit: kg/m; range: finite > 0.

Result: positive vibrating string length in metres.
Formula: length = sqrt(tension/linear_density)/(2*frequency).
Errors: common errors above; none beyond the common errors.
Derivation: Solve frequency = sqrt(tension/linear_density)/(2*length), from the fixed-end wave equation model, for length. End stiffness and bending stiffness are excluded.

- Worked: frequency=50, tension=100, linear_density=0.01 -> 1; check: sqrt(tension)/(2*frequency*sqrt(linear_density)) = 1.0.
- Worked: frequency=100, tension=100, linear_density=0.01 -> 0.5; check: sqrt(tension)/(2*frequency*sqrt(linear_density)) = 0.5.
- Worked: frequency=100, tension=400, linear_density=0.01 -> 1; check: sqrt(tension)/(2*frequency*sqrt(linear_density)) = 1.0.

### string_tension

- Input: frequency; unit: Hz; range: finite > 0.
- Input: length; unit: m; range: finite > 0.
- Input: linear_density; unit: kg/m; range: finite > 0.

Result: positive tension in newtons.
Formula: tension = linear_density*(2*length*frequency)^2.
Errors: common errors above; none beyond the common errors.
Derivation: Square and rearrange the ideal fixed-end string frequency equation. The model assumes small transverse displacement and uniform linear density.

- Worked: frequency=50, length=1, linear_density=0.01 -> 100; check: 4*linear_density*length*length*frequency*frequency = 100.0.
- Worked: frequency=100, length=0.5, linear_density=0.01 -> 100; check: 4*linear_density*length*length*frequency*frequency = 100.0.
- Worked: frequency=100, length=1, linear_density=0.01 -> 400; check: 4*linear_density*length*length*frequency*frequency = 400.0.

### string_linear_density

- Input: frequency; unit: Hz; range: finite > 0.
- Input: length; unit: m; range: finite > 0.
- Input: tension; unit: N; range: finite > 0.

Result: positive linear mass density in kg/m.
Formula: linear_density = tension/(2*length*frequency)^2.
Errors: common errors above; none beyond the common errors.
Derivation: Solve the squared ideal fixed-end frequency equation for mass per unit length; no material density or string gauge table is required.

- Worked: frequency=50, length=1, tension=100 -> 0.01; check: (tension/4)/(length*length*frequency*frequency) = 0.01.
- Worked: frequency=100, length=0.5, tension=100 -> 0.01; check: (tension/4)/(length*length*frequency*frequency) = 0.01.
- Worked: frequency=100, length=1, tension=100 -> 0.0025; check: (tension/4)/(length*length*frequency*frequency) = 0.0025.

### open_pipe_fundamental_frequency

- Input: length; unit: m; range: finite > 0.
- Input: speed; unit: m/s; range: finite > 0.

Result: positive fundamental frequency in Hz.
Formula: frequency = speed/(2*length).
Errors: common errors above; none beyond the common errors.
Derivation: Assume a one-dimensional lossless wave with pressure zero at both ends of an ideal open pipe. The lowest nonzero sinusoidal pressure mode has wavelength 2*length. No end correction is applied.

- Worked: length=1, speed=340 -> 170; check: (speed/length)/2 = 170.0.
- Worked: length=0.5, speed=340 -> 340; check: (speed/length)/2 = 340.0.
- Worked: length=2, speed=320 -> 80; check: (speed/length)/2 = 80.0.

### open_pipe_length

- Input: frequency; unit: Hz; range: finite > 0.
- Input: speed; unit: m/s; range: finite > 0.

Result: positive ideal acoustic length in metres.
Formula: length = speed/(2*frequency).
Errors: common errors above; none beyond the common errors.
Derivation: Solve the open-open pressure-node equation frequency = speed/(2*length) for acoustic length, with zero end correction.

- Worked: frequency=170, speed=340 -> 1; check: (speed/frequency)/2 = 1.0.
- Worked: frequency=340, speed=340 -> 0.5; check: (speed/frequency)/2 = 0.5.
- Worked: frequency=80, speed=320 -> 2; check: (speed/frequency)/2 = 2.0.

### closed_pipe_fundamental_frequency

- Input: length; unit: m; range: finite > 0.
- Input: speed; unit: m/s; range: finite > 0.

Result: positive fundamental frequency in Hz.
Formula: frequency = speed/(4*length).
Errors: common errors above; none beyond the common errors.
Derivation: Assume pressure zero at the open end and zero pressure gradient at the closed end. The lowest nonzero standing-wave mode spans a quarter wavelength, so wavelength = 4*length. No end correction is applied.

- Worked: length=1, speed=340 -> 85; check: (speed/length)/4 = 85.0.
- Worked: length=0.5, speed=340 -> 170; check: (speed/length)/4 = 170.0.
- Worked: length=2, speed=320 -> 40; check: (speed/length)/4 = 40.0.

### closed_pipe_length

- Input: frequency; unit: Hz; range: finite > 0.
- Input: speed; unit: m/s; range: finite > 0.

Result: positive ideal acoustic length in metres.
Formula: length = speed/(4*frequency).
Errors: common errors above; none beyond the common errors.
Derivation: Solve the quarter-wave pressure-node/gradient-node model for acoustic length, with zero end correction.

- Worked: frequency=85, speed=340 -> 1; check: (speed/frequency)/4 = 1.0.
- Worked: frequency=170, speed=340 -> 0.5; check: (speed/frequency)/4 = 0.5.
- Worked: frequency=40, speed=320 -> 2; check: (speed/frequency)/4 = 2.0.

### closed_pipe_partial_frequency

- Input: length; unit: m; range: finite > 0.
- Input: speed; unit: m/s; range: finite > 0.
- Input: partial; unit: ordinal count; range: integer in [1, 2147483647].

Result: positive partial frequency in Hz.
Formula: frequency = (2*partial-1)*speed/(4*length).
Errors: common errors above; none beyond the common errors.
Derivation: For the closed-open pressure boundary conditions, cos(k*length)=0 gives k*length=(2*partial-1)*pi/2. Using frequency=speed*k/(2*pi) leaves the odd partial series; partial=1 is the fundamental.

- Worked: length=1, speed=340, partial=1 -> 85; check: (partial-1/2)*speed/(2*length) = 85.0.
- Worked: length=1, speed=340, partial=2 -> 255; check: (partial-1/2)*speed/(2*length) = 255.0.
- Worked: length=1, speed=340, partial=3 -> 425; check: (partial-1/2)*speed/(2*length) = 425.0.

## Needs a source

- Standardized note names, MIDI-specific numbering, spelling and historical reference
  pitches: require a permitted source for the mapping or convention. The abstract
  note coordinates above deliberately have no built-in name or pitch table.
- Named historical scales, just-intonation note assignments and wolf placements:
  require the actual documented scale or assignment rule. Caller-supplied ratios
  and explicit fifth chains above do not assert such assignments.
- Piano stretch, inharmonicity coefficients, real string stiffness and instrument
  calibration: require a permitted model and any measured or fitted parameters.
- Pipe end corrections for flanged/unflanged openings, bore/taper effects and
  temperature corrections beyond the existing sound-speed API: need a permitted
  source with geometry, boundary assumptions and constants. No guessed coefficient.
- Perceptual roughness, critical bands, audibility of beats and stylistic swing
  presets: require permitted evidence; an arithmetic beat rate or supplied swing
  ratio is not a psychoacoustic or performance claim.

## What a later task changes for each new function

The list is an API specification, not permission to bypass per-language or per-file
ownership rules. A prerequisite task must declare a new module in `src/lib.rs` before
a function row uses it. Later rows retain unique names, no allocation, no_std, libm
through Float, existing Error rules, lint standard v1 and the exact scope of their packet.

1. Core: implement in `src/<module>.rs`, with rustdoc Usage, Examples, See also and
   Errors; add its function and routes O, X and P to `spec/<module>.yaml`; write
   `tests/<module>.rs` using `tests/common/mod.rs`. Mark the spec implemented only
   after the signatures exist. Do not implement the withdrawn functions in
   `docs/withdrawn.txt` as part of a music row.
2. Oracle: a separately authorized generator row adds high-precision definitions to
   `tools/oracle/formulas.py`, independent checks to `tools/oracle/mirror.py` and
   generation in `tools/oracle/gen_fixtures.py` or a dedicated generator like
   `tools/oracle/gen_room_modes.py`. Generate `tests/fixtures/` values and their
   MANIFEST, never hand-edit them. Function implementation rows do not change these
   files or `tests/common/`. Worked values in this catalogue are not fixtures.
3. Numeric forms: each real-number function needs plain f64, `_f32`, measured `_u`
   and integer/exact-ratio `_ratio` forms. Run `tools/gen_number_forms.py --write
   <module>` for `src/generated/` and `docs/number-forms/<module>.tsv`; edit only
   formula, example and reason columns in that list, then `--join` for the combined
   `docs/number-forms.tsv`. The generic Rust Float API also supports f32. Discrete
   and rounding operations need explicit behavior for measured inputs; later tasks
   must specify discontinuities rather than invent a differentiable uncertainty.
4. C: implement exports under `capi/src/`, with caller-owned outputs and optional
   error detail. Regenerate `capi/include/ricemath_acoustics.h` and its measured
   companion with `tools/gen_capi.py`; never edit a generated header. Preserve the
   null-check, conversion, core-call, output, detail ordering and error-field names.
5. Port/bind every admitted function and its applicable numeric forms in the folders
   below. The function inventory for each folder starts from all 60 headings above;
   a later language row records its implemented subset explicitly. Each row carries
   an explicit list of the functions it provides,
   tests and examples. `tools/check_language_functions.py --write` updates only the
   row's `tools/language_gaps/<language>.txt`; `docs/language-coverage.md` holds
   justified exclusions. Do not mark a language complete by copying this proposal.

| Language/folder | Function inventory and generation to maintain |
|---|---|
| Rust (`src/`) | Public signatures, specs, numeric-form lists and core tests. |
| C (`capi/`) | Exports, generated headers, measured exports and boundary tests. |
| WebAssembly/JavaScript (`wasm/`) | `wasm/src/lib.rs` exports, JavaScript API and tests. |
| Python (`python/`) | `python/pyrmathacoustics/_functions.py`, `__init__.py`, `__init__.pyi`, pyo3 `src/functions.rs`, tests and README table. |
| Go (`go/`) | `go/acoustics.go`, tests and `go/README.md` function list; standard library only. |
| Ada (`ada/`) | `ada/src/ricemath_acoustics.ads` and bodies, coverage and examples; build only in target/ada. |
| R (`r/`) | `r/R/functions.R`, wrappers and registration; `r/tools/gen_r.py` generates bindings. |
| Java (`java/`) | `java/src/main/java/com/ricemath/acoustics/Acoustics.java`, FFM classes and tests; `tools/gen_java_propagate.py` for propagated forms. |
| Kotlin (`kotlin/`) | tools/gen_kotlin.py generates main sources and README table from Java; hand-write tests only. |
| C# (`csharp/`) | Generated `csharp/src/Native.g.cs`, `Acoustics.g.cs` and measured bindings, tests; `tools/gen_csharp_propagate.py` for propagated forms. |
| Visual Basic (`vb/`) | Tests and example call the C# assembly directly; no wrapper. |
| Fortran (`fortran/`) | `fortran/src/ricemath_acoustics.f90`, C interfaces and tests; `tools/gen_fortran_measured.py` for measured forms. |
| COBOL (`cobol/`) | `cobol/copy/` copybooks, calls and tests; `tools/gen_cobol_measured.py` for measured forms. |
| Perl (`perl/`) | `perl/lib/Math/RiceMath/Acoustics.pm`, FFI::Platypus bindings, tests and function list. |
| MATLAB/Octave (`matlab/`) | `matlab/src/mex_core.c`, functions and gateway; `tools/matlab/gen_mex.py` writes `matlab/generated/`. |
| Excel (`excel/`) | `excel/src/functions.ts`, Office.js registration and tests over wasm. |
| Excel XLL (`excel-xll/`) | `excel-xll/src/udf_list.h` and C exports over capi, tests and existing local ABI declarations. |
| PHP (`php/`) | tools/gen_php.py writes declarations, Acoustics.php, test calls list and README table. |
| Swift (`swift/`) | tools/gen_swift.py writes Acoustics.swift, CallsList.swift, ReplayDispatch.swift and README table. |

6. Pages and sources: add the function section to `docs/pages/functions.md` and the
   method to `docs/methods/<module>.md`. Register it in
   `docs/bibliography/functions.d/<writer>.toml`, using derived or definition for
   formulas actually derived here. External works need permitted provenance in
   `PROVENANCE.d/<writer>.<key>.md` and
   `docs/bibliography/works.d/<writer>.<key>.toml`, with truthful locator/read/via.
   A missing source goes in `docs/missing-citations.d/<writer>.txt` with a reason.
   Run `tools/parts.py --write` before inspecting joined files and
   `tools/bibliography.py --write` for generated registers and page source lines.
   Shared pages and root files need a task that explicitly names them.
7. Validation and release notes: add a private `CHANGELOG.d/<writer>.md` part, run
   the focused core and affected binding tests and the required generator checks.
   A new gate step belongs in `tools/gate.d/NN-<writer>.sh`. The integration gate
   must exit zero with GATE GREEN; source, fixture, lint and language-coverage
   checks remain in force. No function implementation is included in this task.
