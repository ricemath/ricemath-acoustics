//! Executable README examples and checks of the documentation acceptance criteria.

#[cfg(test)]
mod common;

/// Given the public exports, when reading the README, then each function has one index row.
#[test]
fn readme_indexes_every_root_function() {
    let readme = include_str!("../README.md");
    let root = include_str!("../src/lib.rs");
    // Generated forms use the README entry of their plain function.
    let generated = generated_forms();
    let index = readme.split("\n### `").next().unwrap();
    for export in root.split("pub use ").skip(1) {
        let Some((module, names)) = export.split_once("::{") else {
            continue;
        };
        if module == "types" || module == "number" {
            continue;
        }
        let Some((names, _)) = names.split_once('}') else {
            continue;
        };
        for name in names.split(',').map(str::trim).filter(|n| !n.is_empty()) {
            if generated.contains(name) {
                continue;
            }
            let row = format!("- [`{name}`](#{name}):");
            assert_eq!(index.matches(&row).count(), 1, "index entry for {name}");
        }
    }
    let headings = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut remaining = readme;
    for heading in headings {
        let Some((_, rest)) = remaining.split_once(heading) else {
            panic!("missing or out-of-order heading: {heading}");
        };
        remaining = rest;
    }
}

/// Given search metadata, when checked, then descriptions and lists fit the requested limits.
#[test]
fn package_and_repository_metadata_limits() {
    fn value<'a>(document: &'a str, key: &str) -> &'a str {
        document
            .lines()
            .find_map(|line| line.strip_prefix(&format!("{key} = ")))
            .unwrap_or("")
    }
    fn strings(value: &str) -> Vec<&str> {
        value.split('"').skip(1).step_by(2).collect()
    }
    let cargo = include_str!("../Cargo.toml");
    let metadata = include_str!("../docs/metadata.toml");
    for (doc, limit) in [(cargo, 200), (metadata, 350)] {
        let description = value(doc, "description").trim_matches('"');
        assert_ne!(description, "");
        assert!(description.chars().count() <= limit);
    }
    let keywords = strings(value(cargo, "keywords"));
    assert!(!keywords.is_empty() && keywords.len() <= 5);
    let categories = strings(value(cargo, "categories"));
    let empty_categories: [&str; 0] = [];
    assert_ne!(categories, empty_categories);
    assert!(
        categories
            .iter()
            .all(|c| ["science", "mathematics", "no-std"].contains(c))
    );
    let topics = strings(value(metadata, "topics"));
    assert!(!topics.is_empty() && topics.len() <= 20);
    for term in keywords.iter().chain(&topics) {
        assert!(
            term.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        );
    }
    assert!((10..=20).contains(&strings(value(metadata, "search_phrases")).len()));
}

#[test]
fn combine_decibel_levels_block_1() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::{Error, db_difference, db_mean, db_sum};
    let levels = [90.0_f64, 84.0]; // dB, same reference
    let total = db_sum(&levels)?;
    let mean = db_mean(&levels)?;
    let source = db_difference(total, levels[1])?; // levels[1] is the background
    println!("total {total:.2} dB, mean {mean:.2} dB, source {source:.2} dB");
    assert!((source - levels[0]).abs() < 1e-11);
    assert!(matches!(
        db_difference(80.0_f64, 80.0),
        Err(Error::NoValue { .. })
    ));
    Ok::<(), Error>(())
}

#[test]
fn sound_speed_in_dry_air_block_1() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::{Error, air_density, characteristic_impedance_air};
    use ricemath_acoustics::{speed_of_sound_air, wavelength};
    let temperature = 20.0_f64 + 273.15; // K
    let pressure = 101_325.0; // Pa, absolute
    let speed = speed_of_sound_air(temperature)?; // m/s
    let density = air_density(temperature, pressure)?; // kg/m^3
    let impedance = characteristic_impedance_air(temperature, pressure)?; // rayl
    let lambda = wavelength(speed, 1000.0)?; // m, at 1000 Hz
    println!("c {speed:.1} m/s, rho {density:.3} kg/m^3");
    println!("Z {impedance:.1} rayl, wavelength {lambda:.4} m");
    assert!((impedance - density * speed).abs() < 1e-9);
    assert!(speed_of_sound_air(0.0_f64).is_err());
    Ok::<(), Error>(())
}

#[test]
fn fractional_octave_band_frequencies_block_1() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::{Error, band_edges, band_index, exact_centre_frequency};
    let fraction = 3; // third octave; 1 is octave
    let index = band_index(fraction, 500.0_f64)?;
    let band = band_edges::<f64>(fraction, index)?;
    let (lower, centre, upper) = (band.lower, band.centre, band.upper);
    println!("band {index}: {lower:.2} / {centre:.2} / {upper:.2} Hz");
    let exact = exact_centre_frequency::<f64>(fraction, index)?;
    assert!((exact - centre).abs() < 1e-9);
    assert!(lower <= 500.0 && 500.0 < upper);
    assert!(band_edges::<f64>(0, index).is_err());
    Ok::<(), Error>(())
}

#[test]
fn a_c_z_frequency_weightings_block_1() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::{Error, Weighting, a_weighting, c_weighting, frequency_weighting};
    let frequency = 100.0_f64; // Hz
    let level = 70.0; // dB, unweighted band level
    let a = a_weighting(frequency)?;
    let c = c_weighting(frequency)?;
    let z = frequency_weighting(Weighting::Z, frequency)?;
    println!("A {a:.2} dB, C {c:.2} dB, Z {z:.2} dB");
    println!("A-weighted level {:.2} dB", level + a);
    assert!(a < c);
    assert!(a_weighting(0.0_f64).is_err());
    Ok::<(), Error>(())
}

/// Given every guide, when its Rust blocks change, then each body matches its named test.
#[test]
fn guide_rust_blocks_match_executable_tests() {
    fn trimmed(text: &str) -> String {
        text.lines().map(str::trim).collect::<Vec<_>>().join("\n")
    }
    let tests = include_str!("doc_examples.rs");
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/guide");
    for entry in std::fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        let page = std::fs::read_to_string(&path).unwrap();
        let stem = path
            .file_stem()
            .unwrap()
            .to_str()
            .unwrap()
            .replace('-', "_");
        for (index, block) in page.split("```rust\n").skip(1).enumerate() {
            let (body, _) = block.split_once("```").unwrap();
            let signature = format!("fn {stem}_block_{}()", index + 1);
            let (_, test) = tests.split_once(&signature).unwrap();
            let (test, _) = test.split_once("\n}").unwrap();
            assert!(trimmed(test).contains(&trimmed(body)), "{signature}");
        }
    }
}

/// Given README task groups, when opening the index, then each has a page and a question map.
#[test]
fn guide_index_covers_readme_task_groups() {
    let index = include_str!("../docs/guide/index.md");
    let (_, questions) = index.split_once("## Which function do I need?").unwrap();
    let readme = include_str!("../README.md");
    let (_, groups) = readme.split_once("Guides with worked examples:").unwrap();
    let (groups, _) = groups.split_once("To choose a function").unwrap();
    let mut seen = 0;
    for line in groups.lines().filter(|line| line.starts_with("- [")) {
        seen += 1;
        let (_, link) = line.split_once("/docs/guide/").unwrap();
        let (page, _) = link.split_once(')').unwrap();
        let target = format!("]({page})");
        assert!(questions.contains(&target), "missing question: {page}");
    }
    assert_eq!(seen, 9, "guide links in the README");
}

/// Given README and all guides, when following each Markdown link, then its repository target exists.
#[test]
fn readme_and_guide_links_resolve() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        pages.push(entry.unwrap().path());
    }
    for path in pages {
        let page = std::fs::read_to_string(&path).unwrap();
        for link in page.split("](").skip(1) {
            let (target, _) = link.split_once(')').unwrap();
            let target = target.split('#').next().unwrap();
            if target.is_empty() {
                continue;
            }
            let blob = "https://github.com/ricemath/ricemath-acoustics/blob/main/";
            let resolved = if let Some(rest) = target.strip_prefix(blob) {
                root.join(rest)
            } else if target.contains("://") {
                assert!(
                    path.ends_with("README.md") || path.ends_with("numbers-with-an-uncertainty.md"),
                    "external link: {target}"
                );
                assert!(
                    target.starts_with("https://justanyone.com")
                        || target == "https://github.com/ricemath/ricemath-acoustics/issues",
                    "external link: {target}"
                );
                continue;
            } else {
                path.parent().unwrap().join(target)
            };
            // A joined file NAME.EXT is not in git: its frame NAME.d/_frame.EXT stands for it.
            let resolved = if resolved.exists() {
                resolved
            } else {
                let name = resolved.file_name().and_then(|n| n.to_str()).unwrap_or("");
                let (stem, ext) = name.rsplit_once('.').unwrap_or((name, ""));
                let frame = resolved
                    .parent()
                    .unwrap()
                    .join(format!("{stem}.d"))
                    .join(format!("_frame.{ext}"));
                // `docs/pages/bibliography.md` is made by `tools/bibliography.py` from these parts.
                let made = root.join("docs/bibliography/works.d/_frame.toml");
                if frame.exists() {
                    frame
                } else if resolved.ends_with("docs/pages/bibliography.md") && made.exists() {
                    made
                } else {
                    resolved
                }
            };
            let resolved = resolved
                .canonicalize()
                .unwrap_or_else(|_| panic!("missing link target: {target}"));
            assert!(resolved.starts_with(root), "outside repository: {target}");
        }
    }
}

#[test]
fn leq_sel_and_exceedance_levels_block_1() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::{Error, equivalent_level, exposure_level};
    use ricemath_acoustics::{exceedance_level, exposure_level_from_leq};
    let pressures = [0.02_f64; 8]; // Pa, equally spaced samples
    let reference = 0.000_02; // Pa
    let leq = equivalent_level(&pressures, reference)?;
    let sel = exposure_level(&pressures, 4.0, reference)?;
    assert!((sel - exposure_level_from_leq(leq, 2.0)?).abs() < 1e-10);
    let mut levels = [60.0_f64, 80.0, 70.0]; // dB, same reference
    let l10 = exceedance_level(&mut levels, 10.0)?;
    assert!((l10 - 80.0).abs() < 1e-10);
    assert!(equivalent_level(&[0.0_f64; 8], reference).is_err());
    Ok::<(), Error>(())
}

#[test]
fn room_reverberation_from_absorption_block_1() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::{Error, absorption_area, mean_absorption_coefficient};
    use ricemath_acoustics::{eyring_reverberation_time, millington_reverberation_time};
    use ricemath_acoustics::{sabine_reverberation_time, speed_of_sound_air};
    let areas = [80.0_f64, 120.0]; // m^2
    let coefficients = [0.2, 0.2]; // fractions
    let speed = speed_of_sound_air(293.15)?; // m/s
    let area = absorption_area(&areas, &coefficients)?;
    let mean = mean_absorption_coefficient(&areas, &coefficients)?;
    let sabine = sabine_reverberation_time(100.0, area, speed, 0.0)?;
    let eyring = eyring_reverberation_time(100.0, 200.0, mean, speed, 0.0)?;
    let millington = millington_reverberation_time(100.0, &areas, &coefficients, speed, 0.0)?;
    assert!(eyring < sabine);
    assert!((eyring - millington).abs() < 1e-10);
    assert!(absorption_area(&areas, &[20.0, 20.0]).is_err());
    Ok::<(), Error>(())
}

#[test]
fn schroeder_decay_and_reverberation_time_block_1() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::{Error, decay_time_between, schroeder_decay};
    let mut impulse = [0.0_f64; 128]; // synthetic response, starting at direct sound
    impulse[0] = 1.0;
    for index in 1..impulse.len() {
        impulse[index] = impulse[index - 1] * 0.9;
    }
    let sample_rate = 1000.0; // Hz
    let mut scratch = [0.0; 128]; // caller-owned storage
    schroeder_decay(&impulse, &mut scratch)?;
    assert!(scratch.windows(2).all(|pair| pair[1] <= pair[0]));
    // `decay_time_between` takes the range in dB: start -5 and end -25 dB give T20.
    assert!(decay_time_between(&impulse, sample_rate, -5.0, -25.0, &mut scratch)? > 0.0);
    assert!(schroeder_decay(&impulse, &mut []).is_err());
    Ok::<(), Error>(())
}

#[test]
fn clarity_definition_and_centre_time_block_1() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::{Error, centre_time, clarity, definition};
    let impulse = [1.0_f64; 100]; // synthetic response starting at direct sound
    let sample_rate = 1000.0; // Hz
    let c50 = clarity(&impulse, sample_rate, 0.05)?; // dB
    let d50 = definition(&impulse, sample_rate, 0.05)?; // fraction
    assert!(clarity(&impulse, sample_rate, 0.08)? > c50);
    assert!((d50 - 0.5).abs() < 1e-10);
    assert!(centre_time(&impulse, sample_rate)? > 0.0);
    assert!(clarity(&impulse, sample_rate, 1.0).is_err()); // no late energy
    Ok::<(), Error>(())
}

#[test]
fn mass_law_and_critical_frequency_block_1() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::{Error, characteristic_impedance_air, critical_frequency};
    use ricemath_acoustics::{mass_law_diffuse, mass_law_normal, speed_of_sound_air};
    let speed = speed_of_sound_air(293.15)?; // m/s
    let impedance = characteristic_impedance_air(293.15, 101_325.0)?; // rayl
    let surface_mass = 10.0_f64; // kg/m^2
    let normal = mass_law_normal(surface_mass, 1000.0, impedance)?; // dB
    let angle = core::f64::consts::FRAC_PI_2; // rad
    let diffuse = mass_law_diffuse(surface_mass, 1000.0, impedance, angle)?;
    let coincidence = critical_frequency(speed, 0.01, 2.0e11, 7800.0, 0.3)?;
    // thickness in m, Young's modulus in Pa, density in kg/m^3, Poisson ratio
    assert!(diffuse < normal);
    assert!(coincidence > 0.0);
    assert!(mass_law_diffuse(surface_mass, 1000.0, impedance, 0.0).is_err());
    Ok::<(), Error>(())
}

// The examples of the README run here. `println!` writes into a buffer, so that a test can compare
// the printed result with the result that the README shows.
thread_local! {
    static CAPTURE: core::cell::RefCell<String> = const { core::cell::RefCell::new(String::new()) };
}

macro_rules! println {
    ($($arg:tt)*) => {
        CAPTURE.with(|buffer| {
            let mut buffer = buffer.borrow_mut();
            buffer.push_str(&format!($($arg)*));
            buffer.push('\n');
        })
    };
}

fn captured(run: impl FnOnce() -> Result<(), ricemath_acoustics::Error>) -> String {
    CAPTURE.with(|buffer| buffer.borrow_mut().clear());
    run().unwrap();
    CAPTURE.with(|buffer| core::mem::take(&mut *buffer.borrow_mut()))
}

fn example_quick1() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::{Error, db_sum};

    fn main() -> Result<(), Error> {
        let total = db_sum(&[90.0_f64, 90.0])?;
        println!("{total:.2} dB");
        Ok(())
    }
    main()
}

fn example_quick2() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::{Error, db_sum};

    fn main() {
        match db_sum::<f64>(&[]) {
            Ok(total) => println!("{total} dB"),
            Err(Error::InvalidInput { name, reason }) => {
                println!("bad input {name}: {reason}");
            }
            Err(other) => println!("{other}"),
        }
    }
    main();
    db_sum(&[90.0_f64])?;
    Ok(())
}

fn example_air_density() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::air_density;
    let rho = air_density(293.15_f64, 101_325.0)?;
    println!("{rho:.4} kg/m3");
    Ok(())
}

fn example_characteristic_impedance_air() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::characteristic_impedance_air;
    let z = characteristic_impedance_air(293.15_f64, 101_325.0)?;
    println!("{z:.2} rayl");
    Ok(())
}

fn example_speed_of_sound_air() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::speed_of_sound_air;
    let c = speed_of_sound_air(293.15_f64)?;
    println!("{c:.2} m/s");
    Ok(())
}

fn example_wavelength() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::wavelength;
    let lambda = wavelength(343.0_f64, 1000.0)?;
    println!("{lambda:.3} m");
    Ok(())
}

fn example_band_edges() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::band_edges;
    let band = band_edges::<f64>(3, 0)?;
    println!("{:.2} {:.2} {:.2}", band.lower, band.centre, band.upper);
    Ok(())
}

fn example_band_index() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::band_index;
    let index = band_index::<f64>(3, 1000.0)?;
    println!("{index}");
    Ok(())
}

fn example_exact_centre_frequency() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::exact_centre_frequency;
    let centre = exact_centre_frequency::<f64>(3, 1)?;
    println!("{centre:.2} Hz");
    Ok(())
}

fn example_centre_time() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::centre_time;
    let rate = 1000.0_f64;
    let rate_of_fall = 3.0 * core::f64::consts::LN_10 / 0.5;
    let mut impulse = [0.0_f64; 1000];
    let mut time = 0.0_f64;
    for sample in &mut impulse {
        *sample = (-rate_of_fall * time).exp();
        time += 1.0 / rate;
    }
    let ts = centre_time(&impulse, rate)?;
    println!("{ts:.4} s");
    Ok(())
}

fn example_clarity() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::clarity;
    let rate = 1000.0_f64;
    let rate_of_fall = 3.0 * core::f64::consts::LN_10 / 0.5;
    let mut impulse = [0.0_f64; 1000];
    let mut time = 0.0_f64;
    for sample in &mut impulse {
        *sample = (-rate_of_fall * time).exp();
        time += 1.0 / rate;
    }
    let c50 = clarity(&impulse, rate, 0.05)?;
    println!("{c50:.2} dB");
    Ok(())
}

fn example_definition() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::definition;
    let rate = 1000.0_f64;
    let rate_of_fall = 3.0 * core::f64::consts::LN_10 / 0.5;
    let mut impulse = [0.0_f64; 1000];
    let mut time = 0.0_f64;
    for sample in &mut impulse {
        *sample = (-rate_of_fall * time).exp();
        time += 1.0 / rate;
    }
    let d50 = definition(&impulse, rate, 0.05)?;
    println!("{d50:.4}");
    Ok(())
}

fn example_amplitude_ratio_from_db() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::amplitude_ratio_from_db;
    let ratio = amplitude_ratio_from_db(6.0_f64)?;
    println!("{ratio:.3}");
    Ok(())
}

fn example_db_difference() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::db_difference;
    let source = db_difference(93.0_f64, 85.0)?;
    println!("{source:.2} dB");
    Ok(())
}

fn example_db_from_amplitude_ratio() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::db_from_amplitude_ratio;
    let level = db_from_amplitude_ratio(2.0_f64)?;
    println!("{level:.3} dB");
    Ok(())
}

fn example_db_from_power_ratio() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::db_from_power_ratio;
    let level = db_from_power_ratio(2.0_f64)?;
    println!("{level:.3} dB");
    Ok(())
}

fn example_db_mean() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::db_mean;
    let mean = db_mean(&[80.0_f64, 90.0])?;
    println!("{mean:.2} dB");
    Ok(())
}

fn example_db_sum() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::db_sum;
    let total = db_sum(&[90.0_f64, 90.0])?;
    println!("{total:.2} dB");
    Ok(())
}

fn example_power_ratio_from_db() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::power_ratio_from_db;
    let ratio = power_ratio_from_db(3.0_f64)?;
    println!("{ratio:.3}");
    Ok(())
}

fn example_decay_time_between() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::decay_time_between;
    let rate = 1000.0_f64;
    let rate_of_fall = 3.0 * core::f64::consts::LN_10 / 0.5;
    let mut impulse = [0.0_f64; 1000];
    let mut time = 0.0_f64;
    for sample in &mut impulse {
        *sample = (-rate_of_fall * time).exp();
        time += 1.0 / rate;
    }
    let mut scratch = [0.0_f64; 1000];
    let t = decay_time_between(&impulse, rate, -5.0, -25.0, &mut scratch)?;
    println!("{t:.3} s");
    Ok(())
}

fn example_schroeder_decay() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::schroeder_decay;
    let impulse = [1.0_f64, 0.5, 0.25, 0.125];
    let mut curve = [0.0_f64; 4];
    schroeder_decay(&impulse, &mut curve)?;
    println!(
        "{:.2} {:.2} {:.2} {:.2}",
        curve[0], curve[1], curve[2], curve[3]
    );
    Ok(())
}

fn example_equivalent_level() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::equivalent_level;
    let pressures = [0.02_f64, -0.02, 0.02, -0.02];
    let leq = equivalent_level(&pressures, 0.00002)?;
    println!("{leq:.2} dB");
    Ok(())
}

fn example_exceedance_level() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::exceedance_level;
    let mut levels = [
        60.0_f64, 72.0, 65.0, 80.0, 55.0, 70.0, 62.0, 68.0, 75.0, 58.0,
    ];
    let l10 = exceedance_level(&mut levels, 10.0)?;
    println!("{l10:.1} dB");
    Ok(())
}

fn example_exposure_level() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::exposure_level;
    let pressures = [0.02_f64, -0.02, 0.02, -0.02];
    let sel = exposure_level(&pressures, 4.0, 0.00002)?;
    println!("{sel:.2} dB");
    Ok(())
}

fn example_exposure_level_from_leq() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::exposure_level_from_leq;
    let sel = exposure_level_from_leq(70.0_f64, 60.0)?;
    println!("{sel:.2} dB");
    Ok(())
}

fn example_critical_frequency() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::critical_frequency;
    let fc = critical_frequency(343.0_f64, 0.012, 3.0e9, 800.0, 0.3)?;
    println!("{fc:.1} Hz");
    Ok(())
}

fn example_mass_law_diffuse() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::mass_law_diffuse;
    let tl = mass_law_diffuse(10.0_f64, 500.0, 413.0, 1.2)?;
    println!("{tl:.2} dB");
    Ok(())
}

fn example_mass_law_normal() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::mass_law_normal;
    let tl = mass_law_normal(10.0_f64, 500.0, 413.0)?;
    println!("{tl:.2} dB");
    Ok(())
}

fn example_absorption_area() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::absorption_area;
    let area = absorption_area(&[40.0_f64, 30.0, 30.0], &[0.1, 0.3, 0.05])?;
    println!("{area:.2} m2");
    Ok(())
}

fn example_eyring_reverberation_time() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::eyring_reverberation_time;
    let t = eyring_reverberation_time(200.0_f64, 100.0, 0.145, 343.0, 0.0)?;
    println!("{t:.3} s");
    Ok(())
}

fn example_mean_absorption_coefficient() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::mean_absorption_coefficient;
    let mean = mean_absorption_coefficient(&[40.0_f64, 30.0, 30.0], &[0.1, 0.3, 0.05])?;
    println!("{mean:.4}");
    Ok(())
}

fn example_millington_reverberation_time() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::millington_reverberation_time;
    let t = millington_reverberation_time(
        200.0_f64,
        &[40.0, 30.0, 30.0],
        &[0.1, 0.3, 0.05],
        343.0,
        0.0,
    )?;
    println!("{t:.3} s");
    Ok(())
}

fn example_sabine_reverberation_time() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::sabine_reverberation_time;
    let t = sabine_reverberation_time(200.0_f64, 14.5, 343.0, 0.0)?;
    println!("{t:.3} s");
    Ok(())
}

fn example_a_weighting() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::a_weighting;
    let a = a_weighting(100.0_f64)?;
    println!("{a:.2} dB");
    Ok(())
}

fn example_c_weighting() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::c_weighting;
    let c = c_weighting(100.0_f64)?;
    println!("{c:.2} dB");
    Ok(())
}

fn example_frequency_weighting() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::{Weighting, frequency_weighting};
    let z = frequency_weighting(Weighting::Z, 100.0_f64)?;
    let a = frequency_weighting(Weighting::A, 100.0_f64)?;
    println!("{z:.1} {a:.2}");
    Ok(())
}

type Run = fn() -> Result<(), ricemath_acoustics::Error>;

fn example_cases() -> [(&'static str, Run); 36] {
    [
        ("quick1", example_quick1),
        ("quick2", example_quick2),
        ("air_density", example_air_density),
        (
            "characteristic_impedance_air",
            example_characteristic_impedance_air,
        ),
        ("speed_of_sound_air", example_speed_of_sound_air),
        ("wavelength", example_wavelength),
        ("band_edges", example_band_edges),
        ("band_index", example_band_index),
        ("exact_centre_frequency", example_exact_centre_frequency),
        ("centre_time", example_centre_time),
        ("clarity", example_clarity),
        ("definition", example_definition),
        ("amplitude_ratio_from_db", example_amplitude_ratio_from_db),
        ("db_difference", example_db_difference),
        ("db_from_amplitude_ratio", example_db_from_amplitude_ratio),
        ("db_from_power_ratio", example_db_from_power_ratio),
        ("db_mean", example_db_mean),
        ("db_sum", example_db_sum),
        ("power_ratio_from_db", example_power_ratio_from_db),
        ("decay_time_between", example_decay_time_between),
        ("schroeder_decay", example_schroeder_decay),
        ("equivalent_level", example_equivalent_level),
        ("exceedance_level", example_exceedance_level),
        ("exposure_level", example_exposure_level),
        ("exposure_level_from_leq", example_exposure_level_from_leq),
        ("critical_frequency", example_critical_frequency),
        ("mass_law_diffuse", example_mass_law_diffuse),
        ("mass_law_normal", example_mass_law_normal),
        ("absorption_area", example_absorption_area),
        (
            "eyring_reverberation_time",
            example_eyring_reverberation_time,
        ),
        (
            "mean_absorption_coefficient",
            example_mean_absorption_coefficient,
        ),
        (
            "millington_reverberation_time",
            example_millington_reverberation_time,
        ),
        (
            "sabine_reverberation_time",
            example_sabine_reverberation_time,
        ),
        ("a_weighting", example_a_weighting),
        ("c_weighting", example_c_weighting),
        ("frequency_weighting", example_frequency_weighting),
    ]
}

/// Given each README example, when it runs, then it prints the result that the README shows.
#[test]
fn readme_examples_run_and_print_the_shown_result() {
    fn trimmed(text: &str) -> String {
        // README lines are broken at 72 characters, the test source at rustfmt width.
        text.split_whitespace()
            .collect::<String>()
            .replace(",)", ")")
    }
    fn until_fence(text: &str) -> &str {
        text.split_once("```").unwrap().0
    }
    fn after<'a>(text: &'a str, fence: &str) -> &'a str {
        text.split_once(fence).unwrap().1
    }
    let readme = include_str!("../README.md");
    let source = include_str!("doc_examples.rs");
    let cases = example_cases();
    for (name, run) in cases {
        let (example, shown) = if let Some(number) = name.strip_prefix("quick") {
            let quick = after(readme, "## Quick start");
            let quick = quick.split_once("## Functions").unwrap().0;
            let at = number.parse::<usize>().unwrap();
            let rust: Vec<&str> = quick.split("```rust\n").skip(1).collect();
            let text: Vec<&str> = quick.split("```text\n").skip(1).collect();
            (until_fence(rust[at - 1]), until_fence(text[at - 1]))
        } else {
            let section = after(readme, &format!("### `{name}`\n"));
            let section = section.split("\n### ").next().unwrap();
            let section = after(section, "- **Example:**");
            (
                until_fence(after(section, "```rust\n")),
                until_fence(after(section, "```text\n")),
            )
        };
        let signature = format!("fn example_{name}()");
        let test = after(source, &signature);
        let test = test.split("\n}").next().unwrap();
        assert!(
            trimmed(test).contains(&trimmed(example)),
            "{name}: the example differs from its test"
        );
        assert_eq!(captured(run), shown, "{name}: printed result");
    }
}

#[test]
fn numbers_with_an_uncertainty_block_1() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::{Error, speed_of_sound_air};
    let speed = speed_of_sound_air(293.15_f64)?;
    println!("{speed:.3} m/s");
    Ok::<(), Error>(())
}

#[test]
fn numbers_with_an_uncertainty_block_2() -> Result<(), ricemath_acoustics::uncertain::UncertainError>
{
    use ricemath_acoustics::air::speed_of_sound_air_u;
    use ricemath_acoustics::uncertain::Measured;
    use ricemath_acoustics::uncertain::UncertainError;
    let temperature = Measured::new(293.15_f64, 0.5)?;
    let speed = speed_of_sound_air_u(temperature)?;
    println!("{:.3} m/s +/- {:.3} m/s", speed.value, speed.std_dev);
    println!("warning: {:?}", speed.warning.map(|w| w.to_string()));
    Ok::<(), UncertainError>(())
}

#[test]
fn numbers_with_an_uncertainty_block_3() -> Result<(), ricemath_acoustics::uncertain::UncertainError>
{
    use ricemath_acoustics::air::speed_of_sound_air_u;
    use ricemath_acoustics::uncertain::Measured;
    use ricemath_acoustics::uncertain::UncertainError;
    let temperature = Measured::new(0.3_f64, 0.2)?;
    let speed = speed_of_sound_air_u(temperature)?;
    println!("{:.3} m/s +/- {:.3} m/s", speed.value, speed.std_dev);
    println!("warning: {:?}", speed.warning.map(|w| w.to_string()));
    Ok::<(), UncertainError>(())
}

/// Given the guide page, when the gate runs each example, then its output equals the shown output.
#[test]
fn numbers_with_an_uncertainty_output_equals_the_page() {
    use ricemath_acoustics::air::{speed_of_sound_air, speed_of_sound_air_u};
    use ricemath_acoustics::uncertain::Measured;
    let page = include_str!("../docs/guide/numbers-with-an-uncertainty.md");
    let plain = speed_of_sound_air(293.15_f64).unwrap();
    let readme = include_str!("../README.md");
    assert!(readme.contains("// 343.236 m/s +/- 0.293 m/s"));
    assert!(page.contains(&format!("```text\n{plain:.3} m/s\n```")));
    for (v, s, warn) in [
        (293.15_f64, 0.5, "None"),
        (0.3, 0.2, "Some(\"near_limit: temperature\")"),
    ] {
        let r = speed_of_sound_air_u(Measured::new(v, s).unwrap()).unwrap();
        let shown = format!(
            "{:.3} m/s +/- {:.3} m/s\nwarning: {warn}",
            r.value, r.std_dev
        );
        assert_eq!(r.warning.map(|w| w.to_string()).is_some(), warn != "None");
        assert!(page.contains(&format!("```text\n{shown}\n```")), "{shown}");
    }
}

#[test]
fn worked_examples_have_runnable_rust_and_matching_results() {
    let page = include_str!("../docs/pages/examples.md");
    let source = include_str!("doc_examples.rs");
    let cases: [(&str, &str, Run); 3] = [
        ("Combine two sound levels", "levels", example_worked_levels),
        ("Check a room echo", "room", example_worked_room),
        ("Find a band for a tone", "band", example_worked_band),
    ];
    for (heading, suffix, run) in cases {
        let section = page.split(&format!("## {heading}\n")).nth(1).unwrap();
        let rust = section
            .split("```rust\n")
            .nth(1)
            .unwrap()
            .split("```")
            .next()
            .unwrap();
        let python = section
            .split("```python\n")
            .nth(1)
            .unwrap()
            .split("```")
            .next()
            .unwrap();
        assert!(python.contains("print("), "{heading}: Python prints result");
        let signature = format!("fn example_worked_{suffix}()");
        let test = source
            .split(&signature)
            .nth(1)
            .unwrap()
            .split("\n}")
            .next()
            .unwrap();
        assert!(test.contains("println!"));
        assert!(rust.contains("println!"));
        let output = section
            .split("```text\n")
            .nth(1)
            .unwrap()
            .split("```")
            .next()
            .unwrap();
        assert_eq!(captured(run), output, "{heading}: printed result");
    }
    assert!(page.starts_with("# Worked examples\n"));
    let readme = include_str!("../README.md");
    assert!(readme.contains("[Worked examples](docs/pages/examples.md)"));
}

fn example_worked_levels() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::db_sum;
    let total = db_sum(&[90.0_f64, 84.0])?;
    println!("{total:.2} dB");
    Ok(())
}

fn example_worked_room() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::sabine_reverberation_time;
    let time = sabine_reverberation_time(100.0_f64, 20.0, 343.0, 0.0)?;
    println!("{time:.2} s");
    Ok(())
}

fn example_worked_band() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::band_index;
    let index = band_index::<f64>(3, 500.0)?;
    println!("third-octave band {index}");
    Ok(())
}

/// The generator owns these names; handwritten forms still need documentation.
fn generated_forms() -> std::collections::BTreeSet<String> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/generated");
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(|entry| std::fs::read_to_string(entry.ok()?.path()).ok())
        .flat_map(|text| {
            text.lines()
                .filter_map(|line| line.strip_prefix("pub fn "))
                .filter_map(|rest| rest.split(['(', '<']).next())
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect()
}
