//! Pattern-level reading of C-like source for languages without a parser here (Swift and Dart).

use crate::lines::Lines;
use std::ops::Range;

pub struct Arg<'a> {
    pub name: Option<&'a str>,
    pub range: Range<usize>,
    pub text: &'a str,
}

pub struct Source<'a> {
    pub text: &'a str,
    /// The text with comments and string contents blanked out, at the same offsets.
    pub mask: String,
    lines: Lines,
}

impl<'a> Source<'a> {
    /// `quotes` are the string delimiters, longer ones first.
    pub fn new(text: &'a str, quotes: &[&str]) -> Source<'a> {
        Source { text, mask: mask(text, quotes), lines: Lines::new(text) }
    }

    pub fn line(&self, offset: usize) -> usize {
        self.lines.at(offset)
    }

    pub fn byte(&self, offset: usize) -> Option<u8> {
        self.mask.as_bytes().get(offset).copied()
    }

    /// The offset of the bracket that closes the one at `open`, or the end of the text.
    pub fn close(&self, open: usize) -> usize {
        let mut depth = 0;
        for (i, b) in self.mask.bytes().enumerate().skip(open) {
            match b {
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => {
                    depth -= 1;
                    if depth <= 0 {
                        return i;
                    }
                }
                _ => {}
            }
        }
        self.mask.len()
    }

    /// The arguments between the bracket at `open` and its partner.
    pub fn args(&self, open: usize) -> Vec<Arg<'a>> {
        let end = self.close(open);
        let mut args = vec![];
        let (mut start, mut i) = (open + 1, open + 1);
        while i < end {
            match self.byte(i) {
                Some(b'(' | b'[' | b'{') => i = self.close(i),
                Some(b',') => {
                    args.extend(self.arg(start, i));
                    start = i + 1;
                }
                _ => {}
            }
            i += 1;
        }
        args.extend(self.arg(start, end));
        args
    }

    fn arg(&self, start: usize, end: usize) -> Option<Arg<'a>> {
        let mut start = self.skip_space(start);
        let mut name = None;
        let word_end = self.word_end(start);
        let colon = self.skip_space(word_end);
        if word_end > start && colon < end && self.byte(colon) == Some(b':') {
            name = Some(&self.text[start..word_end]);
            start = self.skip_space(colon + 1);
        }
        (start < end).then(|| Arg { name, range: start..end, text: self.text[start..end].trim() })
    }

    pub fn skip_space(&self, mut i: usize) -> usize {
        while self.byte(i).is_some_and(|b| b.is_ascii_whitespace()) {
            i += 1;
        }
        i
    }

    pub fn word_end(&self, mut i: usize) -> usize {
        while self.byte(i).is_some_and(is_word) {
            i += 1;
        }
        i
    }

    /// Names in the code that are not members of something, with their offsets.
    pub fn names(&self) -> impl Iterator<Item = (usize, &str)> {
        names(&self.mask)
    }
}

pub fn names(mask: &str) -> impl Iterator<Item = (usize, &str)> {
    let bytes = mask.as_bytes();
    let mut i = 0;
    std::iter::from_fn(move || {
        while i < bytes.len() {
            let start = i;
            while i < bytes.len() && is_word(bytes[i]) {
                i += 1;
            }
            if i == start {
                i += 1;
            } else if !bytes[start].is_ascii_digit() && (start == 0 || bytes[start - 1] != b'.') {
                return Some((start, &mask[start..i]));
            }
        }
        None
    })
}

fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn mask(text: &str, quotes: &[&str]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while let Some(c) = text[i..].chars().next() {
        let rest = &text[i..];
        let find = |needle: &str| rest.find(needle);
        let end = if rest.starts_with("//") {
            find("\n").unwrap_or(rest.len())
        } else if rest.starts_with("/*") {
            find("*/").map_or(rest.len(), |e| e + 2)
        } else if let Some(quote) = quotes.iter().find(|q| rest.starts_with(**q)) {
            let end = string_end(rest, quote);
            out.push_str(quote);
            blank(&mut out, &rest[quote.len()..end]);
            let closed = (end + quote.len()).min(rest.len());
            out.push_str(&rest[end..closed]);
            i += closed;
            continue;
        } else {
            out.push(c);
            i += c.len_utf8();
            continue;
        };
        blank(&mut out, &rest[..end]);
        i += end;
    }
    out
}

fn blank(out: &mut String, text: &str) {
    out.extend(text.bytes().map(|b| if b == b'\n' { '\n' } else { ' ' }));
}

/// The offset of the closing quote, or the end of the text.
fn string_end(text: &str, quote: &str) -> usize {
    let mut escaped = false;
    for (i, c) in text.char_indices().skip(quote.len()) {
        if escaped {
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if text[i..].starts_with(quote) {
            return i;
        }
    }
    text.len()
}
