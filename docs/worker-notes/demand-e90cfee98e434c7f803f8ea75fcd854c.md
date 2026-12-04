Implement the authorized root release files and CI setup within the task paths.
Read PLAN.md and repository instructions before changing release validation.
Add regression cases for filled DOI fields, then run the prerequisite tests and full gate.
Keep owner metadata blank and preserve the existing pinned workflow requirements.
The three new release cases failed as expected before implementation; added blank Zenodo metadata, isolated standard-library validation, and runner setup including both Rust targets used by the gate. The packet omits the Rust action hash; requested that missing value.
All 34 prerequisite and release tests pass after implementation. Started the full offline gate; adding metadata edge cases and checking the workflow configuration next.
