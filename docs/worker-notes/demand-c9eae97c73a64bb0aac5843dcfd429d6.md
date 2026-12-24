Plan: add the optional header to the C release workflow archive, add a section "Numbers with an uncertainty" to docs/c-api.md after the plain sections, add two tested C examples under capi/examples/, add header guidance on note, and Rust tests in capi/tests/.
Why: row ACOUSTICS-UNCERTAIN-03-C-ABI-3. No Python tests in this project, so tests are Rust under capi/tests/.
- Read the workflow, header, doc page and doc_page.rs test. Next: write examples, build, capture output.
- Wrote examples, doc section, workflow change, header note, capi/tests/uncertain_release.rs. Focused tests and check_pages pass. Next: full tools/gate.sh, commit.
