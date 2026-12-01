//! Executable README examples and checks of the documentation acceptance criteria.

#[cfg(test)]
mod common;

#[test]
fn readme_block_1() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::{Error, db_difference, db_mean, db_sum};
    let levels = [90.0_f64, 90.0];
    let total = db_sum(&levels)?;
    let mean = db_mean(&levels)?;
    assert!((mean - levels[0]).abs() < 1e-11);
    assert!(total > mean);
    let source = db_difference(total, levels[0])?;
    assert!((source - levels[1]).abs() < 1e-11);
    assert!(db_sum::<f64>(&[]).is_err());
    Ok::<(), Error>(())
}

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
            let row = format!("| `{name}` |");
            assert_eq!(readme.matches(&row).count(), 1, "index entry for {name}");
        }
    }
    let headings = [
        "## What you can compute",
        "## Install and combine sound levels",
        "## Function index",
        "## Errors and input rules",
        "## Accuracy and validation",
        "## Citations",
    ];
    let mut remaining = readme;
    for heading in headings {
        let Some((_, rest)) = remaining.split_once(heading) else {
            panic!("missing or out-of-order heading: {heading}");
        };
        remaining = rest;
    }
}

/// Given the README, when its Rust blocks change, then each body must still match its test.
#[test]
fn readme_rust_blocks_match_executable_tests() {
    let readme = include_str!("../README.md");
    let tests = include_str!("doc_examples.rs");
    let mut count = 0;
    for (index, block) in readme.split("```rust\n").skip(1).enumerate() {
        let Some((body, _)) = block.split_once("```") else {
            panic!("unclosed Rust block");
        };
        let signature = format!("fn readme_block_{}()", index + 1);
        let Some((_, test)) = tests.split_once(&signature) else {
            panic!("missing executable test: {signature}");
        };
        let normalized = body.lines().map(str::trim).collect::<Vec<_>>().join("\n");
        let normalized_test = test.lines().map(str::trim).collect::<Vec<_>>().join("\n");
        assert!(normalized_test.contains(&normalized));
        count += 1;
    }
    assert_eq!(count, 1);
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
    let tests = trimmed(include_str!("doc_examples.rs"));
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
            assert!(
                test.contains(&trimmed(body)),
                "no matching test: {signature}"
            );
        }
    }
}

/// Given README task groups, when opening the index, then each has a page and a question map.
#[test]
fn guide_index_covers_readme_task_groups() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    let (_, questions) = index.split_once("## Which function do I need?").unwrap();
    let readme = include_str!("../README.md");
    let (_, groups) = readme.split_once("## What you can compute").unwrap();
    let (groups, _) = groups.split_once("## Install").unwrap();
    for link in groups.split("](docs/guide/").skip(1) {
        let (page, _) = link.split_once(')').unwrap();
        if page == "index.md" {
            continue;
        }
        assert!(
            root.join("docs/guide").join(page).is_file(),
            "missing {page}"
        );
        let target = format!("]({page})");
        assert!(index.contains(&target), "page absent from index: {page}");
        assert!(
            questions.contains(&target),
            "page absent from question map: {page}"
        );
    }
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
            assert!(
                !target.contains("://"),
                "external link in {}: {target}",
                path.display()
            );
            let target = target.split('#').next().unwrap();
            let resolved = path.parent().unwrap().join(target).canonicalize().unwrap();
            assert!(
                resolved.starts_with(root),
                "link outside repository: {target}"
            );
        }
    }
}

#[test]
fn leq_sel_and_exceedance_levels_block_1() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::{Error, equivalent_level, exposure_level};
    use ricemath_acoustics::{exceedance_level, exposure_level_from_leq};
    let pressures = [0.02_f64; 8]; // Pa, equally spaced samples
    let reference = 0.000_02; // Pa
    let sample_rate = 4.0; // Hz; this example spans 2 seconds
    let leq = equivalent_level(&pressures, reference)?;
    let sel = exposure_level(&pressures, sample_rate, reference)?;
    let from_leq = exposure_level_from_leq(leq, 2.0)?;
    assert!((sel - from_leq).abs() < 1e-10);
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
    let volume = 100.0; // m^3
    let speed = speed_of_sound_air(293.15)?; // m/s
    let attenuation = 0.0; // 1/m, omit air absorption
    let area = absorption_area(&areas, &coefficients)?;
    let mean = mean_absorption_coefficient(&areas, &coefficients)?;
    let sabine = sabine_reverberation_time(volume, area, speed, attenuation)?;
    let eyring = eyring_reverberation_time(volume, 200.0, mean, speed, attenuation)?;
    let millington =
        millington_reverberation_time(volume, &areas, &coefficients, speed, attenuation)?;
    assert!(eyring < sabine);
    assert!((eyring - millington).abs() < 1e-10);
    assert!(absorption_area(&areas, &[20.0, 20.0]).is_err());
    Ok::<(), Error>(())
}

#[test]
fn schroeder_decay_and_reverberation_time_block_1() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::{DecayRange, Error, decay_time, decay_time_between, schroeder_decay};
    let mut impulse = [0.0_f64; 128]; // synthetic response, starting at direct sound
    let mut amplitude = 1.0;
    for sample in &mut impulse {
        *sample = amplitude;
        amplitude *= 0.9;
    }
    let sample_rate = 1000.0; // Hz
    let mut scratch = [0.0; 128]; // caller-owned storage
    schroeder_decay(&impulse, &mut scratch)?;
    assert!(scratch.windows(2).all(|pair| pair[1] <= pair[0]));
    for range in [DecayRange::EarlyDecay, DecayRange::T20, DecayRange::T30] {
        let seconds = decay_time(&impulse, sample_rate, range, &mut scratch)?;
        assert!(seconds > 0.0);
    }
    let custom = decay_time_between(&impulse, sample_rate, -5.0, -25.0, &mut scratch)?;
    let t20 = decay_time(&impulse, sample_rate, DecayRange::T20, &mut scratch)?;
    assert!((custom - t20).abs() < 1e-10);
    assert!(schroeder_decay(&impulse, &mut []).is_err());
    Ok::<(), Error>(())
}

#[test]
fn clarity_definition_and_centre_time_block_1() -> Result<(), ricemath_acoustics::Error> {
    use ricemath_acoustics::{Error, centre_time, clarity, definition};
    let impulse = [1.0_f64; 100]; // synthetic response starting at direct sound
    let sample_rate = 1000.0; // Hz
    let c50 = clarity(&impulse, sample_rate, 0.05)?; // dB
    let c80 = clarity(&impulse, sample_rate, 0.08)?; // dB
    let d50 = definition(&impulse, sample_rate, 0.05)?; // fraction
    let seconds = centre_time(&impulse, sample_rate)?;
    assert!(c80 > c50);
    assert!((d50 - 0.5).abs() < 1e-10);
    assert!(seconds > 0.0);
    assert!(matches!(
        clarity(&impulse, sample_rate, 1.0),
        Err(Error::NoValue { .. })
    )); // no late energy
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
    let diffuse = mass_law_diffuse(
        surface_mass,
        1000.0,
        impedance,
        core::f64::consts::FRAC_PI_2,
    )?;
    let coincidence = critical_frequency(speed, 0.01, 2.0e11, 7800.0, 0.3)?;
    // thickness in m, Young's modulus in Pa, density in kg/m^3, Poisson ratio
    assert!(diffuse < normal);
    assert!(coincidence > 0.0);
    assert!(mass_law_diffuse(surface_mass, 1000.0, impedance, 0.0).is_err());
    Ok::<(), Error>(())
}
