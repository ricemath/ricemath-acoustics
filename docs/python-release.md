# Releasing pyrmathacoustics to PyPI

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them to PyPI when a tag
`py-v*` is pushed. It uses PyPI trusted publishing, so no token or secret is stored in the repository.

## One-time setup: the trusted publisher

On PyPI, add a trusted publisher for the project `pyrmathacoustics` with these fields:

- PyPI project: `pyrmathacoustics`
- Owner: `ricemath`
- Repository: `ricemath-acoustics`
- Workflow: `wheels.yml`
- Environment: `pypi`

The publisher must exist before the first tag is pushed.

## Release steps

1. Bump `version` in `python/pyproject.toml` (for example `0.1.1`).
2. Merge the change to the main branch.
3. Push the tag `py-v<version>` on the main branch (for example `py-v0.1.1`).

The `publish` job checks that the `version` in `python/pyproject.toml` equals the tag without the
`py-v` prefix, and that every file in `dist` starts with `pyrmathacoustics-`. It fails otherwise and
uploads nothing. A tag `v*` (the Rust crate tag) does not start this workflow.
