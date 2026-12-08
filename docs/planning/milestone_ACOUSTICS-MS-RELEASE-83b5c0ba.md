# Milestone ACOUSTICS-MS-RELEASE-83b5c0ba: Release: the next version

- ACOUSTICS-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB | npm package @ricemath/acoustics: ship the .wasm, load() with no argument, npm publish job (trusted publishing) | 0d35118ccdcc3cca5d12a1d7b1b750dd83875805
- ACOUSTICS-PYTHON-PYO3-PYRMATHACOUSTICS | Python pyrmathacoustics by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - ACOUSTICS-PYTHON-PYO3-PYRMATHACOUSTICS-1 | pyo3 crate python/pyo3 with module pyrmathacoustics._native_pyo3 and the exception classes of _errors.py | 68943634939422f3d8390154ad031ee3eaad9c12
    - ACOUSTICS-PYTHON-WHEEL-PYRMATHACOUSTICS | Python wheel pyrmathacoustics: the Rust C library inside a platform wheel, import package pyrmathacoustics, gate step, wheel workflow | 3a6de81f8cc71e85bf7ed3d4767e7665910a972d
  - ACOUSTICS-PYTHON-PYO3-PYRMATHACOUSTICS-2 | pyo3 module: every public function of the ctypes package with the same names, parameters, defaults and errors | 3263ec728071cf13f98edcee691c2f9f8105a522
  - ACOUSTICS-PYTHON-PYO3-PYRMATHACOUSTICS-3 | pyrmathacoustics uses the pyo3 module: import switch, stubs, replay, maturin wheel, wheels workflow, gate wheel step and docs | 9a1fc11bdb60328e4e21736c8560ac699a00425f
