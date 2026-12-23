//! Times three common scalar air calls. Run: `cargo bench --bench plain_calls`
//! `--snapshot` prints the read-only compatibility snapshot for its explicit generator.
#[path = "../tests/plain_api_support/mod.rs"]
mod plain_api_support;

use core::hint::black_box;
use ricemath_acoustics::air;
use std::io::{self, Write};
use std::time::Instant;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    if std::env::args().any(|arg| arg == "--snapshot") {
        let snapshot = plain_api_support::snapshot()?;
        assert!(plain_api_support::differences(&snapshot, &snapshot).is_empty());
        io::stdout().write_all(snapshot.as_bytes())?;
        return Ok(());
    }
    writeln!(io::stdout(), "| function | ns per call |\n| --- | --- |")?;
    type Call = fn(f64) -> Result<f64, ricemath_acoustics::Error>;
    let calls: [(&str, Call); 3] = [
        ("speed_of_sound_air", air::speed_of_sound_air),
        ("air_density", |temperature| {
            air::air_density(temperature, black_box(101_325.0))
        }),
        ("characteristic_impedance_air", |temperature| {
            air::characteristic_impedance_air(temperature, black_box(101_325.0))
        }),
    ];
    for (name, call) in calls {
        let mut best = f64::MAX;
        for _ in 0..5 {
            let start = Instant::now();
            for i in 0..2_000_000_u32 {
                let temperature = 280.0 + f64::from(i % 300) / 10.0;
                let _ = black_box(call(black_box(temperature)));
            }
            best = best.min(start.elapsed().as_secs_f64() * 1e9 / 2_000_000.0);
        }
        writeln!(io::stdout(), "| {name} | {best:.2} |")?;
    }
    Ok(())
}
