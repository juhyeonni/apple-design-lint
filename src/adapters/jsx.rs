use crate::label::{combine, is_button, is_control, Content};
use crate::lines::Lines;
use crate::style::{apply_declaration, apply_viewport, push_scaling, NEEDED_SCALE};
use crate::tailwind::apply_classes;
use crate::types::{Located, Severity, Subject};
use oxc_allocator::Allocator;
use oxc_ast::ast::{
    CallExpression, Expression, ImportDeclaration, JSXAttribute, JSXAttributeItem, JSXAttributeValue, JSXChild, JSXElement,
    JSXOpeningElement, ObjectExpression, ObjectPropertyKind, StringLiteral, TemplateElement, VariableDeclarator,
};
use oxc_ast::AstKind;
use oxc_ast_visit::Visit;
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType};
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

const LABEL_ATTRIBUTES: &[&str] = &["aria-label", "aria-labelledby", "title", "alt", "accessibilityLabel"];
const ICON_COMPONENTS: &[&str] = &[
    "svg", "img", "i", "Image", "Ionicons", "MaterialIcons", "MaterialCommunityIcons", "Feather", "AntDesign", "Entypo", "SymbolView",
];

pub fn subjects(text: &str, jsx: bool) -> Result<Vec<Subject>, String> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, text, if jsx { SourceType::tsx() } else { SourceType::ts() }).parse();
    if parsed.fatal_error {
        return Err(parsed.diagnostics.first().map_or("syntax error".into(), ToString::to_string));
    }
    let mut nodes = Nodes::default();
    nodes.visit_program(&parsed.program);
    let scope = Scope::new(text, &nodes);
    let mut found: Vec<Subject> = scope.sheets.values().flat_map(HashMap::values).map(|object| scope.object_subject(object)).collect();
    for el in nodes.elements {
        scope.element(el, &mut found);
    }
    Ok(found)
}

#[derive(Default)]
struct Nodes<'a> {
    elements: Vec<&'a JSXElement<'a>>,
    imports: Vec<&'a ImportDeclaration<'a>>,
    variables: Vec<&'a VariableDeclarator<'a>>,
}

impl<'a> Visit<'a> for Nodes<'a> {
    fn enter_node(&mut self, kind: AstKind<'a>) {
        match kind {
            AstKind::JSXElement(n) => self.elements.push(n),
            AstKind::ImportDeclaration(n) => self.imports.push(n),
            AstKind::VariableDeclarator(n) => self.variables.push(n),
            _ => {}
        }
    }
}

/// What the file defines that its elements refer to.
struct Scope<'a> {
    text: &'a str,
    lines: Lines,
    objects: HashMap<&'a str, &'a ObjectExpression<'a>>,
    sheets: HashMap<&'a str, HashMap<Cow<'a, str>, &'a ObjectExpression<'a>>>,
    icons: HashSet<&'a str>,
}

impl<'a> Scope<'a> {
    fn new(text: &'a str, nodes: &Nodes<'a>) -> Scope<'a> {
        let mut scope = Scope { text, lines: Lines::new(text), objects: HashMap::new(), sheets: HashMap::new(), icons: HashSet::new() };
        for import in &nodes.imports {
            let module = import.source.value.as_str().to_ascii_lowercase();
            if module.contains("icon") || module.contains("lucide") {
                scope.icons.extend(import.specifiers.iter().flatten().map(|s| s.local().name.as_str()));
            }
        }
        for v in &nodes.variables {
            let (Some(name), Some(init)) = (v.id.get_binding_identifier().map(|i| i.name.as_str()), &v.init) else { continue };
            match init.get_inner_expression() {
                Expression::ObjectExpression(object) => {
                    scope.objects.insert(name, object);
                }
                Expression::CallExpression(call) if is_style_sheet(call) => {
                    let sheet = call.arguments.first().and_then(|a| a.as_expression());
                    if let Some(Expression::ObjectExpression(sheet)) = sheet {
                        let styles = entries(sheet).filter_map(|(key, value)| match value.get_inner_expression() {
                            Expression::ObjectExpression(object) => Some((key, &**object)),
                            _ => None,
                        });
                        scope.sheets.insert(name, styles.collect());
                    }
                }
                _ => {}
            }
        }
        scope
    }

    fn line(&self, node: &impl GetSpan) -> usize {
        self.lines.at(node.span().start as usize)
    }

    fn slice(&self, node: &impl GetSpan) -> &'a str {
        let span = node.span();
        &self.text[span.start as usize..span.end as usize]
    }

    fn object_subject(&self, object: &'a ObjectExpression<'a>) -> Subject {
        let mut s = Subject::default();
        self.apply_object(&mut s, object);
        s
    }

    fn apply_object(&self, s: &mut Subject, object: &'a ObjectExpression<'a>) {
        for (key, node) in entries(object) {
            let prop = kebab(&key);
            let value = match node.get_inner_expression() {
                Expression::NumericLiteral(n) if prop == "font-weight" => n.value.to_string(),
                Expression::NumericLiteral(n) => format!("{}px", n.value),
                other => static_string(other).unwrap_or("").to_string(),
            };
            apply_declaration(s, &prop, &value, self.line(node));
        }
    }

    /// Applies the style an expression always has. Parts that depend on a condition are left out.
    fn apply_style(&self, s: &mut Subject, node: &'a Expression<'a>) {
        let object = match node.get_inner_expression() {
            Expression::ObjectExpression(object) => Some(&**object),
            Expression::Identifier(id) => self.objects.get(id.name.as_str()).copied(),
            Expression::StaticMemberExpression(m) => match &m.object {
                Expression::Identifier(id) => {
                    self.sheets.get(id.name.as_str()).and_then(|sheet| sheet.get(m.property.name.as_str())).copied()
                }
                _ => None,
            },
            Expression::ArrowFunctionExpression(f) => {
                if let Some(body) = f.body.as_expression() {
                    return self.apply_style(s, body);
                }
                None
            }
            Expression::ArrayExpression(list) => {
                return list.elements.iter().filter_map(|e| e.as_expression()).for_each(|e| self.apply_style(s, e));
            }
            Expression::LogicalExpression(_) | Expression::ConditionalExpression(_) => return,
            _ => None,
        };
        match object {
            Some(object) => self.apply_object(s, object),
            // Something unseen may set the colors.
            None => (s.color, s.background) = (None, None),
        }
    }

    fn element(&self, el: &'a JSXElement<'a>, found: &mut Vec<Subject>) {
        let open = &*el.opening_element;
        let name = self.slice(&open.name);
        let attr = |key: &str| attributes(open).find(|a| a.is_identifier(key));
        let text = |key: &str| attr(key).and_then(attribute_string);
        let mut s = Subject::default();

        if let Some(classes) = attr("className").or_else(|| attr("class")) {
            match attribute_string(classes) {
                Some(names) => apply_classes(&mut s, names, self.line(classes)),
                None => self.conditional_classes(classes, found),
            }
        }
        if let Some(style) = attr("style").and_then(attribute_expression) {
            self.apply_style(&mut s, style);
        }

        let role = text("role").or_else(|| text("accessibilityRole"));
        let pressable = matches!(name, "Pressable" | "Button" | "IconButton") || name.starts_with("Touchable");
        s.interactive = (is_control(name, role, text("type")) || pressable || name == "TextInput") && attr("hitSlop").is_none();

        for color in ["color", "tintColor"].into_iter().filter_map(attr) {
            apply_declaration(&mut s, "tint-color", attribute_string(color).unwrap_or(""), self.line(color));
        }
        if name == "meta" && text("name") == Some("viewport") {
            apply_viewport(&mut s, text("content").unwrap_or(""), self.line(open));
        }
        self.font_scaling(&mut s, attr("allowFontScaling"), attr("maxFontSizeMultiplier"));

        let spread = open.attributes.iter().any(|a| matches!(a, JSXAttributeItem::SpreadAttribute(_)));
        if (is_button(name, role) || pressable) && !spread && !is_labeled(open) && self.inner(&el.children) == Content::Icon {
            s.unlabeled_icon_button = Some(Located { value: format!("<{name}>"), line: self.line(open) });
        }
        found.push(s);
    }

    /// Strings inside an expression such as `cn('a', on && 'b')` may not apply together, so each is read alone.
    fn conditional_classes(&self, classes: &'a JSXAttribute<'a>, found: &mut Vec<Subject>) {
        let mut strings = Strings::default();
        strings.visit_jsx_attribute(classes);
        for (text, offset) in strings.0 {
            let mut s = Subject::default();
            apply_classes(&mut s, &text, self.lines.at(offset as usize));
            found.push(s);
        }
    }

    fn font_scaling(&self, s: &mut Subject, allow: Option<&'a JSXAttribute<'a>>, cap: Option<&'a JSXAttribute<'a>>) {
        if let Some((a, Expression::BooleanLiteral(b))) = allow.and_then(|a| Some((a, attribute_expression(a)?))) {
            if !b.value {
                push_scaling(s, "allowFontScaling={false}".into(), Severity::Error, self.line(a));
            }
        }
        if let Some((a, Expression::NumericLiteral(n))) = cap.and_then(|a| Some((a, attribute_expression(a)?))) {
            if n.value > 0.0 && n.value < NEEDED_SCALE {
                push_scaling(s, format!("maxFontSizeMultiplier={{{}}}", n.value), Severity::Error, self.line(a));
            }
        }
    }

    fn inner(&self, children: &'a [JSXChild<'a>]) -> Content {
        combine(children.iter().map(|c| self.content(c)))
    }

    fn content(&self, child: &'a JSXChild<'a>) -> Content {
        let el = match child {
            JSXChild::Text(t) if t.value.trim().is_empty() => return Content::Empty,
            JSXChild::Text(_) => return Content::Labeled,
            JSXChild::ExpressionContainer(c) => {
                return match c.expression.as_expression() {
                    None => Content::Empty,
                    Some(e) if static_string(e).is_some_and(|t| !t.trim().is_empty()) => Content::Labeled,
                    Some(_) => Content::Unknown,
                }
            }
            JSXChild::Fragment(f) => return self.inner(&f.children),
            JSXChild::Spread(_) => return Content::Unknown,
            JSXChild::Element(el) => el,
        };
        if is_labeled(&el.opening_element) {
            return Content::Labeled;
        }
        let name = self.slice(&el.opening_element.name);
        if self.is_icon(name) {
            let titled = el.children.iter().any(|c| matches!(c, JSXChild::Element(e) if self.slice(&e.opening_element.name) == "title"));
            return if titled { Content::Labeled } else { Content::Icon };
        }
        let plain = name.starts_with(|c: char| c.is_ascii_lowercase()) && !name.contains(['.', '-']);
        if plain || matches!(name, "View" | "Text" | "Fragment" | "React.Fragment") {
            self.inner(&el.children)
        } else {
            Content::Unknown
        }
    }

    fn is_icon(&self, name: &str) -> bool {
        ICON_COMPONENTS.contains(&name)
            || name.starts_with("Icon")
            || name.starts_with("FontAwesome")
            || name.ends_with("Icon")
            || self.icons.contains(name)
    }
}

#[derive(Default)]
struct Strings(Vec<(String, u32)>);

impl<'a> Visit<'a> for Strings {
    fn visit_string_literal(&mut self, s: &StringLiteral<'a>) {
        self.0.push((s.value.to_string(), s.span.start));
    }

    fn visit_template_element(&mut self, t: &TemplateElement<'a>) {
        self.0.push((t.value.raw.to_string(), t.span.start));
    }
}

fn is_style_sheet(call: &CallExpression) -> bool {
    match &call.callee {
        Expression::StaticMemberExpression(m) => {
            m.property.name == "create" && matches!(&m.object, Expression::Identifier(id) if id.name == "StyleSheet")
        }
        _ => false,
    }
}

fn entries<'a>(object: &'a ObjectExpression<'a>) -> impl Iterator<Item = (Cow<'a, str>, &'a Expression<'a>)> {
    object.properties.iter().filter_map(|p| match p {
        ObjectPropertyKind::ObjectProperty(p) if !p.computed => Some((p.key.static_name()?, &p.value)),
        _ => None,
    })
}

fn kebab(key: &str) -> String {
    let mut out = String::with_capacity(key.len() + 4);
    for c in key.chars() {
        if c.is_ascii_uppercase() {
            out.push('-');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

fn static_string<'a>(node: &'a Expression<'a>) -> Option<&'a str> {
    match node {
        Expression::StringLiteral(s) => Some(s.value.as_str()),
        Expression::TemplateLiteral(t) if t.expressions.is_empty() => t.quasis.first()?.value.cooked.as_ref().map(|c| c.as_str()),
        _ => None,
    }
}

fn attributes<'a>(open: &'a JSXOpeningElement<'a>) -> impl Iterator<Item = &'a JSXAttribute<'a>> {
    open.attributes.iter().filter_map(|a| match a {
        JSXAttributeItem::Attribute(a) => Some(&**a),
        JSXAttributeItem::SpreadAttribute(_) => None,
    })
}

fn attribute_expression<'a>(a: &'a JSXAttribute<'a>) -> Option<&'a Expression<'a>> {
    match a.value.as_ref()? {
        JSXAttributeValue::ExpressionContainer(c) => c.expression.as_expression(),
        _ => None,
    }
}

fn attribute_string<'a>(a: &'a JSXAttribute<'a>) -> Option<&'a str> {
    match a.value.as_ref()? {
        JSXAttributeValue::StringLiteral(s) => Some(s.value.as_str()),
        _ => attribute_expression(a).and_then(static_string),
    }
}

/// A label that is computed counts: only an empty one does not.
fn is_labeled<'a>(open: &'a JSXOpeningElement<'a>) -> bool {
    attributes(open)
        .filter(|a| LABEL_ATTRIBUTES.iter().any(|l| a.is_identifier(l)))
        .any(|a| attribute_string(a).is_none_or(|t| !t.trim().is_empty()))
}
