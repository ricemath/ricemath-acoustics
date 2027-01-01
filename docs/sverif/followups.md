# Remaining SVERIF follow-ups (2027-01-01)

F4 remains open at grade B for verification limits. The independent reruns and
closed repair work are recorded in `report.md`, Recheck 4. No implementation
repair is requested by the remaining findings.

- **D1.20–D1.22 and route X — package-input limit (B).** The permitted runtime
  inventory and independent value calls require the `acoustics` package.
  `python3 -I -c 'import importlib.util; print(importlib.util.find_spec("acoustics"))'`
  returns `None`. When an authorized offline installation is supplied, inventory
  the four named modules with `dir()` and classify their public functions against
  the release scope and exclusions. Run the applicable fresh route X comparisons.
  Do not read upstream source or substitute route O for route X.
- **D7.5 — literal mutation check outstanding (B).** The 11 `replay_guard` tests
  pass, including textbook sum/mean overflow and cancellation controls. They do
  not prove that a production-source mutation is rejected. In a separate authorized
  verification run, mutate a production method to its textbook form and show the
  corresponding bound test fails, then restore it. This recheck changes no code.
- **D7.6 — current mutation campaign outstanding (B).** The numbered reports in
  `docs/mutants/` describe historical mutations, equivalents and timeouts; the last
  report explicitly says the campaign was not rerun. A complete current campaign
  must meet the gate's bar and classify every survivor in functions checked by D2.
  No current mutation percentage or absence of survivors is certified here.

Paid standards remain an owner-imposed source limit: no text, table or conformity
claim can be obtained by reading a forbidden standard. This is not permission to
fetch a copy. It does not prevent checking the repository's stated formulas.
`decay_time` is withdrawn in `docs/withdrawn.txt`; no new value test or binding
coverage for that function is requested. Active coverage uses `decay_time_between`.

Full-gate validation is pending the factory merge checks under this session's
explicit restriction. Focused successes do not certify `GATE GREEN` for this head.
