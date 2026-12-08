# Install pyrmathacoustics

## Requirements

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
The wheels have the tag `cp311-abi3`.
One wheel for each platform serves CPython 3.11 and later.
The [wheel notes](python-wheels.md) list the platforms.

## Install in a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathacoustics
```

On Windows (PowerShell):

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
pip install pyrmathacoustics
```

## Check the installation

Run this command in the virtual environment:

```sh
python -c "import pyrmathacoustics as ra; print(ra.db_sum([90.0, 90.0]))"
```

The command prints a level of approximately 93.01 dB.
The same call in a script is:

```python
import pyrmathacoustics as ra

total = ra.db_sum([90.0, 90.0])
print(f"total level: {total:.2f} dB")
```

## Build from source

Do this when no wheel matches your platform.
You need these tools:

- Git.
- Python 3.11 or later.
- The Rust toolchain of `rust-toolchain.toml`: the `stable` channel, Rust 1.85 or later.
- maturin 1.x.

Get the source code:

```sh
git clone https://github.com/ricemath/ricemath-acoustics
cd ricemath-acoustics
```

Build the C library, copy it into the package and build the wheel.
These commands are for Linux and macOS:

```sh
cargo build --release --locked -p ricemath-acoustics-capi
python3 python/tools/copy_capi.py
(cd python && maturin build --release --locked --offline -o ../target/wheels)
pip install target/wheels/pyrmathacoustics-*.whl
```

The option `--offline` needs the crates in the local Cargo cache.
Remove the option if the cache does not have them.

## Use a C library that you built

The package has a compiled module and a `ctypes` layer.
The `ctypes` layer operates when Python cannot import the compiled module.
This occurs, for example, in a checkout without a wheel build.
Only the `ctypes` layer loads the C library.

The environment variable `RICEMATH_ACOUSTICS_LIB` gives the full path of the C library.
The file name of the library is:

- `libricemath_acoustics_capi.so` on Linux.
- `libricemath_acoustics_capi.dylib` on macOS.
- `ricemath_acoustics_capi.dll` on Windows.

On Linux, run these commands in the root of the checkout:

```sh
cargo build --release --locked -p ricemath-acoustics-capi
export RICEMATH_ACOUSTICS_LIB="$PWD/target/release/libricemath_acoustics_capi.so"
PYTHONPATH=python python3 -c "import pyrmathacoustics as ra; print(ra._BACKEND)"
```

Without the variable, the layer looks in `_lib/` of the package, then in `target/release/`.

## When no library is found

The import fails with `LibraryNotFoundError`, which is a subclass of `OSError`.
The message names the three places:

```text
C library not found: RICEMATH_ACOUSTICS_LIB=None, installed <path>, default <path>
```

If the variable has a value, the layer uses only that path.
Correct the path or remove the variable.

## Uninstall

```sh
pip uninstall pyrmathacoustics
```
