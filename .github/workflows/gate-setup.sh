#!/usr/bin/env bash
# Fetch what the offline gate needs from the repository. The tools come from the shared gate image.
set -euo pipefail
cd "$(dirname "$0")/../.."
# Each lockfile can belong to an independent workspace.
mapfile -d '' -t lockfiles < <(git ls-files -z -- Cargo.lock '**/Cargo.lock')
[ "${#lockfiles[@]}" -gt 0 ] || { echo 'no Cargo.lock files found' >&2; exit 1; }
for lockfile in "${lockfiles[@]}"; do
  cargo fetch --locked --manifest-path "${lockfile%Cargo.lock}Cargo.toml"
done
