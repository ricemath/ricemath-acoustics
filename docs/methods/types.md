# Methods of the functions of `types`

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

## DecayRange::levels_db

The start level and the end level, in dB, of a standard decay range: the part of the decay curve that is fitted.

Values: EarlyDecay (0, -10); T20 (-5, -25); T30 (-5, -35). The pair is (start, end) as f64 with end < start <= 0.

Steps: a match on the variant that returns the constant pair. No calculation.

Range and errors: none; no input but the variant, and it cannot fail.

Source: a table of constants chosen by this repository for the ranges named EDT, T20 and T30; no source read for these bounds. The definition is the table above.
