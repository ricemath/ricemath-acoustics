#!/usr/bin/env bash
# Build the C library, install the R package under target/r and run its tests.
set -euo pipefail
cd "$(dirname "$0")/../.."
export PATH="$PATH:$HOME/.local/rlang/bin"
export RICEMATH_ACOUSTICS_ROOT="$PWD"
cargo build --offline --locked -j 2 --release -p ricemath-acoustics-capi
# A fresh folder for each run, so no old object file is used.
mkdir -p target/r
work=$(mktemp -d "$PWD/target/r/run.XXXXXX")
mkdir "$work/src" "$work/lib"
cp -R r/. "$work/src/"
R CMD INSTALL -l "$work/lib" "$work/src"
export R_LIBS="$work/lib"
cd "$work/src/tests"
Rscript -e 'library(testthat); library(ricemathacoustics)' \
  -e 'test_check("ricemathacoustics", reporter = "summary", stop_on_warning = TRUE)'
