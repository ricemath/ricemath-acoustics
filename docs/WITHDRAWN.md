# Withdrawn functions

## What is withdrawn and why

Only `decay_time` is withdrawn. It returns the error `Error::NoValue` for every input, also for a wrong one,
with the reason "withdrawn: no clear free source, see docs/WITHDRAWN.md; use decay_time_between". Its name,
signature and C symbol stay. This is caution. It is no statement that the code infringed a right.

The list with one reason is in `docs/withdrawn.txt` (name, TAB, reason).

- `decay_time`: no free source with its own origin was found for the 20 dB and 30 dB ranges.

## The way around it

Call `decay_time_between`, where the caller gives the range (start and end level in dB). It does the same
work. `DecayRange` and `DecayRange::levels_db` stay, so a caller can pass the endpoints of a named range
itself. `schroeder_decay`, `decay_time_between`, `centre_time`, `clarity`, `definition` and all loudness
functions (ITU-R BS.1770 is a free recommendation) keep their values.

## Returned on 2026-12-26

On 2026-12-25 the owner withdrew 18 functions because no free source was known. A source search then found
free works. Owner decision of 2026-12-26: these 17 functions come back, with no change of formula or result:
`exact_centre_frequency`, `band_edges`, `band_index`, `band_filter`, `highest_band_index`, `band_bank_design`,
`recording_band_levels`, `weighted_band_levels`, `weighted_total_level`, `a_weighting`, `c_weighting`,
`frequency_weighting`, `frequency_weighting_u`, `frequency_weighting_propagate`, `weighting_filter`,
`recording_total_level`, `recording_level_series`.

Sources (read for the project on 2026-12-26 by a separate reader; the run itself did not read them):

- Bands: Martin and others 2021, erratum, JASA Express Letters 1, 081201, DOI 10.1121/10.0005818, eq. 2 and
  Table 1 (CC BY 4.0). Our own derivation: an octave has the ratio 10^(3/10); N equal parts on a logarithmic
  scale have the ratio 10^(3/(10 N)); for an odd N a band centre is at 1000 Hz, for an even N a band edge is
  at 1000 Hz. We define that a band holds its lower edge.
- A and C curves, design values: Owusu-Ansah 1976, PhD thesis, Georgia Institute of Technology,
  http://hdl.handle.net/1853/27560, pages 41, 45, 46; Hedegaard 1997, Proceedings of the Institute of
  Acoustics 19(4), page 16.
- A and C curves, poles: Magrab (editor) 1976, NBS Technical Note 931, pages 102 and 105. Its printed
  equation has a misprint (the two double poles are not squared); only its pole values are used.
- A and C curves, values: 40 CFR 211.207, Figure 2; Bennett and Pearsons 1981, NASA CR-3406, pages 22 and 35
  (tables), pages 19 to 21.
- The same rules are also in IEC 61260-1 and IEC 61672-1, which were not read.
- Loudness: Recommendation ITU-R BS.1770 is a permitted source (owner exception of 2026-12-26). It is free to
  read and ITU keeps the copyright: the formulas and numbers are used, no text, table or figure is copied. The
  edition that was read is 6 (12/2026), on 2026-12-26; edition 5 (11/2023) is the earlier edition with the same method.
