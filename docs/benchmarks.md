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
| speed_of_sound_air | 64 | 8.47 | 6.09 | 13.69 |
| air_density | 64 | 10.50 | 12.53 | 13.46 |
| characteristic_impedance_air | 64 | 9.02 | 15.76 | 14.21 |
| wavelength | 64 | 7.49 | 9.11 | 11.98 |
| speed_of_sound_air | 1000 | 8.31 | 4.74 | 14.30 |
| air_density | 1000 | 8.84 | 12.07 | 14.82 |
| characteristic_impedance_air | 1000 | 7.85 | 14.82 | 14.62 |
| wavelength | 1000 | 7.44 | 12.96 | 12.75 |
| speed_of_sound_air | 100000 | 10.39 | 5.18 | 12.97 |
| air_density | 100000 | 10.31 | 7.65 | 15.44 |
| characteristic_impedance_air | 100000 | 13.98 | 10.84 | 20.28 |
| wavelength | 100000 | 13.73 | 15.54 | 12.05 |

## Result

The SIMD kernel is slower than the scalar batch kernel in most rows on this processor.
The gain is smaller than expected.

Each element returns a `Result`. The kernel must write the value or the error for each lane.
It must also keep the bits of the scalar function, so it uses no fused multiply-add and no reordered sum.
These rules keep the work of the vector code small.
The numbers vary by a few ns between runs. Do not use one cell as a proof.
Results are the same bits with and without `simd`.
