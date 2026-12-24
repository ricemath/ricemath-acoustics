# Python package `pyrmathacoustics`

The wheel of the Python package `pyrmathacoustics` uses the compiled pyo3 module
`pyrmathacoustics._native_pyo3` (abi3, CPython 3.11 and later), which calls the Rust crate directly.
The package also holds the `ctypes` layer over the C library of `capi/`: when the compiled module
cannot be imported (for example a checkout with no wheel build), `import pyrmathacoustics` uses the
`ctypes` layer. Both give the same public names, signatures, error classes and messages, with the same
bits as the Rust result. `pyrmathacoustics._BACKEND` is `"pyo3"` or `"ctypes"`. It has no runtime
dependency.

## Install

```sh
pip install pyrmathacoustics
```

```python
import pyrmathacoustics
```

The package needs CPython 3.11 or later.
The wheels are abi3 platform wheels (`cp311-abi3-<platform>`).
Each wheel holds the compiled module and the C library in `pyrmathacoustics/_lib/`.
The workflow `.github/workflows/wheels.yml` builds the wheels with maturin for these platforms:

- Linux x86_64 and aarch64 (manylinux_2_28 and musllinux_1_2).
- macOS x86_64 and arm64.
- Windows AMD64.

### Build from source

You need a Rust toolchain, Python 3.11 or later and maturin.
Run these commands in the root of a checkout:

```sh
cargo build --release --locked --offline -p ricemath-acoustics-capi
python3 python/tools/copy_capi.py
(cd python && maturin build --release --locked --offline -o ../target/wheels)
pip install target/wheels/pyrmathacoustics-*.whl
```

The option `--offline` needs the crates in the local Cargo cache.
Remove the option if the cache does not have them.

## Where the ctypes layer finds the C library

`load()` in `python/pyrmathacoustics/_native.py` tries these places in this order:

1. the path in the environment variable `RICEMATH_ACOUSTICS_LIB`;
2. `_lib/<library name>` next to `_native.py` (an installed wheel);
3. `target/release/` of the repository (a checkout after `cargo build --release`).

If it finds no library, it raises `LibraryNotFoundError`, and the message names all three places.

## What the build does

`python/tools/copy_capi.py` copies the library built by `cargo build` (C library crate `ricemath-acoustics-capi`)
to `python/pyrmathacoustics/_lib/`. If `CARGO_BUILD_TARGET` is set, it reads
`target/<triple>/release/`. maturin (`python/pyproject.toml`: `bindings = "pyo3"`,
`module-name = "pyrmathacoustics._native_pyo3"`) builds `python/pyo3/` and packs the module, the `ctypes`
layer and the C library. `tools/gate.sh` builds the wheel, installs it in a new virtual environment,
checks that `pyrmathacoustics._native_pyo3` is the module in use, and replays the native fixtures through it.

## Uncertain scalar inputs

A scalar argument of the in-scope functions may be an object with numeric `nominal` and `std_dev`
attributes. The plain call runs first; the attributes are read only when it refuses a non-number.
The C `_propagate` export gives the gradient. The result is `value + sum(g[i] * (x[i] - x[i].nominal))`,
built with the caller's operators, so linked inputs and repeated inputs cancel exactly. An input
with a `covariance(other)` method supplies the correlation. `NearLimitWarning` (a `UserWarning`)
names an input near a limit; `UncertainBindingError` names `std_dev` for a bad deviation. Batch
arrays reject uncertain elements with `TypeError`. The ctypes layer only; the pyo3 module is plain.

See the [Python page](https://github.com/ricemath/ricemath-acoustics/blob/main/python/README.md) for a plain call and an uncertain call side by side. Plain calls do not change.
