# Withdrawn functions

## What is withdrawn and why

The functions in the list below are withdrawn. In the last row of the chain, each call returns an error, and
nobody works on them. This is caution. It is no statement that the code infringed a right.

The list with one reason for each function is in `docs/withdrawn.txt` (name, TAB, reason).

- `exact_centre_frequency`: no free source was found for the band rule with an even fraction and for the rule that a band holds its lower edge.
- `band_edges`: no free source was found for the band rule with an even fraction and for the rule that a band holds its lower edge.
- `band_index`: no free source was found for the band rule with an even fraction and for the rule that a band holds its lower edge.
- `a_weighting`: the numbers of the curves were chosen by a committee, and no free source was found for their derivation.
- `c_weighting`: the numbers of the curves were chosen by a committee, and no free source was found for their derivation.
- `frequency_weighting`: the numbers of the curves were chosen by a committee, and no free source was found for their derivation.
- `decay_time`: the fixed evaluation ranges are a choice of a standard; decay_time_between, where the caller gives the range, stays.
- `band_filter`: depends on the withdrawn band functions.
- `highest_band_index`: depends on the withdrawn band functions.
- `band_bank_design`: depends on the withdrawn band functions.
- `recording_band_levels`: depends on the withdrawn band functions.
- `weighted_band_levels`: depends on the withdrawn band functions.
- `weighted_total_level`: depends on the withdrawn band functions.
- `weighting_filter`: depends on the withdrawn weighting curves A and C (weighting Z has no filter and stays).
- `recording_total_level`: depends on the withdrawn weighting curves A and C (weighting Z has no filter and stays).
- `recording_level_series`: depends on the withdrawn weighting curves A and C (weighting Z has no filter and stays).
- `frequency_weighting_propagate`: depends on the withdrawn function frequency_weighting.
- `frequency_weighting_u`: depends on the withdrawn function frequency_weighting.

These stay and keep their values: centre_time, clarity, definition, schroeder_decay, decay_time_between, and
all loudness functions (ITU-R BS.1770 is a free recommendation).

## The decision

Owner decision of 2026-12-25: this library uses only public academic, government and open source works.
Functions without a clear free source are withdrawn, to respect the rights of other people.

## What a user can do

- Give the value as an input (for example the band edges, the weighting values or the decay range).
- Use the standard that you own, and take the numbers from it yourself.

## What must be true before a function can come back

- A free source that was read, with the origin of each number.
- A new written decision of the owner.
