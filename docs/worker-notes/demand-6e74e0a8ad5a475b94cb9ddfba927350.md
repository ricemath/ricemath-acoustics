# Worker notes demand-6e74e0a8ad5a475b94cb9ddfba927350
- Plan: add capi/build.rs SONAME/install_name, capi test (readelf) under capi/tests/, workflow check+relocated run steps, docs line, changelog line.
- Focused tests only (no full gate, time limit).
- Wrote capi/build.rs, capi/tests/soname.rs. Next: workflow steps, docs/c-api.md sentence, CHANGELOG line, run soname test.
- Workflow steps, docs/c-api.md, CHANGELOG done. Running soname test.
- Focused tests pass (soname 2/2, c_release_workflow 5/5). Committing.
