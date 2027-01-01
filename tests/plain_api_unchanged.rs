//! Pins plain calls. Regenerate explicitly: `python3 tools/oracle/gen_plain_api.py`
//! This test reads the data; it never writes or refreshes a pin.
#[cfg(test)]
mod common;
mod plain_api_support;

use plain_api_support::{inventory, snapshot};

// Given the pinned API, when signatures and scalar bits are read, then changes name the function.
#[test]
fn plain_signatures_and_result_bits_are_unchanged() {
    let expected = std::fs::read_to_string("tests/data/plain_api.txt").unwrap();
    let failures = differences(&expected, &snapshot().unwrap());
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// Given each Cargo.toml that names libm, when it is read, then the version is exactly `=0.2.16`.
#[test]
fn libm_version_is_exact() {
    let root = env!("CARGO_MANIFEST_DIR");
    for file in [
        "Cargo.toml",
        "capi/Cargo.toml",
        "wasm/Cargo.toml",
        "python/pyo3/Cargo.toml",
    ] {
        let text = std::fs::read_to_string(format!("{root}/{file}")).unwrap_or_default();
        for line in text.lines().filter(|l| l.trim_start().starts_with("libm")) {
            assert!(
                line.contains("version = \"=0.2.16\"") || line.contains("= \"=0.2.16\""),
                "{file}: libm must be `=0.2.16`: {line}"
            );
        }
    }
    let manifest = std::fs::read_to_string(format!("{root}/Cargo.toml")).unwrap();
    assert!(
        manifest.contains("libm = \"=0.2.16\""),
        "Cargo.toml lacks the exact libm"
    );
    assert!(!manifest.contains("force-soft-floats"));
}

// Given changed or missing entries, when compared, then each rejection names its function.
#[test]
fn changed_and_missing_pins_fail_but_additions_are_allowed() {
    let baseline = std::fs::read_to_string("tests/data/plain_api.txt").unwrap();
    let data: Vec<_> = baseline
        .lines()
        .filter(|line| !line.starts_with('#'))
        .collect();
    for (index, line) in data.iter().enumerate() {
        let (key, value) = line.split_once('\t').unwrap();
        for replacement in [format!("{key}\t{value}changed"), String::new()] {
            let mut changed = data.clone();
            changed[index] = &replacement;
            let failures = differences(&baseline, &changed.join("\n"));
            assert_eq!(failures.len(), 1, "mutated pin {key}");
            assert!(failures[0].contains(key), "failure must name {key}");
        }
    }
    let added = format!("{baseline}rust/air/new_function\tpubfnnew_function()\n");
    assert!(
        differences(&baseline, &added).is_empty(),
        "additional functions must remain allowed"
    );
}

// Given a pinned scalar signature, when its result entries are counted, then both types have three points.
#[test]
fn every_pinned_scalar_has_three_points_per_precision() {
    let baseline = std::fs::read_to_string("tests/data/plain_api.txt").unwrap();
    for line in baseline.lines().filter(|line| line.starts_with("rust/")) {
        let (key, signature) = line.split_once('\t').unwrap();
        if signature.contains("[T") || !signature.ends_with("->Result<T,Error>") {
            continue;
        }
        let name = key.trim_start_matches("rust/");
        for precision in ["f64", "f32"] {
            let prefix = format!("value/{precision}/{name}/");
            let entries: Vec<_> = baseline
                .lines()
                .filter(|row| row.starts_with(&prefix))
                .collect();
            let expected = if name == "weighting/frequency_weighting" {
                9
            } else {
                3
            };
            assert_eq!(
                entries.len(),
                expected,
                "three points per branch for {name} {precision}"
            );
            for entry in entries {
                let (_, value) = entry.split_once('\t').unwrap();
                assert_eq!(
                    value.len(),
                    if precision == "f64" { 16 } else { 8 },
                    "native hex bits for {name}"
                );
                assert!(
                    u64::from_str_radix(value, 16).is_ok(),
                    "hex bits for {name}"
                );
            }
        }
    }
}

// Given the scope table, when compared with public functions, then each has a scope or reason.
#[test]
fn uncertainty_table_covers_every_public_function() {
    let doc = std::fs::read_to_string("docs/uncertainty-scope.md").unwrap();
    for key in inventory()
        .unwrap()
        .keys()
        .filter(|key| key.starts_with("rust/"))
    {
        let name = key.trim_start_matches("rust/").replace('/', "::");
        // An uncertain form shares the scope row of its plain function; the uncertain module has none.
        if name.starts_with("uncertain::") {
            continue;
        }
        if ["_u", "_u_f32", "_propagate", "_propagate_f32"]
            .iter()
            .any(|suffix| name.ends_with(suffix))
        {
            continue;
        }
        let prefix = format!("| `{name}` |");
        let rows: Vec<_> = doc
            .lines()
            .filter(|line| line.starts_with(&prefix))
            .collect();
        assert_eq!(rows.len(), 1, "scope row for {name}");
        let fields: Vec<_> = rows[0].split('|').map(str::trim).collect();
        assert!(
            fields[2] == "in scope"
                || fields[2]
                    .strip_prefix("out: ")
                    .is_some_and(|reason| !reason.trim().is_empty()),
            "scope decision for {name}"
        );
        assert!(
            !fields[3].is_empty() && !fields[4].is_empty(),
            "limits and seams for {name}"
        );
    }
}

fn differences(expected: &str, actual: &str) -> Vec<String> {
    let parse = |text: &str| -> std::collections::BTreeMap<String, String> {
        let mut entries = std::collections::BTreeMap::new();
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

// The functions below have no pin in `tests/data/plain_api.txt`. Each one has stored result rows of its own.
// not here: channel_weights: rows in tests/data/loudness.tsv
// not here: k_weighting_design: rows in tests/data/loudness.tsv
// not here: segment_length: rows in tests/data/loudness.tsv
// not here: segment_powers: rows in tests/data/loudness.tsv
// not here: loudness_from_power: rows in tests/data/loudness.tsv
// not here: windowed_loudness: rows in tests/data/loudness.tsv
// not here: momentary_loudness_series: rows in tests/data/loudness.tsv
// not here: short_term_loudness_series: rows in tests/data/loudness.tsv
// not here: integrated_loudness: rows in tests/data/loudness.tsv
// not here: programme_loudness: rows in tests/data/loudness.tsv
// not here: highest_band_index: rows in tests/data/recording.tsv
// not here: calibration_factor: rows in tests/data/recording.tsv
// not here: calibration_level_u: rows in tests/data/recording.tsv
// not here: band_bank_design: rows in tests/data/recording.tsv
// not here: band_bank_accumulate: rows in tests/data/recording.tsv
// not here: band_bank_levels: rows in tests/data/recording.tsv
// not here: recording_band_levels: rows in tests/data/recording.tsv
// not here: weighted_energy_accumulate: rows in tests/data/recording.tsv
// not here: recording_total_level: rows in tests/data/recording.tsv
// not here: recording_level_series: rows in tests/data/recording.tsv
// not here: level_sum_and_distance: rows in tests/data/whole_task.tsv
// not here: channels: a method of Layout, gives a count
// not here: integrated: a method of LoudnessMeter, a method with state
// not here: momentary: a method of LoudnessMeter, a method with state
// not here: short_term: a method of LoudnessMeter, a method with state
// not here: process: a method of LoudnessMeter, a method with state
// not here: note_text: a C function that gives a text

#[test]
fn requested_functions_have_forms_or_specific_reasons() {
    for (module, names) in [
        ("recording", "calibration_factor calibration_level_u"),
        ("clarity", "clarity definition centre_time"),
        ("decay", "decay_time decay_time_between"),
        (
            "levels",
            "equivalent_level exposure_level exceedance_level max_time_weighted_level peak_level daily_exposure_level noise_dose",
        ),
        ("loudness", "k_weighting_design programme_loudness"),
        (
            "room",
            "millington_reverberation_time rectangular_mode_frequency fitzroy_reverberation_time",
        ),
        ("weighting", "sos_response_db"),
    ] {
        let table = std::fs::read_to_string(format!("docs/number-forms/{module}.tsv")).unwrap();
        for name in names.split_whitespace() {
            let row = table
                .lines()
                .find(|row| row.split('\t').next() == Some(name))
                .unwrap();
            let fields: Vec<_> = row.split('\t').collect();
            let has_form = fields.get(3) == Some(&"yes");
            let reason = fields.last().unwrap();
            assert!(
                has_form || (reason.contains("uncertain:") && !reason.contains("to do")),
                "{module}::{name}: {row}"
            );
        }
    }
}
