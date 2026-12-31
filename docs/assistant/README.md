# Function catalog for assistants

`functions.json` describes the plain public functions of `pyrmathacoustics`.
`python/pyrmathacoustics/assistant.json` is its identical installed copy:

```python
from importlib.resources import files
catalog = files("pyrmathacoustics").joinpath("assistant.json").read_text(encoding="utf-8")
```

Entries are sorted by function name. Precision and uncertainty forms are listed
under their base function, rather than as separate search results. The two
functions whose names end in `_u` have different roles: `calibration_level_u`
has no plain base, so has its own entry; `loudness_from_power_u` is a form of
`loudness_from_power`.

Units follow the function pages, specifications and method sections. `1` means
a dimensionless number, including integer codes, counts and filter coefficients.
Array units apply to every element. Digital samples are dimensionless;
`calibration` converts them to pascals. The impulse-response metrics depend on
relative sample amplitudes. `vapour_fraction` is a mole fraction, not relative
humidity. A dose uses percent, with 100 meaning a full dose. LKFS is the same
loudness scale as LUFS.

The source names refer to keys in `docs/bibliography/works.toml`. `definition`
refers to a definition in the repository; `derivation` refers to the repository
mathematics or algorithm, without claiming an external source was read. Source
gaps and qualifications remain in `docs/bibliography/functions.toml` and the
linked method sections. A source taken through another work uses that work's
key, rather than claiming direct access to a standard.

Examples call the Python API with keyword arguments. A mutable buffer is
represented as `{"typecode": "d", "values": [...]}`; the checker constructs an
`array.array` from it. A returned buffer is stored as a JSON list. Functions
that return a count also write the work buffers named under `outputs`; their
example result is the returned count. Records are stored as objects of their
fields. Each run constructs fresh buffers, so examples do not retain state.
The withdrawn `decay_time` entry demonstrates only `NoValueError` and carries
the README notice. Use `decay_time_between` to choose a supported decay range.

`whole_task` identifies calls that directly answer a question with their inputs.
The filter-bank, segment and streaming helpers still require other steps.

Regenerate example results and the package copy after an intentional edit:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathacoustics --write
```

The C library must be built or `RICEMATH_ACOUSTICS_LIB` must name it, as for the
Python package tests. Without `--write`, the checker detects missing entries,
example mismatches, differing package data and questions whose target is outside
the first three search results. `--self-test` removes an entry, corrupts a result
and supplies an unmatched question to verify those failures. Improve descriptions
and synonyms when a natural question fails the search check.
