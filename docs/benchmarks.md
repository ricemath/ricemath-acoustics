# Benchmarks of the batch functions

Times are ns per element for valid `f64` inputs. Lower is better. Each cell is the median of six runs; each run is the best of five loops of at least 2,000,000 elements. Input creation and output allocation are outside the timed loop; inputs and outputs use `black_box`. Processor family: x86-64 Broadwell server processor, with AVX2, on a shared machine. Compiler: rustc 1.100.1, release profile. Repeat with `cargo bench --features simd --bench batch`. The columns measure a scalar function loop, the scalar batch kernel, and the AVX2 batch kernel.

| function | elements | scalar loop | batch scalar | batch simd |
| --- | --- | --- | --- | --- |
| speed_of_sound_air | 64 | 10.78 | 8.54 | 6.62 |
| air_density | 64 | 13.30 | 11.50 | 6.67 |
| characteristic_impedance_air | 64 | 16.18 | 11.71 | 9.23 |
| wavelength | 64 | 13.34 | 10.64 | 5.62 |
| speed_of_sound_air | 1000 | 10.77 | 8.02 | 6.27 |
| air_density | 1000 | 13.88 | 11.33 | 6.09 |
| characteristic_impedance_air | 1000 | 16.86 | 13.46 | 8.81 |
| wavelength | 1000 | 13.06 | 10.19 | 5.04 |
| speed_of_sound_air | 100000 | 10.56 | 8.04 | 6.64 |
| air_density | 100000 | 14.11 | 10.68 | 5.95 |
| characteristic_impedance_air | 100000 | 17.67 | 13.41 | 8.86 |
| wavelength | 100000 | 13.41 | 10.81 | 5.52 |

Before the repair, the SIMD kernel took 8.7 to 15.3 ns per element and was slower than the scalar batch kernel in all 12 rows (for example `speed_of_sound_air` at 1000 elements: 12.14 against 4.38 ns, and `air_density` 11.22 against 11.05). The cause was per-element overhead around the vector arithmetic: each element went through `to_f64`, a temporary array and a check, and each lane went through a separate `finish` call. The fix loads the slices directly in one `#[target_feature(enable = "avx2")]` kernel for `f64` and one for `f32`. One vector compare and a mask check a whole group of four lanes; only a group with an invalid lane uses the scalar function. All four kernels (`speed_of_sound_air`, `air_density`, `characteristic_impedance_air`, `wavelength`) keep their AVX2 path, and each is faster than the scalar loop and the scalar batch at 1000 elements. Results keep the scalar bits, with no fused multiply-add or reordered sum.

## Plain scalar calls before uncertainty support

Measured with the plain library from head `fbc3b302bc0659c0515afcdd54574a39252feb56`;
this survey changes no library implementation. Run
`nice -n 10 cargo bench --offline --locked -j 2 --bench plain_calls`.
The benchmark has no extra dependency. It measures the three core air calls already
used by the batch benchmark: sound speed, density and impedance. These are the selected
common scalar workload; the repository has no caller telemetry to rank actual usage.

Each number is the best of five timed loops of 2,000,000 valid `f64` calls. Temperature
cycles through 280.0 to 309.9 K; density and impedance use 101325 Pa. Inputs and returned
`Result` values pass through `black_box`. Timing includes loop, input arithmetic,
validation, and indirect call overhead. There is no allocation in the timed loop and no
batch or SIMD dispatch. Release optimization uses the default Cargo bench profile and
rustc 1.100.1. These are local elapsed-time observations, not portable performance limits.

- `speed_of_sound_air`: 12.87 ns per call.
- `air_density`: 15.33 ns per call.
- `characteristic_impedance_air`: 15.24 ns per call.
