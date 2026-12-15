# Worker notes demand-f0f2960c2ed24fc48a7b3aefded1fa8e

- Plan: add .github/workflows/cpan.yml (test + publish jobs, pinned SHAs from wheels.yml).
- Add a Install section to docs/perl.md with cpanm line, releases link, MetaCPAN link.
- Add cpanm line and docs/perl.md link to README.md (keep byte-copy checks in sync).
- Add a repo-only test in perl/t/00-dist.t checking cpan.yml content.
- Then run tools/gate.sh and confirm GATE GREEN.
- Done: cpan.yml, docs/perl.md Install, README.md line, 00-dist.t repo-only checks. Committed.
- tools/gate.sh was refused (needs approval). perl/t tests fail here: FFI::Platypus is not installed (no network). Not verified.
- Last line: gate not run; the perl tests could not run on this machine.
