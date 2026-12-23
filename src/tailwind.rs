use crate::style::apply_declaration;
use crate::types::{Located, Subject};
use crate::values::plain_number;

const SPACING: f64 = 4.0;

/// Longer names first, so `min-h-` is not taken for something else.
const KINDS: &[(&str, &[&str])] = &[
    ("min-h-", &["min-height"]),
    ("min-w-", &["min-width"]),
    ("size-", &["width", "height"]),
    ("h-", &["height"]),
    ("w-", &["width"]),
    ("text-", &["color"]),
    ("bg-", &["background-color"]),
    ("border-", &["border-color"]),
    ("fill-", &["fill"]),
    ("stroke-", &["stroke"]),
];

fn text_size(key: &str) -> Option<f64> {
    Some(match key {
        "xs" => 12.0,
        "sm" => 14.0,
        "base" => 16.0,
        "lg" => 18.0,
        "xl" => 20.0,
        "2xl" => 24.0,
        "3xl" => 30.0,
        "4xl" => 36.0,
        "5xl" => 48.0,
        "6xl" => 60.0,
        "7xl" => 72.0,
        "8xl" => 96.0,
        "9xl" => 128.0,
        _ => return None,
    })
}

/// Reads Tailwind's default classes. Classes with a variant such as `md:` are not read.
pub fn apply_classes(s: &mut Subject, classes: &str, line: usize) {
    for name in classes.split_whitespace() {
        if let Some(weight) = name.strip_prefix("font-") {
            if crate::values::font_weight(weight).is_some() {
                apply_declaration(s, "font-weight", weight, line);
            }
            continue;
        }
        let Some((key, kind, props)) = KINDS.iter().find_map(|(k, p)| name.strip_prefix(k).map(|key| (key, *k, *p))) else {
            continue;
        };
        if let Some(value) = key.strip_prefix('[').and_then(|v| v.strip_suffix(']')) {
            let is_size = kind == "text-" && value.starts_with(|c: char| c.is_ascii_digit() || c == '.');
            for prop in if is_size { &["font-size"] } else { props } {
                apply_declaration(s, prop, &value.replace('_', " "), line);
            }
        } else if let Some(size) = text_size(key).filter(|_| kind == "text-") {
            apply_declaration(s, "font-size", &format!("{size}px"), line);
        } else if key == "white" || key == "black" {
            let color = Some(Located { value: key.to_string(), line });
            match kind {
                "text-" => s.color = color,
                "bg-" => s.background = color,
                _ => {}
            }
        } else if let Some(n) = plain_number(key).filter(|_| props[0].ends_with("width") || props[0].ends_with("height")) {
            for prop in props {
                apply_declaration(s, prop, &format!("{}px", n * SPACING), line);
            }
        } else if kind == "bg-" {
            s.background = None;
        }
    }
}
