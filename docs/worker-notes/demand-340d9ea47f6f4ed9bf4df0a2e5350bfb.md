Start: read AGENTS.md, inspect cobol/ for the 13 functions, add missing ones with tests.
Plan: extend cobol/test/replay.mjs with rows from tests/data (time_weighting, noise_dose, weighted_bands, weighting_filters, band_filters, room_modes) so the 13 functions are checked from COBOL against reference data; docs after.
- 2026-12-24T22:19:08Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-340d9ea47f6f4ed9bf4df0a2e5350bfb.md.
Edited replay.mjs (data rows). Building capi lib and running.
replay.mjs: 24 failures left, weighting_filter coef rows 0;0 read wrong; debugging
replay.mjs passes: 1368 data rows (shared out-buffer bug fixed). Next: docs, CHANGELOG, gate.
