# AGENTS.md: rules for every agent and person working in this repository

`CLAUDE.md` points here. Read `PLAN.md` first (scope, design points C1 to C11, rows).

## 1. Sources (provenance)

1. Read only the sources in `PROVENANCE.md` (today: mpmath, numpy and the Python package acoustics as value
   sources for the oracle, and the free works for the bands and the weighting curves). To add a source: check its licence,
   then add a row to `PROVENANCE.md` first.
2. **Source denylist. Do not read, download, run or copy:** Numerical Recipes (any edition, book code or
   text), GSL and any other GPL or LGPL code. Read only what the owner decision (point 5) allows.
3. No upstream code is ported. Write the Rust code new from the mathematics in the spec and the stub doc.
   The plan names the Python package `acoustics` (BSD-3-Clause, archived) as a source: it was called for
   route X values only; its code was not read or copied, and a row does not write `acoustics` code from
   memory.
4. Dependencies of the library: `libm` only (owner decision 2026-11-28). No other dependency, no
   dev-dependency and no other ricemath crate without the owner's approval. Tests may call `libm`. Owner exception 2026-12-25: the library may also depend on the shared number crate (alias `num_core`): the checked copy in `vendor/generated/num-core/`, written only by the factory import step, with `[patch.crates-io]` until version 0.1.3 is published, then its registry version. No other dependency.
5. Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace each formula and number to a source that was read; a number from memory is not a source. A free paper gives us the formula, not the right to copy its text, tables or figures. Exception by the owner, 2026-12-26: Recommendation ITU-R BS.1770 is a permitted source for the loudness functions. It is free to read and ITU keeps the copyright: use the formulas and numbers, copy no text, table or figure. The heat capacity ratio and the speed of sound of humid air are derived in this repository: write the derivation, cite no patent. Functions in docs/withdrawn.txt are closed: do not implement, repair, extend, test for values or port them, and do not add them to a language.
6. Code and comments name no build box, no person other than the copyright holder and the authors of
   cited sources, and no development branch.

## 2. Fixture rule

1. Fixtures (`tests/fixtures/`) are made by `tools/oracle/gen_fixtures.py` from the definitions in
   `tools/oracle/formulas.py` and `tools/oracle/mirror.py`. Never type a fixture value.
2. Rows may not change `tests/fixtures/`, `tools/` or `tests/common/`. If a fixture looks wrong, or a
   tolerance cannot be met with a correct method, report it in the commit message as `PLAN.md` ("Fixture
   rule for the rows") says. Do not "fix" the fixture to make a test pass.
3. `tests/fixtures/MANIFEST` holds the sha256 of each fixture file and of the generator sources.
   `tools/check_fixtures.py` (standard library, in the gate) finds a hand edit.
4. A validation route must not call the code under test. Route O and route S (mpmath at 60 digits) and
   route X (the package acoustics or numpy in float64) share no code with the crate. Route P is defined in
   the helpers of `tests/common/` and in the test files.
5. The fixture header names the generator, its version, the Python, mpmath, numpy, scipy and acoustics
   versions, the date and the precision. The tolerance of each row is in the row; the rules are in the
   header and in the helper docs of `tests/common/`, not in a function test.
6. The generator needs mpmath, numpy, scipy and acoustics. The gate does not run it and needs none of them.

## 3. One file set per row

1. A function row edits only its own module file (`src/<module>.rs`), creates its own test file
   (`tests/<module>.rs`) and edits its own spec file (`spec/<module>.yaml`). It adds nothing to
   `src/lib.rs`, `src/float.rs`, `src/error.rs`, `src/types.rs`, `src/db.rs`, `src/air.rs`,
   `tests/common/`, `tools/`, `README.md`, `PLAN.md` or `Cargo.toml`. It may call the crate-internal
   helpers of those files and the functions of the modules that its row depends on.
2. The stub module doc gives the signatures and the method to write. Keep them exactly.
3. When the functions of a spec exist, set `status: implemented` in it. `tools/check_specs.py` checks this.
4. A row adds at most 800 lines outside `tests/fixtures/` and at most 3 new files. No `unsafe`, no
   `#[allow]` of a lint, no `todo!()`, no `unimplemented!()`, no allocation in `src/`. Exception: the crates `capi/` (the C library) and `wasm/` (the WebAssembly module) use `unsafe` only at the C or WebAssembly boundary, each time with a `// SAFETY:` comment; the core crate forbids unsafe code by default; feature `simd` permits it only in `mod simd` with a SAFETY comment.
5. A row puts each new file in a folder (`src/`, `tests/`, `spec/`, `docs/`, `examples/`). A new file in
   the repository root is not saved by the factory. Every root file of release 0.1 is in the seed.
6. A file that `tools/gate.sh` compares (for example `docs/validation-report.json`) is committed by the
   row that makes it.
7. Start with the failing test. A new test must fail without the code of its row.
8. Unit tests inside `src/` also run in the no_std mode: they use the `Float` trait or `libm`, not the
   float methods of `std` (`powi`, `sqrt`, `abs` of a concrete float). Test files in `tests/` may use `std`.
9. A test file starts with a `//!` line and includes the helpers with `#[cfg(test)] mod common;`.

## 4. Lint rule (lint standard v1)

1. This crate follows lint standard v1 (`tools/lint/`, the `[workspace.lints.*]` tables of `Cargo.toml`,
   `.cargo/config.toml`). New code passes it, and no row weakens `tools/lint/` or the lint tables.
2. An exception is `#[expect(<lint>, reason = "...")]` on the smallest item, never `#[allow]`; each one
   adds its count to `tools/lint/baseline.txt` in the same change. The baseline only shrinks.
   `tools/lint/check_lints.py` (in the gate) checks this.
3. Tests compare floats by bits or with a bound (`common::close`, `common::within`), not with `==`
   (the lint `float_cmp`).

## 5. Citation rule

1. A citation has a source, a locator and a `read` value: `direct` (the author of the spec read it), `via`
   (taken from another source, named in `via`) or `none` (no source text was read).
2. Never write an equation number, page, section, table, DOI or locator that you did not read. A missing
   locator is written `missing`. In the seed every citation is `read: none`: IEC 61260-1, IEC 61672-1,
   ISO 3382-1 and the paper of Schroeder were not read (they were not on the machine of the seed session).

## 6. Quality rules

1. Rust API Guidelines, `rustfmt`, `clippy` with the lint tables of `Cargo.toml` as errors, standard names
   and layout.
2. The crate is `no_std` without the default feature `std`. It allocates nothing. All transcendental math
   goes through `libm` (through the `Float` trait), so results are bit-identical on every platform.
3. Every public function has a spec in `spec/` with the routes O, X and P, all three tested through
   `tests/common/` and the test file of the spec.
4. `tools/gate.sh` must end with the line `GATE GREEN` before you hand work in. It runs cargo `--offline
   --locked`. Its startup prerequisite check reports every missing program, module or Rust target
   as `MISSING TOOL: name` and fails; repository checks never skip a missing prerequisite.
5. Keep builds small and CPU-limited: `nice -n 10`, `-j 2` (the gate does this). Run no other project's
   tests.
6. Do not publish, push, or create remote repositories. The owner does the first publish.
7. The Go module `go/` ports the public API with the Go standard library only (no `require`, no `go.sum`); Go rows edit only `go/` (the document row also `docs/go.md` and `README.md`), may add up to 6 new files, keep the Go steps of `tools/gate.sh` green, write a lint exception only as `//nolint:<linter> // reason`, and write `T(x*y) + z` where a product feeds a sum.

8. The Perl dist `perl/` (Math::RiceMath::Acoustics) binds the C library with FFI::Platypus (its only runtime dependency; tests use Test2::V0); Perl rows edit only `perl/` (the document row also `docs/perl.md` and `README.md`), add at most 6 new files, keep the Perl steps of `tools/gate.sh` green, and write a lint exception only as `## no critic (Policy::Name) -- reason`.
9. The Excel add-in `excel/` holds Office.js custom functions over the wasm wrapper (erasable TypeScript, no runtime dependency, namespace `ACOUSTICS`); Excel rows edit only `excel/` (the document row also `docs/excel.md` and `README.md`), add at most 6 new files, keep every file prettier clean and the Excel steps of `tools/gate.sh` green, never run `npm install` in the gate, and write a lint exception only as `// eslint-disable-next-line <rule> -- <reason>`.

9. The MATLAB/Octave functions (`ricemath.acoustics`) call the C library through one MEX gateway; `tools/matlab/gen_mex.py` writes `matlab/generated/` (never edit it by hand; a row that changes the C header reruns it); MATLAB rows edit only `matlab/` and that generator (the document row also `docs/matlab.md` and `README.md`), add at most 6 new files, keep the MATLAB steps of `tools/gate.sh` green, and write a lint exception only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

10. The XLL `excel-xll/` is C over the static library of `capi/` with its own Excel C API declarations (`excel-xll/src/xll_abi.h`); never add, read or copy a Microsoft SDK file; XLL rows edit only `excel-xll/` (the document row also `docs/excel-xll.md` and `README.md`), add at most 6 new files, keep the XLL steps of `tools/gate.sh` green, and write a lint exception only as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

11. Java rows bind the C library under `java/` with the Java 22 Foreign Function and Memory API,
    no JNI and no third-party dependency. Binding rows may also edit the Java steps in `tools/gate.sh`;
    page rows may update `tools/check_pages.py`, the shared Languages lines and the Java entry in
    `docs/pages/under-construction.md`. Compile with `--release 22`, `-Xlint:all -Werror`, run plain Java
    test programs with native access enabled, and check Javadoc with all documentation lint checks.
    Each call owns a confined arena; no call argument memory survives the call.

12. A new public function comes with its entry in `docs/bibliography/functions.toml` and its method section in `docs/methods/<module>.md`, or a line in `docs/missing-citations.txt` with a reason (the file `docs/bibliography/first-gaps.txt` only gets shorter). `tools/bibliography.py --check` is in the gate; `--write` makes the generated files (do not edit them by hand). The form is in `docs/bibliography/README.md`.

## 7. Where things are

| Path | Content |
|---|---|
| `PLAN.md` | Scope, design points, routes, rows, later work |
| `src/float.rs`, `src/error.rs`, `src/types.rs` | The shared API: the float trait, the error type and input checks, the shared types (seed; rows do not edit) |
| `src/db.rs`, `src/air.rs` | Decibel arithmetic and air (seed) |
| `src/<module>.rs` | One module per row; the stub doc names its row, signatures and method |
| `tests/common/` | Fixture reader and replay helper (seed; rows do not edit) |
| `tests/fixtures/` | Generated reference values and their MANIFEST |
| `tools/oracle/` | The oracle formulas (mpmath), the float mirror (numpy) and the fixture generator |
| `tools/lint/` | Lint standard v1: configuration, `check_lints.py`, the baselines |
| `spec/` | One spec per function module |
| `docs/` | Generated reports (made by rows) |

## C library error details

Fallible C functions take a last `detail` argument; null is allowed.
`rm_acoustics_error_kind`, `rm_acoustics_error_kind_name`, and `rm_acoustics_version` omit it.
Use compact `Fault` errors and `finish` to write the whole detail once, after panic handling.
Order: null checks, conversions, core call, outputs on success, detail, return.
The code identifies the C parameter; `field` preserves the core name (the C name for null pointers).
Each call uses caller-owned storage; the library stores no error state.

## Ada library rows

An Ada row edits only `ada/` and its own files. `tools/gate.sh` holds every Ada step; a row does not edit it.
Build output goes to `target/ada` (the variable `RICEMATH_ADA_OBJ`): leave no file under `ada/`.
A lint exception is one pragma `Warnings (Off, ...)` or `Annotate (GNATcheck, Exempt_On, ...)` around the
smallest code, with a one-line reason in the same place. Never change `ada/gnatcheck.rules` or the switches
of `ada/ricemath_acoustics.gpr` to pass a check.
10. The Kotlin package `kotlin/` (`com.ricemath.acoustics.kotlin`) is a thin layer over the Java classes: `tools/gen_kotlin.py` writes `kotlin/src/main/kotlin/` (do not edit; the gate runs it with `--check`) and the table of `kotlin/README.md`. Tests are in `kotlin/src/test/kotlin/` (`TestMain.kt`, `Example.kt`); the gate step "Kotlin" needs `kotlinc` and fails without it. `docs/language-coverage.md` lists the C functions that a language does not call, with the reason.
11. The PHP package `php/` (`RiceMath\Acoustics`, `ext-ffi`, no other package) binds the C library: `tools/gen_php.py` writes `php/src/declarations.h`, `php/src/Acoustics.php` and `php/tests/calls_list.php` (do not edit; the gate runs it with `--check`) and the table of `php/README.md`. `php/src/` holds the hand-written classes, `php/tests/` the plain test programs (exit code 1 on a failure), `php/examples/example.php` the program of the page, and `php/lib/` the optional place of the C library. The gate step "PHP" needs `php` 8.2 or later with `ffi` and fails without them.
12. The Swift package `swift/` (`RiceMathAcoustics`, tools version 6.0, no dependency, no `unsafeFlags`, no `XCTSkip`) binds the C library: `tools/gen_swift.py` writes `swift/Sources/RiceMathAcoustics/Acoustics.swift`, `swift/tests/RiceMathAcousticsTests/CallsList.swift` and `ReplayDispatch.swift` (do not edit; the gate runs it with `--check`) and the function table of `swift/README.md`. The build folder `swift/.build/` is never committed; the gate builds in `target/swift`. `tools/check_swift_page.py` compares the page with the example program and its output.
13. The Visual Basic folder `vb/` (`vb/example`, `vb/tests`, `vb/Directory.Build.props`, page `vb/README.md`) has no wrapper: Visual Basic calls the C# assembly `RiceMath.Acoustics`. Build output goes to `target/vb/`; `tools/check_vb_page.py` compares the page with the example and its output; the gate step "Visual Basic" fails when `dotnet` is missing.

## One file for each writer

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`.
After a merge conflict in `tools/language_gaps.txt` or in this folder: take the version of the base
(when the base does not have the file, `git rm` it), then run the same command.
Never join both sides: this brings back lines of finished functions.

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.

## Number forms

Each public function with real numbers has the forms `name` (`f64`), `name_f32`, `name_u` (measured numbers) and `name_ratio` (integers of 32 and 64 bits and exact ratios). `tools/gen_number_forms.py --write MODULE` writes `name_f32` and `name_ratio` to src/generated/ and the list to docs/number-forms/MODULE.tsv. Edit only the columns formula, example and reason of that list. Never edit a generated file. When you change a public function, run `--write` for its module, then `--join` when docs/number-forms.tsv exists.
In the files of tools/exact_scope.txt an exact number is a fraction of two integers, never rounded decimal text; `tools/check_exact_numbers.py` stops the gate on each other decimal literal.
A task that adds a source file with new functions adds its path to tools/exact_scope.txt.
