use std::path::Path;

#[test]
fn loads_the_data_folder() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    hex_sim::load_data(&dir).unwrap();
}

#[test]
fn names_a_missing_file() {
    let error = hex_sim::load_data(Path::new("no-such-folder")).unwrap_err();
    assert_eq!(error.file, "economy.toml");
    assert!(error.problem.contains("can't read"), "{error}");
}
