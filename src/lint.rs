use crate::adapters::for_extension;
use crate::config::Config;
use crate::rules::check;
use crate::types::{Finding, Report, Skipped};
use std::collections::HashSet;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// UI source types that cannot be read. Other files hold no design and are passed over when a folder is walked.
const UNSUPPORTED_UI: &[&str] = &["vue", "svelte", "astro", "less", "sass", "kt", "xml", "xib", "storyboard"];

const IGNORED_DIRS: &[&str] = &["node_modules", "dist", "build", "target", "coverage", "Pods", "DerivedData", "Carthage"];

pub fn lint(paths: &[PathBuf], cwd: &Path, config: &Config) -> std::io::Result<Report> {
    let mut files = vec![];
    for path in paths {
        if path.is_dir() { walk(path, &mut files)? } else { files.push(path.clone()) }
    }
    let mut seen = HashSet::new();
    files.retain(|f| seen.insert(f.clone()));

    let mut report = Report::default();
    for path in files {
        let file = relative(&path, cwd);
        let ext = extension(&path);
        let result = if for_extension(ext).is_none() {
            Err(format!("{} files are not supported", if ext.is_empty() { "such" } else { ext }))
        } else {
            std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|text| lint_text(&text, ext, &file, config))
        };
        match result {
            Ok(findings) => {
                report.files_checked += 1;
                report.findings.extend(findings);
            }
            Err(reason) => report.skipped.push(Skipped { file, reason }),
        }
    }
    Ok(report)
}

pub fn lint_text(text: &str, ext: &str, file: &str, config: &Config) -> Result<Vec<Finding>, String> {
    let adapter = for_extension(ext).ok_or_else(|| format!("{ext} files are not supported"))?;
    let subjects = adapter(text).map_err(|e| format!("could not be parsed: {e}"))?;
    let limits = config.profile.limits();
    let mut seen = HashSet::new();
    let mut findings: Vec<Finding> = subjects
        .iter()
        .flat_map(|s| check(s, &limits))
        .filter_map(|f| {
            let severity = config.rules.get(&f.rule).copied().unwrap_or(Some(f.severity))?;
            Some(Finding {
                rule: f.rule,
                severity,
                file: file.to_string(),
                line: f.line,
                message: f.message,
                actual: f.actual,
                expected: f.expected,
                source: f.rule.source(),
            })
        })
        .filter(|f| seen.insert((f.rule, f.line, f.message.clone())))
        .collect();
    findings.sort_by_key(|f| f.line);
    Ok(findings)
}

fn extension(path: &Path) -> &str {
    path.extension().and_then(OsStr::to_str).unwrap_or("")
}

fn walk(dir: &Path, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
    let mut entries = std::fs::read_dir(dir)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_dir() && !name.starts_with('.') && !IGNORED_DIRS.contains(&name.as_ref()) {
            walk(&path, files)?;
        } else if kind.is_file() && !name.ends_with(".d.ts") {
            let ext = extension(&path);
            if for_extension(ext).is_some() || UNSUPPORTED_UI.contains(&ext) {
                files.push(path);
            }
        }
    }
    Ok(())
}

fn relative(path: &Path, cwd: &Path) -> String {
    let (path, cwd): (Vec<_>, Vec<_>) = (path.components().collect(), cwd.components().collect());
    let shared = path.iter().zip(&cwd).take_while(|(a, b)| a == b).count();
    let up = cwd[shared..].iter().map(|_| "..".to_string());
    let down = path[shared..].iter().map(|c| c.as_os_str().to_string_lossy().into_owned());
    up.chain(down).collect::<Vec<_>>().join("/")
}
