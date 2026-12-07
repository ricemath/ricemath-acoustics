# Worker notes: ACOUSTICS-SVERIF-4-RECHECK-1
Plan: read report.md/followups.md, list open findings and SKIPPED statements, un-ignore tests in tests/sverif.rs,
run `cargo test --offline --test sverif`, record results, update report grade line and rewrite followups.
No src/ changes; code bugs stay open findings.
- sverif tests: 14 pass, 0 ignored; F1/F2 closed by fix rows. Next: run generator with venv python.
