pub mod check_case_conflict;
pub mod check_large_files;
pub mod check_merge_conflict;
pub mod detect_private_key;
pub mod end_of_file;
pub mod mixed_line_ending;
pub mod trailing_whitespace;

use anyhow::{Context, Result, bail};
use glob::Pattern;
use std::collections::HashSet;
use std::path::Path;
use std::process::Command;

use crate::config::{self, HealthcheckSection};

pub const ALL_CHECKS: &[&str] = &[
    check_merge_conflict::NAME,
    check_large_files::NAME,
    detect_private_key::NAME,
    check_case_conflict::NAME,
    trailing_whitespace::NAME,
    end_of_file::NAME,
    mixed_line_ending::NAME,
];

pub struct Finding {
    pub file: String,
    pub detail: String,
}

pub struct CheckResult {
    pub name: &'static str,
    pub description: &'static str,
    pub passed: bool,
    pub findings: Vec<Finding>,
}

pub struct FileEntry {
    pub path: String,
    pub is_binary: bool,
    skip_content: bool,
    staged_content: Option<Vec<u8>>,
}

impl FileEntry {
    pub(crate) fn read_bytes(&self, base_dir: &Path) -> Option<std::borrow::Cow<'_, [u8]>> {
        if self.skip_content {
            return None;
        }
        if let Some(ref content) = self.staged_content {
            return Some(std::borrow::Cow::Borrowed(content.as_slice()));
        }
        let path = base_dir.join(&self.path);
        let meta = std::fs::symlink_metadata(&path).ok()?;
        if !meta.is_file() {
            return None;
        }
        std::fs::read(&path).ok().map(std::borrow::Cow::Owned)
    }

    pub(crate) fn byte_len(&self, base_dir: &Path) -> Option<u64> {
        if self.skip_content {
            return None;
        }
        if let Some(ref content) = self.staged_content {
            return Some(content.len() as u64);
        }
        let path = base_dir.join(&self.path);
        let meta = std::fs::symlink_metadata(&path).ok()?;
        if !meta.is_file() {
            return None;
        }
        Some(meta.len())
    }
}

pub const IGNORE_MARKER: &str = "plz:ignore";
pub const IGNORE_FILE_MARKER: &str = "plz:ignore-file";

fn has_ignore(text: &str, marker: &str, rule: &str) -> bool {
    for (i, _) in text.match_indices(marker) {
        let after = &text[i + marker.len()..];
        if after.starts_with('-') {
            continue;
        }
        let rest = after.trim_start();
        if rest.is_empty() || rest.starts_with(rule) {
            return true;
        }
    }
    false
}

pub fn line_is_ignored(line: &str, rule: &str) -> bool {
    has_ignore(line, IGNORE_MARKER, rule)
}

pub fn line_bytes_ignored(line: &[u8], rule: &str) -> bool {
    let line_str = String::from_utf8_lossy(line);
    has_ignore(&line_str, IGNORE_MARKER, rule)
}

pub fn file_is_ignored(content: &[u8], rule: &str) -> bool {
    let first_line = content.split(|&b| b == b'\n').next().unwrap_or(content);
    let line_str = String::from_utf8_lossy(first_line);
    has_ignore(&line_str, IGNORE_FILE_MARKER, rule)
}

pub fn file_str_is_ignored(content: &str, rule: &str) -> bool {
    content
        .lines()
        .next()
        .is_some_and(|l| has_ignore(l, IGNORE_FILE_MARKER, rule))
}

pub fn collect_files(base_dir: &Path) -> Result<Vec<FileEntry>> {
    let output = Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(base_dir)
        .output()?;
    if !output.status.success() {
        anyhow::bail!(
            "git ls-files failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    let entries = output
        .stdout
        .split(|&b| b == 0)
        .filter(|s| !s.is_empty())
        .map(|s| String::from_utf8_lossy(s).into_owned())
        .map(|path| {
            let full = base_dir.join(&path);
            let is_regular_file = std::fs::symlink_metadata(&full)
                .ok()
                .is_some_and(|m| m.is_file());
            let is_binary = is_regular_file && is_binary(&full);
            FileEntry {
                path,
                is_binary,
                skip_content: !is_regular_file,
                staged_content: None,
            }
        })
        .collect();
    Ok(entries)
}

pub fn collect_staged_files(base_dir: &Path) -> Result<Vec<FileEntry>> {
    // --no-renames ensures each entry is strictly two NUL-delimited fields: metadata then path
    let output = Command::new("git")
        .args([
            "diff",
            "--cached",
            "--raw",
            "--no-abbrev",
            "-z",
            "--no-renames",
            "--diff-filter=ACM",
        ])
        .current_dir(base_dir)
        .output()?;
    if !output.status.success() {
        anyhow::bail!(
            "git diff failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    let mut entries = Vec::new();
    let mut parts = output.stdout.split(|&b| b == 0).filter(|s| !s.is_empty());
    while let (Some(header_bytes), Some(path_bytes)) = (parts.next(), parts.next()) {
        let header = String::from_utf8_lossy(header_bytes);
        let mut fields = header.split_whitespace();
        let _old_mode = fields.next();
        let Some(new_mode) = fields.next() else {
            continue;
        };
        let _old_oid = fields.next();
        let Some(new_oid) = fields.next() else {
            continue;
        };

        let path = String::from_utf8_lossy(path_bytes).into_owned();
        let is_regular_file = new_mode == "100644" || new_mode == "100755";

        if !is_regular_file {
            entries.push(FileEntry {
                path,
                is_binary: false,
                skip_content: true,
                staged_content: None,
            });
            continue;
        }

        let blob = Command::new("git")
            .args(["cat-file", "blob", new_oid])
            .current_dir(base_dir)
            .output()?;
        if !blob.status.success() {
            anyhow::bail!(
                "git cat-file failed for {}: {}",
                path,
                String::from_utf8_lossy(&blob.stderr)
            );
        }

        let is_binary = is_binary_bytes(&blob.stdout);
        entries.push(FileEntry {
            path,
            is_binary,
            skip_content: false,
            staged_content: Some(blob.stdout),
        });
    }

    Ok(entries)
}

fn is_binary_bytes(bytes: &[u8]) -> bool {
    let sample_len = bytes.len().min(1024);
    bytes[..sample_len].contains(&0)
}

fn is_binary(path: &Path) -> bool {
    let Ok(file) = std::fs::File::open(path) else {
        return false;
    };
    use std::io::Read;
    let mut buf = [0u8; 1024];
    let Ok(n) = file.take(1024).read(&mut buf) else {
        return false;
    };
    is_binary_bytes(&buf[..n])
}

pub fn load_section(base_dir: &Path) -> Result<Option<HealthcheckSection>> {
    let Some(config_path) = ["plz.toml", ".plz.toml"]
        .iter()
        .map(|n| base_dir.join(n))
        .find(|p| p.exists())
    else {
        return Ok(None);
    };
    Ok(config::load(&config_path)?.healthcheck)
}

fn exclude_patterns(section: Option<&HealthcheckSection>) -> Result<Vec<Pattern>> {
    let Some(hc) = section else {
        return Ok(Vec::new());
    };
    hc.exclude
        .iter()
        .map(|s| {
            Pattern::new(s).with_context(|| format!("Invalid healthcheck exclude pattern \"{s}\""))
        })
        .collect()
}

fn validate_check_names(names: &[String], flag: &str) -> Result<Vec<&'static str>> {
    let mut out = Vec::with_capacity(names.len());
    for n in names {
        let trimmed = n.trim();
        if trimmed.is_empty() {
            continue;
        }
        match ALL_CHECKS.iter().find(|c| **c == trimmed) {
            Some(c) => out.push(*c),
            None => bail!(
                "{flag}: unknown check \"{trimmed}\". Valid checks: {}",
                ALL_CHECKS.join(", ")
            ),
        }
    }
    Ok(out)
}

/// Resolve which checks should run. CLI flags override config.
/// `--only` wins over `enable`; `--skip` wins over `disable`.
/// Returns an error if both `--only` and `--skip` are set.
pub fn resolve_active_checks(
    section: Option<&HealthcheckSection>,
    cli_only: &[String],
    cli_skip: &[String],
) -> Result<HashSet<&'static str>> {
    if !cli_only.is_empty() && !cli_skip.is_empty() {
        bail!("--only and --skip cannot be used together");
    }

    if !cli_only.is_empty() {
        let only = validate_check_names(cli_only, "--only")?;
        if only.is_empty() {
            bail!("--only: no check names provided");
        }
        return Ok(only.into_iter().collect());
    }
    if !cli_skip.is_empty() {
        let skip: HashSet<&'static str> = validate_check_names(cli_skip, "--skip")?
            .into_iter()
            .collect();
        return Ok(ALL_CHECKS
            .iter()
            .copied()
            .filter(|c| !skip.contains(c))
            .collect());
    }

    if let Some(hc) = section {
        if let Some(ref enable) = hc.enable {
            // Config is validated at load time; names must be known.
            return Ok(enable
                .iter()
                .filter_map(|n| ALL_CHECKS.iter().find(|c| **c == n.as_str()).copied())
                .collect());
        }
        if let Some(ref disable) = hc.disable {
            let skip: HashSet<&str> = disable.iter().map(|s| s.as_str()).collect();
            return Ok(ALL_CHECKS
                .iter()
                .copied()
                .filter(|c| !skip.contains(*c))
                .collect());
        }
    }
    Ok(ALL_CHECKS.iter().copied().collect())
}

pub fn run_all_checks(
    base_dir: &Path,
    staged_only: bool,
    section: Option<&HealthcheckSection>,
    active: &HashSet<&'static str>,
) -> Result<Vec<CheckResult>> {
    let exclude_patterns = exclude_patterns(section)?;
    let collected = if staged_only {
        collect_staged_files(base_dir)?
    } else {
        collect_files(base_dir)?
    };
    let files: Vec<FileEntry> = collected
        .into_iter()
        .filter(|f| !is_excluded(&f.path, &exclude_patterns))
        .collect();

    let mut results = Vec::new();
    if active.contains(check_merge_conflict::NAME) {
        results.push(check_merge_conflict::run(base_dir, &files)?);
    }
    if active.contains(check_large_files::NAME) {
        results.push(check_large_files::run(base_dir, &files)?);
    }
    if active.contains(detect_private_key::NAME) {
        results.push(detect_private_key::run(base_dir, &files)?);
    }
    if active.contains(check_case_conflict::NAME) {
        results.push(check_case_conflict::run(&files)?);
    }
    if active.contains(trailing_whitespace::NAME) {
        results.push(trailing_whitespace::run(base_dir, &files)?);
    }
    if active.contains(end_of_file::NAME) {
        results.push(end_of_file::run(base_dir, &files)?);
    }
    if active.contains(mixed_line_ending::NAME) {
        results.push(mixed_line_ending::run(base_dir, &files)?);
    }
    Ok(results)
}

fn is_excluded(path: &str, patterns: &[Pattern]) -> bool {
    patterns.iter().any(|p| p.matches(path))
}

pub fn print_results(results: &[CheckResult]) {
    let green = "\x1b[32m";
    let red = "\x1b[31m";
    let dim = "\x1b[2m";
    let reset = "\x1b[0m";

    for result in results {
        if result.passed {
            eprintln!("{green}✓{reset} {dim}{}{reset}", result.description);
        } else {
            eprintln!(
                "{red}✗{reset} {} {dim}({}){reset}",
                result.description, result.name
            );
            for finding in &result.findings {
                let file = crate::utils::sanitize_terminal(&finding.file);
                let detail = crate::utils::sanitize_terminal(&finding.detail);
                eprintln!("  {dim}{file}: {detail}{reset}");
            }
        }
    }

    let any_failed = results.iter().any(|r| !r.passed);
    if any_failed {
        eprintln!(
            "\n{dim}Make sure you really want to do this first, but to suppress a finding,add\nplz:ignore [rule] before a line or plz:ignore-file [rule] to the first line of a file.{reset}"
        );
    }
}

pub fn run_healthcheck(
    base_dir: &Path,
    staged_only: bool,
    only: &[String],
    skip: &[String],
) -> Result<()> {
    let section = load_section(base_dir)?;
    let active = resolve_active_checks(section.as_ref(), only, skip)?;
    let results = run_all_checks(base_dir, staged_only, section.as_ref(), &active)?;
    print_results(&results);
    let any_failed = results.iter().any(|r| !r.passed);
    if any_failed {
        std::process::exit(1);
    }
    Ok(())
}
