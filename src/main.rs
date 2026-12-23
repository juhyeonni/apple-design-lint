use apple_design_lint::config;
use apple_design_lint::lint::lint;
use apple_design_lint::types::{Report, Severity};
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "Usage: apple-design-lint [options] <file or folder>...

  --format <text|json>       output format (default: text)
  --profile <touch|desktop>  which sizes to hold the code to (default: touch)
  --config <file>            config file (default: apple-design-lint.config.json in this folder)
  --help                     show this text

Exit codes: 0 no errors, 1 errors found, 2 wrong use";

#[derive(Default)]
struct Options {
    json: bool,
    help: bool,
    profile: Option<String>,
    config: Option<String>,
    paths: Vec<String>,
}

fn parse(args: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut o = Options::default();
    let mut args = args;
    while let Some(arg) = args.next() {
        if !arg.starts_with("--") {
            o.paths.push(arg);
            continue;
        }
        let (name, inline) = match arg.split_once('=') {
            Some((n, v)) => (n.to_string(), Some(v.to_string())),
            None => (arg, None),
        };
        let mut value = || inline.clone().or_else(|| args.next()).ok_or(format!("{name} needs a value"));
        match name.as_str() {
            "--help" => o.help = true,
            "--profile" => o.profile = Some(value()?),
            "--config" => o.config = Some(value()?),
            "--format" => {
                o.json = match value()?.as_str() {
                    "json" => true,
                    "text" => false,
                    other => return Err(format!("Unknown format: {other}")),
                }
            }
            _ => return Err(format!("Unknown option: {name}")),
        }
    }
    Ok(o)
}

fn text(report: &Report) -> String {
    let errors = count_errors(report);
    let mut out = String::new();
    for f in &report.findings {
        let severity = if f.severity == Severity::Error { "error" } else { "warning" };
        out += &format!("{}:{}  {severity}  {}\n  {}\n  {}\n", f.file, f.line, f.rule.id(), f.message, f.source);
    }
    for s in &report.skipped {
        out += &format!("{}  skipped: {}\n", s.file, s.reason);
    }
    let warnings = report.findings.len() - errors;
    out + &format!("{} files checked, {errors} errors, {warnings} warnings, {} skipped", report.files_checked, report.skipped.len())
}

fn count_errors(report: &Report) -> usize {
    report.findings.iter().filter(|f| f.severity == Severity::Error).count()
}

fn run() -> Result<ExitCode, String> {
    let options = parse(std::env::args().skip(1))?;
    if options.help {
        println!("{USAGE}");
        return Ok(ExitCode::SUCCESS);
    }
    if options.paths.is_empty() {
        return Err("Name at least one file or folder.".into());
    }
    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
    let paths: Vec<PathBuf> = options.paths.iter().map(|p| normalize(cwd.join(p))).collect();
    if let Some(missing) = paths.iter().find(|p| !p.exists()) {
        return Err(format!("No such file or folder: {}", missing.display()));
    }
    let config = config::load(&cwd, options.config.as_deref(), options.profile.as_deref())?;
    let report = lint(&paths, &cwd, &config).map_err(|e| e.to_string())?;
    let out = if options.json { serde_json::to_string_pretty(&report).map_err(|e| e.to_string())? } else { text(&report) };
    println!("{out}");
    Ok(if count_errors(&report) > 0 { ExitCode::from(1) } else { ExitCode::SUCCESS })
}

/// Resolves `.` and `..` by name, so that paths print the way they were given.
fn normalize(path: PathBuf) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                out.pop();
            }
            _ => out.push(c),
        }
    }
    out
}

fn main() -> ExitCode {
    run().unwrap_or_else(|e| {
        eprintln!("{e}\n\n{USAGE}");
        ExitCode::from(2)
    })
}
