//! Raw XML schema diagnostics that produce client LUA_WARNING messages.

use super::warning_schema::{XmlProductSchema, XmlTagSchema, active};
use quick_xml::events::Event;
use std::collections::HashMap;
use std::sync::LazyLock;

mod layer_templates;
pub(crate) use layer_templates::warn_missing_layer_template;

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
    inherited_node_line: Option<usize>,
}

struct XmlWarningPass<'a> {
    schema: &'static XmlProductSchema,
    intrinsics: &'a HashMap<String, XmlIntrinsic>,
    context: XmlDiagnosticContext<'a>,
    status_line: Option<usize>,
    messages: Vec<String>,
}

pub fn validate_xml_warnings(
    source: &str,
    intrinsics: &mut HashMap<String, XmlIntrinsic>,
    context: XmlDiagnosticContext<'_>,
    elements: &mut [super::XmlElement],
) -> Vec<String> {
    let schema = active();
    let snapshot = intrinsics.clone();
    let Some(mut root) = parse_dom(source) else {
        return Vec::new();
    };
    let root_children = root_child_tags(schema);
    let mut pass = XmlWarningPass {
        schema,
        intrinsics: &snapshot,
        context,
        // Each file has its own pass; nested loads cannot overwrite this cursor.
        status_line: (context.source_location && status_cursor_enabled()).then_some(root.line),
        messages: Vec::new(),
    };
    pass.visit(&mut root, &root_children, true, "");
    if status_cursor_enabled() && context.source_location {
        layer_templates::annotate_top_level(&root, elements, context);
    }
    record_intrinsic_declarations(&root, schema, intrinsics);
    pass.messages
}

fn root_child_tags(schema: &XmlProductSchema) -> Vec<&'static str> {
    schema
        .tags
        .iter()
        .filter(|(_, tag)| tag.root)
        .map(|(name, _)| *name)
        .collect()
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
        inherited_node_line: None,
    }
}

fn attach(stack: &mut Vec<Node>, root: &mut Option<Node>, node: Node) {
    if let Some(parent) = stack.last_mut() {
        parent.children.push(node);
    } else if root.is_none() {
        *root = Some(node);
    }
}

impl XmlWarningPass<'_> {
    fn visit(
        &mut self,
        node: &mut Node,
        parent_children: &[&str],
        parent_containment_warnings: bool,
        parent: &str,
    ) {
        let lower = node.name.to_ascii_lowercase();
        let static_tag = self.resolve_static_tag(&lower);
        let dispatches = status_cursor_enabled() && parent == "ui" && static_tag.is_some();
        if dispatches {
            self.status_line = Some(node.line);
        }
        let tag = static_tag.or_else(|| self.schema.tag(&self.intrinsics.get(&lower)?.base_tag));
        let Some(tag) = self.admit_tag(
            node,
            tag,
            parent,
            parent_children,
            parent_containment_warnings,
        ) else {
            return;
        };
        self.write_region_status(node, &lower, parent);
        if !dispatches || lower != "animationgroup" {
            self.validate_node_attributes(node, tag);
        }
        self.visit_children(node, tag, &lower);
    }

    fn validate_node_attributes(&mut self, node: &Node, tag: &XmlTagSchema) {
        let line = self.status_line.unwrap_or(node.line);
        validate_attribute_values(node, tag, line, self.context, &mut self.messages);
    }

    fn admit_tag(
        &mut self,
        node: &Node,
        tag: Option<&'static XmlTagSchema>,
        parent: &str,
        parent_children: &[&str],
        parent_containment_warnings: bool,
    ) -> Option<&'static XmlTagSchema> {
        if crate::client_profile::HAS_VECTOR_GRAPHICS
            && parent == "layer"
            && node.name.eq_ignore_ascii_case("vectorgraphics")
        {
            return Some(&VECTOR_GRAPHICS_LAYER_TAG);
        }
        if let Some(tag) = tag
            && tag
                .supertypes
                .iter()
                .any(|name| parent_children.contains(name))
        {
            return Some(tag);
        }
        if tag.is_none() || parent_containment_warnings {
            warn_unrecognized(node, self.context, &mut self.messages);
        }
        None
    }

    fn resolve_static_tag(&self, lower: &str) -> Option<&'static XmlTagSchema> {
        let base = match lower {
            // Native item 27h lists these two Frame tags absent from the XML schema export.
            "mapscene" | "modelffx" if status_cursor_enabled() => "frame",
            // Wrath `UI.xsd` and `MovieFrame.xml` have these two script tags;
            // the Classic schema it shares with Mists has not.
            "onmovieshowsubtitle" | "onmoviehidesubtitle"
                if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath =>
            {
                "onmoviefinished"
            }
            _ => lower,
        };
        self.schema.tag(base)
    }

    fn visit_children(&mut self, node: &mut Node, tag: &XmlTagSchema, parent: &str) {
        for child in &mut node.children {
            if status_cursor_enabled()
                && FRAME_CURSOR_WRITERS.contains(&parent)
                && child.name.eq_ignore_ascii_case("scripts")
            {
                self.visit_frame_script_lines(child);
            }
            self.visit(child, &tag.children, tag.containment_warnings, parent);
        }
    }

    fn visit_frame_script_lines(&mut self, scripts: &Node) {
        for handler in &scripts.children {
            if self
                .schema
                .tag(&handler.name)
                .is_some_and(|tag| tag.supertypes.contains(&"scripttype"))
            {
                self.status_line = Some(handler.line);
            }
        }
    }

    fn write_region_status(&mut self, node: &mut Node, lower: &str, parent: &str) {
        if parent == "layer" && matches!(lower, "texture" | "fontstring" | "vectorgraphics") {
            node.inherited_node_line = self.status_line;
        }
        self.update_status_line(node, lower, parent);
    }

    fn update_status_line(&mut self, node: &Node, lower: &str, parent: &str) {
        if !self.context.source_location || !status_cursor_enabled() {
            return;
        }
        // Native 27h: the Frame walker leaves accepted region, anchor and handler writes in place.
        if FRAME_CURSOR_WRITERS.contains(&lower)
            || (parent == "layer"
                && matches!(
                    lower,
                    "texture" | "fontstring" | "line" | "masktexture" | "vectorgraphics"
                ))
            || (parent == "anchors" && lower == "anchor")
        {
            self.status_line = Some(node.line);
        }
    }
}

pub(crate) fn status_cursor_enabled() -> bool {
    cfg!(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever"
    ))
}

// Blizzard's UI.xsd admits this under Layer, unlike the Wowless schema export.
static VECTOR_GRAPHICS_LAYER_TAG: LazyLock<XmlTagSchema> = LazyLock::new(|| {
    let mut children = vec![
        "animations",
        "anchors",
        "forbiddenaspects",
        "keyvalues",
        "mixins",
        "scripts",
        "size",
    ];
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        children.push("color");
    }
    XmlTagSchema {
        supertypes: Vec::new(),
        children,
        root: false,
        containment_warnings: false,
        has_intrinsic_attr: false,
        has_name_attr: true,
        warns_looping: false,
    }
});

const FRAME_CURSOR_WRITERS: &[&str] = &[
    "archaeologydigsiteframe",
    "browser",
    "button",
    "checkbutton",
    "checkout",
    "cinematicmodel",
    "colorselect",
    "cooldown",
    "dressupmodel",
    "editbox",
    "fogofwarframe",
    "frame",
    "gametooltip",
    "mapscene",
    "messageframe",
    "minimap",
    "model",
    "modelffx",
    "modelscene",
    "movieframe",
    "offscreenframe",
    "playermodel",
    "questpoiframe",
    "scenariopoiframe",
    "scrollframe",
    "simplehtml",
    "slider",
    "statusbar",
    "tabardmodel",
    "unitpositionframe",
];

fn validate_attribute_values(
    node: &Node,
    tag: &XmlTagSchema,
    line: usize,
    context: XmlDiagnosticContext<'_>,
    messages: &mut Vec<String>,
) {
    if tag.supertypes.contains(&"animation") {
        messages.extend(animation_order_warning(node).map(|text| context.message(line, text)));
    }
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
            messages.push(context.message(line, message));
        }
    }
}

/// VERIFIED (clean-room 268): the client limits the order to 0..99, and its text
/// names other limits.
fn animation_order_warning(node: &Node) -> Option<String> {
    let order = attr_value(node, "order")?.parse::<i64>().ok()?;
    let name = attr_value(node, "name").unwrap_or_else(|| node.name.clone());
    (!(0..=99).contains(&order))
        .then(|| format!("{name}: Invalid order value: {order}. Order must be between 1 and 100."))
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
