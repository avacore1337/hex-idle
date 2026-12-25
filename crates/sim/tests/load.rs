use std::collections::BTreeSet;
use std::path::Path;

#[test]
fn loads_the_data_folder() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    hex_sim::load_data(&dir).unwrap();
}

#[test]
fn every_island_is_a_good_one() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let data = hex_sim::load_data(&dir).unwrap();
    let spec = &data.maps["first"];
    let seeds: BTreeSet<u32> = (spec.later_seeds.iter().copied())
        .chain([spec.seed])
        .collect();
    assert_eq!(
        seeds.len(),
        spec.later_seeds.len() + 1,
        "one is there twice"
    );
    for seed in seeds {
        assert_eq!(
            hex_sim::islands::problem(&data, "first", seed),
            None,
            "{seed}"
        );
    }
}

#[test]
fn names_a_missing_file() {
    let error = hex_sim::load_data(Path::new("no-such-folder")).unwrap_err();
    assert_eq!(error.file, "economy.toml");
    assert!(error.problem.contains("can't read"), "{error}");
}
