use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::rule::{Confidence, Maturity, Reference, Severity};

/// Schema version of the JSON report.
pub const REPORT_SCHEMA_VERSION: u32 = 1;

/// A single readiness exposure found in the target repository.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Finding {
    pub rule_id: String,
    pub title: String,
    pub severity: Severity,
    pub confidence: Confidence,
    pub maturity: Maturity,
    /// Repository-relative path with `/` separators.
    pub path: String,
    /// One-based line number.
    pub line: usize,
    pub message: String,
    /// The matched source text, truncated for report size.
    pub evidence: String,
    pub remediation: String,
    pub references: Vec<Reference>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolInfo {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RulePackInfo {
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TargetInfo {
    pub path: String,
    pub files_scanned: usize,
}

/// Provenance recorded when a report is produced for a real repository.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceInfo {
    pub repo_url: String,
    pub commit: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Summary {
    pub total: usize,
    pub critical: usize,
    pub high: usize,
    pub medium: usize,
    pub low: usize,
}

impl Summary {
    fn from_findings(findings: &[Finding]) -> Self {
        let mut summary = Self {
            total: findings.len(),
            ..Self::default()
        };
        for finding in findings {
            match finding.severity {
                Severity::Critical => summary.critical += 1,
                Severity::High => summary.high += 1,
                Severity::Medium => summary.medium += 1,
                Severity::Low => summary.low += 1,
            }
        }
        summary
    }
}

/// Canonical Protolens report.
///
/// Findings are sorted by path, line, rule id, and message so that two runs
/// over the same inputs serialize identically. The digest covers the canonical
/// JSON with the `digest` field omitted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    pub schema_version: u32,
    pub tool: ToolInfo,
    pub rule_pack: RulePackInfo,
    pub target: TargetInfo,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<SourceInfo>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generated_at: Option<String>,
    pub summary: Summary,
    pub findings: Vec<Finding>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub digest: Option<String>,
}

impl Report {
    pub fn new(
        tool_version: &str,
        rule_pack_version: &str,
        target: TargetInfo,
        mut findings: Vec<Finding>,
    ) -> Self {
        findings.sort_by(|left, right| {
            left.path
                .cmp(&right.path)
                .then(left.line.cmp(&right.line))
                .then(left.rule_id.cmp(&right.rule_id))
                .then(left.message.cmp(&right.message))
        });
        findings.dedup();
        let summary = Summary::from_findings(&findings);

        Self {
            schema_version: REPORT_SCHEMA_VERSION,
            tool: ToolInfo {
                name: "protolens".to_string(),
                version: tool_version.to_string(),
            },
            rule_pack: RulePackInfo {
                version: rule_pack_version.to_string(),
            },
            target,
            source: None,
            generated_at: None,
            summary,
            findings,
            digest: None,
        }
    }

    /// Record the repository URL and commit the report was produced from.
    pub fn with_source(mut self, repo_url: &str, commit: &str) -> Self {
        self.source = Some(SourceInfo {
            repo_url: repo_url.to_string(),
            commit: commit.to_string(),
        });
        self
    }

    /// Record the date the report was produced, as supplied by the caller.
    pub fn with_generated_at(mut self, generated_at: &str) -> Self {
        self.generated_at = Some(generated_at.to_string());
        self
    }

    /// Canonical JSON bytes with the digest field omitted.
    pub fn canonical_bytes(&self) -> Result<Vec<u8>, serde_json::Error> {
        let mut canonical = self.clone();
        canonical.digest = None;
        serde_json::to_vec(&canonical)
    }

    /// SHA-256 of the canonical report bytes, lowercase hex.
    pub fn compute_digest(&self) -> Result<String, serde_json::Error> {
        Ok(sha256_hex(&self.canonical_bytes()?))
    }

    /// Return a copy with the `digest` field populated.
    pub fn seal(mut self) -> Result<Self, serde_json::Error> {
        let digest = self.compute_digest()?;
        self.digest = Some(digest);
        Ok(self)
    }
}

/// SHA-256 of arbitrary bytes, lowercase hex.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let hash = Sha256::digest(bytes);
    hex::encode(hash)
}
