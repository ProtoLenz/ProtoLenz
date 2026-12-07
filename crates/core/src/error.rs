use std::path::PathBuf;
use thiserror::Error;

/// Errors produced while loading rules, scanning a repository, or handling
/// reports.
#[derive(Debug, Error)]
pub enum Error {
    #[error("failed to read {path}: {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("failed to parse rule file {path}: {source}")]
    RuleYaml {
        path: PathBuf,
        #[source]
        source: serde_yaml::Error,
    },

    #[error("invalid rule: {0}")]
    InvalidRule(String),

    #[error("failed to parse manifest {path}: {message}")]
    Manifest { path: PathBuf, message: String },

    #[error("failed to parse JSON report: {0}")]
    ReportJson(#[from] serde_json::Error),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("no rule files found in {0}")]
    NoRules(PathBuf),

    #[error("rule pack version file is missing: {0}")]
    MissingRulePackVersion(PathBuf),

    #[error("rule pack version is not valid semver: {0}")]
    InvalidRulePackVersion(String),

    #[error("target is not a directory: {0}")]
    NotADirectory(PathBuf),
}
