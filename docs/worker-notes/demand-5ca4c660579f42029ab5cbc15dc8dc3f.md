Start: fix go vet error in go/cgo/acousticscgo_test.go:253 (Wavelength signature), then check other failures.
Fixed cgo bench: Wavelength (2 args) -> DbFromPowerRatio; go vet -tags ricemath_capi passes. Full gate not run.
