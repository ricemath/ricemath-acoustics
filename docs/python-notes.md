# pyrmathacoustics: notes for Python users

## Number types

A scalar argument accepts a Python `float` or `int`.
A function without a suffix calculates in 64-bit floats.
A function with the `_f32` suffix, for example `db_sum_f32`, calculates in 32-bit floats.
Both forms return a real result as a Python `float`.
A scalar of a wrong type, for example a `str`, raises `ctypes.ArgumentError`.

## Integer arguments

The package converts a single integer argument, for example `fraction` or `index`, with `int()`.
Thus it removes the fraction part of a `float`.
It keeps only 32 bits of the value, so give values in the 32-bit range.

```python
import pyrmathacoustics as ra

assert ra.band_edges(3.9, 0) == ra.band_edges(3, 0)
```

## Input sequences

An input array accepts a sequence of numbers, for example a `list`, a `tuple` or an `array.array`.
The sequence must have a length, so a generator is not accepted.
The functions do not change an input array.

```python
from array import array

import pyrmathacoustics as ra

levels = [90.0, 90.0]
assert ra.db_sum(levels) == ra.db_sum(tuple(levels)) == ra.db_sum(array("d", levels))
```

## Output buffers

Some functions write into a buffer that you give, for example `schroeder_decay`.
The buffer must be writable and C-contiguous.
Use `array.array("d")` for 64-bit functions and `array.array("f")` for `_f32` functions.
The function checks the size in bytes, not the item type.
Thus a buffer of a wrong type can get wrong values without an error.

```python
from array import array

import pyrmathacoustics as ra

impulse = [1.0, 0.5, 0.25]
out = array("d", [0.0] * len(impulse))
assert ra.schroeder_decay(impulse, out) is out
```

## NaN and infinity

A NaN or infinite input raises `InvalidInputError`.
A result that has no finite value raises `NoValueError`.

```python
import pyrmathacoustics as ra

for value, expected in (
    (float("nan"), ra.InvalidInputError),
    (float("inf"), ra.InvalidInputError),
    (0.0, ra.NoValueError),
):
    try:
        ra.db_from_power_ratio(value)
    except ra.AcousticsError as error:
        assert isinstance(error, expected)
    else:
        raise AssertionError(value)
```

## Exceptions

Each class in this table is a subclass of `AcousticsError`.

| Class | Also a | C status kind | Rust error |
|---|---|---|---|
| `InvalidInputError` | `ValueError` | 1 | `Error::InvalidInput` |
| `NoValueError` | `ArithmeticError` | 2 | `Error::NoValue` |
| `NullPointerError` | `ValueError` | 3 | none |
| `PanicError` | `RuntimeError` | 4 | none |
| `UnknownError` | none | 5 and other kinds | another kind of error |

An error has the attributes `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
`position` is the index of the C parameter that failed, from 0, or `None`.

## Keyword arguments and defaults

You can give each argument by position or by keyword.
No argument has a default value, so give reference values explicitly.

```python
import pyrmathacoustics as ra

density = ra.air_density(temperature=293.15, pressure=101325.0)
assert density == ra.air_density(293.15, 101325.0)
```

## Threads and the GIL

The compiled module releases the GIL while the Rust code calculates.
It holds the GIL while it converts arguments and writes results.
The library keeps no error state between calls.
Do not let two threads use the same output buffer at the same time.

## The backend in use

An installed wheel uses the compiled pyo3 module `pyrmathacoustics._native_pyo3`.
If Python cannot import it, the package uses the `ctypes` layer over the C library.
Both have the same public names, signatures and error classes.
`pyrmathacoustics._BACKEND` shows which one is in use.

```python
import pyrmathacoustics as ra

assert ra._BACKEND in ("pyo3", "ctypes")
print(ra._BACKEND)
```

## Differences from the Rust API

- A failed call raises an exception. The Rust function returns a `Result`.
- Each function has a 64-bit name and an `_f32` name. The Rust function is generic.
- A weighting is an integer: 0 for A, 1 for C, 2 for Z.
- A decay range is a `DecayRange` value (`EARLY_DECAY`, `T20`, `T30`) or 0, 1 or 2.
- `band_edges` returns a frozen data class `Band` with `lower`, `centre` and `upper` in Hz.
- Filter sections are one flat sequence with six numbers for each section.
- The filter state is one flat buffer with two numbers for each section.
- A function that only fills a buffer, for example `sos_filter`, returns the output buffer.
- Units are SI, as in the Rust crate.

```python
import pyrmathacoustics as ra

band = ra.band_edges(3, 0)
assert band.lower < band.centre < band.upper
assert ra.frequency_weighting(0, 1000.0) == ra.a_weighting(1000.0)
```

## Source package and free-threaded builds

The job `sdist` of `wheels.yml` builds the source package with `maturin sdist`, installs it in a clean environment and replays the fixture rows. The job `freethreaded` builds wheels for Python 3.13t and 3.14t with `--no-default-features --features free-threaded`, which turns off abi3 and declares the module safe without the GIL. Both jobs upload artifacts named `extra-...`, so the job `publish` does not take them.

## Version

`pyrmathacoustics.__version__` is the version of the compiled library.
