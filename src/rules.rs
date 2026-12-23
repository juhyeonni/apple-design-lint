use crate::profiles::Limits;
use crate::types::{Located, RuleId, Severity, Subject};
use crate::values::{contrast_ratio, opaque_color};

const REGULAR: f64 = 400.0;
const BOLD: f64 = 700.0;
const LARGE_TEXT: f64 = 18.0;

pub struct RawFinding {
    pub rule: RuleId,
    pub severity: Severity,
    pub line: usize,
    pub actual: String,
    pub expected: String,
    pub message: String,
}

fn pt(n: f64) -> String {
    format!("{}pt", (n * 100.0).round() / 100.0)
}

pub fn check(s: &Subject, limits: &Limits) -> Vec<RawFinding> {
    let mut found = vec![];
    font_size(s, limits, &mut found);
    thin_weight(s, &mut found);
    contrast(s, &mut found);
    touch_target(s, limits, &mut found);
    icon_button(s, &mut found);
    hardcoded_color(s, &mut found);
    text_scaling(s, &mut found);
    found
}

fn font_size(s: &Subject, limits: &Limits, found: &mut Vec<RawFinding>) {
    let Some(Located { value, line }) = s.font_size else { return };
    if value < limits.text_min {
        found.push(RawFinding {
            rule: RuleId::MinFontSize,
            severity: Severity::Error,
            line,
            actual: pt(value),
            expected: format!("at least {}", pt(limits.text_min)),
            message: format!("Text is {}; the minimum is {}.", pt(value), pt(limits.text_min)),
        });
        return;
    }
    let scale = limits.text_scale;
    if value > scale[scale.len() - 1] || scale.contains(&value) {
        return;
    }
    let nearest = scale.iter().rev().min_by(|a, b| (*a - value).abs().total_cmp(&(*b - value).abs())).unwrap_or(&value);
    let sizes: Vec<String> = scale.iter().map(f64::to_string).collect();
    found.push(RawFinding {
        rule: RuleId::TypeScale,
        severity: Severity::Warning,
        line,
        actual: pt(value),
        expected: format!("one of {}pt", sizes.join(", ")),
        message: format!("Text is {}, which is not a text style size; the nearest is {}.", pt(value), pt(*nearest)),
    });
}

fn thin_weight(s: &Subject, found: &mut Vec<RawFinding>) {
    let Some(Located { value, line }) = s.font_weight else { return };
    if value < REGULAR {
        found.push(RawFinding {
            rule: RuleId::ThinFontWeight,
            severity: Severity::Warning,
            line,
            actual: value.to_string(),
            expected: format!("at least {REGULAR}"),
            message: format!("Font weight is {value}; use {REGULAR} (Regular) or heavier."),
        });
    }
}

fn contrast(s: &Subject, found: &mut Vec<RawFinding>) {
    let (Some(color), Some(background)) = (&s.color, &s.background) else { return };
    let (Some(text), Some(back)) = (opaque_color(&color.value), opaque_color(&background.value)) else { return };
    let at_least = |v: &Option<Located<f64>>, n: f64| v.as_ref().is_some_and(|v| v.value >= n);
    let large = at_least(&s.font_size, LARGE_TEXT) || at_least(&s.font_weight, BOLD);
    let minimum = if large { 3.0 } else { 4.5 };
    let ratio = contrast_ratio(text, back);
    if ratio >= minimum {
        return;
    }
    let actual = format!("{:.2}:1", (ratio * 100.0).floor() / 100.0);
    let kind = if large { "large or bold" } else { "this" };
    found.push(RawFinding {
        rule: RuleId::Contrast,
        severity: Severity::Error,
        line: color.line,
        expected: format!("at least {minimum}:1"),
        message: format!("{} on {} has a contrast of {actual}; {kind} text needs {minimum}:1.", color.value, background.value),
        actual,
    });
}

fn touch_target(s: &Subject, limits: &Limits, found: &mut Vec<RawFinding>) {
    if !s.interactive {
        return;
    }
    let sides = [larger(&s.width, &s.min_width), larger(&s.height, &s.min_height)];
    let Some(small) = sides.into_iter().flatten().min_by(|a, b| a.value.total_cmp(&b.value)) else { return };
    if small.value >= limits.control_default {
        return;
    }
    let (severity, name, limit) = if small.value < limits.control_min {
        (Severity::Error, "minimum", limits.control_min)
    } else {
        (Severity::Warning, "default", limits.control_default)
    };
    found.push(RawFinding {
        rule: RuleId::TouchTarget,
        severity,
        line: small.line,
        actual: pt(small.value),
        expected: format!("at least {}", pt(limit)),
        message: format!("This control is {} on its shorter side; the {name} is {}.", pt(small.value), pt(limit)),
    });
}

/// A minimum alone does not fix the size: the content may be larger.
fn larger<'a>(size: &'a Option<Located<f64>>, minimum: &'a Option<Located<f64>>) -> Option<&'a Located<f64>> {
    let size = size.as_ref()?;
    Some(minimum.as_ref().filter(|m| m.value > size.value).unwrap_or(size))
}

fn icon_button(s: &Subject, found: &mut Vec<RawFinding>) {
    let Some(Located { value, line }) = &s.unlabeled_icon_button else { return };
    found.push(RawFinding {
        rule: RuleId::IconButtonLabel,
        severity: Severity::Error,
        line: *line,
        actual: "no label".into(),
        expected: "an accessibility label".into(),
        message: format!("{value} shows only an icon and has no label for screen readers."),
    });
}

fn hardcoded_color(s: &Subject, found: &mut Vec<RawFinding>) {
    found.extend(s.raw_colors.iter().map(|Located { value, line }| RawFinding {
        rule: RuleId::HardcodedColor,
        severity: Severity::Warning,
        line: *line,
        actual: value.clone(),
        expected: "a color token".into(),
        message: format!("{value} is written in place; use a color token so it adapts to dark mode and increased contrast."),
    }));
}

fn text_scaling(s: &Subject, found: &mut Vec<RawFinding>) {
    found.extend(s.scaling.iter().map(|Located { value, line }| RawFinding {
        rule: RuleId::TextScalingDisabled,
        severity: value.severity,
        line: *line,
        actual: value.actual.clone(),
        expected: "text that can grow to 200%".into(),
        message: format!("{} keeps text from growing with the reader's text size setting.", value.actual),
    }));
}
