Implemented both inverse formulas with ordered validation and finite-result checks.
Added independent mpmath/numpy generator, scipy route X, O/X tables for f64 and f32, replay and round-trip property tests, and implemented spec.
Fixed generator lint, Rust formatting, and required rustdoc sections after gate findings.
Focused room_inverse test passed; full gate passed, ending GATE GREEN. Scope is src/room.rs plus five requested new files; launcher snapshots all task files automatically.
