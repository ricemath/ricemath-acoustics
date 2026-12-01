# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1 from the first commit).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input checks, and the types
  `Band`, `Weighting` and `DecayRange`.
- `db`: levels from power and amplitude ratios and back, and the energy sum, mean and difference of
  levels; `air`: the speed of sound, the density and the characteristic impedance of dry air, and the
  wavelength. Unit tests and the replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 24 functions; fixtures for all 35 functions with an mpmath oracle,
  an independent mpmath route and values of the Python package acoustics or numpy; fixture, spec and
  lint checks in the gate.
