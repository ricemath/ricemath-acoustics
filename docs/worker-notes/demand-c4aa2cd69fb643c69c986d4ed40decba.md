Continue the weighting-filter implementation from the declared source head.
Inspect the retained Go fixture and C documentation failures and preserve all eight criteria.
Change only the implementation or dependent checks needed for the new filter response.
Run focused gate steps; the session explicitly excludes the full gate.
Rust weighting-filter tests pass; Go still has the old bilinear implementation and caller-type curve evaluation. Reproduce the exact replay failure, then update the port without changing fixtures or bounds.
A fresh release C library makes all three C page tests pass, so no C output change is needed. Go now builds the fitted design; three strict f64 response rows expose its old cosine approximation, which will be checked with the standard cosine.
The generator ran successfully with the required date and curve-limit assertions. Go's strict response bounds still need numerical alignment; test standard log10/pow normalization before adding any numerical machinery. Ada's existing gate is running.
Ada gate passed all 18 AUnit cases and 28 proof checks. Go now passes every coefficient row and f32 response row; three f64 response rows remain sensitive to rounding. Compare Rust and Go intermediate coefficients to identify the difference, keeping all fixture tolerances intact.
The residual Go errors come from cancellation in the double-DC-zero numerator. Evaluate that exact factor as 4*b0*sin²(w/2), retaining the generic denominator and f32 mirror arithmetic. All Rust acceptance tests and C/Ada checks remain green.
Added a Go sweep over both curves at all eight rates, checking 200 frequencies, 1 kHz normalization and bit-exact single rounding to f32; it passes. Rust no_std tests pass. Corrected stale bilinear descriptions in the spec and C/Rust docs; testing magnitude-ratio normalization for Go.
Magnitude-ratio gain normalization resolves all Go O/X fixture failures without changing bounds. Both Go weighting tests pass. Running all Go race tests, vet/lints, core Rust tests and the C doc-page check before handoff.
Rust clippy, specs, bibliography, pages and lint-standard checks pass. Go lint found one extra statement in the design helper; removed the redundant local. Re-run analysis with cache directories under target because the default home caches are read-only.
All Go race tests pass, and Go vet/staticcheck/golangci-lint now pass using writable caches. The Rust suite found one documentation-policy wording mismatch introduced by the corrected float policy; fix the wording and rerun that check. C doc-page tests pass again.
