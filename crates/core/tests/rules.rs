use std::path::PathBuf;

use protolens_stellar_core::{check_repository, load_rule_pack};

fn repository_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn rule_pack_loads_and_contains_the_three_rules() {
    let pack = load_rule_pack(&repository_root().join("rules")).expect("rule pack should load");
    assert_eq!(pack.version, "0.1.0");
    let ids: Vec<&str> = pack.rules.iter().map(|rule| rule.id.as_str()).collect();
    assert_eq!(ids, vec!["PL-P27-001", "PL-P30-001", "PL-P30-003"]);
}

#[test]
fn each_rule_flags_its_hazard_and_clears_its_fixed_fixture() {
    let root = repository_root();
    let rules = root.join("rules");

    for rule_id in ["PL-P30-001", "PL-P27-001", "PL-P30-003"] {
        let hazard = root.join("fixtures").join(rule_id).join("hazard");
        let fixed = root.join("fixtures").join(rule_id).join("fixed");

        let hazard_report = check_repository(&hazard, &rules).expect("hazard fixture should scan");
        assert!(
            hazard_report
                .findings
                .iter()
                .any(|finding| finding.rule_id == rule_id),
            "{rule_id} did not flag its hazard fixture"
        );

        let fixed_report = check_repository(&fixed, &rules).expect("fixed fixture should scan");
        assert!(
            !fixed_report
                .findings
                .iter()
                .any(|finding| finding.rule_id == rule_id),
            "{rule_id} flagged its fixed fixture"
        );
    }
}

#[test]
fn manifest_rule_covers_cargo_npm_and_go() {
    let root = repository_root();
    let report = check_repository(
        &root.join("fixtures/PL-P30-001/hazard"),
        &root.join("rules"),
    )
    .expect("fixture should scan");

    assert!(report
        .findings
        .iter()
        .any(|finding| finding.path == "Cargo.toml" && finding.message.contains("soroban-sdk")));
    assert!(report
        .findings
        .iter()
        .any(|finding| finding.path == "package.json"
            && finding.message.contains("@stellar/stellar-sdk")));
    assert!(report
        .findings
        .iter()
        .any(|finding| finding.path == "go.mod" && finding.message.contains("go-stellar-sdk")));
    assert!(report
        .findings
        .iter()
        .any(|finding| finding.path == "go.mod"
            && finding.message.contains("github.com/stellar/go ")));
}

#[test]
fn findings_are_repository_relative_and_line_aware() {
    let root = repository_root();
    let report = check_repository(
        &root.join("fixtures/PL-P30-001/hazard"),
        &root.join("rules"),
    )
    .expect("fixture should scan");

    let cargo_toml = report
        .findings
        .iter()
        .find(|finding| finding.path == "Cargo.toml")
        .expect("Cargo.toml finding");
    assert_eq!(cargo_toml.line, 7);
    assert!(!cargo_toml.path.contains(root.to_string_lossy().as_ref()));

    let lock = report
        .findings
        .iter()
        .find(|finding| finding.path == "Cargo.lock" && finding.message.contains("soroban-sdk"))
        .expect("Cargo.lock finding");
    assert_eq!(lock.line, 5);
}
