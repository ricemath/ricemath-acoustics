I will resolve the retained Python type and lint findings in the verification generators.
I will read the plan and verification records before editing, preserving the existing scope.
I will run focused lint and generator checks; the full gate belongs to the factory.
The retained implementation already records all findings and source limits in followups.md. Refurb reproduced both FURB109 findings; the repair now uses tuple iteration and converts the filter oracle result to an mpmath real before abs.
The first focused Pyright run also found an existing broad object annotation on _ext_centre. I narrowed it to the actual str-or-float input domain. Focused Rust verification and repeat Python checks are running; next I will compare generated supplemental rows with the declared base.
Pyright, Refurb and configured Ruff now pass. The declared base predates filter_points.py, so an attempted base comparison could not run; an in-memory pre-edit comparison is running instead. mw-test selected zero tests, so I am running the two explicit Cargo integration targets directly.
