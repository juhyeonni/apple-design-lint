mod common;
use common::{json, project, run};
use serde_json::Value;

const BAD: &str = ".note {\n  font-size: 9px;\n}\n";
const GOOD: &str = ".note { font-size: 13px; }";
const CSS: &str = ".a { font-size: 10.5px; }";
const CONFIG: &str = "apple-design-lint.config.json";

fn errors(report: &Value) -> usize {
    report["findings"].as_array().unwrap().iter().filter(|f| f["severity"] == "error").count()
}

fn is_empty(report: &Value) -> bool {
    report["findings"].as_array().unwrap().is_empty()
}

#[test]
fn a_finding_has_every_field() {
    let report = json(project(&[("a.css", BAD)]).path(), &["."]);
    assert_eq!(report["findings"].as_array().unwrap().len(), 1);
    let f = &report["findings"][0];
    assert_eq!(f["rule"], "min-font-size");
    assert_eq!(f["severity"], "error");
    assert_eq!(f["file"], "a.css");
    assert_eq!(f["line"], 2);
    assert_eq!(f["actual"], "9pt");
    assert_eq!(f["expected"], "at least 11pt");
    let message = f["message"].as_str().unwrap();
    assert!(message.contains('9') && message.contains("11"), "{message}");
    assert!(f["source"].as_str().unwrap().starts_with("https://developer.apple.com/design/human-interface-guidelines/"));
}

#[test]
fn text_output_shows_place_rule_and_source() {
    let r = run(project(&[("a.css", BAD)]).path(), &["."]);
    for part in ["a.css:2", "min-font-size", "https:"] {
        assert!(r.out.contains(part), "{}", r.out);
    }
}

#[test]
fn exit_1_on_an_error_and_0_without() {
    assert_eq!(run(project(&[("a.css", BAD)]).path(), &["."]).code, 1);
    assert_eq!(run(project(&[("a.css", GOOD)]).path(), &["."]).code, 0);
    let warning = project(&[("a.css", ".a { font-size: 14px; }")]);
    assert_eq!(json(warning.path(), &["."])["findings"][0]["severity"], "warning");
    assert_eq!(run(warning.path(), &["."]).code, 0);
}

#[test]
fn exit_2_when_used_wrongly() {
    let dir = project(&[("a.css", GOOD)]);
    for args in [&[][..], &["--nope", "."], &["missing-dir"], &["--format", "xml", "."], &[".", "--format"]] {
        let r = run(dir.path(), args);
        assert_eq!(r.code, 2, "{args:?}");
        assert!(!r.err.is_empty() && r.out.is_empty(), "{args:?}");
    }
}

#[test]
fn unsupported_and_broken_files_are_skipped_and_dependencies_not_read() {
    let dir = project(&[
        ("App.vue", "<template/>"),
        ("broken.css", ".a { color: "),
        ("broken.tsx", "const = <"),
        ("ok.css", GOOD),
        ("node_modules/x/x.css", BAD),
    ]);
    let report = json(dir.path(), &["."]);
    let skipped: Vec<_> = report["skipped"].as_array().unwrap().iter().map(|s| s["file"].as_str().unwrap()).collect();
    assert_eq!(skipped, ["App.vue", "broken.css", "broken.tsx"]);
    assert_eq!(report["filesChecked"], 1);
    assert!(is_empty(&report));
    assert!(run(dir.path(), &["."]).out.contains("App.vue"));
}

#[test]
fn small_text_is_an_error_in_touch_and_not_in_desktop() {
    let dir = project(&[("a.css", CSS)]);
    assert_eq!(errors(&json(dir.path(), &["."])), 1);
    assert_eq!(errors(&json(dir.path(), &["--profile", "touch", "."])), 1);
    assert_eq!(errors(&json(dir.path(), &["--profile=desktop", "."])), 0);
}

#[test]
fn the_config_file_chooses_the_profile_and_the_flag_wins() {
    let dir = project(&[("a.css", CSS), (CONFIG, r#"{"profile":"desktop"}"#)]);
    assert_eq!(errors(&json(dir.path(), &["."])), 0);
    assert_eq!(errors(&json(dir.path(), &["--profile", "touch", "."])), 1);
}

#[test]
fn the_config_file_turns_a_rule_off_or_changes_its_severity() {
    let off = project(&[("a.css", CSS), (CONFIG, r#"{"rules":{"min-font-size":"off"}}"#)]);
    assert!(is_empty(&json(off.path(), &["."])));
    let warning = project(&[("a.css", CSS), (CONFIG, r#"{"rules":{"min-font-size":"warning"}}"#)]);
    assert_eq!(json(warning.path(), &["."])["findings"][0]["severity"], "warning");
    let other = project(&[("a.css", CSS), ("other.json", r#"{"rules":{"min-font-size":"off"}}"#)]);
    assert!(is_empty(&json(other.path(), &["--config", "other.json", "."])));
}

#[test]
fn a_wrong_config_exits_2_and_names_the_problem() {
    for (config, expected) in [
        (r#"{"rules":{"no-such-rule":"off"}}"#, "no-such-rule"),
        (r#"{"rules":{"contrast":"loud"}}"#, "loud"),
        (r#"{"profile":"tv"}"#, "tv"),
        (r#"{"rulez":{}}"#, "rulez"),
        ("{", CONFIG),
    ] {
        let r = run(project(&[("a.css", CSS), (CONFIG, config)]).path(), &["."]);
        assert_eq!(r.code, 2, "{config}");
        assert!(r.err.contains(expected), "{}", r.err);
    }
    let dir = project(&[("a.css", CSS)]);
    assert_eq!(run(dir.path(), &["--profile", "tv", "."]).code, 2);
    assert_eq!(run(dir.path(), &["--config", "none.json", "."]).code, 2);
}
