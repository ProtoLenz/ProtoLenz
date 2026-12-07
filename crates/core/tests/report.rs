use protolens_stellar_core::{
    sha256_hex, Confidence, Finding, Maturity, Reference, Report, Severity, TargetInfo,
};

fn finding(path: &str, line: usize, rule_id: &str, message: &str) -> Finding {
    Finding {
        rule_id: rule_id.to_string(),
        title: "Example hazard".to_string(),
        severity: Severity::High,
        confidence: Confidence::Medium,
        maturity: Maturity::Draft,
        path: path.to_string(),
        line,
        message: message.to_string(),
        evidence: "let example = 1;".to_string(),
        remediation: "Change the example.".to_string(),
        references: vec![Reference {
            title: "Example source".to_string(),
            url: "https://example.com/source".to_string(),
        }],
    }
}

fn sample_report() -> Report {
    Report::new(
        "0.1.0",
        "0.1.0",
        TargetInfo {
            path: ".".to_string(),
            files_scanned: 3,
        },
        vec![finding("src/lib.rs", 7, "PL-P99-001", "Example message.")],
    )
}

#[test]
fn findings_are_sorted_by_path_line_and_rule() {
    let report = Report::new(
        "0.1.0",
        "0.1.0",
        TargetInfo {
            path: ".".to_string(),
            files_scanned: 4,
        },
        vec![
            finding("b.rs", 1, "PL-P30-003", "b"),
            finding("a.rs", 2, "PL-P30-001", "a2"),
            finding("a.rs", 1, "PL-P30-003", "a1"),
        ],
    );

    let order: Vec<(&str, usize, &str)> = report
        .findings
        .iter()
        .map(|finding| {
            (
                finding.path.as_str(),
                finding.line,
                finding.rule_id.as_str(),
            )
        })
        .collect();
    assert_eq!(
        order,
        vec![
            ("a.rs", 1, "PL-P30-003"),
            ("a.rs", 2, "PL-P30-001"),
            ("b.rs", 1, "PL-P30-003")
        ]
    );
}

#[test]
fn duplicate_findings_are_removed() {
    let duplicate = finding("src/lib.rs", 7, "PL-P99-001", "Example message.");
    let report = Report::new(
        "0.1.0",
        "0.1.0",
        TargetInfo {
            path: ".".to_string(),
            files_scanned: 1,
        },
        vec![duplicate.clone(), duplicate],
    );
    assert_eq!(report.summary.total, 1);
}

#[test]
fn summary_counts_by_severity() {
    let mut low = finding("a.rs", 1, "PL-P99-001", "low");
    low.severity = Severity::Low;
    let mut medium = finding("a.rs", 2, "PL-P99-001", "medium");
    medium.severity = Severity::Medium;
    let high = finding("a.rs", 3, "PL-P99-001", "high");

    let report = Report::new(
        "0.1.0",
        "0.1.0",
        TargetInfo {
            path: ".".to_string(),
            files_scanned: 3,
        },
        vec![low, medium, high],
    );
    assert_eq!(report.summary.total, 3);
    assert_eq!(report.summary.low, 1);
    assert_eq!(report.summary.medium, 1);
    assert_eq!(report.summary.high, 1);
    assert_eq!(report.summary.critical, 0);
}

#[test]
fn sha256_known_answer() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
}

#[test]
fn digest_is_stable_and_sensitive_to_content() {
    let report = sample_report();
    let digest = report.compute_digest().expect("digest");
    assert_eq!(digest.len(), 64);
    assert_eq!(digest, report.clone().compute_digest().expect("digest"));

    let mut changed = report.clone();
    changed.findings[0].line = 8;
    assert_ne!(digest, changed.compute_digest().expect("digest"));
}

#[test]
fn sealing_sets_the_digest_without_changing_it() {
    let report = sample_report();
    let digest = report.compute_digest().expect("digest");
    let sealed = report.clone().seal().expect("seal");
    assert_eq!(sealed.digest.as_deref(), Some(digest.as_str()));
    assert_eq!(sealed.compute_digest().expect("digest"), digest);

    let canonical =
        String::from_utf8(sealed.canonical_bytes().expect("canonical")).expect("canonical bytes");
    assert!(!canonical.contains("\"digest\""));
}

#[test]
fn report_matches_the_golden_model() {
    let golden: Report =
        serde_json::from_str(include_str!("golden/report.json")).expect("golden report parses");
    assert_eq!(golden, sample_report());
}
