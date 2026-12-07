use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::path::Path;

use regex::Regex;
use semver::Version;
use serde::{Deserialize, Serialize};

use crate::error::Error;

/// Schema version understood by this engine.
pub const RULE_SCHEMA_VERSION: u32 = 1;

/// The name of the file inside a rule-pack directory that carries the pack
/// version.
pub const RULE_PACK_VERSION_FILE: &str = "VERSION";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Low,
    Medium,
    High,
    Critical,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Critical => "critical",
        }
    }
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Confidence {
    Low,
    Medium,
    High,
}

impl Confidence {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }
}

impl fmt::Display for Confidence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Maturity {
    Draft,
    Reviewed,
    Stable,
}

impl Maturity {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Reviewed => "reviewed",
            Self::Stable => "stable",
        }
    }
}

impl fmt::Display for Maturity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Ecosystem {
    Npm,
    Cargo,
    Go,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reference {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManifestCheck {
    /// Manifest file to inspect. A bare file name matches that file at any
    /// depth; a path containing `/` is matched exactly relative to the scan
    /// root.
    pub file: String,
    pub ecosystem: Ecosystem,
    pub package: String,
    /// First version that is considered ready. Declared versions below this
    /// value are reported.
    pub minimum: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegexPattern {
    pub id: String,
    pub pattern: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileSelector {
    /// Extensions to scan, with or without a leading dot.
    pub extensions: Vec<String>,
    /// Directory names to skip in addition to the global excludes.
    #[serde(default)]
    pub exclude_dirs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Detection {
    ManifestVersion {
        checks: Vec<ManifestCheck>,
    },
    Regex {
        files: FileSelector,
        patterns: Vec<RegexPattern>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub schema_version: u32,
    pub id: String,
    pub title: String,
    pub protocol: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cap: Option<String>,
    pub severity: Severity,
    pub confidence: Confidence,
    pub maturity: Maturity,
    pub summary: String,
    pub detection: Detection,
    pub remediation: String,
    pub references: Vec<Reference>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

impl Rule {
    /// Check the structural invariants that the loader cannot get from serde
    /// alone.
    pub fn validate(&self) -> Result<(), Error> {
        if self.schema_version != RULE_SCHEMA_VERSION {
            return Err(Error::InvalidRule(format!(
                "{} uses schema_version {}, but this engine supports {}",
                self.id, self.schema_version, RULE_SCHEMA_VERSION
            )));
        }
        if !valid_rule_id(&self.id) {
            return Err(Error::InvalidRule(format!(
                "{} is not a valid rule id (expected PL-PNN-NNN)",
                self.id
            )));
        }
        if self.title.trim().is_empty() {
            return Err(Error::InvalidRule(format!(
                "{} has an empty title",
                self.id
            )));
        }
        if self.protocol == 0 {
            return Err(Error::InvalidRule(format!("{} has protocol 0", self.id)));
        }
        if self.summary.trim().is_empty() {
            return Err(Error::InvalidRule(format!(
                "{} has an empty summary",
                self.id
            )));
        }
        if self.remediation.trim().is_empty() {
            return Err(Error::InvalidRule(format!(
                "{} has empty remediation guidance",
                self.id
            )));
        }
        if let Some(cap) = &self.cap {
            if !valid_cap(cap) {
                return Err(Error::InvalidRule(format!(
                    "{} cites {cap}, which is not a CAP identifier",
                    self.id
                )));
            }
        }
        if self.references.is_empty() {
            return Err(Error::InvalidRule(format!(
                "{} has no primary-source references",
                self.id
            )));
        }
        for reference in &self.references {
            if reference.title.trim().is_empty() {
                return Err(Error::InvalidRule(format!(
                    "{} has a reference with an empty title",
                    self.id
                )));
            }
            if !reference.url.starts_with("https://") {
                return Err(Error::InvalidRule(format!(
                    "{} has a non-HTTPS reference URL: {}",
                    self.id, reference.url
                )));
            }
        }
        if self.confidence == Confidence::Low
            && self
                .notes
                .as_deref()
                .map(str::trim)
                .unwrap_or_default()
                .is_empty()
        {
            return Err(Error::InvalidRule(format!(
                "{} has low confidence and must explain why in notes",
                self.id
            )));
        }

        match &self.detection {
            Detection::ManifestVersion { checks } => {
                if checks.is_empty() {
                    return Err(Error::InvalidRule(format!(
                        "{} has a manifest_version detector with no checks",
                        self.id
                    )));
                }
                for check in checks {
                    if check.file.trim().is_empty() || check.package.trim().is_empty() {
                        return Err(Error::InvalidRule(format!(
                            "{} has a manifest check with an empty file or package",
                            self.id
                        )));
                    }
                    if check.file.starts_with('/')
                        || check
                            .file
                            .split('/')
                            .any(|part| part == ".." || part == ".")
                    {
                        return Err(Error::InvalidRule(format!(
                            "{} has an unsafe manifest path: {}",
                            self.id, check.file
                        )));
                    }
                    Version::parse(&check.minimum).map_err(|error| {
                        Error::InvalidRule(format!(
                            "{} has an invalid minimum version {}: {error}",
                            self.id, check.minimum
                        ))
                    })?;
                }
            }
            Detection::Regex { files, patterns } => {
                if files.extensions.is_empty() {
                    return Err(Error::InvalidRule(format!(
                        "{} has a regex detector with no file extensions",
                        self.id
                    )));
                }
                if patterns.is_empty() {
                    return Err(Error::InvalidRule(format!(
                        "{} has a regex detector with no patterns",
                        self.id
                    )));
                }
                let mut pattern_ids = BTreeSet::new();
                for pattern in patterns {
                    if pattern.id.trim().is_empty() || pattern.message.trim().is_empty() {
                        return Err(Error::InvalidRule(format!(
                            "{} has a regex pattern with an empty id or message",
                            self.id
                        )));
                    }
                    if !pattern_ids.insert(pattern.id.clone()) {
                        return Err(Error::InvalidRule(format!(
                            "{} has duplicate regex pattern id {}",
                            self.id, pattern.id
                        )));
                    }
                    Regex::new(&pattern.pattern).map_err(|error| {
                        Error::InvalidRule(format!(
                            "{} has an invalid regex for {}: {error}",
                            self.id, pattern.id
                        ))
                    })?;
                }
            }
        }

        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct RulePack {
    pub version: String,
    pub rules: Vec<Rule>,
}

/// Load and validate every YAML rule in `dir`, together with its `VERSION`
/// file. Rules are returned sorted by id.
pub fn load_rule_pack(dir: &Path) -> Result<RulePack, Error> {
    let version_path = dir.join(RULE_PACK_VERSION_FILE);
    let version_text = match fs::read_to_string(&version_path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err(Error::MissingRulePackVersion(version_path));
        }
        Err(source) => {
            return Err(Error::Read {
                path: version_path,
                source,
            });
        }
    };
    let version = version_text.trim().to_string();
    Version::parse(&version).map_err(|_| Error::InvalidRulePackVersion(version.clone()))?;

    let mut files = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let path = entry.path();
        let Some(extension) = path.extension().and_then(|value| value.to_str()) else {
            continue;
        };
        if extension.eq_ignore_ascii_case("yaml") || extension.eq_ignore_ascii_case("yml") {
            files.push(path);
        }
    }
    files.sort();
    if files.is_empty() {
        return Err(Error::NoRules(dir.to_path_buf()));
    }

    let mut rules = Vec::with_capacity(files.len());
    let mut seen = BTreeSet::new();
    for path in files {
        let text = fs::read_to_string(&path).map_err(|source| Error::Read {
            path: path.clone(),
            source,
        })?;
        let rule: Rule = serde_yaml::from_str(&text).map_err(|source| Error::RuleYaml {
            path: path.clone(),
            source,
        })?;
        rule.validate()?;
        if !seen.insert(rule.id.clone()) {
            return Err(Error::InvalidRule(format!("duplicate rule id {}", rule.id)));
        }
        rules.push(rule);
    }
    rules.sort_by(|left, right| left.id.cmp(&right.id));

    Ok(RulePack { version, rules })
}

fn valid_rule_id(id: &str) -> bool {
    Regex::new(r"^PL-P\d{2}-\d{3}$")
        .map(|pattern| pattern.is_match(id))
        .unwrap_or(false)
}

fn valid_cap(cap: &str) -> bool {
    Regex::new(r"^CAP-\d{2,4}$")
        .map(|pattern| pattern.is_match(cap))
        .unwrap_or(false)
}
