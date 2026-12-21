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
    for (node, child) in node.children.iter().zip(&mut frame.children) {
        match child {
            FrameChildElement::Layers(layers) => annotate_layers(node, layers, context),
            FrameChildElement::Frames(frames) => {
                annotate_frames(node, &mut frames.elements, context)
            }
            FrameChildElement::ScrollChild(scroll) => {
                annotate_frames(node, &mut scroll.children, context)
            }
            _ => {
                if let Some(frame) = child.standalone_frame_mut() {
                    annotate_frame(node, frame, context);
                }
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
