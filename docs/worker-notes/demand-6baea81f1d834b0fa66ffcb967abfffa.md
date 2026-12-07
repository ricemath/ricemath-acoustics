# demand-6baea81f notes (ACOUSTICS-SVERIF-FIX-R3-3)
- Plan: add route O fresh points for weighting max, decay responses, 90-deg mass-law quadrature via tools/sverif/fresh_points.py; regenerate TSV; add sverif.rs tests and a k-mapping test; update report.md F4.
- Why: finding F4 says these D4 bounds are checked only against route P, and test k is unmapped to fixture k.
- read generator, oracle, sverif.rs; all fixture k are 16 (band_edges 64/256). Next: generator prop_ rows.
- generator prop_ rows added (21 per type, 51 s); existing rows unchanged. Next: Rust tests + k map.
- sverif.rs: prop_rows, close_sum, fixture_k, D4.12/23/28 oracle checks added. Next: test run, then k fixes + mapping test.
- 2026-12-07T09:54:02Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: docs/worker-notes/demand-6baea81f1d834b0fa66ffcb967abfffa.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- k: compound checks use close_sum (k 16 over summed scales); D4.31 uses fixture_k per function; mapping test added. Running tests.
- mapping test parser skipped comments; rerun.
- report section added; running gate.
