# Release 0.1.0 checklist

The checkout is ready for the owner's publication review. `publish = false` remains set.
The preparation run did not publish, tag, push, or contact a registry. Expected outputs below
are checks for the owner, not claims that publication commands ran during preparation.

## Owner steps

1. Review licences and provenance: `cat LICENSE-MIT LICENSE-APACHE NOTICE PROVENANCE.md`.
   Expected: MIT and Apache-2.0 texts, copyright Kevin J. Rice, and the recorded third-party
   notices and permitted sources. Confirm `libm` is the only dependency in `Cargo.lock`.
2. Review package contents: `cargo package --list --allow-dirty --offline`.
   Expected: exit 0; source, specs, tests, fixtures, oracle tools and documentation listed.
   Inspect every path for unwanted material, including worker notes, before publication.
3. Remove `publish = false` from `Cargo.toml` in the owner's release change, for example with
   `sed -i '/^publish = false$/d' Cargo.toml`. Expected: no stdout; the publish guard is absent.
   Review that change and commit the final release files before packaging without `--allow-dirty`.
4. Run `nice -n 10 tools/gate.sh`. Expected: exit 0, last line `GATE GREEN`.
5. With registry access available, run `CARGO_BUILD_JOBS=2 cargo publish --dry-run`.
   Expected: successful package verification and a warning that upload is aborted for the dry run;
   no upload. Resolve every failure before proceeding. This command was not run during preparation.
6. When ready to publish, run `CARGO_BUILD_JOBS=2 cargo publish`.
   Expected: a successful `Published ricemath-acoustics v0.1.0` registry response.
   This command belongs to the owner and was not run during preparation.
7. Tag the reviewed release commit: `git tag -a v0.1.0 -m "Release 0.1.0"`.
   Expected: exit 0, no stdout; `git show v0.1.0` identifies the reviewed release commit.
8. Push through the owner's approved remote workflow: `git push origin HEAD` and
   `git push origin v0.1.0`. Expected: the approved release head and new tag reach the remote.
   Neither command was run during preparation.

## Decisions retained for the owner

- Weighting normalization: retain rounded `A1000 = -2.000` dB and `C1000 = -0.062` dB,
  or choose exact normalization in a later change. Current A weighting at 1000 Hz is about
  0.000344 dB. This release does not change the convention.
- The later list in `PLAN.md` remains outside 0.1: band and A/C weighting filters for sampled
  signals; Fast/Slow time weighting, Lmax and Lpeak; nominal band frequencies; STC and Rw contours
  after reading the standards; impulse-response start detection and noise compensation;
  humidity in air; double walls and orthotropic plates; unit types; a Python package in its own
  repository; calculator pages; a C ABI and other languages; and the owner's platform matrix.
- CI workflow, explicit MSRV 1.85 toolchain testing and speed measurements remain later work.
  Current validation is not a comparison against standards tables. See `PLAN.md` for route limits.

## Preparation evidence

- `nice -n 10 cargo test --offline --locked -j 2 --lib version_is_set`: passed, 1 test.
  The strengthened test first failed with version 0.0.0, then passed with 0.1.0.
- `cargo package --list --allow-dirty --offline`: exit 0; 73 paths listed.
  Last stdout line: `tools/oracle/mirror.py`. All 10 files currently under
  `tools/oracle/`, `docs/` and `tests/fixtures/` are included. Missing required files: none.
  `tests/common/mod.rs`, the Rust integration tests and the validation-report example are also listed.
  Oracle sources and fixture MANIFEST are present for the fixture-integrity gate; both TSV files
  are present for replay tests. Package review found no missing test input.
- `nice -n 10 tools/gate.sh`: exit 0; last line `GATE GREEN`.
  Fixture integrity, 35 implemented spec functions, formatting, clippy and lint checks, default
  and no_std host tests, report replay, rustdoc and the installed microcontroller target passed.
  C lint was skipped because this release has no C files.
- The standalone Rust documentation checks below: 3 passed, 0 failed, under one second.
  The checklist check first failed before preparation evidence was recorded, then passed once recorded.

## Reproduce the release documentation checks

These standalone Rust tests prove the three Given / When / Then release criteria without adding
crate dependencies or changing the protected test files. Run from the repository root:

```sh
python3 -c 'from pathlib import Path; print(Path("docs/release-checklist-0.1.md").read_text().split("```rust\n", 1)[1].split("```", 1)[0])' | rustc --edition=2024 --test - -o target/release-doc-checks
target/release-doc-checks
```

```rust
use std::fs;
fn read(path: &str) -> String { fs::read_to_string(path).unwrap() }
#[test]
fn given_report_when_readme_read_then_all_35_measurements_match() {
    let report = read("docs/validation-report.json");
    let readme = read("README.md");
    let rows: Vec<_> = readme.lines().filter(|s| s.starts_with("| `")).collect();
    assert_eq!(rows.len(), 35);
    let mut precision = "";
    let mut checked = 0;
    for line in report.lines() {
        if line.contains("\"f32\": {") { precision = "f32"; }
        if line.contains("\"f64\": {") { precision = "f64"; }
        if !line.contains("\"worst_error\"") { continue; }
        let name = line.split('"').nth(1).unwrap();
        let matches: Vec<_> = rows.iter().filter(|r| r.starts_with(&format!("| `{name}` |"))).collect();
        assert_eq!(matches.len(), 1, "{name}");
        let cells: Vec<_> = matches[0].split('|').map(str::trim).collect();
        let number = |key| line.split(&format!("\"{key}\": ")).nth(1).unwrap()
            .split([',', '}']).next().unwrap().trim().parse::<f64>().unwrap();
        let expected = format!("{:.3} / {:.3}", number("worst_error"), number("bound_k"));
        assert_eq!(cells[if precision == "f64" { 4 } else { 5 }], expected, "{name}");
        let spec = cells[3].split("](spec/").nth(1).unwrap().trim_end_matches(')');
        let spec_text = read(&format!("spec/{spec}"));
        assert!(spec_text.lines().any(|l| l.starts_with("functions:") && l.contains(name)));
        assert!(spec_text.contains("range_note:"));
        checked += 1;
    }
    assert_eq!(checked, 70);
}
#[test]
fn given_metadata_when_read_then_version_and_publish_guard_match() {
    let manifest = read("Cargo.toml");
    assert!(manifest.contains("\nversion = \"0.1.0\"\n"));
    assert!(manifest.contains("\npublish = false\n"));
    assert!(read("Cargo.lock").contains("name = \"ricemath-acoustics\"\nversion = \"0.1.0\""));
    assert!(read("CITATION.cff").contains("\nversion: 0.1.0\n"));
}
#[test]
fn given_checklist_when_read_then_owner_steps_and_package_result_present() {
    let checklist = read("docs/release-checklist-0.1.md");
    for command in ["cat LICENSE-MIT", "cargo package --list", "sed -i",
        "cargo publish --dry-run", "git tag -a", "git push origin"] {
        assert!(checklist.contains(command), "{command}");
    }
    let evidence = checklist.split("## Preparation evidence").nth(1).unwrap()
        .split("## Reproduce").next().unwrap();
    assert!(evidence.contains("exit 0"));
    assert!(evidence.contains("Missing required files: none"));
    assert!(evidence.contains("GATE GREEN"));
    assert!(!evidence.contains("pending"));
}
```

## crates.io package

`Cargo.toml` holds an `include` list. The gate step `crates.io package: file list and size` checks
the output of `cargo package --list --allow-dirty --offline` against the allowed paths and the
archive size limit. Its output line on this repository:

    crates.io package: <count> files, archive <bytes> bytes

(Not yet recorded from a full gate run: the gate run on 2026-12-07 stopped with "disk quota exceeded"
in the temporary folder. The node test of this step passed on this repository's list.)

Extra paths of the include list (gate tuple `EXTRA`). All are read by `tests/doc_examples.rs`:

- `docs/metadata.toml`: `include_str!` in `package_and_repository_metadata_limits`.
- `docs/guide/**`: read by `guide_rust_blocks_match_executable_tests`, `guide_index_covers_readme_task_groups`
  and `readme_and_guide_links_resolve`.
- `PLAN.md`, `docs/c-api.md`, `docs/go.md`, `docs/perl.md`, `docs/wasm.md`,
  `docs/validation-report.json`, `spec/air.yaml`, `spec/bands.yaml`, `spec/clarity.yaml`,
  `spec/db.yaml`, `spec/decay.yaml`, `spec/levels.yaml`, `spec/partition.yaml`, `spec/room.yaml`,
  `spec/weighting.yaml`: link targets in `README.md` and `docs/guide/`, which
  `readme_and_guide_links_resolve` resolves with `canonicalize`.

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io, crate `ricemath-acoustics`, Settings, Trusted Publishing: add repository
   `ricemath/ricemath-acoustics-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub, repository settings, Environments: create `crates-io` with required reviewers.
3. Later versions: push a tag `v<version>` that equals the `Cargo.toml` version.
   `.github/workflows/release.yml` checks and publishes. It skips a version that is already on crates.io.

Proof of the packed crate (run once; not a gate step), result 2026-12-07:

- `cargo package --allow-dirty --offline`: last line
  ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.83s``.
- `cargo test --offline` (run with `--no-fail-fast` to list every failure) in a copy of
  `target/package/ricemath-acoustics-0.1.0/` in a temporary folder outside the repository (removed
  afterwards): **fails**, last line ``error: 2 targets failed: `--test doc_examples` `--test sverif` ``.
  `tests/sverif.rs` (6 tests) reads `capi/`, `wasm/`, `go/`, all of `spec/` and `PLAN.md`.
  `package_and_repository_metadata_limits` reads the Cargo.toml that cargo rewrites in the package,
  where `keywords` spans several lines. No include path fixes either failure without the Go, C and
  WASM folders, so the decision is open for the owner (`NEEDS_OWNER.json`).
