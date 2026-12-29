//! Carry the pre-region status cursor to the template lookup at load time.

use super::{Node, XmlDiagnosticContext};
use crate::lua_api::LoaderEnv;
use crate::xml::{FrameChildElement, FrameElement, FrameXml, LayerElement, LayersXml, XmlElement};

pub(in crate::xml) fn annotate_top_level(
    container: &Node,
    elements: &mut [XmlElement],
    context: XmlDiagnosticContext<'_>,
) {
    for (node, element) in container.children.iter().zip(elements) {
        if let XmlElement::ScopedModifier(scoped) = element {
            annotate_top_level(node, &mut scoped.elements, context);
        } else if let Some((frame, _)) = element.as_frame_data_mut() {
            annotate_frame(node, frame, context);
        }
    }
}

fn annotate_frame(node: &Node, frame: &mut FrameXml, context: XmlDiagnosticContext<'_>) {
    // The typed parser drops duplicate Size nodes. Match only tags that can contain layers.
    let mut siblings = node.children.iter();
    let mut next_node = |tag: &str| siblings.find(|node| node.name == tag);
    for child in &mut frame.children {
        annotate_frame_child(child, &mut next_node, context);
    }
}

fn annotate_frame_child<'a>(
    child: &mut FrameChildElement,
    mut next_node: impl FnMut(&str) -> Option<&'a Node>,
    context: XmlDiagnosticContext<'_>,
) {
    match child {
        FrameChildElement::Layers(layers) => {
            if let Some(node) = next_node("Layers") {
                annotate_layers(node, layers, context);
            }
        }
        FrameChildElement::Frames(frames) => {
            if let Some(node) = next_node("Frames") {
                annotate_frames(node, &mut frames.elements, context);
            }
        }
        FrameChildElement::ScrollChild(scroll) => {
            if let Some(node) = next_node("ScrollChild") {
                annotate_frames(node, &mut scroll.children, context);
            }
        }
        _ => {
            if let Some((frame, tag)) = child.standalone_frame_data_mut()
                && let Some(node) = next_node(tag)
            {
                annotate_frame(node, frame, context);
            }
        }
    }
}

fn annotate_frames(node: &Node, elements: &mut [FrameElement], context: XmlDiagnosticContext<'_>) {
    for (node, element) in node.children.iter().zip(elements) {
        if let FrameElement::ScopedModifier(scoped) = element {
            annotate_top_level(node, &mut scoped.elements, context);
        } else if let Some((frame, _)) = element.as_frame_data_mut() {
            annotate_frame(node, frame, context);
        }
    }
}

fn annotate_layers(node: &Node, layers: &mut LayersXml, context: XmlDiagnosticContext<'_>) {
    let nodes = node.children.iter().filter(|child| child.name == "Layer");
    for (layer, typed) in nodes.zip(&mut layers.layers) {
        for (node, region) in layer.children.iter().zip(&mut typed.elements) {
            annotate_region(node, region, context);
        }
    }
}

fn annotate_region(node: &Node, region: &mut LayerElement, context: XmlDiagnosticContext<'_>) {
    let prefix = match region {
        LayerElement::Texture(tex) if tex.inherits.is_some() => &mut tex.inherited_node_prefix,
        LayerElement::FontString(fs) if fs.inherits.is_some() => &mut fs.inherited_node_prefix,
        LayerElement::VectorGraphics(vg) if vg.inherits.is_some() => &mut vg.inherited_node_prefix,
        _ => return,
    };
    *prefix = node
        .inherited_node_line
        .map(|line| context.message(line, String::new()));
}

pub(crate) fn warn_missing_layer_template(env: &LoaderEnv<'_>, name: &str, prefix: Option<&str>) {
    let prefix = prefix.unwrap_or_default();
    let message = format!("{prefix}Couldn't find inherited node: {name}");
    env.state().borrow_mut().queue_operation_warning(message);
}
