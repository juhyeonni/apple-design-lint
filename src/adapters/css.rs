use crate::lines::Lines;
use crate::style::apply_declaration;
use crate::types::Subject;
use crate::values::re;

pub fn subjects(text: &str, scss: bool) -> Result<Vec<Subject>, String> {
    let lines = Lines::new(text);
    let mut parser = Parser { text, pos: 0, scss, rules: vec![] };
    parser.block(None, 0)?;
    Ok(parser
        .rules
        .iter()
        .map(|rule| {
            let mut s = Subject { interactive: rule.selector.split(',').any(is_control), ..Default::default() };
            for d in &rule.declarations {
                apply_declaration(&mut s, &d.prop, &d.value, lines.at(d.offset));
            }
            s
        })
        .collect())
}

/// Reads the content of a style attribute.
pub fn apply_style_text(s: &mut Subject, text: &str, line: usize) {
    let mut parser = Parser { text, pos: 0, scss: false, rules: vec![] };
    if parser.block(Some(""), 0).is_ok() {
        for d in parser.rules.iter().flat_map(|r| &r.declarations) {
            apply_declaration(s, &d.prop, &d.value, line);
        }
    }
}

struct Declaration {
    prop: String,
    value: String,
    offset: usize,
}

struct Rule {
    selector: String,
    declarations: Vec<Declaration>,
}

struct Parser<'a> {
    text: &'a str,
    pos: usize,
    scss: bool,
    rules: Vec<Rule>,
}

impl Parser<'_> {
    /// Reads up to the closing brace, or to the end at depth 0. `selector` is what declarations here apply to.
    fn block(&mut self, selector: Option<&str>, depth: usize) -> Result<(), String> {
        let mut declarations = vec![];
        loop {
            let (start, chunk, end) = self.chunk()?;
            let chunk = chunk.trim();
            if end == Some('{') {
                if let Some(at_rule) = chunk.strip_prefix('@') {
                    let applies = ["media", "supports", "container", "layer", "include"].iter().any(|n| at_rule.starts_with(n));
                    self.block(selector.filter(|_| applies), depth + 1)?;
                } else {
                    self.block(Some(chunk), depth + 1)?;
                }
                continue;
            }
            if let Some((prop, value)) = chunk.split_once(':').filter(|_| !chunk.starts_with('@')) {
                declarations.push(Declaration {
                    prop: prop.trim().to_ascii_lowercase(),
                    value: value.trim().trim_end_matches("!important").trim().to_string(),
                    offset: start,
                });
            } else if !chunk.is_empty() && !chunk.starts_with('@') && !self.scss {
                return Err(format!("unexpected \"{}\"", chunk.chars().take(30).collect::<String>()));
            }
            match end {
                Some('}') if depth == 0 => return Err("unexpected }".into()),
                None if depth > 0 => return Err("a block is not closed".into()),
                Some('}') | None => break,
                _ => {}
            }
        }
        if let Some(selector) = selector.filter(|_| !declarations.is_empty()) {
            self.rules.push(Rule { selector: selector.to_string(), declarations });
        }
        Ok(())
    }

    /// The text up to the next `;`, `{` or `}` outside strings and brackets, without comments.
    fn chunk(&mut self) -> Result<(usize, String, Option<char>), String> {
        let mut out = String::new();
        let mut start = None;
        let mut depth = 0usize;
        while let Some(c) = self.text[self.pos..].chars().next() {
            let rest = &self.text[self.pos..];
            if rest.starts_with("/*") {
                self.pos += rest.find("*/").ok_or("a comment is not closed")? + 2;
                continue;
            }
            if self.scss && depth == 0 && rest.starts_with("//") {
                self.pos += rest.find('\n').unwrap_or(rest.len());
                continue;
            }
            if !c.is_whitespace() {
                start.get_or_insert(self.pos);
            }
            let taken = match c {
                '"' | '\'' => string_length(rest).ok_or("a string is not closed")?,
                '\\' => 1 + rest[1..].chars().next().map_or(0, char::len_utf8),
                '#' if rest.starts_with("#{") => {
                    depth += 1;
                    2
                }
                '(' | '[' => {
                    depth += 1;
                    1
                }
                ')' | ']' => {
                    depth = depth.saturating_sub(1);
                    1
                }
                '}' if depth > 0 => {
                    depth -= 1;
                    1
                }
                ';' | '{' | '}' if depth == 0 => {
                    self.pos += 1;
                    return Ok((start.unwrap_or(self.pos), out, Some(c)));
                }
                _ => c.len_utf8(),
            };
            out.push_str(&rest[..taken]);
            self.pos += taken;
        }
        if depth > 0 {
            return Err("a bracket is not closed".into());
        }
        Ok((start.unwrap_or(self.pos), out, None))
    }
}

fn string_length(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut i = 1;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b if b == bytes[0] => return Some(i + 1),
            _ => i += 1,
        }
    }
    None
}

fn is_control(selector: &str) -> bool {
    let target = selector.trim().rsplit([' ', '\t', '\n', '>', '+', '~']).next().unwrap_or("");
    if target.contains("::") {
        return false;
    }
    let element = target.split(['.', '#', ':', '[']).next().unwrap_or("");
    let kind = re!(r#"type=["']?(checkbox|radio|hidden|range)"#).is_match(target);
    if matches!(element, "button" | "select" | "textarea") || (element == "input" && !kind) {
        return true;
    }
    if re!(r#"\[role=["']?button"#).is_match(target) {
        return true;
    }
    let class = target.split('.').skip(1).map(|c| c.split(['#', ':', '[']).next().unwrap_or("")).find(|c| c.contains("btn") || c.contains("button"));
    class.is_some_and(|c| !re!(r"(btn|button)[\w-]*[-_](icon|label|text|group|row|bar|container|wrapper|spinner|badge|image)$").is_match(c))
}
