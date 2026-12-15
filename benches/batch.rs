//! Times the batch functions: a loop over the scalar function, the batch with the scalar
//! kernel and the batch with the SIMD kernel, for 64, 1,000 and 100,000 elements.
//!
//! Command: `cargo bench --features simd --bench batch`. It prints one table row for each
//! function and size, in nanoseconds for each element.

use core::hint::black_box;
use std::io::{self, Write};
use std::time::Instant;

use ricemath_acoustics::Error;
use ricemath_acoustics::air::{
    air_density, characteristic_impedance_air, speed_of_sound_air, wavelength,
};
use ricemath_acoustics::batch::{
    air_density_batch, batch_kernel, characteristic_impedance_air_batch, speed_of_sound_air_batch,
    wavelength_batch,
};

const SIZES: [u32; 3] = [64, 1_000, 100_000];
const BUDGET: u32 = 2_000_000;

type Out = Vec<Result<f64, Error>>;

fn set_scalar(force: bool) {
    #[cfg(all(feature = "simd", feature = "std"))]
    ricemath_acoustics::batch::force_scalar_for_current_thread(force);
    #[cfg(not(all(feature = "simd", feature = "std")))]
    let _ = force;
}

/// Returns the best time of five runs, in nanoseconds for each element.
fn time(n: u32, mut run: impl FnMut()) -> f64 {
    let reps = (BUDGET / n).max(1);
    let mut best = f64::MAX;
    for _ in 0..5 {
        let start = Instant::now();
        for _ in 0..reps {
            run();
        }
        let ns = start.elapsed().as_secs_f64() * 1e9;
        let per = ns / f64::from(reps * n);
        if per < best {
            best = per;
        }
    }
    best
}

fn inputs(n: u32) -> (Vec<f64>, Vec<f64>) {
    let a = (0..n)
        .map(|i| 250.0 + 100.0 * f64::from(i % 1000) / 1000.0)
        .collect();
    let b = (0..n)
        .map(|i| 90_000.0 + 20_000.0 * f64::from(i % 997) / 997.0)
        .collect();
    (a, b)
}

fn row(name: &str, n: u32, times: [f64; 2], simd: Option<f64>) -> io::Result<()> {
    let simd = simd.map_or_else(|| "n/a".to_owned(), |v| format!("{v:.2}"));
    writeln!(
        io::stdout(),
        "| {name} | {n} | {:.2} | {:.2} | {simd} |",
        times[0],
        times[1]
    )
}

fn measure(
    name: &str,
    n: u32,
    simd_on: bool,
    scalar: impl Fn(f64, f64) -> Result<f64, Error>,
    batch: impl Fn(&[f64], &[f64], &mut Out) -> bool,
) -> io::Result<()> {
    let (a, b) = inputs(n);
    let mut out: Out = vec![Ok(0.0); usize::try_from(n).unwrap_or(0)];
    let s = time(n, || {
        for (o, (x, y)) in out.iter_mut().zip(a.iter().zip(b.iter())) {
            *o = scalar(black_box(*x), black_box(*y));
        }
        black_box(&out);
    });
    set_scalar(true);
    let k = time(n, || {
        black_box(batch(black_box(&a), black_box(&b), &mut out));
        black_box(&out);
    });
    set_scalar(false);
    let v = simd_on.then(|| {
        time(n, || {
            black_box(batch(black_box(&a), black_box(&b), &mut out));
            black_box(&out);
        })
    });
    row(name, n, [s, k], v)
}

fn main() -> io::Result<()> {
    let simd_on = batch_kernel() != "scalar";
    let mut stdout = io::stdout();
    writeln!(
        stdout,
        "| function | elements | scalar loop | batch scalar | batch simd |"
    )?;
    writeln!(stdout, "| --- | --- | --- | --- | --- |")?;
    for n in SIZES {
        measure(
            "speed_of_sound_air",
            n,
            simd_on,
            |x, _| speed_of_sound_air(x),
            |x, _, o| speed_of_sound_air_batch(x, o).is_ok(),
        )?;
        measure("air_density", n, simd_on, air_density, |x, y, o| {
            air_density_batch(x, y, o).is_ok()
        })?;
        measure(
            "characteristic_impedance_air",
            n,
            simd_on,
            characteristic_impedance_air,
            |x, y, o| characteristic_impedance_air_batch(x, y, o).is_ok(),
        )?;
        measure("wavelength", n, simd_on, wavelength, |x, y, o| {
            wavelength_batch(x, y, o).is_ok()
        })?;
    }
    Ok(())
}
