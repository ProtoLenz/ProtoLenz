use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::sync::OnceLock;

use regex::Regex;
use semver::Version;

use crate::error::Error;
use crate::report::Finding;
use crate::rule::{
    Detection, Ecosystem, FileSelector, ManifestCheck, RegexPattern, Rule, RulePack,
};

const MAX_TEXT_FILE_BYTES: u64 = 2 * 1024 * 1024;
const MAX_EVIDENCE_CHARS: usize = 240;
const GLOBAL_EXCLUDED_DIRS: &[&str] = &[".git", "target", "node_modules", "vendor"];

#[derive(Debug, Clone, Default)]
pub struct CheckOutcome {
    pub findings: Vec<Finding>,
    pub files_scanned: usize,
}

/// Run every rule in `pack` against the tree rooted at `root`.
pub fn check(root: &Path, pack: &RulePack) -> Result<CheckOutcome, Error> {
    if !root.is_dir() {
        return Err(Error::NotADirectory(root.to_path_buf()));
    }

    let mut findings = Vec::new();
    let mut scanned = BTreeSet::new();

    for rule in &pack.rules {
        match &rule.detection {
            Detection::ManifestVersion { checks } => {
                for check in checks {
                    check_manifest(root, rule, check, &mut findings, &mut scanned)?;
                }
            }
            Detection::Regex { files, patterns } => {
                check_regex(root, rule, files, patterns, &mut findings, &mut scanned)?;
            }
        }
    }

    Ok(CheckOutcome {
        findings,
        files_scanned: scanned.len(),
    })
}

struct Hit {
    line: usize,
    message: String,
    evidence: String,
}

fn check_manifest(
    root: &Path,
    rule: &Rule,
    check: &ManifestCheck,
    findings: &mut Vec<Finding>,
    scanned: &mut BTreeSet<String>,
) -> Result<(), Error> {
    let minimum = Version::parse(&check.minimum).map_err(|error| {
        Error::InvalidRule(format!(
            "{} has an invalid minimum version {}: {error}",
            rule.id, check.minimum
        ))
    })?;

    walk_files(root, &[], |path, name| {
        let relative = relative_path(root, path);
        let matches = if check.file.contains('/') {
            relative == check.file
        } else {
            name == check.file.as_str()
        };
        if !matches {
            return Ok(());
        }

        let Some(text) = read_text_file(path)? else {
            return Ok(());
        };
        scanned.insert(relative.clone());

        let hits = match check.ecosystem {
            Ecosystem::Npm => scan_npm(&text, check, &minimum, path)?,
            Ecosystem::Cargo => {
                if name == "Cargo.lock" {
                    scan_cargo_lock(&text, check, &minimum, path)?
                } else {
                    scan_cargo_toml(&text, check, &minimum, path)?
                }
            }
            Ecosystem::Go => scan_go_mod(&text, check, &minimum),
        };

        for hit in hits {
            findings.push(make_finding(
                rule,
                relative.clone(),
                hit.line,
                hit.message,
                hit.evidence,
            ));
        }
        Ok(())
    })
}

fn check_regex(
    root: &Path,
    rule: &Rule,
    files: &FileSelector,
    patterns: &[RegexPattern],
    findings: &mut Vec<Finding>,
    scanned: &mut BTreeSet<String>,
) -> Result<(), Error> {
    let mut compiled = Vec::with_capacity(patterns.len());
    for pattern in patterns {
        let regex = Regex::new(&pattern.pattern).map_err(|error| {
            Error::InvalidRule(format!(
                "{} has an invalid regex for {}: {error}",
                rule.id, pattern.id
            ))
        })?;
        compiled.push((pattern, regex));
    }

    let extensions: Vec<String> = files
        .extensions
        .iter()
        .map(|extension| extension.trim_start_matches('.').to_ascii_lowercase())
        .collect();

    walk_files(root, &files.exclude_dirs, |path, _name| {
        let Some(extension) = path.extension().and_then(|value| value.to_str()) else {
            return Ok(());
        };
        if !extensions
            .iter()
            .any(|candidate| candidate == &extension.to_ascii_lowercase())
        {
            return Ok(());
        }
        let Some(text) = read_text_file(path)? else {
            return Ok(());
        };
        let relative = relative_path(root, path);
        scanned.insert(relative.clone());

        for (line_index, line) in text.lines().enumerate() {
            for (pattern, regex) in &compiled {
                if regex.is_match(line) {
                    findings.push(make_finding(
                        rule,
                        relative.clone(),
                        line_index + 1,
                        pattern.message.clone(),
                        truncate_evidence(line),
                    ));
                }
            }
        }
        Ok(())
    })
}

fn scan_npm(
    text: &str,
    check: &ManifestCheck,
    minimum: &Version,
    path: &Path,
) -> Result<Vec<Hit>, Error> {
    let value: serde_json::Value = serde_json::from_str(text).map_err(|error| Error::Manifest {
        path: path.to_path_buf(),
        message: error.to_string(),
    })?;

    let mut hits = Vec::new();
    let mut seen_lines = BTreeSet::new();
    for section in [
        "dependencies",
        "devDependencies",
        "peerDependencies",
        "optionalDependencies",
    ] {
        let Some(dependencies) = value.get(section).and_then(|value| value.as_object()) else {
            continue;
        };
        let Some(spec) = dependencies
            .get(&check.package)
            .and_then(|value| value.as_str())
        else {
            continue;
        };
        let Some(declared) = leading_version(spec) else {
            continue;
        };
        if declared >= *minimum {
            continue;
        }

        let line = find_line(text, &format!("\"{}\"", check.package));
        if !seen_lines.insert(line) {
            continue;
        }
        hits.push(Hit {
            line,
            message: format!(
                "{} declares {spec}, whose lower bound {declared} is below the rule minimum {minimum}",
                check.package
            ),
            evidence: truncate_evidence(&line_text(text, line)),
        });
    }
    Ok(hits)
}

fn scan_cargo_toml(
    text: &str,
    check: &ManifestCheck,
    minimum: &Version,
    path: &Path,
) -> Result<Vec<Hit>, Error> {
    let value: toml::Value = toml::from_str(text).map_err(|error| Error::Manifest {
        path: path.to_path_buf(),
        message: error.to_string(),
    })?;

    let mut specs = Vec::new();
    for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
        collect_cargo_dependency(value.get(section), &check.package, &mut specs);
    }
    if let Some(workspace) = value.get("workspace") {
        collect_cargo_dependency(workspace.get("dependencies"), &check.package, &mut specs);
    }

    let mut hits = Vec::new();
    let line = find_cargo_line(text, &check.package);
    for spec in specs {
        let Some(declared) = leading_version(&spec) else {
            continue;
        };
        if declared < *minimum {
            hits.push(Hit {
                line,
                message: format!(
                    "{} declares {spec}, whose lower bound {declared} is below the rule minimum {minimum}",
                    check.package
                ),
                evidence: truncate_evidence(&line_text(text, line)),
            });
            break;
        }
    }
    Ok(hits)
}

fn collect_cargo_dependency(table: Option<&toml::Value>, package: &str, specs: &mut Vec<String>) {
    let Some(table) = table.and_then(|value| value.as_table()) else {
        return;
    };
    let Some(dependency) = table.get(package) else {
        return;
    };
    match dependency {
        toml::Value::String(spec) => specs.push(spec.clone()),
        toml::Value::Table(table) => {
            if let Some(toml::Value::String(spec)) = table.get("version") {
                specs.push(spec.clone());
            }
        }
        _ => {}
    }
}

fn scan_cargo_lock(
    text: &str,
    check: &ManifestCheck,
    minimum: &Version,
    path: &Path,
) -> Result<Vec<Hit>, Error> {
    let value: toml::Value = toml::from_str(text).map_err(|error| Error::Manifest {
        path: path.to_path_buf(),
        message: error.to_string(),
    })?;

    let Some(packages) = value.get("package").and_then(|value| value.as_array()) else {
        return Ok(Vec::new());
    };

    let mut hits = Vec::new();
    for package in packages {
        let name = package.get("name").and_then(|value| value.as_str());
        let version = package.get("version").and_then(|value| value.as_str());
        if name != Some(check.package.as_str()) {
            continue;
        }
        let Some(version) = version else {
            continue;
        };
        let Ok(declared) = Version::parse(version) else {
            continue;
        };
        if declared >= *minimum {
            continue;
        }
        let line = find_lock_version_line(text, &check.package);
        hits.push(Hit {
            line,
            message: format!(
                "locked {} {version} is below the rule minimum {minimum}",
                check.package
            ),
            evidence: truncate_evidence(&line_text(text, line)),
        });
    }
    Ok(hits)
}

fn scan_go_mod(text: &str, check: &ManifestCheck, minimum: &Version) -> Vec<Hit> {
    let mut hits = Vec::new();
    let mut in_require_block = false;

    for (index, raw) in text.lines().enumerate() {
        let line = raw.split("//").next().unwrap_or_default().trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with("require (") {
            in_require_block = true;
            continue;
        }
        if in_require_block && line == ")" {
            in_require_block = false;
            continue;
        }

        let rest = if in_require_block {
            line
        } else if let Some(rest) = line.strip_prefix("require ") {
            rest.trim()
        } else {
            continue;
        };

        let mut fields = rest.split_whitespace();
        let Some(module) = fields.next() else {
            continue;
        };
        let Some(version) = fields.next() else {
            continue;
        };
        if module != check.package {
            continue;
        }
        let Some(declared) = leading_version(version) else {
            continue;
        };
        if declared >= *minimum {
            continue;
        }
        hits.push(Hit {
            line: index + 1,
            message: format!(
                "{} requires {version}, which is below the rule minimum {minimum}",
                check.package
            ),
            evidence: truncate_evidence(line),
        });
    }
    hits
}

/// Parse the first numeric version in a dependency spec. Range operators and a
/// leading `v` are ignored; anything that does not begin with a digit after
/// those is treated as an unpinned or non-numeric spec and skipped.
fn leading_version(spec: &str) -> Option<Version> {
    let trimmed = spec.trim().trim_start_matches(|character: char| {
        character == '^'
            || character == '~'
            || character == '>'
            || character == '<'
            || character == '='
            || character.is_whitespace()
    });
    let trimmed = trimmed.strip_prefix('v').unwrap_or(trimmed);
    if !trimmed
        .chars()
        .next()
        .is_some_and(|character| character.is_ascii_digit())
    {
        return None;
    }

    static VERSION_RE: OnceLock<Regex> = OnceLock::new();
    let regex = VERSION_RE
        .get_or_init(|| Regex::new(r"^(\d+)(?:\.(\d+))?(?:\.(\d+))?").expect("version regex"));
    let captures = regex.captures(trimmed)?;
    let major = captures.get(1)?.as_str().parse().ok()?;
    let minor = captures
        .get(2)
        .and_then(|value| value.as_str().parse().ok())
        .unwrap_or(0);
    let patch = captures
        .get(3)
        .and_then(|value| value.as_str().parse().ok())
        .unwrap_or(0);
    Some(Version::new(major, minor, patch))
}

fn walk_files(
    root: &Path,
    extra_excludes: &[String],
    mut visit: impl FnMut(&Path, &str) -> Result<(), Error>,
) -> Result<(), Error> {
    let mut stack = vec![root.to_path_buf()];
    while let Some(directory) = stack.pop() {
        let mut entries = Vec::new();
        for entry in fs::read_dir(&directory)? {
            entries.push(entry?);
        }
        entries.sort_by_key(|entry| entry.file_name());

        for entry in entries {
            let file_type = entry.file_type()?;
            if file_type.is_symlink() {
                continue;
            }
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();

            if file_type.is_dir() {
                if GLOBAL_EXCLUDED_DIRS.contains(&name.as_str())
                    || extra_excludes.iter().any(|excluded| excluded == &name)
                {
                    continue;
                }
                stack.push(path);
            } else if file_type.is_file() {
                visit(&path, &name)?;
            }
        }
    }
    Ok(())
}

fn read_text_file(path: &Path) -> Result<Option<String>, Error> {
    if fs::metadata(path)?.len() > MAX_TEXT_FILE_BYTES {
        return Ok(None);
    }
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::InvalidData => Ok(None),
        Err(source) => Err(Error::Read {
            path: path.to_path_buf(),
            source,
        }),
    }
}

fn make_finding(
    rule: &Rule,
    path: String,
    line: usize,
    message: String,
    evidence: String,
) -> Finding {
    Finding {
        rule_id: rule.id.clone(),
        title: rule.title.clone(),
        severity: rule.severity,
        confidence: rule.confidence,
        maturity: rule.maturity,
        path,
        line,
        message: message.trim().to_string(),
        evidence,
        remediation: rule.remediation.trim().to_string(),
        references: rule.references.clone(),
    }
}

fn relative_path(root: &Path, path: &Path) -> String {
    let relative = path.strip_prefix(root).unwrap_or(path);
    let parts: Vec<String> = relative
        .components()
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect();
    if parts.is_empty() {
        ".".to_string()
    } else {
        parts.join("/")
    }
}

fn find_line(text: &str, needle: &str) -> usize {
    text.lines()
        .position(|line| line.contains(needle))
        .map(|index| index + 1)
        .unwrap_or(1)
}

fn find_cargo_line(text: &str, package: &str) -> usize {
    text.lines()
        .position(|line| {
            let line = line.trim_start();
            line.starts_with(&format!("{package} "))
                || line.starts_with(&format!("{package}="))
                || line.starts_with(&format!("{package} ="))
        })
        .map(|index| index + 1)
        .unwrap_or(1)
}

fn find_lock_version_line(text: &str, package: &str) -> usize {
    let name_line = format!("name = \"{package}\"");
    let mut found_name = false;
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line == name_line {
            found_name = true;
            continue;
        }
        if found_name && line.starts_with("version = ") {
            return index + 1;
        }
    }
    1
}

fn line_text(text: &str, line: usize) -> String {
    text.lines()
        .nth(line.saturating_sub(1))
        .unwrap_or_default()
        .trim()
        .to_string()
}

fn truncate_evidence(text: &str) -> String {
    let trimmed = text.trim();
    let mut output: String = trimmed.chars().take(MAX_EVIDENCE_CHARS).collect();
    if trimmed.chars().count() > MAX_EVIDENCE_CHARS {
        output.push('…');
    }
    output
}
