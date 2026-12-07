use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};
use protolens_stellar_core::{check_repository, Report};

#[derive(Debug, Parser)]
#[command(
    name = "protolens",
    version,
    about = "Protocol-upgrade readiness checks for Stellar and Soroban repositories"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Check a repository against the rule pack
    Check {
        /// Repository directory to inspect
        #[arg(long)]
        path: PathBuf,

        /// Output format
        #[arg(long, value_enum, default_value = "text")]
        format: Format,

        /// Directory containing the rule pack
        #[arg(long, default_value = "rules")]
        rules: PathBuf,

        /// Repository URL to record in the report (requires --commit)
        #[arg(long, requires = "commit")]
        repo_url: Option<String>,

        /// Commit SHA to record in the report (requires --repo-url)
        #[arg(long, requires = "repo_url")]
        commit: Option<String>,

        /// Date to record in the report, for example 2026-12-07
        #[arg(long)]
        generated_at: Option<String>,
    },

    /// Print the SHA-256 digest of a JSON report
    Digest {
        /// Path to a report.json produced by `protolens check --format json`
        report: PathBuf,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Format {
    Text,
    Json,
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("protolens: {error}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<ExitCode, Box<dyn std::error::Error>> {
    match Cli::parse().command {
        Command::Check {
            path,
            format,
            rules,
            repo_url,
            commit,
            generated_at,
        } => run_check(&path, format, &rules, repo_url, commit, generated_at),
        Command::Digest { report } => run_digest(&report),
    }
}

fn run_check(
    path: &Path,
    format: Format,
    rules: &Path,
    repo_url: Option<String>,
    commit: Option<String>,
    generated_at: Option<String>,
) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let mut report = check_repository(path, rules)?;
    if let (Some(repo_url), Some(commit)) = (repo_url, commit) {
        report = report.with_source(&repo_url, &commit);
    }
    if let Some(generated_at) = generated_at {
        report = report.with_generated_at(&generated_at);
    }
    let report = report.seal()?;
    match format {
        Format::Json => println!("{}", serde_json::to_string_pretty(&report)?),
        Format::Text => print_text(&report),
    }
    Ok(if report.findings.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn run_digest(path: &Path) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let text = fs::read_to_string(path)?;
    let report: Report = serde_json::from_str(&text)?;
    let digest = report.compute_digest()?;
    println!("{digest}");
    if let Some(stored) = &report.digest {
        if stored != &digest {
            eprintln!("protolens: warning: stored digest does not match report content");
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn print_text(report: &Report) {
    if report.findings.is_empty() {
        println!("No readiness exposures found.");
    } else {
        println!("{} readiness exposure(s) found.\n", report.summary.total);
        for finding in &report.findings {
            println!(
                "[{}] {} — {}",
                finding.severity, finding.rule_id, finding.title
            );
            println!("  {}:{}", finding.path, finding.line);
            println!("  {}", finding.message);
            if !finding.evidence.is_empty() {
                println!("  evidence: {}", finding.evidence);
            }
            println!("  remediation: {}", finding.remediation);
            for reference in &finding.references {
                println!("  source: {} ({})", reference.title, reference.url);
            }
            println!();
        }
    }
    if let Some(digest) = &report.digest {
        println!("report digest: {digest}");
    }
}
