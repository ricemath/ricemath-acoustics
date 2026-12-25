Plan: fix clippy errors (too_many_lines 131/80, indexing_slicing) in wasm crate ricemath-acoustics-wasm; run clippy only on that crate.
Split remaining() into recording/bank/accumulate/loudness arms + sos_split helper; fixed indexing. clippy -D warnings, fmt, cargo test in wasm/ pass. Gate not run (too long).
