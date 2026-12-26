//! Virtual animation definitions, separate from widget and animation-group templates.
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use super::template::{append_unique_mixins, lookup_ascii_template, xml_template_names};
use super::{
    AnimationElement, AnimationGroupXml, AnimationXml, FrameXml, KeyValuesXml, ScriptsXml,
    get_actor_template, get_anim_group_template, get_font_string_template, get_template,
    get_texture_template,
};

thread_local! {
    static ANIMATION_TEMPLATES: RefCell<HashMap<String, AnimationXml>> = RefCell::new(HashMap::new());
    static FACTORY_FONT_NAMES: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
}

pub fn register_animation_template(name: &str, animation: AnimationXml) {
    ANIMATION_TEMPLATES.with(|templates| {
        templates
            .borrow_mut()
            .insert(name.to_ascii_lowercase(), animation);
    });
}

/// Record a virtual Font name without projecting any font properties onto animations.
pub fn register_animation_factory_font(name: &str) {
    FACTORY_FONT_NAMES.with(|names| names.borrow_mut().insert(name.to_ascii_lowercase()));
}

pub(super) fn clear_animation_templates() {
    ANIMATION_TEMPLATES.with(|templates| templates.borrow_mut().clear());
    FACTORY_FONT_NAMES.with(|names| names.borrow_mut().clear());
}

pub(super) fn with_animation_templates<R>(
    f: impl FnOnce(&HashMap<String, AnimationXml>) -> R,
) -> R {
    ANIMATION_TEMPLATES.with(|templates| f(&templates.borrow()))
}

/// Resolve parents before children, retaining explicit left-to-right inheritance order.
/// Inline XML keeps its checked animation-only inheritance path.
pub fn resolve_animation_templates(inherits: &str) -> Result<Vec<AnimationXml>, String> {
    resolve_animation_template_names(xml_template_names(Some(inherits)))
}

/// Resolve one literal XML node for the animation factory, independent of its tag.
/// Non-animation nodes contribute inheritance and fields shared with animations.
pub fn find_animation_factory_node(name: &str) -> Option<AnimationXml> {
    let animation =
        with_animation_templates(|entries| lookup_ascii_template(entries, name).cloned());
    if animation.is_some() {
        return animation;
    }
    if let Some(entry) = get_template(name) {
        return Some(project_frame_node(&entry.frame));
    }
    find_other_factory_node(name).or_else(|| find_factory_font_node(name))
}

/// The nodes that the factory applies for `node`, parents first. The factory itself warns about
/// a missing or recursive parent; here it adds nothing.
pub fn animation_factory_layers(name: &str, node: &AnimationXml) -> Vec<AnimationXml> {
    let mut layers = Vec::new();
    append_factory_layers(node, &mut vec![name.to_ascii_lowercase()], &mut layers);
    layers
}

fn append_factory_layers(
    node: &AnimationXml,
    visiting: &mut Vec<String>,
    layers: &mut Vec<AnimationXml>,
) {
    for name in xml_template_names(node.inherits.as_deref()) {
        let key = name.to_ascii_lowercase();
        if visiting.contains(&key) {
            continue;
        }
        let Some(parent) = find_animation_factory_node(name) else {
            continue;
        };
        visiting.push(key);
        append_factory_layers(&parent, visiting, layers);
        visiting.pop();
    }
    layers.push(node.clone());
}

/// The mixins of an animation, inherited ones first. `layers` are its nodes, parents first.
pub fn collect_animation_mixins(layers: &[AnimationXml]) -> Vec<String> {
    let mut mixins = Vec::new();
    let mut seen_mixins = HashSet::new();
    for layer in layers {
        append_unique_mixins(&mut mixins, &mut seen_mixins, layer.mixin.as_deref());
    }
    mixins
}

fn find_factory_font_node(name: &str) -> Option<AnimationXml> {
    let key = name.to_ascii_lowercase();
    FACTORY_FONT_NAMES.with(|names| names.borrow().contains(&key).then(AnimationXml::default))
}

fn project_frame_node(frame: &FrameXml) -> AnimationXml {
    let values = frame
        .all_key_values()
        .flat_map(|block| block.values.iter().cloned())
        .collect();
    AnimationXml {
        inherits: frame.inherits.clone(),
        mixin: frame.combined_mixin(),
        scripts: frame.scripts_merged().map(Box::new),
        key_values: Some(KeyValuesXml { values }),
        ..AnimationXml::default()
    }
}

fn find_other_factory_node(name: &str) -> Option<AnimationXml> {
    if let Some(texture) = get_texture_template(name) {
        return Some(project_shared_node(
            texture.inherits,
            texture.mixin,
            texture.scripts,
            texture.key_values,
        ));
    }
    if let Some(text) = get_font_string_template(name) {
        return Some(project_shared_node(
            text.inherits,
            text.mixin,
            text.scripts,
            text.key_values,
        ));
    }
    if let Some(group) = get_anim_group_template(name) {
        return Some(project_group_node(group));
    }
    let actor = get_actor_template(name)?;
    Some(project_shared_node(
        actor.inherits,
        actor.mixin,
        actor.scripts,
        None,
    ))
}

fn project_shared_node(
    inherits: Option<String>,
    mixin: Option<String>,
    scripts: Option<ScriptsXml>,
    key_values: Option<KeyValuesXml>,
) -> AnimationXml {
    AnimationXml {
        inherits,
        mixin,
        scripts: scripts.map(Box::new),
        key_values,
        ..AnimationXml::default()
    }
}

fn project_group_node(group: AnimationGroupXml) -> AnimationXml {
    let mut scripts = ScriptsXml::default();
    let mut values = Vec::new();
    for child in group.elements {
        match child {
            AnimationElement::Scripts(block) => scripts.merge_from(&block),
            AnimationElement::KeyValues(block) => values.extend(block.values),
            _ => {}
        }
    }
    project_shared_node(
        group.inherits,
        group.mixin,
        Some(scripts),
        Some(KeyValuesXml { values }),
    )
}

fn resolve_animation_template_names<'a>(
    names: impl IntoIterator<Item = &'a str>,
) -> Result<Vec<AnimationXml>, String> {
    let mut chain = Vec::new();
    let mut visiting = Vec::new();
    ANIMATION_TEMPLATES.with(|templates| {
        let templates = templates.borrow();
        for name in names {
            append_template(name, &templates, &mut visiting, &mut chain)?;
        }
        Ok(chain)
    })
}

fn append_template(
    name: &str,
    templates: &HashMap<String, AnimationXml>,
    visiting: &mut Vec<String>,
    chain: &mut Vec<AnimationXml>,
) -> Result<(), String> {
    if visiting
        .iter()
        .any(|parent| parent.eq_ignore_ascii_case(name))
    {
        return Err(format!(
            "cyclic animation template inheritance: {} -> {name}",
            visiting.join(" -> ")
        ));
    }
    let template = lookup_ascii_template(templates, name)
        .ok_or_else(|| format!("unknown animation template: {name}"))?;
    visiting.push(name.to_owned());
    for parent in xml_template_names(template.inherits.as_deref()) {
        append_template(parent, templates, visiting, chain)?;
    }
    visiting.pop();
    chain.push(template.clone());
    Ok(())
}
