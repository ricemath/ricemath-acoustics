# Benchmarks of the batch functions

This page shows the time of the four batch functions of `ricemath_acoustics::batch`.
The numbers are nanoseconds for each element. Lower is better.
Each cell is the best of five runs.
The inputs and outputs use `f64`. All inputs are valid.
Each run processes at least 2,000,000 elements by repeating the call.
Input creation and output allocation are outside the timed loop.
The benchmark uses `black_box` on inputs and outputs.

- Processor family: x86-64 server processor of the Broadwell generation, with AVX2.
- Compiler: rustc 1.100.1 (20ddd0171 2026-11-25), release profile.
- Kernel of the `batch simd` column: `avx2`.

Command to repeat the measurement:

```text
cargo bench --features simd --bench batch
```

The columns:

- `scalar loop`: a loop that calls the scalar function for each element.
- `batch scalar`: the batch function with the scalar kernel.
- `batch simd`: the batch function with the SIMD kernel.

| function | elements | scalar loop | batch scalar | batch simd |
| --- | --- | --- | --- | --- |
| speed_of_sound_air | 64 | 8.14 | 5.64 | 14.02 |
| air_density | 64 | 8.77 | 9.55 | 10.97 |
| characteristic_impedance_air | 64 | 7.94 | 11.11 | 16.25 |
| wavelength | 64 | 9.53 | 12.24 | 11.84 |
| speed_of_sound_air | 1000 | 6.97 | 6.20 | 13.06 |
| air_density | 1000 | 11.17 | 16.91 | 16.32 |
| characteristic_impedance_air | 1000 | 13.02 | 11.66 | 17.43 |
| wavelength | 1000 | 8.92 | 12.04 | 12.23 |
| speed_of_sound_air | 100000 | 6.64 | 7.31 | 15.25 |
| air_density | 100000 | 8.18 | 8.15 | 14.26 |
| characteristic_impedance_air | 100000 | 7.99 | 15.54 | 17.81 |
| wavelength | 100000 | 9.51 | 9.71 | 11.47 |

## Result

The SIMD kernel is not faster on this processor. It is slower in most rows.
The gain is smaller than expected. It is below zero.

Each element returns a `Result`. The kernel must write the value or the error for each lane.
It must also keep the bits of the scalar function, so it uses no fused multiply-add and no reordered sum.
These rules keep the work of the vector code small.
The numbers vary by a few ns between runs. Do not use one cell as a proof.
Results are the same bits with and without `simd`.
