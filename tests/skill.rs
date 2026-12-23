#[path = "common/mod.rs"]
mod common;
use apple_design_lint::types::RuleId;
use apple_design_lint::values::{contrast_ratio, css_length, opaque_color};
use common::run;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn skill() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("skills/apple-design")
}

fn read(name: &str) -> String {
    std::fs::read_to_string(skill().join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// The JSON tokens by their CSS names: `text.body.size` is `text-body-size`.
fn flatten(value: &Value, name: String, out: &mut BTreeMap<String, String>) {
    match value {
        Value::Object(map) => {
            for (key, v) in map {
                let name = if name.is_empty() { key.clone() } else { format!("{name}-{key}") };
                flatten(v, name, out);
            }
        }
        Value::String(s) => drop(out.insert(name, s.clone())),
        other => drop(out.insert(name, other.to_string())),
    }
}

fn json_tokens(theme: &str) -> BTreeMap<String, String> {
    let tokens: Value = serde_json::from_str(&read("tokens.json")).unwrap();
    let mut out = BTreeMap::new();
    for (key, v) in tokens.as_object().unwrap() {
        match key.as_str() {
            "color" => flatten(&v[theme], "color".into(), &mut out),
            _ => flatten(v, key.clone(), &mut out),
        }
    }
    out
}

fn css_tokens(block: &str) -> BTreeMap<String, String> {
    let declaration = |line: &str| {
        let (name, value) = line.trim().strip_prefix("--")?.strip_suffix(';')?.split_once(": ")?;
        // The CSS has lengths in rem so that they follow the reader's text size.
        let value = css_length(value).map_or(value.to_string(), |n| n.to_string());
        Some((name.to_string(), value))
    };
    block.lines().filter_map(declaration).collect()
}

#[test]
fn css_and_json_tokens_hold_the_same_values() {
    let css = read("tokens.css");
    let (light, rest) = css.split_once("@media (prefers-color-scheme: dark)").unwrap();
    let (dark, _) = rest.split_once("@media").unwrap();
    let light = css_tokens(light);
    assert!(light.len() > 40, "{}", light.len());
    assert_eq!(light, json_tokens("light"));
    let dark_colors: BTreeMap<_, _> = json_tokens("dark").into_iter().filter(|(k, _)| k.starts_with("color-")).collect();
    assert_eq!(css_tokens(dark), dark_colors);
}

#[test]
fn text_colors_reach_4_5_on_every_background_in_both_themes() {
    for theme in ["light", "dark"] {
        let t = json_tokens(theme);
        let ratio = |a: &str, b: &str| {
            let color = |n: &str| opaque_color(&t[&format!("color-{n}")]).unwrap();
            contrast_ratio(color(a), color(b))
        };
        for back in ["background", "background-grouped", "surface", "fill"] {
            for text in ["label", "label-secondary", "accent", "destructive", "success", "warning"] {
                assert!(ratio(text, back) >= 4.5, "{theme}: {text} on {back} is {:.2}", ratio(text, back));
            }
        }
        assert!(ratio("on-accent-fill", "accent-fill") >= 4.5, "{theme}");
        assert!(ratio("on-destructive-fill", "destructive-fill") >= 4.5, "{theme}");
    }
}

#[test]
fn the_lint_has_no_complaint_about_the_tokens() {
    let r = run(&skill(), &["tokens.css"]);
    assert_eq!(r.code, 0, "{}", r.out);
    assert!(r.out.contains("1 files checked, 0 errors, 0 warnings"), "{}", r.out);
}

#[test]
fn the_tokens_use_system_fonts_and_ship_none() {
    let css = read("tokens.css");
    assert!(css.contains("system-ui"));
    for shipped in ["@font-face", "SF Pro", "SF Compact", "New York", "url("] {
        assert!(!css.contains(shipped), "{shipped}");
    }
}

const GUIDE: &str = "https://developer.apple.com/design/human-interface-guidelines/";

/// The `### ` sections of the guide's rule chapter: rule id and body.
fn documented_rules() -> Vec<(String, String)> {
    let guide = read("guide.md");
    let chapter = guide.split("\n## ").find(|c| c.starts_with("Rules the lint checks")).expect("the rule chapter");
    let sections = chapter.split("\n### ").skip(1);
    sections.map(|s| s.split_once('\n').unwrap()).map(|(id, body)| (id.trim_matches('`').into(), body.into())).collect()
}

#[test]
fn the_guide_documents_exactly_the_rules_of_the_lint() {
    let rules = documented_rules();
    let ids: Vec<&str> = rules.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(ids, RuleId::ALL.map(RuleId::id));
    for (id, body) in &rules {
        let source = RuleId::from_id(id).unwrap().source();
        assert!(source.starts_with(GUIDE));
        assert!(body.contains(&format!("Source: <{source}>, checked 20")), "{id} lacks its source or check date");
    }
}

#[test]
fn the_guide_says_whose_the_severities_are_and_what_not_to_ship() {
    let guide = read("guide.md");
    assert!(guide.contains("The severities are this project's choice, not Apple's."));
    assert!(guide.contains("Do not ship San Francisco fonts or SF Symbols outside Apple platforms."));
}

#[test]
fn every_chapter_of_guidance_names_its_source() {
    let guide = read("guide.md");
    let chapter = guide.split("\n## ").find(|c| c.starts_with("Review checklist")).expect("the checklist");
    for section in chapter.split("\n### ").skip(1) {
        assert!(section.contains(GUIDE), "{}", section.lines().next().unwrap());
    }
}

#[test]
fn the_skill_names_itself_and_tells_the_agent_the_workflow_in_order() {
    let skill = read("SKILL.md");
    let (front, body) = skill.strip_prefix("---\n").and_then(|s| s.split_once("\n---\n")).expect("front matter");
    for key in ["name: ", "description: "] {
        assert!(front.lines().any(|l| l.strip_prefix(key).is_some_and(|v| !v.trim().is_empty())), "{key}");
    }
    let steps = ["Read `guide.md`", "**Build**", "apple-design-lint --format json", "until no error is left"];
    let at: Vec<usize> = steps.iter().map(|s| body.find(s).unwrap_or_else(|| panic!("missing: {s}"))).collect();
    assert!(at.is_sorted(), "{at:?}");
}

#[test]
fn the_examples_cover_web_and_react_native_and_pass_the_lint() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let report = common::json(root, &["examples"]);
    assert_eq!(report["findings"], serde_json::json!([]));
    assert_eq!(report["skipped"], serde_json::json!([]));
    assert_eq!(report["filesChecked"], 3);
}

#[test]
fn the_readme_says_which_stacks_each_rule_reads_and_how() {
    let readme = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md")).unwrap();
    let header = readme.lines().find(|l| l.starts_with("| Rule |")).expect("the rule table");
    for stack in ["CSS", "HTML", "JSX/TSX", "React Native", "SwiftUI", "Flutter"] {
        assert!(header.contains(stack), "{stack}");
    }
    for rule in RuleId::ALL {
        assert!(readme.lines().any(|l| l.starts_with(&format!("| `{}` |", rule.id()))), "{}", rule.id());
    }
    assert!(readme.contains("Swift and Dart are matched by pattern"));
}

#[test]
fn cards_stand_out_and_the_scrim_darkens_in_both_themes() {
    for theme in ["light", "dark"] {
        let t = json_tokens(theme);
        assert_ne!(t["color-surface"], t["color-background-grouped"], "{theme}");
        assert!(t.get("color-scrim").is_some_and(|c| c.starts_with("rgb(0 0 0 / ")), "{theme}");
    }
}
