# pyrmathacoustics wheels

## Platforms

The workflow `.github/workflows/wheels.yml` builds these wheels with maturin.
Each wheel is an abi3 wheel for CPython 3.11 and later.

| Operating system | CPU | Wheel platform tag | Python and ABI tag | Replay test |
|---|---|---|---|---|
| Linux (glibc) | x86_64 | `manylinux_2_28_x86_64` | `cp311-abi3` | yes |
| Linux (glibc) | aarch64 | `manylinux_2_28_aarch64` | `cp311-abi3` | yes |
| Linux (musl) | x86_64 | `musllinux_1_2_x86_64` | `cp311-abi3` | no |
| Linux (musl) | aarch64 | `musllinux_1_2_aarch64` | `cp311-abi3` | no |
| macOS | x86_64 | `macosx_*_x86_64` | `cp311-abi3` | yes |
| macOS | arm64 | `macosx_*_arm64` | `cp311-abi3` | yes |
| Windows | AMD64 | `win_amd64` | `cp311-abi3` | yes |

In a replay test, the workflow installs the wheel and compares its results with the Rust results.

## Minimum system versions

- Linux with glibc: glibc 2.28 or later (`manylinux_2_28`).
- Linux with musl: musl 1.2 or later (`musllinux_1_2`).

The project does not set a minimum macOS version or a minimum Windows version.

## Content of a wheel

- The compiled pyo3 module `pyrmathacoustics._native_pyo3`, which calls the Rust crate directly.
- The C library of the crate in `pyrmathacoustics/_lib/`.
- The Python files of the package, which include the `ctypes` layer.
- The type stubs `__init__.pyi` and the marker file `py.typed`.

The project licence is `MIT OR Apache-2.0`.

## Runtime dependencies

The package has no runtime dependency (`dependencies = []`).

## Source distribution

The job `sdist` builds a source package. It holds the Rust sources (root crate, `capi/`, `python/pyo3/`)
and the lock file, and no built file (`.so`, `.dylib`, `.dll`, `.a`, `.lib`, `.pyd`).
The pyo3 module `_native_pyo3` of a source install also holds the C functions (`rm_acoustics_*`), so
`pyrmathacoustics._native.load()` finds them as its last step, in the file of the module.
The job installs the package in a new virtual environment with no `_lib/` folder and no
`RICEMATH_ACOUSTICS_LIB`, and runs `python/tests/test_replay.py` on it.

## Free-threaded wheels

The job `freethreaded` builds wheels for Python 3.14t only. PyO3 does not support the free-threaded
build of CPython versions below 3.14, so the job does not build 3.13t.

## How the wheels are built

The workflow starts for a tag `v*`, or when a person starts it manually.
It uses Python 3.11 and Rust 1.100.1.
It keeps the wheels as workflow artifacts.
The workflow does not upload the wheels to a package index.
