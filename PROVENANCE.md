# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | route X values (float64 of the textbook forms) and the float64 and float32 mirror of the methods in the generator (tolerance factors) |
| acoustics (python-acoustics) | 0.2.6 | BSD-3-Clause, archived | documentation | route X values only: `acoustics.decibel`, `acoustics.standards.iec_61260_1_2014`, `acoustics.standards.iec_61672_1_2013`, `acoustics.room`; called, source not read |
| scipy | 1.18.1 | BSD-3-Clause | documentation | imported by acoustics; not called by the generator |
| IEC 61260-1 (fractional-octave-band filters) | as published | standard (cite, no text copied) | text | the band equations; not read for the seed (`read: none`) |
| IEC 61672-1 (sound level meters) | as published | standard (cite, no text copied) | text | the weighting equations; not read for the seed (`read: none`) |
| ISO 3382-1 (room acoustic parameters) | as published | standard (cite, no text copied) | text | EDT, T20, T30, C50, C80, D50, centre time; not read for the seed (`read: none`) |
| Schroeder, M. R., New method of measuring reverberation time (1965) | as published | paper (cite) | text | backward integration; not read for the seed (`read: none`) |
| Recommendation ITU-R BS.1770-5 (11/2023), Annex 1 (loudness measurement) | 11/2023 | standard (cite, no text copied or stored) | text | the K-weighting filter values, the channel weights, the gating and the loudness equation of `src/loudness.rs`; read by the owner on 2026-12-23 (`read: direct`); the facts are given in our words in the task text; the library is not certified |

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
