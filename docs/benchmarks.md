# Benchmarks of the batch functions

Times are ns per element for valid `f64` inputs. Lower is better. Each cell is the best of five runs of at least 2,000,000 elements. Input creation and output allocation are outside the timed loop; inputs and outputs use `black_box`. Processor family: x86-64 Broadwell server processor, with AVX2. Compiler: rustc 1.100.1 (20ddd0171 2026-11-25), release profile. Repeat with `cargo bench --features simd --bench batch`. The columns measure a scalar function loop, the scalar batch kernel, and the AVX2 batch kernel.

| function | elements | scalar loop | batch scalar | batch simd |
| --- | --- | --- | --- | --- |
| speed_of_sound_air | 64 | 4.53 | 4.80 | 10.68 |
| air_density | 64 | 5.97 | 7.79 | 10.29 |
| characteristic_impedance_air | 64 | 9.98 | 10.87 | 15.26 |
| wavelength | 64 | 8.11 | 7.79 | 8.73 |
| speed_of_sound_air | 1000 | 5.93 | 4.38 | 12.14 |
| air_density | 1000 | 6.48 | 11.05 | 11.22 |
| characteristic_impedance_air | 1000 | 9.17 | 8.46 | 14.41 |
| wavelength | 1000 | 6.28 | 7.73 | 10.91 |
| speed_of_sound_air | 100000 | 6.56 | 4.52 | 12.34 |
| air_density | 100000 | 6.83 | 7.82 | 11.72 |
| characteristic_impedance_air | 100000 | 8.38 | 9.00 | 14.77 |
| wavelength | 100000 | 6.83 | 7.61 | 10.41 |

The SIMD kernel is slower than the scalar batch kernel in all rows on this processor. The gain is smaller than expected. Times vary by a few ns between runs. Each lane writes a `Result` and keeps the scalar bits, with no fused multiply-add or reordered sum. Results have the same bits with and without `simd`.
