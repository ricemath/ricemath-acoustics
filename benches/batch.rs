//! Measures scalar loops, scalar batches and SIMD batches in ns per element.
//! Run with `cargo bench --features simd --bench batch`.
use core::hint::black_box;
use ricemath_acoustics::{Error, air, batch};
use std::{
    io::{self, Write},
    time::Instant,
};
type Output = [Result<f64, Error>];
type Scalar = fn(f64, f64) -> Result<f64, Error>;
type Batch = fn(&[f64], &[f64], &mut Output) -> bool;
fn measure(name: &str, n: u32, scalar: Scalar, batch: Batch) -> io::Result<()> {
    let a: Vec<_> = (0..n).map(|i| 250.0 + f64::from(i % 1000) / 10.0).collect();
    let b: Vec<_> = (0..n)
        .map(|i| 90_000.0 + 20_000.0 * f64::from(i % 997) / 997.0)
        .collect();
    let mut out = vec![Ok(0.0); a.len()];
    let reps = (2_000_000 / n).max(1);
    let mut times = [f64::MAX; 3];
    let simd = batch::batch_kernel() != "scalar";
    for (mode, best) in times.iter_mut().enumerate() {
        if mode == 2 && !simd {
            continue;
        }
        #[cfg(all(feature = "simd", feature = "std"))]
        batch::force_scalar_for_current_thread(mode == 1);
        for _ in 0..5 {
            let start = Instant::now();
            for _ in 0..reps {
                if mode == 0 {
                    for (o, (x, y)) in out.iter_mut().zip(a.iter().zip(&b)) {
                        *o = scalar(black_box(*x), black_box(*y));
                    }
                } else {
                    black_box(batch(black_box(&a), black_box(&b), &mut out));
                }
                black_box(&out);
            }
            *best = best.min(start.elapsed().as_secs_f64() * 1e9 / f64::from(reps * n));
        }
    }
    let [scalar, batch, vector] = times;
    let vector = if simd {
        format!("{vector:.2}")
    } else {
        "n/a".to_owned()
    };
    writeln!(
        io::stdout(),
        "| {name} | {n} | {scalar:.2} | {batch:.2} | {vector} |"
    )
}
fn main() -> io::Result<()> {
    writeln!(
        io::stdout(),
        "| function | elements | scalar loop | batch scalar | batch simd |\n| --- | --- | --- | --- | --- |"
    )?;
    let functions: [(&str, Scalar, Batch); 4] = [
        (
            "speed_of_sound_air",
            |x, _| air::speed_of_sound_air(x),
            |x, _, o| batch::speed_of_sound_air_batch(x, o).is_ok(),
        ),
        ("air_density", air::air_density, |x, y, o| {
            batch::air_density_batch(x, y, o).is_ok()
        }),
        (
            "characteristic_impedance_air",
            air::characteristic_impedance_air,
            |x, y, o| batch::characteristic_impedance_air_batch(x, y, o).is_ok(),
        ),
        ("wavelength", air::wavelength, |x, y, o| {
            batch::wavelength_batch(x, y, o).is_ok()
        }),
    ];
    for n in [64, 1_000, 100_000] {
        for (name, scalar, batch) in functions {
            measure(name, n, scalar, batch)?;
        }
    }
    Ok(())
}
