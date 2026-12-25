start: inspect branch state vs base, check which language folders still use withdrawn fns
plan: temp src patch inserting Err returns in 7 base fns, run python/perl tests, revert via git checkout src
- 2026-12-25T20:39:54Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-ff253c8ae460453bbfa5adab57e10f4f.md, src/bands.rs, src/decay.rs, src/weighting.rs.
found: python/README links need https; MIN_EXAMPLES; docs/python-notes.md uses band_edges
reverted src patch; python run with patch: only failures were from truncated fixture_results (generator stops at first Err); fixed README links, notes example, MIN_EXAMPLES 57
final: src restored to da0801aa (clean tests: python 260 passed). patched-run: python tests green except those needing the whole fixture_results (generator stops at first Err)
