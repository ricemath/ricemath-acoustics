import re

doc = open('../docs/go.md').read()
rows = re.findall(r'^\| (\w+) \| `(\w+)` \| `(\w+)` \|$', doc, re.M)
fn = "\n".join(f"| {g} | `{go}` | Rust function `{ru}` |" for g, ru, go in rows)
ex = open('example_test.go').read().split('// docs:start\n')[1]
code, tail = ex.split('\t// docs:end')
code = code.rstrip('\n')
out = tail.split('// Output:\n')[1].split('\n}')[0]
outl = "\n".join(l.strip()[3:] for l in out.split('\n'))
groups = []
for r in rows:
    if r[0] not in groups:
        groups.append(r[0])
flist = ", ".join(groups)
n = len(rows)
readme = """# acoustics

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/acoustics.svg)](https://pkg.go.dev/ricemath.com/acoustics)

This package calculates room and building acoustics, sound levels and frequency weighting for float32 and float64 values. It is a port to Go of the Rust crate in the repository https://github.com/ricemath/ricemath-acoustics.

## Install

```sh
go get ricemath.com/acoustics@latest
```

The module needs Go 1.24 or later. It needs no cgo and no other module.

## Example

```go
package main

import (
	"fmt"

	acoustics "ricemath.com/acoustics"
)

func main() {
@CODE@
}
```

```text
@OUT@
```

## Functions

`Float` is the set of supported types. `Band[T]` holds the lower, centre and upper frequency of a band in Hz. `Weighting` selects a frequency weighting. `DecayRange` selects a decay fit. `Version` is the version of the Rust crate.

| Group | Go function | Meaning |
|---|---|---|
@FN@

## Errors

Check the error before you use a result. Use `errors.Is` with `ErrInvalidInput` for an input that is not finite or is out of domain. Use `errors.Is` with `ErrNoValue` for a valid input that has no finite result. Use `errors.As` to get `*InvalidInputError` (fields `Name`, `Reason`) or `*NoValueError` (field `Reason`).

```text
invalid input {name}: {reason}
no value: {reason}
```

## Accuracy

Go follows the arithmetic steps of Rust. The `math` functions of Go differ from the `libm` algorithms of Rust. Results can differ in the last bits. The tests keep each fixture result within the tolerance of its row. The bound is `|result - oracle| <= k * eps * scale`. The value of `eps` is 2^-23 for float32 and 2^-52 for float64. These bounds describe the tested rows, not all inputs.

## Versions

A release is a git tag of the form `go/vX.Y.Z`, for example `go/v0.1.1`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/acoustics
- https://github.com/ricemath/ricemath-acoustics/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
"""
readme = readme.replace('@CODE@', code).replace('@OUT@', outl).replace('@FN@', fn)
open('README.md', 'w').write(readme)
open('CHANGELOG.md', 'w').write("""# Changelog

All notable changes to this module are in this file. The form follows https://keepachangelog.com/en/1.1.0/.

Each release is the git tag `go/v<version>`.

## [0.1.1]

- First Go release.
- The release holds the %d functions of the Rust crate in these groups: %s.
- The release holds the types `Float`, `Band`, `Weighting` and `DecayRange`, and the errors `ErrInvalidInput` and `ErrNoValue`.
""" % (n, flist))
