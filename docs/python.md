# Python package `pyrmacoustics`

The Python package `pyrmacoustics` calls the C library of `capi/` through `ctypes`.
It has no runtime dependency. The functions, error classes and messages are those of the C library,
with the same bits as the Rust result.

## Install

```sh
pip install pyrmacoustics
```

```python
import pyrmacoustics
```

The PyPI wheels are platform wheels (`py3-none-<platform>`) with the C library in
`pyrmacoustics/_lib/`. The workflow `.github/workflows/wheels.yml` builds them for Linux x86_64 and
aarch64 (manylinux and musllinux), macOS x86_64 and arm64, and Windows AMD64.

## Where the package finds the C library

`load()` in `python/pyrmacoustics/_native.py` tries these places in this order:

1. the path in the environment variable `RICEMATH_ACOUSTICS_LIB`;
2. `_lib/<library name>` next to `_native.py` (an installed wheel);
3. `target/release/` of the repository (a checkout after `cargo build --release`).

If it finds no library, it raises `LibraryNotFoundError`, and the message names all three places.

## Build a wheel from a checkout

```sh
python3 -m pip wheel --no-deps --no-build-isolation --no-index -w target/wheels ./python
```

`python/setup.py` runs `cargo build --release --locked -p ricemath-acoustics-capi`, and copies the library
into the wheel. If `CARGO_BUILD_TARGET` is set, it reads `target/<triple>/release/`.
`tools/gate.sh` builds the wheel, installs it in a new virtual environment and replays the native fixtures
through it.
