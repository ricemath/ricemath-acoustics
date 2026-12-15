# Benchmarks of the batch functions

Times are ns per element for valid `f64` inputs. Lower is better.
Each cell is the best of five runs of at least 2,000,000 elements.
Input creation and output allocation are outside the timed loop.
The benchmark uses `black_box` on inputs and outputs.
Processor family: x86-64 Broadwell server processor, with AVX2.
Compiler: rustc 1.100.1 (20ddd0171 2026-11-25), release profile.
Repeat with `cargo bench --features simd --bench batch`.
The columns measure a scalar function loop, the scalar batch kernel, and the AVX2 batch kernel.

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


The SIMD kernel is slower than the scalar batch kernel in most rows on this processor.
The gain is smaller than expected. Times vary by a few ns between runs.
Each lane writes a `Result` and keeps the scalar bits, with no fused multiply-add or reordered sum.
Results have the same bits with and without `simd`.
