//! Virtual animation definitions, separate from widget and animation-group templates.
use std::cell::RefCell;
use std::collections::HashMap;

use super::AnimationXml;

thread_local! {
    static ANIMATION_TEMPLATES: RefCell<HashMap<String, AnimationXml>> = RefCell::new(HashMap::new());
}

pub fn register_animation_template(name: &str, animation: AnimationXml) {
    ANIMATION_TEMPLATES.with(|templates| {
        templates.borrow_mut().insert(name.to_owned(), animation);
    });
}

pub(super) fn clear_animation_templates() {
    ANIMATION_TEMPLATES.with(|templates| templates.borrow_mut().clear());
}

pub(super) fn with_animation_templates<R>(
    f: impl FnOnce(&HashMap<String, AnimationXml>) -> R,
) -> R {
    ANIMATION_TEMPLATES.with(|templates| f(&templates.borrow()))
}

pub fn find_animation_template(name: &str) -> Option<AnimationXml> {
    with_animation_templates(|templates| {
        super::template::find_case_insensitive(templates, name).cloned()
    })
}

/// Resolve parents before children, retaining explicit left-to-right inheritance order.
/// Unknown names and recursion are rejected before the factory allocates an instance.
pub fn resolve_animation_templates(inherits: &str) -> Result<Vec<AnimationXml>, String> {
    let names = inherits
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty());
    resolve_animation_template_names(names)
}

/// The Lua factory takes one literal name; XML `inherits` takes a list.
pub fn resolve_animation_template(name: &str) -> Result<Vec<AnimationXml>, String> {
    resolve_animation_template_names(std::iter::once(name))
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
    if visiting.iter().any(|parent| parent == name) {
        return Err(format!(
            "cyclic animation template inheritance: {} -> {name}",
            visiting.join(" -> ")
        ));
    }
    let template = templates
        .get(name)
        .ok_or_else(|| format!("unknown animation template: {name}"))?;
    visiting.push(name.to_owned());
    if let Some(inherits) = &template.inherits {
        for parent in inherits
            .split(',')
            .map(str::trim)
            .filter(|parent| !parent.is_empty())
        {
            append_template(parent, templates, visiting, chain)?;
        }
    }
    visiting.pop();
    chain.push(template.clone());
    Ok(())
}
