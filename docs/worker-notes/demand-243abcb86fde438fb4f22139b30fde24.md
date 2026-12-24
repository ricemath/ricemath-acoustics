Plan: inspect fortran/ and how Ada (task 1) did measured; mirror for Fortran in fortran/src, test in tests/*.rs.
- parsed C header; writing tools/gen_fortran_measured.py -> fortran/src/ricemath_acoustics_measured.f90 (separate module re-exporting plain names), fortran/README.md user page, test program + tests/fortran_measured.rs
- Fortran module+generator+test built; fixed old check (fraction 7 valid -> 0); running cargo test fortran_measured
