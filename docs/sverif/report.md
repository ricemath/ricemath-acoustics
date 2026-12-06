# SVERIF verification report

Audit in progress: base 4bf61433a80053f0ed100bbb3b5017fde75d8b72, 2026-12-06.
The base contains route-P tests but neither the fresh-point generator nor generated points.
Initial focused run: `cargo test --offline --locked -j 2 --test sverif`: 6 passed in 0.02 s.
`python3 -I tools/check_specs.py`: 18 specs, 63 functions, 63 implemented, all consistent.
`python3 -I tools/lint/check_fn_docs.py`: all public functions have their rustdoc sections.
