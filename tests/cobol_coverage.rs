//! Coverage of the COBOL page: each plain function of the C header has a section on the page
//! `cobol/README.md` (with its `CALL` name and the table of arguments), unless it is on the short
//! list of exceptions below. COBOL calls the C library directly, so the page and the copybooks are
//! the whole binding; `cobol/test/replay.mjs` calls each function of the header.

const HEADER: &str = include_str!("../capi/include/ricemath_acoustics.h");
const PAGE: &str = include_str!("../cobol/README.md");

/// C functions that have no section of their own on the page, each with its reason.
const EXCEPTIONS: &[(&str, &str)] = &[(
    "error_kind",
    "takes a status and returns a kind, with no status of its own and no f32 form; the page names it in the section on errors",
)];

fn c_names(header: &str) -> Vec<String> {
    let mut names: Vec<String> = header
        .lines()
        .filter(|l| l.starts_with("int32_t rm_acoustics_"))
        .filter_map(|l| l.split("rm_acoustics_").nth(1))
        .filter_map(|r| r.split('(').next())
        .filter(|n| !n.ends_with("_f32"))
        .map(str::to_owned)
        .collect();
    names.sort();
    names.dedup();
    names
}

fn missing(header: &str, page: &str) -> Vec<String> {
    c_names(header)
        .into_iter()
        .filter(|n| EXCEPTIONS.iter().all(|(e, _)| e != n))
        // The forms of this language come with its own task; the table gives each reason.
        .filter(|n| {
            !include_str!("../docs/language-coverage.md").contains(&format!("| cobol | {n} |"))
        })
        .filter(|n| {
            !page.lines().any(|l| l == format!("### {n}"))
                || !page.contains(&format!(
                    "**Call:** `rm_acoustics_{n}` and `rm_acoustics_{n}_f32`"
                ))
        })
        .collect()
}

/// Given the C header, when the COBOL page is read, then each C function has a section.
#[test]
fn every_c_function_is_on_the_cobol_page() {
    let gone = missing(HEADER, PAGE);
    assert!(gone.is_empty(), "not in cobol/: {gone:?}");
}

/// Given a copy of the page without one section, when the coverage runs, then it names the function.
#[test]
fn a_page_without_a_function_fails_and_names_it() {
    let cut = PAGE.replace("### noise_dose\n", "### noise_dose_gone\n");
    assert_eq!(missing(HEADER, &cut), vec!["noise_dose".to_owned()]);
}
