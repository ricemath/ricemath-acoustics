# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | route X values (float64 of the textbook forms) and the float64 and float32 mirror of the methods in the generator (tolerance factors) |
| acoustics (python-acoustics) | 0.2.6 | BSD-3-Clause, archived | documentation | route X values only: `acoustics.decibel`, `acoustics.standards.iec_61260_1_2014`, `acoustics.standards.iec_61672_1_2013`, `acoustics.room`; called, source not read |
| scipy | 1.18.1 | BSD-3-Clause | documentation | imported by acoustics; not called by the generator |
| Martin and others 2021, erratum, JASA Express Letters 1, 081201, DOI 10.1121/10.0005818 | 2021 | CC BY 4.0 | text | the band rule: eq. 2 and Table 1; it names IEC 61260-1 as its origin; read for the project on 2026-12-26 by a separate reader |
| Owusu-Ansah 1976, PhD thesis, Georgia Institute of Technology, http://hdl.handle.net/1853/27560 | 1976 | thesis (cite only) | text | design values of the A and C curves (31.62 Hz, 7942 Hz, 281.84 Hz), pages 41, 45, 46; it names ANSI S1.4-1971; read for the project on 2026-12-26 |
| Hedegaard 1997, Proceedings of the Institute of Acoustics 19(4) | 1997 | paper (cite only) | text | design values 10^1.5 Hz and 10^3.9 Hz and the poles 20.6, 107.7, 737.9 and 12194.2 Hz, page 16; it names IEC 1672; read for the project on 2026-12-26 |
| Magrab (editor) 1976, NBS Technical Note 931 | 1976 | US government work | text | pole values 20.6, 107.7, 737.9 and 12200 Hz, pages 102 and 105; its printed equation has a misprint (the two double poles are not squared), so only the pole values are used; read for the project on 2026-12-26 |
| 40 CFR 211.207, Figure 2 | US regulation | public | text | values of the A and C curves in octave bands; read for the project on 2026-12-26 |
| Bennett and Pearsons 1981, NASA CR-3406 | 1981 | US government work | text | tables on pages 22 and 35; use on band levels on pages 19 to 21; read for the project on 2026-12-26 |
| IEC 61260-1 and IEC 61672-1 | as published | paid standards, not read | none | the same rules are also in IEC 61260-1 and IEC 61672-1, which were not read |
| ISO 3382-1 (room acoustic parameters) | as published | standard (cite, no text copied) | text | EDT, T20, T30, C50, C80, D50, centre time; not read for the seed (`read: none`) |
| Schroeder, M. R., New method of measuring reverberation time (1965) | as published | paper (cite) | text | backward integration; not read for the seed (`read: none`) |
| Recommendation ITU-R BS.1770-6 (12/2026), Annex 1 (loudness measurement) | 11/2023 | standard (cite, no text copied or stored) | text | the K-weighting filter values, the channel weights, the gating and the loudness equation of `src/loudness.rs`; read by the owner on 2026-12-23 (`read: direct`); permitted by the owner exception of 2026-12-26 (free to read, ITU keeps the copyright: formulas and numbers only, no text, table or figure; edition 6 (12/2026) was read on 2026-12-26; edition 5 (11/2023) is the earlier edition with the same method; address https://www.itu.int/dms_pubrec/itu-r/rec/bs/R-REC-BS.1770-6-202612-I!!PDF-E.pdf); the facts are given in our words in the task text; the library is not certified |
<!-- parts -->

| Microsoft Excel C API reference (public documentation on Microsoft Learn) | public reference | Microsoft Learn documentation (CC BY 4.0); interface facts only | interface facts only; no SDK files | used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04. |

The Rust code is written new from the mathematical relations. The stable forms of the methods (for example
the energy mean with `exp_m1` and `ln_1p`, the energy difference with `exp_m1`, the weighting terms
`10 log10(1 + x^2)` with `ln_1p` and no overflow, the Eyring area with `ln_1p(-alpha)`, the Kahan sums of
the decay curve, and the closed form of the diffuse-field mass law with `ln_1p`) were derived in the seed
session and checked against the oracle. The pole frequencies of the A and C weightings were derived from
the design values (1000 Hz, 10^1.5 Hz, 10^3.9 Hz, D^2 = 1/2, 10^2.45 Hz) and checked against route X.

The Python package `acoustics` (BSD-3-Clause, named by the plan as a source): it was called for values in
the oracle environment (`ricemath-oracles`), with a one-line shim that sets the name `sph_harm` in
`scipy.special` (scipy 1.18 removed it; acoustics imports it at load time). No `acoustics` code was read
or copied, and a row does not write `acoustics` code from memory.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code. Their existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes or of `acoustics` while writing this repository. Nothing was downloaded.

Bands: an octave has the ratio 10^(3/10); N equal parts on a logarithmic scale have the ratio 10^(3/(10 N)); for an odd N a band centre is at 1000 Hz, for an even N a band edge is at 1000 Hz. We define that a band holds its lower edge. A committee chose the curves of the A and C weightings; the four poles follow from the design values 10^1.5, 10^3.9 and 10^2.45 Hz with half power at the two corner frequencies.

| Hak, Wenmaekers, van Luxemburg 2012, Acta Acustica united with Acustica 98(6), 907-915, DOI 10.3813/AAA.918574 | 2012 | paper (cite only) | text | Table I, p. 909: the formulas of clarity, definition, centre time and the decay curve; read directly on 2026-12-25 |
| Goswami, AcoustiVision Pro, arXiv:2602.12299 | 2026 | CC BY 4.0 | text | eq. 2 to 4 (decay curve), eq. 7 (decay time), eq. 9 to 11 (clarity, definition); read directly on 2026-12-25; formulas only, no text copied |
| Masovic, Room Acoustics, TU Berlin, arXiv:2111.01900 | 2021 | open access (cite only) | text | eq. 6.22 (centre time); read directly on 2026-12-25 |
