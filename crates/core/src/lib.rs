//! Core rule loading, detection, and canonical reporting for Protolens.
//!
//! This crate is the engine behind the `protolens` CLI. It contains no
//! network access and performs no mutation of the inspected repository.

#![forbid(unsafe_code)]

pub mod error;
pub mod report;
pub mod rule;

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
