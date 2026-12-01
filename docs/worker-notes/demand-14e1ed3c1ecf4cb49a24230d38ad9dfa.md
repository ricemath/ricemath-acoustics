# Worker notes: demand-14e1ed3c1ecf4cb49a24230d38ad9dfa

Plan: implement Schroeder EDC, EDT/T20/T30 and any-range decay time in `src/decay.rs` by the stub method (scale by max |h|, backward Kahan sum, 10 log10, centred least squares). Write `tests/decay.rs` first (replay counts plus route P), confirm it fails, then implement and set `spec/decay.yaml` to implemented. No other files. Gate must end GATE GREEN.

- Read AGENTS.md, PLAN.md, the decay stub, spec, error helpers, Float, and the oracle mirror. Replay closures match the row. Next: failing tests, then the three functions.

- 2026-12-01T06:46:23Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: none.
- 2026-12-01T06:47:24Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-14e1ed3c1ecf4cb49a24230d38ad9dfa.md.
- 2026-12-01T06:48:24Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-14e1ed3c1ecf4cb49a24230d38ad9dfa.md.
- 2026-12-01T06:49:24Z launcher: no commit for 60 s; 270 s elapsed. Files changed so far: docs/worker-notes/demand-14e1ed3c1ecf4cb49a24230d38ad9dfa.md.
- 2026-12-01T06:50:24Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: docs/worker-notes/demand-14e1ed3c1ecf4cb49a24230d38ad9dfa.md.
- 2026-12-01T06:51:24Z launcher: no commit for 60 s; 391 s elapsed. Files changed so far: docs/worker-notes/demand-14e1ed3c1ecf4cb49a24230d38ad9dfa.md.
- 2026-12-01T06:52:24Z launcher: no commit for 60 s; 451 s elapsed. Files changed so far: docs/worker-notes/demand-14e1ed3c1ecf4cb49a24230d38ad9dfa.md.
- 2026-12-01T06:53:24Z launcher: no commit for 60 s; 511 s elapsed. Files changed so far: docs/worker-notes/demand-14e1ed3c1ecf4cb49a24230d38ad9dfa.md.
- 2026-12-01T06:54:25Z launcher: no commit for 60 s; 571 s elapsed. Files changed so far: docs/worker-notes/demand-14e1ed3c1ecf4cb49a24230d38ad9dfa.md.
- 2026-12-01T06:55:25Z launcher: no commit for 60 s; 631 s elapsed. Files changed so far: docs/worker-notes/demand-14e1ed3c1ecf4cb49a24230d38ad9dfa.md.
- 2026-12-01T06:56:25Z launcher: no commit for 60 s; 691 s elapsed. Files changed so far: docs/worker-notes/demand-14e1ed3c1ecf4cb49a24230d38ad9dfa.md.
- 2026-12-01T06:57:25Z launcher: no commit for 60 s; 751 s elapsed. Files changed so far: docs/worker-notes/demand-14e1ed3c1ecf4cb49a24230d38ad9dfa.md.
- 2026-12-01T06:58:25Z launcher: no commit for 60 s; 812 s elapsed. Files changed so far: docs/worker-notes/demand-14e1ed3c1ecf4cb49a24230d38ad9dfa.md.
- 2026-12-01T06:59:25Z launcher: no commit for 60 s; 872 s elapsed. Files changed so far: docs/worker-notes/demand-14e1ed3c1ecf4cb49a24230d38ad9dfa.md.
- 2026-12-01T07:00:27Z launcher: no commit for 61 s; 934 s elapsed. Files changed so far: docs/worker-notes/demand-14e1ed3c1ecf4cb49a24230d38ad9dfa.md.
- 2026-12-01T07:01:27Z launcher: no commit for 60 s; 994 s elapsed. Files changed so far: docs/worker-notes/demand-14e1ed3c1ecf4cb49a24230d38ad9dfa.md.
- 2026-12-01T07:02:27Z launcher: no commit for 60 s; 1054 s elapsed. Files changed so far: docs/worker-notes/demand-14e1ed3c1ecf4cb49a24230d38ad9dfa.md.
