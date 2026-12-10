# Install

## Requirements

- Go 1.24 or later (the `go` line of go.mod).
- No C compiler. The package is pure Go.

## Install the module

Get the latest version:

```sh
go get ricemath.com/acoustics@latest
```

Get a fixed version:

```sh
go get ricemath.com/acoustics@v0.1.1
```

Import the package with the line `import "ricemath.com/acoustics"`.

## Check the install

Put this program in a file. Run it with `go run`.

```go
package main

import (
	"fmt"

	"ricemath.com/acoustics"
)

func main() {
	speed, _ := acoustics.SpeedOfSoundAir(293.15)
	fmt.Println(speed)
}
```

## Direct proxy mode and offline builds

With `GOPROXY=direct`, use Go 1.25 or later. The ricemath.com go-import page names the go/ folder of the repository. Go reads this from version 1.25.

For an offline build, run `go mod vendor` in your module while you are online. Then build with `go build -mod=vendor ./...`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-acoustics
cd ricemath-acoustics/go
go test ./...
```

Some tests read files of the repository outside go/. These tests run only in a clone.

## For maintainers

The folder cgo holds an optional package. It needs cgo and a C compiler. It also needs the static library of the Rust C API. Build it with the build tag `ricemath_capi`. See [CONTRIBUTING.md](CONTRIBUTING.md).
