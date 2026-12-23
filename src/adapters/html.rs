use super::css;
use crate::label::{combine, is_button, is_control, Content};
use crate::style::apply_viewport;
use crate::tailwind::apply_classes;
use crate::types::{Located, Subject};
use tree_sitter::Node;

pub fn subjects(text: &str) -> Result<Vec<Subject>, String> {
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&tree_sitter_html::LANGUAGE.into()).map_err(|e| e.to_string())?;
    let tree = parser.parse(text, None).ok_or("the HTML could not be read")?;
    let mut found = vec![];
    visit(tree.root_node(), text, &mut found)?;
    Ok(found)
}

fn children<'t>(node: Node<'t>) -> Vec<Node<'t>> {
    node.children(&mut node.walk()).collect()
}

fn line(node: Node) -> usize {
    node.start_position().row + 1
}

fn visit(node: Node, text: &str, found: &mut Vec<Subject>) -> Result<(), String> {
    match node.kind() {
        "style_element" => {
            for raw in children(node).into_iter().filter(|n| n.kind() == "raw_text") {
                // Blank lines in front keep the line numbers of the page.
                let padded = "\n".repeat(line(raw) - 1) + &text[raw.byte_range()];
                found.extend(css::subjects(&padded, false)?);
            }
        }
        "element" => found.extend(element(node, text)),
        _ => {}
    }
    children(node).into_iter().try_for_each(|c| visit(c, text, found))
}

struct Attribute<'a> {
    name: String,
    value: &'a str,
    line: usize,
}

struct Tag<'a> {
    name: String,
    attributes: Vec<Attribute<'a>>,
}

impl<'a> Tag<'a> {
    fn of(element: Node, text: &'a str) -> Option<Tag<'a>> {
        let tag = children(element).into_iter().find(|n| matches!(n.kind(), "start_tag" | "self_closing_tag"))?;
        let mut out = Tag { name: String::new(), attributes: vec![] };
        for n in children(tag) {
            match n.kind() {
                "tag_name" => out.name = text[n.byte_range()].to_ascii_lowercase(),
                "attribute" => {
                    let parts = children(n);
                    let name = parts.first().map_or("", |p| &text[p.byte_range()]).to_ascii_lowercase();
                    let value = parts.get(2).map_or("", |v| text[v.byte_range()].trim_matches(['"', '\'']));
                    out.attributes.push(Attribute { name, value, line: line(n) });
                }
                _ => {}
            }
        }
        Some(out)
    }

    fn attribute(&self, name: &str) -> Option<&Attribute<'a>> {
        self.attributes.iter().find(|a| a.name == name)
    }

    fn value(&self, name: &str) -> Option<&'a str> {
        self.attribute(name).map(|a| a.value)
    }

    fn is_labeled(&self) -> bool {
        ["aria-label", "aria-labelledby", "title", "alt"].iter().any(|n| self.value(n).is_some_and(|v| !v.trim().is_empty()))
    }
}

fn element(node: Node, text: &str) -> Option<Subject> {
    let tag = Tag::of(node, text)?;
    let role = tag.value("role");
    let mut s = Subject { interactive: is_control(&tag.name, role, tag.value("type")), ..Default::default() };
    if let Some(a) = tag.attribute("class") {
        apply_classes(&mut s, a.value, a.line);
    }
    if let Some(a) = tag.attribute("style") {
        css::apply_style_text(&mut s, a.value, a.line);
    }
    if tag.name == "meta" && tag.value("name") == Some("viewport") {
        apply_viewport(&mut s, tag.value("content").unwrap_or(""), line(node));
    }
    if is_button(&tag.name, role) && !tag.is_labeled() && inner(node, text) == Content::Icon {
        s.unlabeled_icon_button = Some(Located { value: format!("<{}>", tag.name), line: line(node) });
    }
    Some(s)
}

fn inner(node: Node, text: &str) -> Content {
    combine(children(node).into_iter().map(|c| content(c, text)))
}

fn content(node: Node, text: &str) -> Content {
    match node.kind() {
        "text" | "entity" => return Content::Labeled,
        "element" => {}
        _ => return Content::Empty,
    }
    let Some(tag) = Tag::of(node, text) else { return Content::Unknown };
    if tag.is_labeled() {
        return Content::Labeled;
    }
    match tag.name.as_str() {
        "svg" => {
            let titled = children(node).into_iter().filter_map(|c| Tag::of(c, text)).any(|t| t.name == "title");
            if titled { Content::Labeled } else { Content::Icon }
        }
        "img" => Content::Icon,
        "i" if inner(node, text) == Content::Empty => Content::Icon,
        name if name.contains('-') => Content::Unknown,
        _ => inner(node, text),
    }
}
