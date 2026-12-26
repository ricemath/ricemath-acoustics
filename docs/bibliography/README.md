# Register of sources and methods

Every public function shows where its method comes from and how it works inside. The statement must
be true, so a gap stays visible until it is closed. `tools/bibliography.py` checks the files below
(`--check`, in `tools/gate.sh`) and makes the generated files (`--write`).

Source rule (owner decision of 2026-12-25, `AGENTS.md`): use only public academic papers, government
publications and open source works whose licence fits MIT OR Apache-2.0. A paid standard is not read.
A free paper gives us the formula, not the right to copy its text, tables or figures. Write "the
formula is published in ...", never that a paper makes a work public domain.

## Files that people write

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper,
  book, standard, report, dataset, web, code), `authors` (list), `title`, `year`; when they exist
  `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the
  data were checked and the date, or "no". It proves the publication data, not that the work was read.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`
  (`["Type::*"]` covers the plain accessors of a type). Keys: `kind`; `method` =
  `docs/methods/<module>.md#<heading>`; `refs` = list of `{work, locator, read, via, role}`; `note`.
  - `kind`: published (a correlation or standard), textbook, derived (this repository derives it),
    definition (a definition or simple helper), algorithm, constants, same-as (a bulk, `_u`, `_into` or
    typed form; `of` = the plain function; no refs).
  - `read`: `direct`, `via` (then `via` = the key of the work that was read) or `none`.
  - `role`: formula, algorithm, constants, range or see-also.
  - A closed function (listed in `docs/withdrawn.txt`) has kind "definition", note "withdrawn", no
    equation and no gap line.
- `docs/methods/<module>.md`: a section `## name` for each function that is not same-as: what it
  calculates, the equation with symbols and units, the steps the code really does, the valid range and
  errors, and the derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
- `first-gaps.txt`: the names at the start. It only gets shorter.

## When a function is complete

It is `definition` or `derived`, with the definition or a full derivation from stated starting
equations in its section; or another kind with one ref (not see-also) that has a locator and `read`
direct or via; or same-as a complete function. Fitted coefficients cannot be derived. A work that
nobody read has `read: none` and `locator: "missing"`, and its function stays in the gap list.

## Generated files (do not edit by hand)

`works.bib`, `docs/pages/bibliography.md`, the `# References` part of each rustdoc, the "Sources" line
of each section of `docs/pages/functions.md`, and one line of `README.md` with the true counts.

## What `--check` finds

A public function with no entry that is not in the gap list; a complete function in the gap list; a
gap name that is not in `first-gaps.txt`; a name that is not in `src/`; a ref to no work; a missing
`via` or heading; a direct or via ref with no locator; a spec citation with `work:` that says more
than the register; a generated file that differs from what `--write` gives. Tests:
`tests/bibliography/test_bibliography.py`.
