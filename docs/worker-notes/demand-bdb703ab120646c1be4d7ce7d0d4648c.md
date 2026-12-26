Plan: add 19 loudness/recording functions to excel-xll (list files, replay test, coverage test, docs). Start by reading excel-xll layout.
read xll.c/replay.h/harness; plan: new shapes S29+ in xll.c, rows in udf_list.h, direct-compare tests in new excel-xll/tests/loudness.h, remove from not_offered, docs
- 2026-12-26T18:35:49Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-bdb703ab120646c1be4d7ce7d0d4648c.md.
added loudness_udf.h, udf_list rows, replay.h call shapes; next: direct tests loudness.h, build, docs
built; testing loudness.h under wine
compiles clean with gate flags; wine run was denied by permission; docs next
