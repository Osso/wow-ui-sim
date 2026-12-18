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

#[derive(Default)]
struct Node {
    name: String,
    attrs: Vec<(String, String)>,
    children: Vec<Node>,
}

pub fn validate_xml_warnings(
    source: &str,
    intrinsics: &mut HashMap<String, XmlIntrinsic>,
) -> Vec<String> {
    let schema = active();
    let snapshot = intrinsics.clone();
    let mut messages = Vec::new();
    let Some(root) = parse_dom(source) else {
        return messages;
    };
    let mut registrations = Vec::new();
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
        &mut messages,
        &mut registrations,
    );
    record_intrinsic_declarations(&root, &schema, intrinsics);
    messages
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
        && !node
            .attrs
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case("intrinsic"))
            .is_some_and(|(_, value)| value.eq_ignore_ascii_case("true"))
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
    let existing = intrinsics.get(&lower).cloned();
    let tag = schema
        .tag(&lower)
        .or_else(|| existing.as_ref().and_then(|i| schema.tag(&i.base_tag)));
    if let Some(tag) = tag
        && tag.has_intrinsic_attr
        && tag.has_name_attr
        && node
            .attrs
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case("intrinsic"))
            .is_some_and(|(_, value)| value.eq_ignore_ascii_case("true"))
        && let Some(name) = node
            .attrs
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case("name"))
            .map(|(_, value)| value.clone())
    {
        let base_tag = existing
            .as_ref()
            .map(|i| i.base_tag.clone())
            .unwrap_or_else(|| lower.clone());
        let nested = existing.is_some();
        intrinsics.insert(
            name.to_ascii_lowercase(),
            XmlIntrinsic {
                base_tag,
                display_name: name,
                nested,
            },
        );
    }
    for child in &node.children {
        record_intrinsic_declarations(child, schema, intrinsics);
    }
}

fn parse_dom(source: &str) -> Option<Node> {
    let mut reader = quick_xml::Reader::from_str(source);
    let mut stack: Vec<Node> = Vec::new();
    let mut root = None;
    loop {
        let event = reader.read_event().ok()?;
        match event {
            Event::Start(start) => {
                stack.push(node_from_start(&start));
            }
            Event::Empty(start) => {
                let node = node_from_start(&start);
                attach(&mut stack, &mut root, node);
            }
            Event::End(_) => {
                let node = stack.pop()?;
                attach(&mut stack, &mut root, node);
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if !stack.is_empty() {
        return None;
    }
    root
}

fn node_from_start(start: &quick_xml::events::BytesStart<'_>) -> Node {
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
    messages: &mut Vec<String>,
    registrations: &mut Vec<(String, XmlIntrinsic)>,
) {
    let lower = node.name.to_ascii_lowercase();
    let (schema_tag, intrinsic_base) = resolve_tag(schema, snapshot, &lower);
    let Some(tag) = schema_tag else {
        warn_unrecognized(node, messages);
        return;
    };
    if !tag
        .supertypes
        .iter()
        .any(|name| parent_children.contains(name))
    {
        if parent_containment_warnings {
            warn_unrecognized(node, messages);
        }
        return;
    }
    validate_attribute_values(node, tag, messages);
    for child in &node.children {
        visit(
            child,
            schema,
            &tag.children,
            tag.containment_warnings,
            snapshot,
            messages,
            registrations,
        );
    }
    register_intrinsic(node, tag, &lower, intrinsic_base, snapshot, registrations);
}

fn resolve_tag<'a>(
    schema: &'a XmlProductSchema,
    snapshot: &'a HashMap<String, XmlIntrinsic>,
    lower: &str,
) -> (Option<&'a XmlTagSchema>, Option<(String, bool)>) {
    if let Some(tag) = schema.tag(lower) {
        return (Some(tag), None);
    }
    let Some(intrinsic) = snapshot.get(lower) else {
        return (None, None);
    };
    let tag = schema.tag(&intrinsic.base_tag);
    (tag, Some((intrinsic.base_tag.clone(), intrinsic.nested)))
}

fn register_intrinsic(
    node: &Node,
    tag: &XmlTagSchema,
    lower: &str,
    intrinsic_base: Option<(String, bool)>,
    snapshot: &HashMap<String, XmlIntrinsic>,
    registrations: &mut Vec<(String, XmlIntrinsic)>,
) {
    if !tag.has_intrinsic_attr || !tag.has_name_attr {
        return;
    }
    let intrinsic = node
        .attrs
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case("intrinsic"))
        .is_some_and(|(_, value)| value.eq_ignore_ascii_case("true"));
    let Some(name) = node
        .attrs
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case("name"))
        .map(|(_, value)| value)
    else {
        return;
    };
    if !intrinsic {
        return;
    }
    let base_tag = intrinsic_base
        .as_ref()
        .map(|(base, _)| base.clone())
        .unwrap_or_else(|| lower.to_string());
    let nested = intrinsic_base.is_some() || snapshot.contains_key(lower);
    registrations.push((
        name.to_ascii_lowercase(),
        XmlIntrinsic {
            base_tag,
            display_name: name.clone(),
            nested,
        },
    ));
}

fn validate_attribute_values(node: &Node, tag: &XmlTagSchema, messages: &mut Vec<String>) {
    if !tag.warns_looping {
        return;
    }
    let display_name = node
        .attrs
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case("name"))
        .map(|(_, value)| value.as_str())
        .unwrap_or(&node.name);
    for (key, value) in &node.attrs {
        if !key.eq_ignore_ascii_case("looping") {
            continue;
        }
        if !matches!(
            value.to_ascii_uppercase().as_str(),
            "BOUNCE" | "NONE" | "REPEAT"
        ) {
            messages.push(format!(
                "{} {}: Invalid {} value: {}",
                node.name, display_name, key, value
            ));
        }
    }
}

fn warn_unrecognized(node: &Node, messages: &mut Vec<String>) {
    messages.push(format!("Unrecognized XML: {}", node.name));
    for (key, _) in &node.attrs {
        messages.push(format!("Unrecognized XML attribute: {}", key));
    }
    for child in &node.children {
        warn_unrecognized(child, messages);
    }
}
