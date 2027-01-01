I will resolve the retained Python type and lint findings in the verification generators.
I will read the plan and verification records before editing, preserving the existing scope.
I will run focused lint and generator checks; the full gate belongs to the factory.
The retained implementation already records all findings and source limits in followups.md. Refurb reproduced both FURB109 findings; the repair now uses tuple iteration and converts the filter oracle result to an mpmath real before abs.
