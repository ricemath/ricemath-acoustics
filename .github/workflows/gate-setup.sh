#!/usr/bin/env bash
# Install prerequisites before the offline gate.
set -euo pipefail
cd "$(dirname "$0")/../.."
export PATH="$HOME/.local/bin:$HOME/go/bin:$HOME/perl5/bin:$PATH"
sudo apt-get update
# Keep the upstream cppcheck version fixed. Accept Ubuntu package rebuilds.
cppcheck_version=$(apt-cache madison cppcheck | awk '$3 ~ /^2[.]13[.]0-/ { print $3; exit }')
[ -n "$cppcheck_version" ] || { echo 'cppcheck 2.13.0 is not available' >&2; exit 1; }
sudo apt-get install -y binutils build-essential clang-tidy-18 "cppcheck=$cppcheck_version" \
  python3-dev python3-venv libffi-dev pkg-config cpanminus gcc-mingw-w64-x86-64 wine gcc-aarch64-linux-gnu qemu-user
# Use LLVM 18 even if another LLVM version is on PATH.
mkdir -p "$HOME/.local/bin"
ln -sf /usr/bin/clang-tidy-18 "$HOME/.local/bin/clang-tidy"
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu aarch64-unknown-linux-gnu
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages ruff==0.17.6 maturin==1.16.0 pytest==9.0.2
cpanm --local-lib "$HOME/perl5" --notest \
  FFI::Platypus@2.12 Test2::Suite@0.000162 Perl::Critic@1.156 Perl::Tidy@20260826
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
# Each lockfile can belong to an independent workspace.
mapfile -d '' -t lockfiles < <(git ls-files -z -- Cargo.lock '**/Cargo.lock')
[ "${#lockfiles[@]}" -gt 0 ] || { echo 'no Cargo.lock files found' >&2; exit 1; }
for lockfile in "${lockfiles[@]}"; do
  cargo fetch --locked --manifest-path "${lockfile%Cargo.lock}Cargo.toml"
done
