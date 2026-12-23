/// Whether the content of a control tells people what it does. Ordered by what wins when parts are combined.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Content {
    Empty,
    Icon,
    /// The source cannot say.
    Unknown,
    Labeled,
}

pub fn combine(parts: impl IntoIterator<Item = Content>) -> Content {
    parts.into_iter().max().unwrap_or(Content::Empty)
}

pub fn is_control(tag: &str, role: Option<&str>, kind: Option<&str>) -> bool {
    match tag {
        "input" => !matches!(kind, Some("checkbox" | "radio" | "hidden" | "range")),
        "button" | "select" | "textarea" => true,
        _ => role == Some("button"),
    }
}

pub fn is_button(tag: &str, role: Option<&str>) -> bool {
    tag == "button" || tag == "a" || role == Some("button")
}
