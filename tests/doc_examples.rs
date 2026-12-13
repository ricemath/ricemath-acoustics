//! Executable README examples and checks of the documentation acceptance criteria.

#[cfg(test)]
mod common;

/// Given the public exports, when reading the README, then each function has one index row.
#[test]
fn readme_indexes_every_root_function() {
    let readme = include_str!("../README.md");
    let root = include_str!("../src/lib.rs");
    for export in root.split("pub use ").skip(1) {
        let Some((module, names)) = export.split_once("::{") else {
            continue;
        };
        if module == "types" {
            continue;
        }
        let Some((names, _)) = names.split_once('}') else {
            continue;
        };
        for name in names.split(',').map(str::trim).filter(|n| !n.is_empty()) {
            let row = format!("| [`{name}`](#{name}) |");
            assert_eq!(readme.matches(&row).count(), 1, "index entry for {name}");
            assert!(
                readme.contains(&format!("### `{name}`\n")),
                "section for {name}"
            );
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

/// Given the README, when its Rust blocks change, then each body matches its test and prints the block after it.
#[test]
fn readme_rust_blocks_match_executable_tests() {
    let readme = include_str!("../README.md");
    let tests = include_str!("doc_examples.rs");
    let mut count = 0;
    for (index, block) in readme.split("```rust\n").skip(1).enumerate() {
        let Some((body, rest)) = block.split_once("```") else {
            panic!("unclosed Rust block");
        };
        let Some(text) = rest.strip_prefix("\n\nOutput:\n\n```text\n") else {
            continue;
        };
        let (printed, _) = text.split_once("\n```").expect("unclosed output block");
        count += 1;
        let signature = format!("fn readme_block_{count}()");
        let Some((_, after)) = tests.split_once(&signature) else {
            panic!("missing executable test: {signature}");
        };
        let (function, _) = after.split_once("\n}\n").expect("end of test");
        // Compare without white space and without trailing commas, so that rustfmt may wrap lines.
        let squash = |s: &str| s.split_whitespace().collect::<String>().replace(",)", ")");
        assert!(squash(function).contains(&squash(body)), "{signature}");
        let _ = index;
        assert_eq!(readme_output(count), printed, "{signature} output");
    }
    assert_eq!(count, 37);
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
    let (_, help) = readme.split_once("## Help").unwrap();
    let mut pages = 0;
    for link in help.split("](").skip(1) {
        let Some((_, page)) = link.split_once("/docs/guide/") else {
            continue;
        };
        let (page, _) = page.split_once(')').unwrap();
        if page != "index.md" {
            pages += 1;
            let target = format!("]({page})");
            assert!(questions.contains(&target), "missing question: {page}");
        }
    }
    assert_eq!(pages, 9);
}

/// Given README and all guides, when following each Markdown link, then its repository target exists.
/// The README links are absolute links to the main branch, so the test maps them to the checkout.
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
            let prefix = "https://github.com/ricemath/ricemath-acoustics/blob/main/";
            if let Some(local) = target.strip_prefix(prefix) {
                assert!(
                    root.join(local.split('#').next().unwrap()).exists(),
                    "missing: {local}"
                );
                continue;
            }
            if target.contains("://") || target.starts_with('#') {
                continue;
            }
            let target = target.split('#').next().unwrap();
            let resolved = path.parent().unwrap().join(target).canonicalize().unwrap();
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
    use ricemath_acoustics::{DecayRange, Error, decay_time, decay_time_between, schroeder_decay};
    let mut impulse = [0.0_f64; 128]; // synthetic response, starting at direct sound
    impulse[0] = 1.0;
    for index in 1..impulse.len() {
        impulse[index] = impulse[index - 1] * 0.9;
    }
    let sample_rate = 1000.0; // Hz
    let mut scratch = [0.0; 128]; // caller-owned storage
    schroeder_decay(&impulse, &mut scratch)?;
    assert!(scratch.windows(2).all(|pair| pair[1] <= pair[0]));
    for range in [DecayRange::EarlyDecay, DecayRange::T20, DecayRange::T30] {
        let seconds = decay_time(&impulse, sample_rate, range, &mut scratch)?;
        assert!(seconds > 0.0);
    }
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

/// The printed output of the README block with this number (1-based).
fn readme_output(number: usize) -> String {
    let outputs: [fn() -> String; 37] = [
        readme_block_1,
        readme_block_2,
        readme_block_3,
        readme_block_4,
        readme_block_5,
        readme_block_6,
        readme_block_7,
        readme_block_8,
        readme_block_9,
        readme_block_10,
        readme_block_11,
        readme_block_12,
        readme_block_13,
        readme_block_14,
        readme_block_15,
        readme_block_16,
        readme_block_17,
        readme_block_18,
        readme_block_19,
        readme_block_20,
        readme_block_21,
        readme_block_22,
        readme_block_23,
        readme_block_24,
        readme_block_25,
        readme_block_26,
        readme_block_27,
        readme_block_28,
        readme_block_29,
        readme_block_30,
        readme_block_31,
        readme_block_32,
        readme_block_33,
        readme_block_34,
        readme_block_35,
        readme_block_36,
        readme_block_37,
    ];
    outputs[number - 1]().trim_end().to_string()
}

// BEGIN README EXAMPLES (generated; do not edit by hand)
thread_local! {
    static OUT: core::cell::RefCell<String> = const { core::cell::RefCell::new(String::new()) };
}
fn emit(text: &str) {
    OUT.with(|out| {
        let mut out = out.borrow_mut();
        out.push_str(text);
        out.push('\n');
    });
}
fn take() -> String {
    OUT.with(|out| core::mem::take(&mut *out.borrow_mut()))
}
macro_rules! println {
    ($($arg:tt)*) => {
        emit(&format!($($arg)*))
    };
}
fn readme_block_1() -> String {
    take();
    {
        use ricemath_acoustics::{Error, db_sum};

        fn main() -> Result<(), Error> {
            let total = db_sum(&[90.0_f64, 90.0])?;
            println!("Two 90 dB sources give {total:.2} dB.");
            Ok(())
        }
        main().unwrap();
    }
    take()
}
fn readme_block_2() -> String {
    take();
    {
        use ricemath_acoustics::db_sum;

        fn main() {
            match db_sum::<f64>(&[]) {
                Ok(total) => println!("Total: {total} dB."),
                Err(error) => println!("Error: {error}"),
            }
        }
        main();
    }
    take()
}
fn readme_block_3() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::speed_of_sound_air;
        let c = speed_of_sound_air(293.15_f64)?;
        println!("{c:.2} m/s");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_4() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::air_density;
        let rho = air_density(293.15_f64, 101_325.0)?;
        println!("{rho:.4} kg/m^3");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_5() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::characteristic_impedance_air;
        let z = characteristic_impedance_air(293.15_f64, 101_325.0)?;
        println!("{z:.2} rayl");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_6() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::wavelength;
        let lambda = wavelength(343.0_f64, 1000.0)?;
        println!("{lambda:.3} m");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_7() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::exact_centre_frequency;
        let f = exact_centre_frequency::<f64>(3, 1)?;
        println!("{f:.2} Hz");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_8() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::band_edges;
        let band = band_edges::<f64>(3, 0)?;
        println!(
            "{:.2} / {:.2} / {:.2} Hz",
            band.lower, band.centre, band.upper
        );
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_9() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::band_index;
        let index = band_index(3, 500.0_f64)?;
        println!("band {index}");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_10() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::db_from_power_ratio;
        let level = db_from_power_ratio(100.0_f64)?;
        println!("{level:.2} dB");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_11() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::db_from_amplitude_ratio;
        let level = db_from_amplitude_ratio(2.0_f64)?;
        println!("{level:.2} dB");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_12() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::power_ratio_from_db;
        let ratio = power_ratio_from_db(3.0_f64)?;
        println!("{ratio:.3}");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_13() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::amplitude_ratio_from_db;
        let ratio = amplitude_ratio_from_db(6.0_f64)?;
        println!("{ratio:.3}");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_14() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::db_sum;
        let total = db_sum(&[90.0_f64, 84.0])?;
        println!("{total:.2} dB");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_15() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::db_mean;
        let mean = db_mean(&[90.0_f64, 84.0])?;
        println!("{mean:.2} dB");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_16() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::db_difference;
        let source = db_difference(91.0_f64, 84.0)?;
        println!("{source:.2} dB");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_17() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::schroeder_decay;
        let mut impulse = [0.0_f64; 400];
        let mut level = 1.0_f64;
        for sample in &mut impulse {
            *sample = level;
            level *= 0.98;
        }
        let sample_rate = 1000.0; // Hz
        let mut curve = [0.0_f64; 400];
        schroeder_decay(&impulse, &mut curve)?;
        println!(
            "{:.2} dB, {:.2} dB, {:.2} dB",
            curve[0], curve[100], curve[200]
        );
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_18() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::{DecayRange, decay_time};
        let mut impulse = [0.0_f64; 400];
        let mut level = 1.0_f64;
        for sample in &mut impulse {
            *sample = level;
            level *= 0.98;
        }
        let sample_rate = 1000.0; // Hz
        let mut scratch = [0.0_f64; 400];
        let t20 = decay_time(&impulse, sample_rate, DecayRange::T20, &mut scratch)?;
        println!("T20 {t20:.3} s");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_19() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::decay_time_between;
        let mut impulse = [0.0_f64; 400];
        let mut level = 1.0_f64;
        for sample in &mut impulse {
            *sample = level;
            level *= 0.98;
        }
        let sample_rate = 1000.0; // Hz
        let mut scratch = [0.0_f64; 400];
        let t = decay_time_between(&impulse, sample_rate, -5.0, -20.0, &mut scratch)?;
        println!("{t:.3} s");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_20() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::equivalent_level;
        let pressures = [0.02_f64, -0.02, 0.02, -0.02]; // Pa
        let leq = equivalent_level(&pressures, 0.000_02)?;
        println!("{leq:.2} dB");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_21() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::exposure_level;
        let pressures = [0.02_f64, -0.02, 0.02, -0.02]; // Pa
        let sel = exposure_level(&pressures, 4.0, 0.000_02)?;
        println!("{sel:.2} dB");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_22() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::exposure_level_from_leq;
        let sel = exposure_level_from_leq(60.0_f64, 100.0)?;
        println!("{sel:.2} dB");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_23() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::exceedance_level;
        let mut levels = [60.0_f64, 80.0, 70.0, 65.0, 75.0];
        let l10 = exceedance_level(&mut levels, 10.0)?;
        println!("{l10:.1} dB");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_24() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::mass_law_normal;
        let loss = mass_law_normal(10.0_f64, 1000.0, 413.5)?;
        println!("{loss:.2} dB");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_25() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::mass_law_diffuse;
        let loss = mass_law_diffuse(10.0_f64, 1000.0, 413.5, 1.3614)?;
        println!("{loss:.2} dB");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_26() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::critical_frequency;
        let f = critical_frequency(343.0_f64, 0.01, 2.0e11, 7800.0, 0.3)?;
        println!("{f:.1} Hz");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_27() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::absorption_area;
        let area = absorption_area(&[80.0_f64, 120.0], &[0.1, 0.3])?;
        println!("{area:.1} m^2");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_28() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::mean_absorption_coefficient;
        let mean = mean_absorption_coefficient(&[80.0_f64, 120.0], &[0.1, 0.3])?;
        println!("{mean:.3}");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_29() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::sabine_reverberation_time;
        let t = sabine_reverberation_time(100.0_f64, 32.0, 343.0, 0.0)?;
        println!("{t:.3} s");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_30() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::eyring_reverberation_time;
        let t = eyring_reverberation_time(100.0_f64, 200.0, 0.16, 343.0, 0.0)?;
        println!("{t:.3} s");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_31() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::millington_reverberation_time;
        let t = millington_reverberation_time(100.0_f64, &[80.0, 120.0], &[0.1, 0.3], 343.0, 0.0)?;
        println!("{t:.3} s");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_32() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::clarity;
        let mut impulse = [0.0_f64; 400];
        let mut level = 1.0_f64;
        for sample in &mut impulse {
            *sample = level;
            level *= 0.98;
        }
        let sample_rate = 1000.0; // Hz
        let c50 = clarity(&impulse, sample_rate, 0.05)?;
        println!("C50 {c50:.2} dB");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_33() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::definition;
        let mut impulse = [0.0_f64; 400];
        let mut level = 1.0_f64;
        for sample in &mut impulse {
            *sample = level;
            level *= 0.98;
        }
        let sample_rate = 1000.0; // Hz
        let d50 = definition(&impulse, sample_rate, 0.05)?;
        println!("D50 {d50:.3}");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_34() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::centre_time;
        let mut impulse = [0.0_f64; 400];
        let mut level = 1.0_f64;
        for sample in &mut impulse {
            *sample = level;
            level *= 0.98;
        }
        let sample_rate = 1000.0; // Hz
        let ts = centre_time(&impulse, sample_rate)?;
        println!("{ts:.4} s");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_35() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::a_weighting;
        let a = a_weighting(100.0_f64)?;
        println!("{a:.2} dB");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_36() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::c_weighting;
        let c = c_weighting(100.0_f64)?;
        println!("{c:.2} dB");
        Ok(())
    })()
    .unwrap();
    take()
}
fn readme_block_37() -> String {
    take();
    (|| -> Result<(), ricemath_acoustics::Error> {
        use ricemath_acoustics::{Weighting, frequency_weighting};
        let a = frequency_weighting(Weighting::A, 1000.0_f64)?;
        let z = frequency_weighting(Weighting::Z, 1000.0_f64)?;
        println!("A {a:.2} dB, Z {z:.2} dB");
        Ok(())
    })()
    .unwrap();
    take()
}
// END README EXAMPLES
