use std::fs;

use protolens_stellar_core::{load_rule_pack, Confidence, Rule, Severity};
use tempfile::TempDir;

#[test]
fn low_confidence_rule_requires_notes() {
    let yaml = minimal_rule("PL-P99-001", "low", None);
    let rule: Rule = serde_yaml::from_str(&yaml).expect("rule should parse");
    assert_eq!(rule.confidence, Confidence::Low);
    assert!(rule.validate().is_err());
}

#[test]
fn non_https_reference_is_rejected() {
    let yaml = minimal_rule("PL-P99-001", "high", None)
        .replace("https://example.com/source", "http://example.com/source");
    let rule: Rule = serde_yaml::from_str(&yaml).expect("rule should parse");
    assert!(rule.validate().is_err());
}

#[test]
fn missing_rule_pack_version_is_rejected() {
    let directory = TempDir::new().expect("temp dir");
    let error = load_rule_pack(directory.path()).expect_err("missing VERSION should fail");
    assert!(error.to_string().contains("VERSION"));
}

#[test]
fn duplicate_rule_ids_are_rejected() {
    let directory = TempDir::new().expect("temp dir");
    fs::write(directory.path().join("VERSION"), "0.1.0\n").expect("write VERSION");
    let rule = minimal_rule("PL-P99-001", "high", None);
    fs::write(directory.path().join("a.yaml"), &rule).expect("write a.yaml");
    fs::write(directory.path().join("b.yaml"), &rule).expect("write b.yaml");

    let error = load_rule_pack(directory.path()).expect_err("duplicate ids should fail");
    assert!(error.to_string().contains("duplicate rule id"));
}

#[test]
fn severity_order_is_low_to_critical() {
    assert!(Severity::Low < Severity::Medium);
    assert!(Severity::Medium < Severity::High);
    assert!(Severity::High < Severity::Critical);
}

fn minimal_rule(id: &str, confidence: &str, notes: Option<&str>) -> String {
    let notes = notes
        .map(|value| format!("notes: {value}\n"))
        .unwrap_or_default();
    format!(
        r#"schema_version: 1
id: {id}
title: Example rule
protocol: 30
severity: high
confidence: {confidence}
maturity: draft
summary: Example summary.
detection:
  kind: regex
  files:
    extensions: [rs]
  patterns:
    - id: example
      pattern: 'example_pattern'
      message: Example message.
remediation: Example remediation.
references:
  - title: Example source
    url: https://example.com/source
{notes}"#
    )
}
