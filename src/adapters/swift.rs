use crate::scan::{names, Arg, Source};
use crate::style::push_scaling;
use crate::types::{Located, Severity, Subject};
use crate::values::{font_weight, plain_number, re};
use std::ops::Range;

struct Closure<'a> {
    label: Option<&'a str>,
    body: Range<usize>,
}

struct Call<'a> {
    name: &'a str,
    args: Vec<Arg<'a>>,
    closures: Vec<Closure<'a>>,
}

const COLOR_MODIFIERS: &[&str] = &[
    "foregroundColor", "foregroundStyle", "background", "tint", "accentColor", "fill", "stroke", "border", "listRowBackground",
];
/// Views that tell people nothing by themselves.
const NEUTRAL_VIEWS: &[&str] = &[
    "Image", "HStack", "VStack", "ZStack", "Circle", "Capsule", "Rectangle", "RoundedRectangle", "Color", "Font", "Spacer",
];

pub fn subjects(text: &str) -> Vec<Subject> {
    let src = Source::new(text, &["\"\"\"", "\""]);
    src.names()
        .filter_map(|(start, name)| {
            let calls = chain(&src, start);
            (calls.len() > 1 || name == "Button").then(|| subject(&src, &calls, start))
        })
        .collect()
}

/// Reads `Base(args) { closure }.modifier(args)...` from the name at `start`.
fn chain<'a>(src: &Source<'a>, start: usize) -> Vec<Call<'a>> {
    let mut calls = vec![];
    let mut i = start;
    loop {
        let end = src.word_end(i);
        if end == i {
            return calls;
        }
        let mut call = Call { name: &src.text[i..end], args: vec![], closures: vec![] };
        i = end;
        if src.byte(i) == Some(b'(') {
            call.args = src.args(i);
            i = src.close(i) + 1;
        }
        while let Some((label, open)) = closure_start(src, i) {
            let close = src.close(open);
            call.closures.push(Closure { label, body: open + 1..close });
            i = close + 1;
        }
        calls.push(call);
        let mut next = src.skip_space(i);
        if src.byte(next) == Some(b'?') {
            next += 1;
        }
        if src.byte(next) != Some(b'.') {
            return calls;
        }
        i = next + 1;
    }
}

/// A trailing closure at `i`, as in ` { }` or ` label: { }`: its label and the offset of its brace.
fn closure_start<'a>(src: &Source<'a>, i: usize) -> Option<(Option<&'a str>, usize)> {
    let blanks = |mut i: usize| {
        while matches!(src.byte(i), Some(b' ' | b'\t')) {
            i += 1;
        }
        i
    };
    let start = blanks(i);
    if src.byte(start) == Some(b'{') {
        return Some((None, start));
    }
    let end = src.word_end(start);
    let colon = blanks(end);
    let open = blanks(colon + 1);
    (end > start && src.byte(colon) == Some(b':') && src.byte(open) == Some(b'{')).then(|| (Some(&src.text[start..end]), open))
}

fn subject(src: &Source, calls: &[Call], start: usize) -> Subject {
    let mut s = Subject::default();
    let (base, modifiers) = (&calls[0], &calls[1..]);
    for m in modifiers {
        let Some(arg) = m.args.first() else { continue };
        let line = src.line(arg.range.start);
        let color = || Some(Located { value: color(arg.text).unwrap_or_default(), line });
        // The modifier closest to the view wins.
        match m.name {
            "font" if base.name != "Image" => read_font(&mut s, src, arg),
            "fontWeight" => s.font_weight = s.font_weight.take().or_else(|| weight(arg.text, line)),
            "foregroundColor" | "foregroundStyle" => s.color = s.color.take().or_else(color),
            "background" => s.background = s.background.take().or_else(color),
            "dynamicTypeSize" if blocks_large_text(arg.text) => {
                push_scaling(&mut s, format!("dynamicTypeSize({})", arg.text), Severity::Error, line);
            }
            _ => {}
        }
        if COLOR_MODIFIERS.contains(&m.name) {
            let raw = re!(r#"\b(?:UI|NS)?Color\(\s*(?:\.\w+\s*,\s*)?(?:(?:red|hue|white)\s*:\s*[\d.]|hex\s*:?\s*["\d])"#).find(arg.text);
            if let Some(raw) = raw {
                let offset = arg.range.start + raw.start();
                let open = offset + raw.as_str().find('(').unwrap_or(0);
                let value = src.text[offset..(src.close(open) + 1).min(src.text.len())].to_string();
                s.raw_colors.push(Located { value, line: src.line(offset) });
            }
        }
    }
    if base.name == "Button" {
        read_button(&mut s, src, base, modifiers, start);
    }
    s
}

fn read_font(s: &mut Subject, src: &Source, arg: &Arg) {
    if let Some(m) = re!(r"\b(size|fixedSize)\s*:\s*(\d+(?:\.\d+)?)\s*[,)]").captures(arg.text) {
        let line = src.line(arg.range.start + m.get(0).unwrap().start());
        if s.font_size.is_none() {
            s.font_size = plain_number(&m[2]).map(|value| Located { value, line });
        }
        if &m[1] == "fixedSize" || re!(r"\bsystem\s*\(").is_match(arg.text) {
            push_scaling(s, format!("A fixed size of {}", &m[2]), Severity::Warning, line);
        }
    }
    if let Some(m) = re!(r"\bweight\s*[:(]\s*(?:Font\.Weight)?(\.\w+)").captures(arg.text) {
        let line = src.line(arg.range.start + m.get(0).unwrap().start());
        s.font_weight = s.font_weight.take().or_else(|| weight(&m[1], line));
    }
}

fn weight(text: &str, line: usize) -> Option<Located<f64>> {
    let (_, name) = text.rsplit_once('.')?;
    font_weight(name).map(|value| Located { value, line })
}

fn blocks_large_text(text: &str) -> bool {
    let upper = text.split_once("...").map_or(text, |(_, upper)| upper).trim();
    let name = upper.rsplit_once('.').map_or("", |(_, name)| name);
    !name.is_empty() && !name.starts_with("accessibility")
}

fn color(text: &str) -> Option<String> {
    if let Some(name) = text.strip_prefix("Color").unwrap_or(text).strip_prefix('.').filter(|n| matches!(*n, "white" | "black")) {
        return Some(name.to_string());
    }
    if let Some(m) = re!(r##"^Color\(\s*hex\s*:\s*(?:"#?|0x)([0-9a-fA-F]{6})"?\s*\)$"##).captures(text) {
        return Some(format!("#{}", &m[1]));
    }
    let m = re!(r"^Color\(\s*(?:\.sRGB\s*,\s*)?red\s*:\s*([\d.]+)\s*,\s*green\s*:\s*([\d.]+)\s*,\s*blue\s*:\s*([\d.]+)\s*\)$").captures(text)?;
    let channel = |i: usize| plain_number(&m[i]).map(|n| (n * 255.0).round());
    Some(format!("rgb({} {} {})", channel(1)?, channel(2)?, channel(3)?))
}

fn read_button(s: &mut Subject, src: &Source, button: &Call, modifiers: &[Call], start: usize) {
    let named = |name: &str| button.args.iter().find(|a| a.name == Some(name)).map(|a| a.range.clone());
    let label = button
        .closures
        .iter()
        .find(|c| c.label == Some("label"))
        .map(|c| c.body.clone())
        .or_else(|| named("label"))
        .or_else(|| named("action").and_then(|_| button.closures.first().map(|c| c.body.clone())));
    let label_code = label.clone().map_or("", |r| &src.mask[r]);

    if !modifiers.iter().any(|m| m.name == "accessibilityLabel") && is_icon_only(label_code) {
        s.unlabeled_icon_button = Some(Located { value: "Button".into(), line: src.line(start) });
    }

    let style = modifiers.iter().find(|m| m.name == "buttonStyle").and_then(|m| m.args.first()).map_or("plain", |a| a.text);
    let pads = !(style.contains("plain") || style.contains("borderless"));
    if pads || label_code.contains(".padding") {
        return;
    }
    s.interactive = true;
    let base = label.map_or(0, |r| r.start);
    let mut frames: Vec<Arg> = label_code.match_indices(".frame(").flat_map(|(i, m)| src.args(base + i + m.len() - 1)).collect();
    if frames.is_empty() {
        frames = modifiers
            .iter()
            .filter(|m| m.name == "frame")
            .flat_map(|m| &m.args)
            .map(|a| Arg { name: a.name, range: a.range.clone(), text: a.text })
            .collect();
    }
    s.width = largest_side(src, &frames, "width", "minWidth");
    s.height = largest_side(src, &frames, "height", "minHeight");
}

fn largest_side(src: &Source, frames: &[Arg], side: &str, minimum: &str) -> Option<Located<f64>> {
    let sizes: Vec<&Arg> = frames.iter().filter(|a| a.name == Some(side) || a.name == Some(minimum)).collect();
    if !sizes.iter().any(|a| a.name == Some(side)) {
        return None;
    }
    let known: Option<Vec<_>> =
        sizes.iter().map(|a| Some(Located { value: plain_number(a.text)?, line: src.line(a.range.start) })).collect();
    known?.into_iter().max_by(|a, b| a.value.total_cmp(&b.value))
}

fn is_icon_only(code: &str) -> bool {
    re!(r"\bImage\s*\(").is_match(code)
        && !re!(r"\b(Text|Label)\s*\(|\baccessibilityLabel\s*\(").is_match(code)
        && names(code).filter(|(_, n)| n.starts_with(|c: char| c.is_ascii_uppercase())).all(|(_, n)| NEUTRAL_VIEWS.contains(&n))
}
