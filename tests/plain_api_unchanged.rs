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

// Given changed or missing entries, when compared, then each rejection names its function.
#[test]
fn changed_and_missing_pins_fail_but_additions_are_allowed() {
    let pin = "rust/air/speed_of_sound_air\tpub fn speed_of_sound_air<T: Float>(temperature: T) -> Result<T, Error>\nvalue/f64/air/speed_of_sound_air/0\t4075700000000000\n";
    for changed in [
        pin.replace("temperature: T", "temperature: f64"),
        pin.replace("4075700000000000", "4075700000000001"),
        pin.lines().take(1).collect::<Vec<_>>().join("\n"),
        String::new(),
    ] {
        let failures = differences(pin, &changed);
        assert!(
            !failures.is_empty(),
            "the mutated function must be rejected"
        );
        assert!(failures.iter().all(|f| f.contains("speed_of_sound_air")));
    }
    assert!(
        differences(
            pin,
            &format!("{pin}rust/air/new_function\tpub fn new_function()\n")
        )
        .is_empty(),
        "additional functions must remain allowed"
    );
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
        let prefix = format!("| `{name}` |");
        let rows: Vec<_> = doc
            .lines()
            .filter(|line| line.starts_with(&prefix))
            .collect();
        assert_eq!(rows.len(), 1, "scope row for {name}");
        let fields: Vec<_> = rows[0].split('|').map(str::trim).collect();
        assert!(
            fields[2] == "in scope" || fields[2].starts_with("out: "),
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
