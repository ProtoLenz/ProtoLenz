//! Core rule loading, detection, and canonical reporting for Protolens.
//!
//! This crate is the engine behind the `protolens` CLI. It contains no
//! network access and performs no mutation of the inspected repository.

#![forbid(unsafe_code)]

pub mod engine;
pub mod error;
pub mod report;
pub mod rule;

use std::path::Path;

pub use engine::{check, CheckOutcome};
pub use error::Error;
pub use report::{
    sha256_hex, Finding, Report, RulePackInfo, SourceInfo, Summary, TargetInfo, ToolInfo,
    REPORT_SCHEMA_VERSION,
};
pub use rule::{
    load_rule_pack, Confidence, Detection, Ecosystem, FileSelector, ManifestCheck, Maturity,
    Reference, RegexPattern, Rule, RulePack, Severity, RULE_PACK_VERSION_FILE, RULE_SCHEMA_VERSION,
};

/// Version of the core engine, taken from the crate manifest.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Load the rule pack in `rules_dir`, scan `root`, and return an unsealed
/// report. Call [`Report::seal`] to populate the digest.
pub fn check_repository(root: &Path, rules_dir: &Path) -> Result<Report, Error> {
    let pack = load_rule_pack(rules_dir)?;
    let outcome = check(root, &pack)?;
    let target = TargetInfo {
        path: target_label(root),
        files_scanned: outcome.files_scanned,
    };
    Ok(Report::new(
        VERSION,
        &pack.version,
        target,
        outcome.findings,
    ))
}

fn target_label(root: &Path) -> String {
    let text = root.to_string_lossy();
    if text.is_empty() {
        ".".to_string()
    } else {
        text.into_owned()
    }
}
