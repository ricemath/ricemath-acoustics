//! Shared, read-only snapshot collection for the test and the explicit generator.
use core::fmt::Write;
use ricemath_acoustics::{Float, Weighting, air, bands, db, levels, partition, room, weighting};
use std::collections::BTreeMap;
use std::fs;

type Failure = Box<dyn core::error::Error>;

type Pins = BTreeMap<String, String>;

fn read(path: &str) -> Result<String, Failure> {
    Ok(fs::read_to_string(path)?)
}

fn compact(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

fn signatures(out: &mut Pins, module: &str, text: &str, prefix: &str) -> Result<(), Failure> {
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let Some(rest) = line.trim().strip_prefix(prefix) else {
            continue;
        };
        let name: String = rest
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        let mut signature = format!("{prefix}{rest}");
        while !signature.contains('{') && !signature.contains(';') {
            signature.push_str(lines.next().ok_or("unterminated signature")?);
        }
        let signature = signature
            .split(['{', ';'])
            .next()
            .ok_or("empty signature")?;
        assert!(
            out.insert(format!("rust/{module}/{name}"), compact(signature))
                .is_none()
        );
    }
    Ok(())
}

pub(crate) fn inventory() -> Result<Pins, Failure> {
    let mut out = Pins::new();
    let lib = read("src/lib.rs")?;
    for line in lib.lines() {
        if let Some(module) = line
            .strip_prefix("pub mod ")
            .and_then(|s| s.strip_suffix(';'))
        {
            signatures(
                &mut out,
                module,
                &read(&format!("src/{module}.rs"))?,
                "pub fn ",
            )?;
        }
    }
    signatures(&mut out, "DecayRange", &read("src/types.rs")?, "pub fn ")?;
    let float = read("src/float.rs")?;
    let trait_text = float
        .split("pub trait Float:")
        .nth(1)
        .ok_or("missing Float trait")?
        .split("\n}")
        .next()
        .ok_or("missing trait body")?;
    signatures(&mut out, "Float", trait_text, "fn ")?;
    signatures(&mut out, "batch", &read("src/batch/kernel.rs")?, "pub fn ")?;
    signatures(&mut out, "batch", &read("src/simd/mod.rs")?, "pub fn ")?;
    let mut exports = lib.lines();
    while let Some(line) = exports.next() {
        if let Some(rest) = line.strip_prefix("pub use ") {
            let mut signature = rest.to_owned();
            while !signature.contains(';') {
                signature.push_str(exports.next().ok_or("unterminated export")?);
            }
            let (module, names) = signature.split_once("::").ok_or("missing export module")?;
            for name in names
                .trim_matches(['{', '}', ';'])
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                out.insert(format!("export/{name}"), format!("{module}::{name}"));
            }
        }
    }
    let header = read("capi/include/ricemath_acoustics.h")?;
    for line in header
        .lines()
        .filter(|l| l.contains("rm_acoustics_") && l.contains('(') && l.ends_with(';'))
    {
        let name = line
            .split('(')
            .next()
            .ok_or("missing C declaration")?
            .split_whitespace()
            .last()
            .ok_or("missing C name")?
            .trim_start_matches('*');
        out.insert(format!("c/{name}"), compact(line));
    }
    Ok(out)
}

#[cfg(test)]
pub(crate) fn differences(expected: &str, actual: &str) -> Vec<String> {
    let parse = |text: &str| -> Pins {
        let mut entries = Pins::new();
        for line in text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let Some((key, value)) = line.split_once('\t') else {
                entries.insert(line.to_owned(), String::new());
                continue;
            };
            assert!(
                entries.insert(key.to_owned(), value.to_owned()).is_none(),
                "duplicate pin {key}"
            );
        }
        entries
    };
    let actual = parse(actual);
    parse(expected)
        .into_iter()
        .filter_map(|(key, value)| {
            (actual.get(&key) != Some(&value)).then(|| {
                format!(
                    "changed or missing {key}: expected {value}, found {:?}",
                    actual.get(&key)
                )
            })
        })
        .collect()
}

fn bits<T: Float>(value: T) -> String {
    if T::MANTISSA_DIGITS == 53 {
        format!("{:016x}", value.to_f64().to_bits())
    } else {
        format!("{:08x}", f32::from_f64(value.to_f64()).to_bits())
    }
}

macro_rules! pin {
            ($out:ident, $precision:ident, $point:ident, $module:ident, $name:ident, $($arg:expr),+ $(,)?) => {{
                let value = $module::$name($($arg),+)?;
                $out.insert(format!("value/{}/{}/{}/{}", $precision, stringify!($module), stringify!($name), $point), bits(value));
            }};
        }

fn air_values<T: Float>(
    out: &mut Pins,
    precision: &str,
    point: usize,
    n: f64,
) -> Result<(), Failure> {
    let t = T::from_f64;
    pin!(
        out,
        precision,
        point,
        air,
        speed_of_sound_air,
        t(270.0 + 10.0 * n)
    );
    pin!(
        out,
        precision,
        point,
        air,
        air_density,
        t(270.0 + 10.0 * n),
        t(90_000.0 + n * 5000.0)
    );
    pin!(
        out,
        precision,
        point,
        air,
        characteristic_impedance_air,
        t(270.0 + 10.0 * n),
        t(90_000.0 + n * 5000.0)
    );
    pin!(
        out,
        precision,
        point,
        air,
        wavelength,
        t(330.0 + n * 5.0),
        t(250.0 * n)
    );
    pin!(
        out,
        precision,
        point,
        air,
        molar_mass_humid_air,
        t(n / 100.0)
    );
    pin!(
        out,
        precision,
        point,
        air,
        heat_capacity_ratio_humid_air,
        t(n / 100.0)
    );
    pin!(
        out,
        precision,
        point,
        air,
        speed_of_sound_humid_air,
        t(280.0 + n * 5.0),
        t(n / 100.0)
    );
    pin!(
        out,
        precision,
        point,
        air,
        humid_air_density,
        t(280.0 + n * 5.0),
        t(100_000.0),
        t(n / 100.0)
    );
    Ok(())
}

fn level_values<T: Float>(
    out: &mut Pins,
    precision: &str,
    point: usize,
    n: f64,
) -> Result<(), Failure> {
    let t = T::from_f64;
    pin!(out, precision, point, db, db_from_power_ratio, t(n * 2.0));
    pin!(
        out,
        precision,
        point,
        db,
        db_from_amplitude_ratio,
        t(n * 2.0)
    );
    pin!(out, precision, point, db, power_ratio_from_db, t(n * 10.0));
    pin!(
        out,
        precision,
        point,
        db,
        amplitude_ratio_from_db,
        t(n * 10.0)
    );
    pin!(
        out,
        precision,
        point,
        db,
        db_difference,
        t(70.0 + n * 5.0),
        t(60.0)
    );
    pin!(
        out,
        precision,
        point,
        levels,
        exposure_level_from_leq,
        t(70.0 + n),
        t(n * 60.0)
    );
    pin!(
        out,
        precision,
        point,
        levels,
        allowed_duration,
        t(80.0 + n * 5.0),
        t(85.0),
        t(28_800.0),
        t(3.0)
    );
    pin!(
        out,
        precision,
        point,
        levels,
        dose_to_twa,
        t(n * 50.0),
        t(85.0),
        t(3.0)
    );
    Ok(())
}

fn partition_values<T: Float>(
    out: &mut Pins,
    precision: &str,
    point: usize,
    n: f64,
) -> Result<(), Failure> {
    let t = T::from_f64;
    pin!(
        out,
        precision,
        point,
        partition,
        mass_law_normal,
        t(n * 5.0),
        t(500.0),
        t(413.0)
    );
    pin!(
        out,
        precision,
        point,
        partition,
        mass_law_diffuse,
        t(n * 5.0),
        t(500.0),
        t(413.0),
        t(1.2)
    );
    pin!(
        out,
        precision,
        point,
        partition,
        critical_frequency,
        t(343.0),
        t(n / 100.0),
        t(2e11),
        t(7800.0),
        t(0.3)
    );
    Ok(())
}

fn reverberation_values<T: Float>(
    out: &mut Pins,
    precision: &str,
    point: usize,
    n: f64,
) -> Result<(), Failure> {
    let t = T::from_f64;
    pin!(
        out,
        precision,
        point,
        room,
        sabine_reverberation_time,
        t(100.0 * n),
        t(20.0),
        t(343.0),
        t(0.001)
    );
    pin!(
        out,
        precision,
        point,
        room,
        eyring_reverberation_time,
        t(100.0 * n),
        t(150.0),
        t(0.2),
        t(343.0),
        t(0.001)
    );
    pin!(
        out,
        precision,
        point,
        room,
        sabine_absorption_area,
        t(100.0 * n),
        t(1.5),
        t(343.0),
        t(0.001)
    );
    pin!(
        out,
        precision,
        point,
        room,
        eyring_mean_coefficient,
        t(100.0 * n),
        t(150.0),
        t(1.5),
        t(343.0),
        t(0.001)
    );
    Ok(())
}

fn room_values<T: Float>(
    out: &mut Pins,
    precision: &str,
    point: usize,
    n: f64,
) -> Result<(), Failure> {
    let t = T::from_f64;
    pin!(
        out,
        precision,
        point,
        room,
        room_constant,
        t(n * 10.0),
        t(0.2)
    );
    pin!(
        out,
        precision,
        point,
        room,
        critical_distance,
        t(n),
        t(50.0)
    );
    pin!(
        out,
        precision,
        point,
        room,
        direct_reverberant_level,
        t(90.0),
        t(2.0),
        t(n),
        t(50.0)
    );
    pin!(
        out,
        precision,
        point,
        room,
        schroeder_frequency,
        t(n),
        t(100.0),
        t(343.0)
    );
    pin!(
        out,
        precision,
        point,
        room,
        mode_count,
        t(100.0),
        t(150.0),
        t(60.0),
        t(n * 100.0),
        t(343.0)
    );
    pin!(
        out,
        precision,
        point,
        room,
        modal_density,
        t(100.0),
        t(150.0),
        t(60.0),
        t(n * 100.0),
        t(343.0)
    );
    pin!(
        out,
        precision,
        point,
        room,
        mean_free_path,
        t(100.0 * n),
        t(150.0)
    );
    pin!(out, precision, point, weighting, a_weighting, t(n * 500.0));
    pin!(out, precision, point, weighting, c_weighting, t(n * 500.0));
    Ok(())
}

fn scalar_values<T: Float>(out: &mut Pins, precision: &str) -> Result<(), Failure> {
    for (point, n) in [1.0, 2.0, 3.0].into_iter().enumerate() {
        let t = T::from_f64;
        air_values::<T>(out, precision, point, n)?;
        level_values::<T>(out, precision, point, n)?;
        partition_values::<T>(out, precision, point, n)?;
        reverberation_values::<T>(out, precision, point, n)?;
        room_values::<T>(out, precision, point, n)?;
        for (variant, weight) in [
            ("A", Weighting::A),
            ("C", Weighting::C),
            ("Z", Weighting::Z),
        ] {
            out.insert(
                format!("value/{precision}/weighting/frequency_weighting/{variant}/{point}"),
                bits(weighting::frequency_weighting(weight, t(n * 500.0))?),
            );
        }
        let index = i32::try_from(point)? - 1;
        out.insert(
            format!("value/{precision}/bands/exact_centre_frequency/{point}"),
            bits(bands::exact_centre_frequency::<T>(3, index)?),
        );
        let band = bands::band_edges::<T>(3, index)?;
        for (field, value) in [
            ("lower", band.lower),
            ("centre", band.centre),
            ("upper", band.upper),
        ] {
            out.insert(
                format!("value/{precision}/bands/band_edges/{field}/{point}"),
                bits(value),
            );
        }
        out.insert(
            format!("value/{precision}/bands/band_index/{point}"),
            bands::band_index(3, t(500.0 * n))?.to_string(),
        );
    }
    Ok(())
}

pub(crate) fn snapshot() -> Result<String, Failure> {
    let mut out = inventory()?;
    scalar_values::<f64>(&mut out, "f64")?;
    scalar_values::<f32>(&mut out, "f32")?;
    let mut text = String::from(
        "# Generated by python3 tools/oracle/gen_plain_api.py; plain compatibility pins, not accuracy oracles.\n# Inputs: tests/plain_api_support/mod.rs, three normal points per scalar, native IEEE hex bits.\n",
    );
    for (key, value) in out {
        writeln!(text, "{key}\t{value}")?;
    }
    Ok(text)
}
