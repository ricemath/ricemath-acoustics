#!/usr/bin/env bash
# Builds the WebAssembly module and copies it and the licence files into wasm/js/ for npm pack.
# The copied files are git-ignored; never commit a built .wasm.
# Extra cargo flags (for example --offline) come from the arguments.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cargo build --release --locked --target wasm32-unknown-unknown --manifest-path "$root/wasm/Cargo.toml" "$@"
target_dir="${CARGO_TARGET_DIR:-$root/target}"
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_acoustics_wasm.wasm" "$root/wasm/js/acoustics.wasm"
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do cp "$root/$f" "$root/wasm/js/$f"; done
echo "wasm/build-npm.sh: wasm/js/acoustics.wasm and licence files ready"
