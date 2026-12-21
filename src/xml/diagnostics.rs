//! Raw XML schema diagnostics that produce client LUA_WARNING messages.

use super::warning_schema::{XmlProductSchema, XmlTagSchema, active};
use quick_xml::events::Event;
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct XmlIntrinsic {
    pub base_tag: String,
    pub display_name: String,
    pub nested: bool,
}

#[derive(Clone, Copy)]
pub struct XmlDiagnosticContext<'a> {
    pub file_name: Option<&'a str>,
    pub source_location: bool,
}

impl XmlDiagnosticContext<'_> {
    fn message(self, line: usize, message: String) -> String {
        match (self.source_location, self.file_name) {
            (true, Some(file)) => format!("{file}:{line} {message}"),
            _ => message,
        }
    }
}

#[derive(Default)]
struct Node {
    name: String,
    attrs: Vec<(String, String)>,
    children: Vec<Node>,
    line: usize,
    looping_warning_line: Option<usize>,
}

pub fn validate_xml_warnings(
    source: &str,
    intrinsics: &mut HashMap<String, XmlIntrinsic>,
    context: XmlDiagnosticContext<'_>,
) -> Vec<String> {
    let schema = active();
    let snapshot = intrinsics.clone();
    let mut messages = Vec::new();
    let Some(mut root) = parse_dom(source) else {
        return messages;
    };
    assign_frame_animation_warning_lines(&mut root, context.source_location);
    let root_children: Vec<&str> = schema
        .tags
        .iter()
        .filter(|(_, tag)| tag.root)
        .map(|(name, _)| *name)
        .collect();
    visit(
        &root,
        &schema,
        &root_children,
        true,
        &snapshot,
        context,
        &mut messages,
    );
    record_intrinsic_declarations(&root, &schema, intrinsics);
    messages
}

fn assign_frame_animation_warning_lines(root: &mut Node, source_location: bool) {
    let has_region_cursor = cfg!(any(
        feature = "client-retail",
        feature = "client-wowforever"
    ));
    if !source_location || !has_region_cursor || !root.name.eq_ignore_ascii_case("Ui") {
        return;
    }
    for frame in &mut root.children {
        if frame.name.eq_ignore_ascii_case("Frame") {
            assign_animation_group_warning_lines(frame);
        }
    }
}

fn assign_animation_group_warning_lines(frame: &mut Node) {
    // Native 70688/70707 region load sets the warning cursor to the frame line.
    // Whether child region loads leave that cursor set is not yet known.
    let sections = frame.children.iter_mut().take_while(|section| {
        !section.name.eq_ignore_ascii_case("Frames") && !section.name.eq_ignore_ascii_case("Layers")
    });
    let animations = sections.filter(|section| section.name.eq_ignore_ascii_case("Animations"));
    for group in animations.flat_map(|section| &mut section.children) {
        if group.name.eq_ignore_ascii_case("AnimationGroup") {
            group.looping_warning_line = Some(frame.line);
        }
    }
}

pub fn dynamic_intrinsics_by_top_level(
    source: &str,
    intrinsics: &HashMap<String, XmlIntrinsic>,
) -> Vec<Vec<String>> {
    let Some(root) = parse_dom(source) else {
        return Vec::new();
    };
    root.children
        .iter()
        .map(|top| {
            let mut found = Vec::new();
            for child in &top.children {
                collect_dynamic_intrinsics(child, intrinsics, &mut found);
            }
            found
        })
        .collect()
}

fn collect_dynamic_intrinsics(
    node: &Node,
    intrinsics: &HashMap<String, XmlIntrinsic>,
    found: &mut Vec<String>,
) {
    let lower = node.name.to_ascii_lowercase();
    if let Some(intrinsic) = intrinsics.get(&lower)
        && intrinsic.nested
        && !attr_is_true(node, "intrinsic")
    {
        found.push(intrinsic.display_name.clone());
    }
    for child in &node.children {
        collect_dynamic_intrinsics(child, intrinsics, found);
    }
}

/// Return the top-level child element names in document order.
pub fn top_level_element_tags(source: &str) -> Vec<String> {
    let mut reader = quick_xml::Reader::from_str(source);
    let mut depth = 0usize;
    let mut names = Vec::new();
    loop {
        let Ok(event) = reader.read_event() else {
            break;
        };
        match event {
            Event::Start(start) => {
                if depth == 1 {
                    names.push(String::from_utf8_lossy(start.name().as_ref()).into_owned());
                }
                depth += 1;
            }
            Event::Empty(start) => {
                if depth == 1 {
                    names.push(String::from_utf8_lossy(start.name().as_ref()).into_owned());
                }
            }
            Event::End(_) => depth = depth.saturating_sub(1),
            Event::Eof => break,
            _ => {}
        }
    }
    names
}

fn record_intrinsic_declarations(
    node: &Node,
    schema: &XmlProductSchema,
    intrinsics: &mut HashMap<String, XmlIntrinsic>,
) {
    let lower = node.name.to_ascii_lowercase();
    record_intrinsic_node(node, schema, intrinsics, &lower);
    for child in &node.children {
        record_intrinsic_declarations(child, schema, intrinsics);
    }
}

fn record_intrinsic_node(
    node: &Node,
    schema: &XmlProductSchema,
    intrinsics: &mut HashMap<String, XmlIntrinsic>,
    lower: &str,
) {
    let existing = intrinsics.get(lower).cloned();
    let Some(name) = intrinsic_name_for_node(node, schema, existing.as_ref(), lower) else {
        return;
    };
    intrinsics.insert(
        name.to_ascii_lowercase(),
        intrinsic_entry(existing, name, lower),
    );
}

fn intrinsic_name_for_node(
    node: &Node,
    schema: &XmlProductSchema,
    existing: Option<&XmlIntrinsic>,
    lower: &str,
) -> Option<String> {
    let tag = schema
        .tag(lower)
        .or_else(|| existing.and_then(|i| schema.tag(&i.base_tag)))?;
    if !tag.has_intrinsic_attr || !tag.has_name_attr || !attr_is_true(node, "intrinsic") {
        return None;
    }
    attr_value(node, "name")
}

fn intrinsic_entry(existing: Option<XmlIntrinsic>, name: String, lower: &str) -> XmlIntrinsic {
    let base_tag = existing
        .as_ref()
        .map(|i| i.base_tag.clone())
        .unwrap_or_else(|| lower.to_string());
    XmlIntrinsic {
        base_tag,
        display_name: name,
        nested: existing.is_some(),
    }
}

fn attr_value(node: &Node, wanted: &str) -> Option<String> {
    node.attrs
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(wanted))
        .map(|(_, value)| value.clone())
}

fn attr_is_true(node: &Node, wanted: &str) -> bool {
    attr_value(node, wanted).is_some_and(|value| value.eq_ignore_ascii_case("true"))
}

fn parse_dom(source: &str) -> Option<Node> {
    let mut reader = quick_xml::Reader::from_str(source);
    let mut stack: Vec<Node> = Vec::new();
    let mut root = None;
    let mut offset = 0usize;
    let mut line = 1usize;
    loop {
        let event = reader.read_event().ok()?;
        let end = (reader.buffer_position() as usize).min(source.len());
        let event_line = advance_dom_line(source, &mut offset, &mut line, end);
        let done = apply_dom_event(event, event_line, &mut stack, &mut root)?;
        if done {
            break;
        }
    }
    stack.is_empty().then_some(root).flatten()
}

fn advance_dom_line(source: &str, offset: &mut usize, line: &mut usize, end: usize) -> usize {
    let event_line = *line;
    let slice = source.get(*offset..end).unwrap_or("");
    *line += slice.bytes().filter(|byte| *byte == b'\n').count();
    *offset = end;
    event_line
}

fn apply_dom_event(
    event: Event<'_>,
    line: usize,
    stack: &mut Vec<Node>,
    root: &mut Option<Node>,
) -> Option<bool> {
    match event {
        Event::Start(start) => stack.push(node_from_start(&start, line)),
        Event::Empty(start) => {
            let node = node_from_start(&start, line);
            attach(stack, root, node);
        }
        Event::End(_) => {
            let node = stack.pop()?;
            attach(stack, root, node);
        }
        Event::Eof => return Some(true),
        _ => {}
    }
    Some(false)
}

fn node_from_start(start: &quick_xml::events::BytesStart<'_>, line: usize) -> Node {
    let name = String::from_utf8_lossy(start.name().as_ref()).into_owned();
    let mut attrs = Vec::new();
    for attr in start.attributes().flatten() {
        let key = String::from_utf8_lossy(attr.key.as_ref()).into_owned();
        let raw = String::from_utf8_lossy(&attr.value).into_owned();
        let value = quick_xml::escape::unescape(&raw)
            .map(|text| text.into_owned())
            .unwrap_or(raw);
        attrs.push((key, value));
    }
    Node {
        name,
        attrs,
        children: Vec::new(),
        line,
        looping_warning_line: None,
    }
}

fn attach(stack: &mut Vec<Node>, root: &mut Option<Node>, node: Node) {
    if let Some(parent) = stack.last_mut() {
        parent.children.push(node);
    } else if root.is_none() {
        *root = Some(node);
    }
}

fn visit(
    node: &Node,
    schema: &XmlProductSchema,
    parent_children: &[&str],
    parent_containment_warnings: bool,
    snapshot: &HashMap<String, XmlIntrinsic>,
    context: XmlDiagnosticContext<'_>,
    messages: &mut Vec<String>,
) {
    let lower = node.name.to_ascii_lowercase();
    let Some(tag) = resolve_tag(schema, snapshot, &lower) else {
        warn_unrecognized(node, context, messages);
        return;
    };
    if !accept_tag(
        node,
        tag,
        parent_children,
        parent_containment_warnings,
        context,
        messages,
    ) {
        return;
    }
    validate_attribute_values(node, tag, context, messages);
    visit_children(node, tag, schema, snapshot, context, messages);
}

fn accept_tag(
    node: &Node,
    tag: &XmlTagSchema,
    parent_children: &[&str],
    parent_containment_warnings: bool,
    context: XmlDiagnosticContext<'_>,
    messages: &mut Vec<String>,
) -> bool {
    if tag
        .supertypes
        .iter()
        .any(|name| parent_children.contains(name))
    {
        return true;
    }
    if parent_containment_warnings {
        warn_unrecognized(node, context, messages);
    }
    false
}

fn visit_children(
    node: &Node,
    tag: &XmlTagSchema,
    schema: &XmlProductSchema,
    snapshot: &HashMap<String, XmlIntrinsic>,
    context: XmlDiagnosticContext<'_>,
    messages: &mut Vec<String>,
) {
    for child in &node.children {
        visit(
            child,
            schema,
            &tag.children,
            tag.containment_warnings,
            snapshot,
            context,
            messages,
        );
    }
}

fn resolve_tag<'a>(
    schema: &'a XmlProductSchema,
    snapshot: &'a HashMap<String, XmlIntrinsic>,
    lower: &str,
) -> Option<&'a XmlTagSchema> {
    schema
        .tag(lower)
        .or_else(|| snapshot.get(lower).and_then(|i| schema.tag(&i.base_tag)))
}

fn validate_attribute_values(
    node: &Node,
    tag: &XmlTagSchema,
    context: XmlDiagnosticContext<'_>,
    messages: &mut Vec<String>,
) {
    if !tag.warns_looping {
        return;
    }
    let display_name = attr_value(node, "name").unwrap_or_else(|| node.name.clone());
    for (key, value) in &node.attrs {
        if !key.eq_ignore_ascii_case("looping") {
            continue;
        }
        if !matches!(
            value.to_ascii_uppercase().as_str(),
            "BOUNCE" | "NONE" | "REPEAT"
        ) {
            let message = format!(
                "{} {}: Invalid {} value: {}",
                node.name, display_name, key, value
            );
            let line = node.looping_warning_line.unwrap_or(node.line);
            messages.push(context.message(line, message));
        }
    }
}

fn warn_unrecognized(node: &Node, context: XmlDiagnosticContext<'_>, messages: &mut Vec<String>) {
    messages.push(context.message(node.line, format!("Unrecognized XML: {}", node.name)));
    for (key, _) in &node.attrs {
        messages.push(context.message(node.line, format!("Unrecognized XML attribute: {}", key)));
    }
    for child in &node.children {
        warn_unrecognized(child, context, messages);
    }
}
