//! Shared, read-only snapshot collection for the test and the explicit generator.
use ricemath_acoustics::{Float, Weighting, air, bands, db, levels, partition, room, weighting};
use std::collections::BTreeMap;
use std::fs;

type Pins = BTreeMap<String, String>;

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap()
}

fn compact(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

fn signatures(out: &mut Pins, module: &str, text: &str, prefix: &str) {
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
            signature.push_str(lines.next().unwrap());
        }
        let signature = signature.split(['{', ';']).next().unwrap();
        assert!(
            out.insert(format!("rust/{module}/{name}"), compact(signature))
                .is_none()
        );
    }
}

pub(crate) fn inventory() -> Pins {
    let mut out = Pins::new();
    let lib = read("src/lib.rs");
    for line in lib.lines() {
        if let Some(module) = line
            .strip_prefix("pub mod ")
            .and_then(|s| s.strip_suffix(';'))
        {
            signatures(
                &mut out,
                module,
                &read(&format!("src/{module}.rs")),
                "pub fn ",
            );
        }
    }
    signatures(&mut out, "DecayRange", &read("src/types.rs"), "pub fn ");
    let float = read("src/float.rs");
    let trait_text = float
        .split("pub trait Float:")
        .nth(1)
        .unwrap()
        .split("\n}")
        .next()
        .unwrap();
    signatures(&mut out, "Float", trait_text, "fn ");
    signatures(&mut out, "batch", &read("src/batch/kernel.rs"), "pub fn ");
    signatures(&mut out, "batch", &read("src/simd/mod.rs"), "pub fn ");
    let mut exports = lib.lines();
    while let Some(line) = exports.next() {
        if let Some(rest) = line.strip_prefix("pub use ") {
            let mut signature = rest.to_owned();
            while !signature.contains(';') {
                signature.push_str(exports.next().unwrap());
            }
            let module = signature.split("::").next().unwrap();
            out.insert(format!("export/{module}"), compact(&signature));
        }
    }
    let header = read("capi/include/ricemath_acoustics.h");
    for line in header
        .lines()
        .filter(|l| l.contains("rm_acoustics_") && l.contains('(') && l.ends_with(';'))
    {
        let name = line
            .split('(')
            .next()
            .unwrap()
            .split_whitespace()
            .last()
            .unwrap()
            .trim_start_matches('*');
        out.insert(format!("c/{name}"), compact(line));
    }
    out
}

pub(crate) fn differences(expected: &str, actual: &str) -> Vec<String> {
    let parse = |text: &str| -> Pins {
        let mut entries = Pins::new();
        for line in text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (key, value) = line.split_once('\t').unwrap();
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

fn scalar_values<T: Float>(out: &mut Pins, precision: &str) {
    for (point, n) in [1.0, 2.0, 3.0].into_iter().enumerate() {
        let t = T::from_f64;
        macro_rules! pin {
            ($module:ident, $name:ident, $($arg:expr),+ $(,)?) => {{
                let value = $module::$name($($arg),+).unwrap();
                out.insert(format!("value/{precision}/{}/{}/{point}", stringify!($module), stringify!($name)), bits(value));
            }};
        }
        pin!(air, speed_of_sound_air, t(270.0 + 10.0 * n));
        pin!(
            air,
            air_density,
            t(270.0 + 10.0 * n),
            t(90_000.0 + n * 5000.0)
        );
        pin!(
            air,
            characteristic_impedance_air,
            t(270.0 + 10.0 * n),
            t(90_000.0 + n * 5000.0)
        );
        pin!(air, wavelength, t(330.0 + n * 5.0), t(250.0 * n));
        pin!(air, molar_mass_humid_air, t(n / 100.0));
        pin!(air, heat_capacity_ratio_humid_air, t(n / 100.0));
        pin!(
            air,
            speed_of_sound_humid_air,
            t(280.0 + n * 5.0),
            t(n / 100.0)
        );
        pin!(
            air,
            humid_air_density,
            t(280.0 + n * 5.0),
            t(100_000.0),
            t(n / 100.0)
        );
        pin!(db, db_from_power_ratio, t(n * 2.0));
        pin!(db, db_from_amplitude_ratio, t(n * 2.0));
        pin!(db, power_ratio_from_db, t(n * 10.0));
        pin!(db, amplitude_ratio_from_db, t(n * 10.0));
        pin!(db, db_difference, t(70.0 + n * 5.0), t(60.0));
        pin!(levels, exposure_level_from_leq, t(70.0 + n), t(n * 60.0));
        pin!(
            levels,
            allowed_duration,
            t(80.0 + n * 5.0),
            t(85.0),
            t(28_800.0),
            t(3.0)
        );
        pin!(levels, dose_to_twa, t(n * 50.0), t(85.0), t(3.0));
        pin!(partition, mass_law_normal, t(n * 5.0), t(500.0), t(413.0));
        pin!(
            partition,
            mass_law_diffuse,
            t(n * 5.0),
            t(500.0),
            t(413.0),
            t(1.2)
        );
        pin!(
            partition,
            critical_frequency,
            t(343.0),
            t(n / 100.0),
            t(2e11),
            t(7800.0),
            t(0.3)
        );
        pin!(
            room,
            sabine_reverberation_time,
            t(100.0 * n),
            t(20.0),
            t(343.0),
            t(0.001)
        );
        pin!(
            room,
            eyring_reverberation_time,
            t(100.0 * n),
            t(150.0),
            t(0.2),
            t(343.0),
            t(0.001)
        );
        pin!(
            room,
            sabine_absorption_area,
            t(100.0 * n),
            t(1.5),
            t(343.0),
            t(0.001)
        );
        pin!(
            room,
            eyring_mean_coefficient,
            t(100.0 * n),
            t(150.0),
            t(1.5),
            t(343.0),
            t(0.001)
        );
        pin!(room, room_constant, t(n * 10.0), t(0.2));
        pin!(room, critical_distance, t(n), t(50.0));
        pin!(
            room,
            direct_reverberant_level,
            t(90.0),
            t(2.0),
            t(n),
            t(50.0)
        );
        pin!(room, schroeder_frequency, t(n), t(100.0), t(343.0));
        pin!(
            room,
            mode_count,
            t(100.0),
            t(150.0),
            t(60.0),
            t(n * 100.0),
            t(343.0)
        );
        pin!(
            room,
            modal_density,
            t(100.0),
            t(150.0),
            t(60.0),
            t(n * 100.0),
            t(343.0)
        );
        pin!(room, mean_free_path, t(100.0 * n), t(150.0));
        pin!(weighting, a_weighting, t(n * 500.0));
        pin!(weighting, c_weighting, t(n * 500.0));
        for (variant, weight) in [
            ("A", Weighting::A),
            ("C", Weighting::C),
            ("Z", Weighting::Z),
        ] {
            out.insert(
                format!("value/{precision}/weighting/frequency_weighting/{variant}/{point}"),
                bits(weighting::frequency_weighting(weight, t(n * 500.0)).unwrap()),
            );
        }
        let index = i32::try_from(point).unwrap() - 1;
        out.insert(
            format!("value/{precision}/bands/exact_centre_frequency/{point}"),
            bits(bands::exact_centre_frequency::<T>(3, index).unwrap()),
        );
        let band = bands::band_edges::<T>(3, index).unwrap();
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
            bands::band_index(3, t(500.0 * n)).unwrap().to_string(),
        );
    }
}

pub(crate) fn snapshot() -> String {
    let mut out = inventory();
    scalar_values::<f64>(&mut out, "f64");
    scalar_values::<f32>(&mut out, "f32");
    let mut text = String::from(
        "# Generated by python3 tools/oracle/gen_plain_api.py; plain compatibility pins, not accuracy oracles.\n# Inputs: tests/plain_api_support/mod.rs, three normal points per scalar, native IEEE hex bits.\n",
    );
    for (key, value) in out {
        text.push_str(&format!("{key}\t{value}\n"));
    }
    text
}
