# Contributing

## The Go code is a port

The behaviour comes from the Rust crate and from spec/ in the repository https://github.com/ricemath/ricemath-acoustics. A change starts there. Change the Rust crate and spec/ first. Then change the Go code to match.

## Test

In the go/ folder, run:

```sh
go test ./...
```

In the root of the repository, run all checks:

```sh
tools/gate.sh
```

The last line of a good run is `GATE GREEN`.

## Format and lint

tools/gate.sh runs these tools on the Go code: `go vet`, `gofumpt -l`, `goimports -l`, `staticcheck` and `golangci-lint`. The settings of golangci-lint are in .golangci.yml in this folder. The tools must print nothing.

## Fixtures

The files in testdata/fixtures are copies of tests/fixtures in the repository. The gate checks that they are the same. Do not edit them by hand.

## Dependencies

The module uses the standard library only. Do not add a `require` line. Do not add a go.sum file.

## Report problems

Open an issue at https://github.com/ricemath/ricemath-acoustics/issues.
