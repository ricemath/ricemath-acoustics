Implemented both inverse formulas with ordered validation and finite-result checks.
Added independent mpmath/numpy generator, scipy route X, O/X tables for f64 and f32, replay and round-trip property tests, and implemented spec.
Generator lint initially found closure capture and style issues; fixed them. Focused test passed for both types.
Gate passed checks through doctests; no-default-features and final gate line still running. Need capture full completion, inspect allowed changed paths, and append final note.
