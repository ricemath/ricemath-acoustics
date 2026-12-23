#!/usr/bin/env bash
# Run the C# tests from the repository root. The C library and the fixture results are made by the gate first.
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD
export RICEMATH_ACOUSTICS_LIB="$root/target/release/libricemath_acoustics_capi.so"
dotnet "target/csharp/bin/RiceMath.Acoustics.Tests/Debug/net10.0/RiceMath.Acoustics.Tests.dll" "${1:-target/csharp/fixture_results.tsv}"
