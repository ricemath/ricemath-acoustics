# ricemath-acoustics for Fortran

The Fortran binding calls the C library of this package through `iso_c_binding`. Every function is a
subroutine. The result is the argument before `status`. A `status` of 0 means success. Any other value is an
error code, and `error_kind_name(status)` gives its name.

## Plain example

```fortran
program speed
  use, intrinsic :: iso_c_binding
  use ricemath_acoustics
  implicit none
  real(c_double) :: c
  integer(c_int32_t) :: status
  call speed_of_sound_air(293.15_c_double, c, status)
  if (status /= 0) error stop error_kind_name(status)
  print '(f8.3)', c
end program
```

Build the C library first (`cargo build --release -p ricemath-acoustics-capi`). Then compile
`fortran/src/ricemath_acoustics.f90` and link `target/release/libricemath_acoustics_capi.a` with
`-ldl -lpthread -lm`.

## Measured inputs and uncertainty notes

This section is separate from the plain example. Plain calls do not change: they keep their
arguments, types, error messages and result bits. Use the module `ricemath_acoustics_measured` instead
of `ricemath_acoustics` when you want both kinds of call under one name. The module also exports every plain name.

A measured call has the same name as the plain call. Give one `measured(value, std_dev)` for each real input,
in the plain order, then a `measured_result`, then `status`. An optional last argument is the correlation
matrix of the inputs. If you leave it out, the inputs are independent. `exact(value)` is an input with no
uncertainty. Measured calls use double precision.

```fortran
program paired
  use, intrinsic :: iso_c_binding
  use ricemath_acoustics_measured
  implicit none
  real(c_double) :: rho
  type(measured_result) :: r
  integer(c_int32_t) :: status
  ! The plain call, unchanged.
  call air_density(293.15_c_double, 101325.0_c_double, rho, status)
  ! The measured call with the same name.
  call air_density(measured(293.15_c_double, 0.5_c_double), &
      measured(101325.0_c_double, 100.0_c_double), r, status)
  if (status /= 0) error stop error_kind_name(status)
  print '(3(a,f10.5))', 'plain ', rho, '  value ', r%value, '  std_dev ', r%std_dev
  print '(a,2f12.7)', 'gradient ', r%gradient
  if (note_kind(r) /= RA_NOTE_NONE) print '(a)', note_text(r)
end program
```

- `r%value` has the same bits as the plain result. `r%std_dev` is the combined standard deviation.
  `r%gradient` has one partial derivative for each input, also for an exact input.
- Variance is the sum over i and j of `g(i) g(j) u(i) u(j) r(i,j)`. The correlation matrix `r` must be
  square, symmetric, with a unit diagonal and positive semidefinite. Otherwise `error_kind(status)` is `RA_BAD_CORRELATION`.
- A negative, infinite or NaN `std_dev` gives `status` with `error_kind(status) == RA_BAD_STD_DEV` (`error_kind_name` returns `bad_std_dev`).
  A bad nominal input keeps the plain error code.
- `r%note` and `note_text(r)` report a note. `near_limit: <input>` means that the input
  plus or minus two standard deviations leaves its range, or that a seam is near. The call still succeeds.
  `unavailable` means that the output has no usable uncertainty. If every output is unavailable,
  `error_kind(status)` is `RA_ALL_UNAVAILABLE`.
