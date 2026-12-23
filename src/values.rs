const ROOT_FONT_SIZE: f64 = 16.0;

const NAMED_COLORS: &[(&str, &str)] = &[
    ("white", "#fff"), ("black", "#000"), ("red", "#f00"), ("green", "#008000"), ("blue", "#00f"), ("yellow", "#ff0"),
    ("orange", "#ffa500"), ("purple", "#800080"), ("pink", "#ffc0cb"), ("gray", "#808080"), ("grey", "#808080"),
    ("silver", "#c0c0c0"), ("navy", "#000080"), ("teal", "#008080"), ("cyan", "#0ff"), ("magenta", "#f0f"),
    ("lime", "#0f0"), ("maroon", "#800000"), ("olive", "#808000"), ("brown", "#a52a2a"), ("gold", "#ffd700"),
    ("indigo", "#4b0082"), ("violet", "#ee82ee"), ("tomato", "#ff6347"), ("crimson", "#dc143c"),
];

/// Compiles a pattern once, on first use, so a run pays only for the patterns it needs.
macro_rules! re {
    ($pattern:expr) => {{
        static RE: std::sync::LazyLock<regex_lite::Regex> =
            std::sync::LazyLock::new(|| regex_lite::Regex::new($pattern).unwrap());
        &*RE
    }};
}
pub(crate) use re;

/// A length in px, or `None` when the source does not fix one.
pub fn css_length(value: &str) -> Option<f64> {
    let v = value.trim().to_ascii_lowercase();
    let (number, unit) = match v.strip_suffix("rem") {
        Some(n) => (n, ROOT_FONT_SIZE),
        None => (v.strip_suffix("px")?, 1.0),
    };
    plain_number(number).map(|n| n * unit)
}

/// An unsigned decimal number and nothing else.
pub fn plain_number(text: &str) -> Option<f64> {
    let ok = text.bytes().all(|b| b.is_ascii_digit() || b == b'.');
    if ok { text.parse().ok() } else { None }
}

pub fn font_weight(value: &str) -> Option<f64> {
    let v = value.trim().to_ascii_lowercase();
    Some(match v.as_str() {
        "ultralight" | "thin" => 100.0,
        "extralight" => 200.0,
        "light" => 300.0,
        "normal" | "regular" => 400.0,
        "medium" => 500.0,
        "semibold" => 600.0,
        "bold" => 700.0,
        "extrabold" | "heavy" => 800.0,
        "black" => 900.0,
        _ if v.len() == 3 => return plain_number(&v),
        _ => return None,
    })
}

type Rgb = [f64; 3];

/// An opaque sRGB color, or `None` when it is not one or cannot be known.
pub fn opaque_color(value: &str) -> Option<Rgb> {
    let v = value.trim().to_ascii_lowercase();
    let text = NAMED_COLORS.iter().find(|(n, _)| *n == v).map_or(v.as_str(), |(_, hex)| hex);
    if let Some(hex) = text.strip_prefix('#') {
        return hex_color(hex);
    }
    let (name, args) = text.strip_suffix(')')?.split_once('(')?;
    let parts: Vec<&str> = args.split([' ', ',', '/', '\t', '\n']).filter(|p| !p.is_empty()).collect();
    if parts.len() < 3 || parts.get(3).is_some_and(|a| *a != "1" && *a != "100%") {
        return None;
    }
    let number = |p: &str| p.trim_end_matches('%').trim_end_matches("deg").parse::<f64>().ok();
    let nums = [number(parts[0])?, number(parts[1])?, number(parts[2])?];
    match name {
        "rgb" | "rgba" => Some([0, 1, 2].map(|i| if parts[i].ends_with('%') { nums[i] * 2.55 } else { nums[i] })),
        "hsl" | "hsla" => Some(hsl_to_rgb(nums)),
        _ => None,
    }
}

fn hex_color(hex: &str) -> Option<Rgb> {
    if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let full = match hex.len() {
        3 | 4 => hex.chars().flat_map(|c| [c, c]).collect(),
        6 | 8 => hex.to_string(),
        _ => return None,
    };
    if full.len() == 8 && !full.ends_with("ff") {
        return None;
    }
    Some([0, 2, 4].map(|i| u8::from_str_radix(&full[i..i + 2], 16).map_or(0.0, f64::from)))
}

fn hsl_to_rgb([h, s, l]: Rgb) -> Rgb {
    let light = l / 100.0;
    let a = s / 100.0 * light.min(1.0 - light);
    [0.0, 8.0, 4.0].map(|n| {
        let k = (n + h / 30.0) % 12.0;
        255.0 * (light - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0))
    })
}

pub fn contrast_ratio(a: Rgb, b: Rgb) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn luminance(rgb: Rgb) -> f64 {
    let [r, g, b] = rgb.map(|c| {
        let v = c / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// The first color written as a value. Colors inside `var()` or `url()` do not count.
pub fn raw_color(value: &str) -> Option<String> {
    let text = without_calls(value, &["var(", "url("]);
    let literal = re!(r"(?i)#[0-9a-f]{3,8}\b|\b(?:rgb|hsl|hwb|lab|lch|oklab|oklch)a?\([^()]*\d[^()]*\)").find(&text);
    let named = re!(r"[\w-]+").find_iter(&text).find(|m| {
        NAMED_COLORS.iter().any(|(n, _)| m.as_str().eq_ignore_ascii_case(n))
    });
    [literal, named].into_iter().flatten().min_by_key(|m| m.start()).map(|m| m.as_str().to_string())
}

fn without_calls(value: &str, names: &[&str]) -> String {
    let mut out = String::new();
    let mut rest = value;
    while let Some((at, name)) = names.iter().filter_map(|n| rest.find(n).map(|i| (i, n))).min() {
        out.push_str(&rest[..at]);
        out.push(' ');
        let mut depth = 0;
        let end = rest[at + name.len() - 1..].char_indices().find_map(|(i, c)| {
            depth += match c { '(' => 1, ')' => -1, _ => 0 };
            (depth == 0).then_some(at + name.len() + i)
        });
        rest = end.map_or("", |e| &rest[e..]);
    }
    out + rest
}
