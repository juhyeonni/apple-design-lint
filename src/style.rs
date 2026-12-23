use crate::types::{Located, Scaling, Severity, Subject};
use crate::values::{css_length, font_weight, plain_number, raw_color, re};

fn holds_color(prop: &str) -> bool {
    matches!(
        prop,
        "color" | "fill" | "stroke" | "tint-color" | "background" | "background-color" | "outline" | "outline-color"
            | "caret-color" | "accent-color" | "text-decoration-color"
    ) || prop.starts_with("border")
}

/// Reads one CSS-like declaration into the subject. A later declaration replaces an earlier one.
pub fn apply_declaration(s: &mut Subject, prop: &str, value: &str, line: usize) {
    let value = value.trim();
    let at = |v: Option<f64>| v.map(|value| Located { value, line });
    let text = || Some(Located { value: value.to_string(), line });
    match prop {
        "font-size" => s.font_size = at(css_length(value)),
        "font-weight" => s.font_weight = at(font_weight(value)),
        "font" => {
            let parts: Vec<&str> = value.split_whitespace().collect();
            let length = |p: &str| css_length(p.split('/').next().unwrap_or(p));
            let size = parts.iter().position(|p| length(p).is_some());
            s.font_size = at(size.and_then(|i| length(parts[i])));
            s.font_weight = at(size.and_then(|i| parts[..i].iter().find_map(|p| font_weight(p))));
        }
        "color" => s.color = text(),
        "background" | "background-color" => s.background = text(),
        "width" => s.width = at(css_length(value)),
        "height" => s.height = at(css_length(value)),
        "min-width" => s.min_width = at(css_length(value)),
        "min-height" => s.min_height = at(css_length(value)),
        "text-size-adjust" | "-webkit-text-size-adjust" | "-moz-text-size-adjust" if value == "none" => {
            push_scaling(s, format!("{prop}: none"), Severity::Error, line);
        }
        _ => {}
    }
    if holds_color(prop) {
        if let Some(value) = raw_color(value) {
            s.raw_colors.push(Located { value, line });
        }
    }
}

pub fn push_scaling(s: &mut Subject, actual: String, severity: Severity, line: usize) {
    s.scaling.push(Located { value: Scaling { actual, severity }, line });
}

/// Text has to be able to reach this many times its size.
pub const NEEDED_SCALE: f64 = 2.0;

pub fn apply_viewport(s: &mut Subject, content: &str, line: usize) {
    let fixed = re!(r"(?i)user-scalable\s*=\s*(?:no|0)\b").find(content).map(|m| m.as_str());
    let capped = re!(r"(?i)maximum-scale\s*=\s*([\d.]+)")
        .captures(content)
        .filter(|c| plain_number(&c[1]).is_some_and(|n| n < NEEDED_SCALE))
        .map(|c| c.get(0).unwrap().as_str());
    if let Some(actual) = fixed.or(capped) {
        push_scaling(s, actual.to_string(), Severity::Error, line);
    }
}
