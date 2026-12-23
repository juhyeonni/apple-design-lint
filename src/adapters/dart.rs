use crate::scan::{Arg, Source};
use crate::style::{push_scaling, NEEDED_SCALE};
use crate::types::{Located, Severity, Subject};
use crate::values::{font_weight, plain_number, re};
use std::ops::Range;

struct Call<'a> {
    name: &'a str,
    member: &'a str,
    range: Range<usize>,
    args: Vec<Arg<'a>>,
}

impl<'a> Call<'a> {
    fn arg(&self, name: &str) -> Option<&Arg<'a>> {
        self.args.iter().find(|a| a.name == Some(name))
    }

    fn read<T>(&self, src: &Source, name: &str, value: impl Fn(&str) -> Option<T>) -> Option<Located<T>> {
        let arg = self.arg(name)?;
        Some(Located { value: value(arg.text)?, line: src.line(arg.range.start) })
    }
}

pub fn subjects(text: &str) -> Vec<Subject> {
    let src = Source::new(text, &["'''", "\"\"\"", "'", "\""]);
    let calls: Vec<Call> = src.names().filter_map(|(start, name)| call(&src, start, name)).collect();
    let labels: Vec<&Call> = calls.iter().filter(|c| matches!(c.name, "Semantics" | "Tooltip")).collect();
    let mut found: Vec<Subject> = calls
        .iter()
        .map(|c| {
            let mut s = subject(&src, c);
            let labeled = labels.iter().any(|l| l.range.start < c.range.start && c.range.start < l.range.end);
            if !labeled && matches!(c.name, "IconButton" | "FloatingActionButton") && is_icon_only(c) {
                s.unlabeled_icon_button = Some(Located { value: c.name.into(), line: src.line(c.range.start) });
            }
            s
        })
        .collect();
    // `copyWith` follows a dot, so it is not among the names.
    found.extend(src.mask.match_indices(".copyWith(").filter_map(|(i, _)| Some(subject(&src, &call(&src, i + 1, "copyWith")?))));
    found.push(scaling(&src));
    found
}

fn call<'a>(src: &Source<'a>, start: usize, name: &str) -> Option<Call<'a>> {
    if !name.starts_with(|c: char| c.is_ascii_uppercase()) && name != "copyWith" {
        return None;
    }
    let mut end = start + name.len();
    let mut member = "";
    if src.byte(end) == Some(b'.') {
        let from = end + 1;
        end = src.word_end(from);
        member = &src.text[from..end];
    }
    (src.byte(end) == Some(b'(')).then(|| Call {
        name: &src.text[start..start + name.len()],
        member,
        range: start..src.close(end),
        args: src.args(end),
    })
}

fn subject(src: &Source, c: &Call) -> Subject {
    let mut s = Subject::default();
    if c.name.ends_with("TextStyle") || c.name == "copyWith" {
        s.font_size = c.read(src, "fontSize", plain_number);
        s.font_weight = c.read(src, "fontWeight", weight);
        s.color = c.read(src, "color", color);
        s.background = c.read(src, "backgroundColor", color);
    }
    if c.member == "styleFrom" {
        s.interactive = true;
        s.color = c.read(src, "foregroundColor", color);
        s.background = c.read(src, "backgroundColor", color);
        s.width = c.read(src, "fixedSize", |t| size(t).map(|s| s.0));
        s.height = c.read(src, "fixedSize", |t| size(t).map(|s| s.1));
        s.min_width = c.read(src, "minimumSize", |t| size(t).map(|s| s.0));
        s.min_height = c.read(src, "minimumSize", |t| size(t).map(|s| s.1));
    }
    let tappable = |a: &Arg| re!(r"^(?:const\s+)?(\w*Button|InkWell|GestureDetector)(?:\.\w+)?\(").is_match(a.text);
    if matches!(c.name, "SizedBox" | "Container") && c.arg("child").is_some_and(tappable) {
        s.interactive = true;
        s.width = c.read(src, "width", plain_number);
        s.height = c.read(src, "height", plain_number);
    }
    let theme = ["Theme", "ThemeData", "Scheme"].iter().any(|t| c.name.ends_with(t));
    if !theme {
        for a in c.args.iter().filter(|a| a.name.is_some_and(|n| n == "color" || n.ends_with("Color"))) {
            let code = &src.mask[a.range.clone()];
            let raw = re!(r"\bColor\(\s*0x[0-9a-fA-F]+\s*\)|\bColor\.from(?:ARGB|RGBO)\([^()]*\)|\bColors\.\w+")
                .find_iter(code)
                .find(|m| m.as_str() != "Colors.transparent");
            if let Some(m) = raw {
                s.raw_colors.push(Located { value: m.as_str().into(), line: src.line(a.range.start + m.start()) });
            }
        }
    }
    s
}

fn scaling(src: &Source) -> Subject {
    let mut s = Subject::default();
    let limits = re!(r"\bTextScaler\.noScaling\b|\b(?:textScaleFactor\s*:|maxScaleFactor\s*:|TextScaler\.linear\()\s*([\d.]+)");
    for m in limits.captures_iter(&src.mask) {
        let factor = m.get(1).and_then(|n| plain_number(n.as_str())).unwrap_or(0.0);
        if factor < NEEDED_SCALE {
            let all = m.get(0).unwrap();
            push_scaling(&mut s, all.as_str().into(), Severity::Error, src.line(all.start()));
        }
    }
    s
}

fn is_icon_only(c: &Call) -> bool {
    let content = c.arg("icon").or_else(|| c.arg("child")).map_or("", |a| a.text);
    c.arg("tooltip").is_none() && re!(r"^(const\s+)?Icon\(").is_match(content) && !content.contains("semanticLabel")
}

fn weight(text: &str) -> Option<f64> {
    let name = text.strip_prefix("FontWeight.")?;
    font_weight(name.strip_prefix('w').unwrap_or(name))
}

fn size(text: &str) -> Option<(f64, f64)> {
    let text = without_const(text);
    if let Some(m) = re!(r"^Size\.square\(\s*([\d.]+)\s*\)$").captures(text) {
        return plain_number(&m[1]).map(|n| (n, n));
    }
    let m = re!(r"^Size\(\s*([\d.]+)\s*,\s*([\d.]+)\s*\)$").captures(text)?;
    Some((plain_number(&m[1])?, plain_number(&m[2])?))
}

fn color(text: &str) -> Option<String> {
    let text = without_const(text);
    if let Some(m) = re!(r"^Color\(\s*0x[fF]{2}([0-9a-fA-F]{6})\s*\)$").captures(text) {
        return Some(format!("#{}", &m[1]));
    }
    text.strip_prefix("Colors.").filter(|n| matches!(*n, "white" | "black")).map(String::from)
}

fn without_const(text: &str) -> &str {
    text.strip_prefix("const ").map_or(text, str::trim_start)
}
