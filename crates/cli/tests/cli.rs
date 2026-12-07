use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

fn repository_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn path_argument(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn run(args: &[String]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_protolens"))
        .args(args)
        .output()
        .expect("protolens should run")
}

fn check_arguments(fixture: &str, format: &str) -> Vec<String> {
    let root = repository_root();
    vec![
        "check".to_string(),
        "--path".to_string(),
        path_argument(&root.join("fixtures").join(fixture)),
        "--rules".to_string(),
        path_argument(&root.join("rules")),
        "--format".to_string(),
        format.to_string(),
    ]
}

#[test]
fn hazard_exits_one_and_emits_json_with_a_digest() {
    let output = run(&check_arguments("PL-P30-001/hazard", "json"));
    assert_eq!(output.status.code(), Some(1));

    let text = String::from_utf8(output.stdout).expect("stdout is UTF-8");
    let report: serde_json::Value = serde_json::from_str(&text).expect("report is JSON");
    assert_eq!(report["tool"]["name"], "protolens");
    assert!(report["digest"].as_str().is_some());
    assert!(report["findings"]
        .as_array()
        .expect("findings array")
        .iter()
        .any(|finding| finding["rule_id"] == "PL-P30-001"));
}

#[test]
fn check_records_source_metadata() {
    let mut args = check_arguments("PL-P30-001/hazard", "json");
    args.extend([
        "--repo-url".to_string(),
        "https://github.com/stellar/soroban-examples".to_string(),
        "--commit".to_string(),
        "0123456789abcdef0123456789abcdef01234567".to_string(),
        "--generated-at".to_string(),
        "2026-12-07".to_string(),
    ]);

    let output = run(&args);
    assert_eq!(output.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("report is JSON");
    assert_eq!(
        report["source"]["repo_url"],
        "https://github.com/stellar/soroban-examples"
    );
    assert_eq!(
        report["source"]["commit"],
        "0123456789abcdef0123456789abcdef01234567"
    );
    assert_eq!(report["generated_at"], "2026-12-07");
    assert!(report["digest"].as_str().is_some());
}

#[test]
fn fixed_exits_zero_and_says_no_exposures_in_text_mode() {
    let output = run(&check_arguments("PL-P30-001/fixed", "text"));
    assert_eq!(output.status.code(), Some(0));
    let text = String::from_utf8(output.stdout).expect("stdout is UTF-8");
    assert!(text.contains("No readiness exposures found."));
    assert!(!text.to_lowercase().contains("vulnerable"));
}

#[test]
fn digest_command_recomputes_the_reported_digest() {
    let check = run(&check_arguments("PL-P30-001/hazard", "json"));
    assert_eq!(check.status.code(), Some(1));
    let text = String::from_utf8(check.stdout).expect("stdout is UTF-8");
    let report: serde_json::Value = serde_json::from_str(&text).expect("report is JSON");
    let expected = report["digest"].as_str().expect("digest").to_string();

    let directory = TempDir::new().expect("temp dir");
    let report_path = directory.path().join("report.json");
    std::fs::write(&report_path, &text).expect("write report");

    let digest = run(&["digest".to_string(), path_argument(&report_path)]);
    assert_eq!(digest.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(digest.stdout)
            .expect("stdout is UTF-8")
            .trim(),
        expected
    );
}

#[test]
fn missing_path_exits_two() {
    let root = repository_root();
    let output = run(&[
        "check".to_string(),
        "--path".to_string(),
        path_argument(&root.join("does-not-exist")),
        "--rules".to_string(),
        path_argument(&root.join("rules")),
    ]);
    assert_eq!(output.status.code(), Some(2));
}
