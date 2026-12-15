//! Checks the table format of docs/benchmarks.md and the `simd` lines of README.md.

const DOC: &str = include_str!("../docs/benchmarks.md");
const README: &str = include_str!("../README.md");
const FUNCTIONS: [&str; 4] = [
    "speed_of_sound_air",
    "air_density",
    "characteristic_impedance_air",
    "wavelength",
];
const SIZES: [&str; 3] = ["64", "1000", "100000"];

/// Given the document, when the table rows are read, then each function has the three sizes with numbers.
#[test]
fn table_has_three_measurements_for_each_function() {
    let rows: Vec<Vec<&str>> = DOC
        .lines()
        .filter(|l| l.starts_with("| ") && !l.starts_with("| function") && !l.starts_with("| ---"))
        .map(|l| l.trim_matches('|').split('|').map(str::trim).collect())
        .collect();
    assert_eq!(rows.len(), FUNCTIONS.len() * SIZES.len());
    for name in FUNCTIONS {
        for size in SIZES {
            let row = rows
                .iter()
                .find(|r| r[0] == name && r[1] == size)
                .expect("row");
            assert_eq!(row.len(), 5);
            assert!(row[2..].iter().all(|c| c.parse::<f64>().is_ok()));
        }
    }
}

/// Given the document, when it is read, then it names the command, the compiler and the processor family.
#[test]
fn document_has_command_compiler_and_processor() {
    assert!(DOC.contains("cargo bench --features simd --bench batch"));
    assert!(DOC.contains("rustc "));
    assert!(DOC.contains("Processor family"));
    assert!(DOC.contains("| function | elements | scalar loop | batch scalar | batch simd |"));
}

/// Given the README, when it is read, then it shows the feature and says the bits do not change.
#[test]
fn readme_shows_feature_simd() {
    assert!(README.contains("features = [\"simd\"]"));
    assert!(README.contains("same bits as the scalar function"));
}
