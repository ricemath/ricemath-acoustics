//! Coverage of generated C number forms and exact input edges.

#[cfg(test)]
mod common {
    pub(super) fn root() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
    }
}

#[test]
fn each_index_form_has_a_binding_or_a_documented_reason() {
    let output = std::process::Command::new("python3")
        .args(["-I", "tools/gen_c_number_forms.py", "--check"])
        .current_dir(common::root())
        .output()
        .unwrap();
    assert!(output.status.success(), "{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
}
