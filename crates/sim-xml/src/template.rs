//! Template registry for virtual frames.

use super::types::{FrameChildElement, FrameXml, TemplateScope};
use super::types_support::{AnchorsXml, AnimationsXml, KeyValueXml, KeyValuesXml, ScriptsXml};
use rilua::Val;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// Template declaration behavior selected by the composition crate.
#[derive(Debug, Clone, Copy)]
pub struct TemplatePolicy {
    pub retain_wrath_declarations: bool,
}

/// Stores a template (virtual frame) with its widget type.
#[derive(Debug, Clone)]
pub struct TemplateEntry {
    pub name: String,
    pub widget_type: String,
    pub frame: FrameXml,
    pub local_source: Option<Val>,
    /// Taint of the XML declaration, independent of the frame constructor's caller.
    pub declaration_taint: Option<String>,
}

/// A name in `inherits` that no XML node has.
#[derive(Clone, Debug)]
struct MissingTemplate {
    name: String,
    /// The template with the bad `inherits`; `None` for the list itself.
    owner: Option<Arc<TemplateEntry>>,
}

#[derive(Default)]
struct TemplateRegistry {
    entries: HashMap<String, Arc<TemplateEntry>>,
    entries_ci: HashMap<String, String>,
    chain_cache: HashMap<String, Arc<Vec<Arc<TemplateEntry>>>>,
    /// For each list of `chain_cache` that reaches unknown names: these names.
    missing_cache: HashMap<String, Arc<Vec<MissingTemplate>>>,
    lifecycle_cache: HashMap<String, (bool, bool)>,
}

thread_local! {
    static TEMPLATE_REGISTRY: RefCell<TemplateRegistry> = RefCell::new(TemplateRegistry::default());
    static TEXTURE_TEMPLATE_REGISTRY: RefCell<HashMap<String, TextureXml>> = RefCell::new(HashMap::new());
    static ANIM_GROUP_TEMPLATE_REGISTRY: RefCell<HashMap<String, AnimationGroupXml>> = RefCell::new(HashMap::new());
    static FONT_STRING_TEMPLATE_REGISTRY: RefCell<HashMap<String, FontStringXml>> = RefCell::new(HashMap::new());
    static ACTOR_TEMPLATE_REGISTRY: RefCell<HashMap<String, super::types_elements::ActorXml>> = RefCell::new(HashMap::new());
}

fn with_template_registry<R>(f: impl FnOnce(&TemplateRegistry) -> R) -> R {
    TEMPLATE_REGISTRY.with(|registry| f(&registry.borrow()))
}

fn with_template_registry_mut<R>(f: impl FnOnce(&mut TemplateRegistry) -> R) -> R {
    TEMPLATE_REGISTRY.with(|registry| f(&mut registry.borrow_mut()))
}

fn with_texture_template_registry<R>(f: impl FnOnce(&HashMap<String, TextureXml>) -> R) -> R {
    TEXTURE_TEMPLATE_REGISTRY.with(|registry| f(&registry.borrow()))
}

fn with_texture_template_registry_mut<R>(
    f: impl FnOnce(&mut HashMap<String, TextureXml>) -> R,
) -> R {
    TEXTURE_TEMPLATE_REGISTRY.with(|registry| f(&mut registry.borrow_mut()))
}

fn with_anim_group_template_registry<R>(
    f: impl FnOnce(&HashMap<String, AnimationGroupXml>) -> R,
) -> R {
    ANIM_GROUP_TEMPLATE_REGISTRY.with(|registry| f(&registry.borrow()))
}

fn with_anim_group_template_registry_mut<R>(
    f: impl FnOnce(&mut HashMap<String, AnimationGroupXml>) -> R,
) -> R {
    ANIM_GROUP_TEMPLATE_REGISTRY.with(|registry| f(&mut registry.borrow_mut()))
}

/// Register a template (virtual frame) in the global registry.
pub fn register_template(name: &str, widget_type: &str, frame: FrameXml, policy: TemplatePolicy) {
    register_template_with_local_source(name, widget_type, frame, None, None, policy);
}

pub fn register_template_with_local_source(
    name: &str,
    widget_type: &str,
    frame: FrameXml,
    local_source: Option<Val>,
    declaration_taint: Option<String>,
    policy: TemplatePolicy,
) {
    with_template_registry_mut(|registry| {
        let lower = name.to_ascii_lowercase();
        if policy.retain_wrath_declarations
            && retain_wrath_declaration(registry, &lower, declaration_taint.as_deref())
        {
            tracing::warn!("Duplicate virtual frame template: {}", name);
            return;
        }
        if policy.retain_wrath_declarations
            && let Some(previous) = registry.entries_ci.get(&lower)
        {
            registry.entries.remove(previous);
        }
        registry.entries.insert(
            name.to_string(),
            Arc::new(TemplateEntry {
                name: name.to_string(),
                widget_type: widget_type.to_string(),
                frame,
                local_source,
                declaration_taint,
            }),
        );
        registry.entries_ci.insert(lower, name.to_string());
        registry.chain_cache.clear();
        registry.missing_cache.clear();
        registry.lifecycle_cache.clear();
    });
}

fn retain_wrath_declaration(
    registry: &TemplateRegistry,
    lowercase_name: &str,
    incoming_taint: Option<&str>,
) -> bool {
    let Some(existing) = registry
        .entries_ci
        .get(lowercase_name)
        .and_then(|name| registry.entries.get(name))
    else {
        return false;
    };
    existing.declaration_taint.is_none() || incoming_taint.is_some()
}

pub fn register_actor_template(name: &str, actor: super::types_elements::ActorXml) {
    with_actor_template_registry_mut(|registry| {
        registry.insert(name.to_ascii_lowercase(), actor);
    });
}

pub fn get_actor_template(name: &str) -> Option<super::types_elements::ActorXml> {
    let lower = name.to_ascii_lowercase();
    with_actor_template_registry(|registry| registry.get(&lower).cloned())
}

fn with_actor_template_registry<R>(
    f: impl FnOnce(&HashMap<String, super::types_elements::ActorXml>) -> R,
) -> R {
    ACTOR_TEMPLATE_REGISTRY.with(|registry| f(&registry.borrow()))
}

fn with_actor_template_registry_mut<R>(
    f: impl FnOnce(&mut HashMap<String, super::types_elements::ActorXml>) -> R,
) -> R {
    ACTOR_TEMPLATE_REGISTRY.with(|registry| f(&mut registry.borrow_mut()))
}

/// Look up an XML template by ASCII-folded name without changing any other bytes.
pub(super) fn lookup_ascii_template<'a, T>(
    templates: &'a HashMap<String, T>,
    name: &str,
) -> Option<&'a T> {
    templates.get(&name.to_ascii_lowercase())
}

/// Test a literal child-template name without cloning its XML definition.
pub fn has_child_object_template(name: &str) -> bool {
    get_template_arc(name).is_some()
        || has_texture_template(name)
        || with_font_string_template_registry(|entries| {
            lookup_ascii_template(entries, name).is_some()
        })
        || with_anim_group_template_registry(|entries| {
            lookup_ascii_template(entries, name).is_some()
        })
        || super::animation_templates::with_animation_templates(|entries| {
            lookup_ascii_template(entries, name).is_some()
        })
}

/// Get a template by name from the registry (case-insensitive).
///
/// WoW's CreateFrame passes type names in various cases (e.g. "DROPDOWNBUTTON"
/// from Lua vs "DropdownButton" from XML). The registry stores the canonical
/// PascalCase name from the XML definition.
pub fn get_template(name: &str) -> Option<TemplateEntry> {
    get_template_arc(name).map(|entry| entry.as_ref().clone())
}

/// The name under which the registry finds a template: the exact name first, then without case.
pub fn get_registered_template_name(name: &str) -> Option<String> {
    get_template_arc(name).map(|entry| entry.name.clone())
}

/// The scope marks of a template, by its own name only: `inherits` is not followed.
pub fn get_template_scope(name: &str) -> Option<TemplateScope> {
    get_template_arc(name).map(|entry| entry.frame.template_scope)
}

fn get_template_arc(name: &str) -> Option<Arc<TemplateEntry>> {
    with_template_registry(|registry| {
        if let Some(entry) = registry.entries.get(name) {
            return Some(Arc::clone(entry));
        }
        lookup_ascii_template(&registry.entries_ci, name)
            .and_then(|canonical| registry.entries.get(canonical))
            .cloned()
    })
}

/// Template info for C_XMLUtil.GetTemplateInfo.
#[derive(Debug, Clone)]
pub struct TemplateInfo {
    pub frame_type: String,
    pub template_name: String,
    pub width: f32,
    pub height: f32,
    pub key_values: Vec<KeyValueXml>,
}

/// Get template info (type, width, height) by resolving inheritance chain.
pub fn get_template_info(name: &str) -> Option<TemplateInfo> {
    let chain = get_template_chain(name);
    if chain.is_empty() {
        return get_texture_template_info(name);
    }
    let frame_type = resolve_frame_type(&chain);
    let (width, height) = resolve_chain_size(&chain);
    let template_name = chain
        .last()
        .map(|entry| entry.name.clone())
        .unwrap_or_else(|| name.to_string());
    let key_values = collect_key_values(&chain);
    Some(TemplateInfo {
        frame_type,
        template_name,
        width,
        height,
        key_values,
    })
}

/// The name and the object type of each frame and texture template, in name order.
pub fn list_templates() -> Vec<(String, String)> {
    let mut names: Vec<String> =
        with_template_registry(|registry| registry.entries.keys().cloned().collect());
    names.extend(with_texture_template_registry(|registry| {
        registry.keys().cloned().collect::<Vec<_>>()
    }));
    names.sort_unstable();
    names.dedup();
    names
        .into_iter()
        .filter_map(|name| get_template_info(&name).map(|info| (name, info.frame_type)))
        .collect()
}

/// Resolve the frame type from an inheritance chain.
///
/// The most derived entry's widget_type wins. The chain is base-to-derived;
/// e.g. `<Button inherits="FrameTemplate">` is a Button, not a Frame.
/// However, many templates inherit from Frame-based parents without explicitly
/// redefining their type. The last entry in the chain is the template itself
/// (most derived) — use its type if non-empty, otherwise fall back to parents.
fn resolve_frame_type(chain: &[Arc<TemplateEntry>]) -> String {
    chain
        .last()
        .filter(|e| !e.widget_type.is_empty())
        .map(|e| e.widget_type.clone())
        .or_else(|| {
            chain
                .iter()
                .find(|e| !e.widget_type.is_empty())
                .map(|e| e.widget_type.clone())
        })
        .unwrap_or_else(|| "Frame".to_string())
}

/// Collect key-value pairs from all entries in the inheritance chain.
fn collect_key_values(chain: &[Arc<TemplateEntry>]) -> Vec<KeyValueXml> {
    chain
        .iter()
        .flat_map(|entry| entry.frame.all_key_values())
        .flat_map(|key_values| key_values.values.iter().cloned())
        .collect()
}

/// Resolve (width, height) across the inheritance chain.
/// Most derived entry wins. Within an entry, direct `x`/`y` attrs override `AbsDimension`.
fn resolve_chain_size(chain: &[Arc<TemplateEntry>]) -> (f32, f32) {
    let mut width: f32 = 0.0;
    let mut height: f32 = 0.0;
    for entry in chain {
        let Some(size) = entry.frame.size() else {
            continue;
        };
        if let Some(ref abs) = size.abs_dimension {
            if let Some(x) = abs.x {
                width = x;
            }
            if let Some(y) = abs.y {
                height = y;
            }
        }
        if let Some(x) = size.x {
            width = x;
        }
        if let Some(y) = size.y {
            height = y;
        }
    }
    (width, height)
}

/// Get the full inheritance chain for a template (including the template itself).
/// Returns templates in order from most base to most derived.
/// Returns Arc to avoid cloning the chain on every access.
pub fn get_template_chain(names: &str) -> Arc<Vec<Arc<TemplateEntry>>> {
    let trimmed = names.trim();
    // A declared literal name can contain whitespace that is not a list separator.
    if trimmed != names && get_template_arc(names).is_some() {
        return Arc::new(collect_chain(&[names]));
    }
    let key = trimmed.to_string();
    if key.is_empty() {
        return Arc::new(Vec::new());
    }

    if let Some(cached) = with_template_registry(|registry| registry.chain_cache.get(&key).cloned())
    {
        return cached;
    }

    let names = listed_templates(&key);
    let chain = Arc::new(collect_chain(&names));
    let missing = find_missing_templates(&names, &chain);
    with_template_registry_mut(|registry| {
        if !missing.is_empty() {
            registry
                .missing_cache
                .insert(key.clone(), Arc::new(missing));
        }
        registry.chain_cache.insert(key, Arc::clone(&chain));
    });
    chain
}

fn find_missing_templates(names: &[&str], chain: &[Arc<TemplateEntry>]) -> Vec<MissingTemplate> {
    let is_missing =
        |name: &&str| !name.starts_with(BEING_APPLIED) && !has_child_object_template(name);
    let missing = |name: &str, owner: Option<&Arc<TemplateEntry>>| MissingTemplate {
        name: name.to_string(),
        owner: owner.cloned(),
    };
    let listed = names.iter().copied().filter(is_missing);
    let mut found: Vec<_> = listed.map(|name| missing(name, None)).collect();
    for entry in chain {
        let inherits = entry.frame.inherits.as_deref().unwrap_or_default();
        let parents = split_names(inherits).filter(is_missing);
        found.extend(parents.map(|name| missing(name, Some(entry))));
    }
    found
}

/// The warnings of the client for the unknown names that the list `names` reaches. `prefix` is
/// the place of the list itself. VERIFIED (clean-room answer 682) on Retail and Forever.
pub fn missing_template_warnings(names: &str, prefix: Option<&str>) -> Vec<String> {
    let key = names.trim();
    // This fills the cache of the missing names.
    get_template_chain(key);
    let missing = with_template_registry(|registry| registry.missing_cache.get(key).cloned());
    let message = |template: &MissingTemplate| {
        let prefix = match &template.owner {
            Some(owner) => owner.frame.inherited_node_prefix.as_deref(),
            None => prefix,
        };
        let prefix = prefix.unwrap_or_default();
        format!("{prefix}Couldn't find inherited node: {}", template.name)
    };
    missing.map_or_else(Vec::new, |missing| missing.iter().map(message).collect())
}

/// The `parent` that the templates of a list give: from left to right, each before its own
/// templates, and the first one found wins (clean-room answer 475 Q4).
fn get_inherited_parent(names: &str) -> Option<String> {
    // The cached chain answers the common case, no parent at all, with one lookup.
    let chain = get_template_chain(names);
    let any_parent = chain.iter().any(|entry| entry.frame.parent.is_some());
    any_parent
        .then(|| find_inherited_parent(names, &mut HashSet::new()))
        .flatten()
}

/// The `parent` of the element, else the one of its templates. It also replaces the enclosing
/// frame of a child element (answer 475 Q4).
pub fn resolve_frame_parent(frame: &FrameXml) -> Option<String> {
    let own = frame.parent.clone();
    own.or_else(|| get_inherited_parent(frame.inherits.as_deref()?))
}

fn find_inherited_parent(names: &str, visited: &mut HashSet<String>) -> Option<String> {
    listed_templates(names).into_iter().find_map(|name| {
        let entry = get_template_arc(name)?;
        if !visited.insert(entry.name.clone()) {
            return None;
        }
        let own = entry.frame.parent.clone();
        own.or_else(|| find_inherited_parent(entry.frame.inherits.as_deref()?, visited))
    })
}

/// Collect the templates of a list. A repeated name applies at its last position.
fn collect_chain(names: &[&str]) -> Vec<Arc<TemplateEntry>> {
    let mut chain: Vec<Arc<TemplateEntry>> = Vec::new();
    walk_templates(names, &mut |entry, _| {
        chain.retain(|earlier| earlier.name != entry.name);
        chain.push(Arc::clone(entry));
    });
    chain
}

/// The templates that are being applied while the content of `target` is applied for the list
/// `names`: `target` and the templates through which the list reaches it.
pub fn get_open_templates(names: &str, target: &str) -> Vec<String> {
    let mut open = Vec::new();
    walk_templates(&listed_templates(names), &mut |entry, path| {
        if entry.name == target {
            open = path.to_vec();
        }
    });
    open
}

/// Marks a name in a template list as already being applied. XML text cannot contain NUL.
const BEING_APPLIED: char = '\0';

/// The list `names` for a frame that is made while the templates `open` are being applied: a walk
/// through the list skips them as it skips a loop.
pub fn list_without_open_templates(names: &str, open: &[String]) -> String {
    let mut list: String = open
        .iter()
        .map(|name| format!("{BEING_APPLIED}{name},"))
        .collect();
    list.push_str(names);
    list
}

fn listed_templates(names: &str) -> Vec<&str> {
    // A declared literal name can contain whitespace that is not a list separator.
    if names.trim() != names && get_template_arc(names).is_some() {
        return vec![names];
    }
    split_names(names).collect()
}

fn split_names(names: &str) -> impl Iterator<Item = &str> {
    names
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
}

/// Receives a template and the names from the list entry down to that template.
type TemplateVisitor<'a> = dyn FnMut(&Arc<TemplateEntry>, &[String]) + 'a;

/// Visit the templates of a list in the order of their application, base first.
fn walk_templates(names: &[&str], visit: &mut TemplateVisitor<'_>) {
    let (open, names): (Vec<&str>, Vec<&str>) = names
        .iter()
        .partition(|name| name.starts_with(BEING_APPLIED));
    let mut path: Vec<String> = open
        .iter()
        .map(|name| name.trim_start_matches(BEING_APPLIED).to_string())
        .collect();
    let mut visited = HashSet::new();
    for name in names {
        visited.retain(|earlier: &String| !earlier.eq_ignore_ascii_case(name));
        walk_template(name, &mut path, &mut visited, visit);
    }
}

/// Get cached lifecycle flags (OnLoad, OnShow) for a template inheritance chain.
pub fn get_template_lifecycle_flags(names: &str) -> (bool, bool) {
    let key = names.trim().to_string();
    if key.is_empty() {
        return (false, false);
    }

    if let Some(cached) =
        with_template_registry(|registry| registry.lifecycle_cache.get(&key).copied())
    {
        return cached;
    }

    let chain = get_template_chain(&key);
    let mut on_load = false;
    let mut on_show = false;
    for entry in chain.iter() {
        let Some(scripts) = entry.frame.scripts_merged() else {
            continue;
        };
        on_load |= !scripts.on_load.is_empty();
        on_show |= !scripts.on_show.is_empty();
        if on_load && on_show {
            break;
        }
    }

    let flags = (on_load, on_show);
    with_template_registry_mut(|registry| {
        registry.lifecycle_cache.insert(key, flags);
    });
    flags
}

/// A template that is reached again while it is being applied is skipped, and the client logs it.
/// VERIFIED (request 438); no `LUA_WARNING` for it is known.
fn walk_template(
    name: &str,
    path: &mut Vec<String>,
    visited: &mut HashSet<String>,
    visit: &mut TemplateVisitor<'_>,
) {
    let Some(entry) = get_template_arc(name) else {
        return;
    };
    if path.contains(&entry.name) {
        eprintln!("Recursively inherited node: {name}");
        return;
    }
    if !visited.insert(entry.name.clone()) {
        return;
    }
    path.push(entry.name.clone());
    for parent in split_names(entry.frame.inherits.as_deref().unwrap_or_default()) {
        walk_template(parent, path, visited, visit);
    }
    visit(&entry, path);
    path.pop();
}

/// Register synthetic templates for C++ intrinsic frame types.
///
/// WoW has several frame types built into the C++ engine that don't have XML
/// definitions in the extracted Interface files. They behave as templates that
/// inherit from a base template and apply a mixin. Register them so the
/// template chain resolution and CreateFrame can find them.
pub fn register_intrinsic_templates(policy: TemplatePolicy) {
    register_intrinsic_frame_templates(policy);
    register_button_frame_template(policy);
}

struct IntrinsicFrameTemplate {
    name: &'static str,
    widget_type: &'static str,
    inherits: &'static str,
    mixin: &'static str,
}

fn register_intrinsic_frame_templates(policy: TemplatePolicy) {
    for spec in intrinsic_frame_templates() {
        register_intrinsic_frame_template(spec, policy);
    }
}

fn intrinsic_frame_templates() -> &'static [IntrinsicFrameTemplate] {
    &[
        IntrinsicFrameTemplate {
            name: "WoWScrollBoxList",
            widget_type: "Frame",
            inherits: "ScrollBoxBaseTemplate",
            mixin: "ScrollBoxListMixin",
        },
        IntrinsicFrameTemplate {
            name: "WoWScrollBox",
            widget_type: "Frame",
            inherits: "ScrollBoxBaseTemplate",
            mixin: "ScrollBoxBaseMixin",
        },
        IntrinsicFrameTemplate {
            name: "WoWTrimScrollBar",
            widget_type: "EventFrame",
            inherits: "WowTrimScrollBarTemplate",
            mixin: "",
        },
        IntrinsicFrameTemplate {
            name: "UIThemeContainerFrame",
            widget_type: "Frame",
            inherits: "",
            mixin: "UIThemeContainerMixin",
        },
    ]
}

fn register_intrinsic_frame_template(spec: &IntrinsicFrameTemplate, policy: TemplatePolicy) {
    register_template(
        spec.name,
        spec.widget_type,
        intrinsic_frame_xml(spec),
        policy,
    );
}

fn intrinsic_frame_xml(spec: &IntrinsicFrameTemplate) -> FrameXml {
    FrameXml {
        inherits: Some(spec.inherits.to_string()),
        mixin: intrinsic_mixin(spec.mixin),
        is_virtual: Some(true),
        ..Default::default()
    }
}

fn intrinsic_mixin(mixin: &str) -> Option<String> {
    if mixin.is_empty() {
        None
    } else {
        Some(mixin.to_string())
    }
}

fn register_button_frame_template(policy: TemplatePolicy) {
    register_template(
        "ButtonFrameTemplate",
        "Frame",
        button_frame_template_xml(),
        policy,
    );
}

fn button_frame_template_xml() -> FrameXml {
    FrameXml {
        is_virtual: Some(true),
        children: vec![button_frame_inset_child()],
        ..Default::default()
    }
}

fn button_frame_inset_child() -> FrameChildElement {
    FrameChildElement::Frame(FrameXml {
        name: Some("$parentInset".to_string()),
        parent_key: Some("Inset".to_string()),
        inherits: Some("InsetFrameTemplate".to_string()),
        ..Default::default()
    })
}

/// Clear the template registry (useful for testing).
pub fn clear_templates() {
    with_template_registry_mut(|registry| {
        registry.entries.clear();
        registry.entries_ci.clear();
        registry.chain_cache.clear();
        registry.missing_cache.clear();
        registry.lifecycle_cache.clear();
    });

    with_texture_template_registry_mut(|registry| registry.clear());
    with_anim_group_template_registry_mut(|registry| registry.clear());
    super::animation_templates::clear_animation_templates();
    with_font_string_template_registry_mut(|registry| registry.clear());
    with_actor_template_registry_mut(|registry| registry.clear());
}

// ---------------------------------------------------------------------------
// Texture template registry (virtual textures with mixin/inherits)
// ---------------------------------------------------------------------------

use super::types_animation::AnimationGroupXml;
use super::types_elements::{FontStringXml, ParentLink, TextureXml};

fn with_font_string_template_registry<R>(
    f: impl FnOnce(&HashMap<String, FontStringXml>) -> R,
) -> R {
    FONT_STRING_TEMPLATE_REGISTRY.with(|registry| f(&registry.borrow()))
}

fn with_font_string_template_registry_mut<R>(
    f: impl FnOnce(&mut HashMap<String, FontStringXml>) -> R,
) -> R {
    FONT_STRING_TEMPLATE_REGISTRY.with(|registry| f(&mut registry.borrow_mut()))
}

/// Register a virtual `<FontString>` template (e.g.
/// `UserScaledFontStringTemplate` from Blizzard_AccessibilityTemplates).
///
/// FontStrings live in their own registry rather than the unified
/// `TemplateRegistry` (which only holds `FrameXml`) so the inherits-chain
/// walker can keep its frame-vs-fontstring shape distinction.
pub fn register_font_string_template(name: &str, fontstring: FontStringXml) {
    with_font_string_template_registry_mut(|registry| {
        registry.insert(name.to_ascii_lowercase(), fontstring);
    });
}

/// Get a virtual `<FontString>` template by name. Returns `None` when the
/// name is unknown — callers should treat this as the inherits-chain
/// terminator for FontString instances.
pub fn get_font_string_template(name: &str) -> Option<FontStringXml> {
    with_font_string_template_registry(|registry| lookup_ascii_template(registry, name).cloned())
}

/// Register a virtual texture template.
pub fn register_texture_template(name: &str, texture: TextureXml) {
    with_texture_template_registry_mut(|registry| {
        registry.insert(name.to_ascii_lowercase(), texture);
    });
}

pub fn has_texture_template(name: &str) -> bool {
    with_texture_template_registry(|registry| lookup_ascii_template(registry, name).is_some())
}

pub fn get_texture_template(name: &str) -> Option<TextureXml> {
    with_texture_template_registry(|registry| lookup_ascii_template(registry, name).cloned())
}

fn get_texture_template_info(name: &str) -> Option<TemplateInfo> {
    let template = get_texture_template(name)?;
    let texture = resolve_texture_inheritance(&template);
    let size = texture.size.as_ref();
    let key_values = texture
        .key_values
        .iter()
        .flat_map(|values| values.values.iter().cloned())
        .collect();
    Some(TemplateInfo {
        frame_type: "Texture".to_string(),
        template_name: name.to_string(),
        width: size.and_then(|size| size.x).unwrap_or(0.0),
        height: size.and_then(|size| size.y).unwrap_or(0.0),
        key_values,
    })
}

pub fn get_texture_template_size(name: &str) -> Option<(f32, f32)> {
    with_texture_template_registry(|registry| {
        let tex = lookup_ascii_template(registry, name)?;
        let size = tex.size.as_ref()?;
        let w = size.x.unwrap_or(0.0);
        let h = size.y.unwrap_or(0.0);
        if w > 0.0 && h > 0.0 {
            Some((w, h))
        } else {
            None
        }
    })
}

/// Resolve texture inheritance: apply the nodes of all templates, each after its own templates,
/// and then the element. A later value wins; points, scripts, animations, key values and
/// parent links of every node stay.
pub fn resolve_texture_inheritance(texture: &TextureXml) -> TextureXml {
    let templates = texture_templates(texture);
    let mut merged = merge_texture_template_chain(texture, &templates);
    let mut points = RegionPoints::default();
    merged.parent_links = Vec::new();
    for node in templates.iter().chain([texture]) {
        points.add_node(node.anchors.as_ref(), node.set_all_points);
        merged.parent_links.push(node.parent_link());
    }
    merged.set_all_points = points.fills_parent.then_some(true);
    merged.anchors = points.anchors;
    merged
}

/// The points that the nodes of one region give, bases first (clean-room answer 475, Q1).
/// The fill comes before the anchors; a later anchor replaces the same point.
#[derive(Debug, Default)]
struct RegionPoints {
    fills_parent: bool,
    anchors: Option<AnchorsXml>,
}

impl RegionPoints {
    fn add_node(&mut self, anchors: Option<&AnchorsXml>, set_all_points: Option<bool>) {
        if let Some(own) = anchors {
            match &mut self.anchors {
                Some(earlier) => earlier.anchors.extend(own.anchors.iter().cloned()),
                None => self.anchors = Some(own.clone()),
            }
        } else if set_all_points == Some(true) {
            self.fills_parent = true;
            self.anchors = None;
        }
    }
}

/// A FontString with the content of all its templates.
#[derive(Debug, Clone)]
pub struct ResolvedFontString {
    /// The element with the text, sizes, state, points, key values and animations of all nodes.
    /// The font style stays that of the element: the creator applies the style of the templates.
    pub element: FontStringXml,
    pub template_mixins: Vec<String>,
    /// The links of all nodes, bases first.
    pub parent_links: Vec<ParentLink>,
    /// The `<Scripts>` of all nodes, bases first.
    pub scripts: Vec<ScriptsXml>,
    /// Inherited names that are neither a Font object nor a template.
    pub missing_templates: Vec<String>,
    /// Font objects after the first one of the same list.
    pub ignored_fonts: Vec<String>,
}

/// Resolve FontString inheritance (clean-room answer 477, Q2). `inherits` is a comma list; each
/// name is first a Font object, then a template. The nodes apply bases first.
pub fn resolve_font_string_inheritance(
    font_string: &FontStringXml,
    is_font: &mut dyn FnMut(&str) -> bool,
) -> ResolvedFontString {
    let mut bases = FontStringBases::new(is_font);
    bases.add_bases_of(font_string);
    bases.resolve(font_string)
}

/// The content of one template and its own templates. The name is literal, not a list.
pub fn resolve_font_string_template(
    name: &str,
    is_font: &mut dyn FnMut(&str) -> bool,
) -> ResolvedFontString {
    let mut bases = FontStringBases::new(is_font);
    bases.add_template(name);
    bases.resolve(&FontStringXml::default())
}

struct FontStringBases<'a> {
    is_font: &'a mut dyn FnMut(&str) -> bool,
    /// The templates whose bases are being added. A name in it is a cycle.
    path: Vec<String>,
    templates: Vec<FontStringXml>,
    missing: Vec<String>,
    ignored_fonts: Vec<String>,
}

impl<'a> FontStringBases<'a> {
    fn new(is_font: &'a mut dyn FnMut(&str) -> bool) -> Self {
        Self {
            is_font,
            path: Vec::new(),
            templates: Vec::new(),
            missing: Vec::new(),
            ignored_fonts: Vec::new(),
        }
    }

    /// `font_string` with the content of the collected templates.
    fn resolve(self, font_string: &FontStringXml) -> ResolvedFontString {
        let templates = self.templates;
        let mut template_mixins = Vec::new();
        let mut seen_mixins = HashSet::new();
        for node in &templates {
            append_unique_mixins(
                &mut template_mixins,
                &mut seen_mixins,
                node.mixin.as_deref(),
            );
        }
        let nodes = || templates.iter().chain([font_string]);
        ResolvedFontString {
            element: merge_font_string_content(font_string, &templates),
            template_mixins,
            parent_links: nodes().map(FontStringXml::parent_link).collect(),
            scripts: nodes().filter_map(|node| node.scripts.clone()).collect(),
            missing_templates: self.missing,
            ignored_fonts: self.ignored_fonts,
        }
    }

    fn add_bases_of(&mut self, node: &FontStringXml) {
        let mut has_font = false;
        for name in xml_template_names(node.inherits.as_deref()) {
            if (self.is_font)(name) {
                if std::mem::replace(&mut has_font, true) {
                    self.ignored_fonts.push(name.to_string());
                }
            } else {
                self.add_template(name);
            }
        }
    }

    /// Every name loads completely, also a base that two names of a list share (clean-room answer
    /// 478, Q1).
    fn add_template(&mut self, name: &str) {
        let key = name.to_ascii_lowercase();
        if self.path.contains(&key) {
            return;
        }
        if let Some(template) = get_font_string_template(name) {
            self.path.push(key);
            self.add_bases_of(&template);
            self.path.pop();
            self.templates.push(template);
        } else if !has_child_object_template(name) {
            self.missing.push(name.to_string());
        }
    }
}

fn merge_font_string_content(own: &FontStringXml, templates: &[FontStringXml]) -> FontStringXml {
    let mut merged = own.clone();
    let mut points = RegionPoints::default();
    let mut key_values = Vec::new();
    let mut animations = Vec::new();
    merged.size.clear();
    for node in templates.iter().chain([own]) {
        points.add_node(node.anchors.as_ref(), node.set_all_points);
        merged.size.extend(node.size.last().cloned());
        key_values.extend(node.key_values.iter().flat_map(|own| own.values.clone()));
        animations.extend(
            node.animations
                .iter()
                .flat_map(|own| own.animations.clone()),
        );
    }
    for template in templates.iter().rev() {
        merged.text = merged.text.or_else(|| template.text.clone());
        merged.hidden = merged.hidden.or(template.hidden);
        merged.alpha = merged.alpha.or(template.alpha);
        merged.non_space_wrap = merged.non_space_wrap.or(template.non_space_wrap);
        merged.ignore_parent_alpha = merged.ignore_parent_alpha.or(template.ignore_parent_alpha);
        merged.ignore_parent_scale = merged.ignore_parent_scale.or(template.ignore_parent_scale);
        merged.collapses_layout = merged.collapses_layout.or(template.collapses_layout);
        merged.round_layout_to_nearest_pixel = merged
            .round_layout_to_nearest_pixel
            .or(template.round_layout_to_nearest_pixel);
    }
    merged.set_all_points = points.fills_parent.then_some(true);
    merged.anchors = points.anchors;
    merged.key_values = Some(KeyValuesXml { values: key_values });
    merged.animations = Some(AnimationsXml { animations });
    merged
}

/// The inherited name that no template has, at any level of the chain of `texture`.
pub fn missing_texture_template(texture: &TextureXml) -> Option<String> {
    let templates = texture_templates(texture);
    let inherits = templates.first().unwrap_or(texture).inherits.clone()?;
    (!inherits.is_empty() && !has_child_object_template(&inherits)).then_some(inherits)
}

/// The nodes that apply before `texture`, in order. `inherits` of a texture is one name; it is not
/// split at commas (clean-room answer 477, Q2). A template that is already in the chain ends it.
fn texture_templates(texture: &TextureXml) -> Vec<TextureXml> {
    let mut chain: Vec<TextureXml> = Vec::new();
    let mut names = HashSet::new();
    with_texture_template_registry(|registry| {
        let mut inherits = texture.inherits.as_deref();
        while let Some(name) = inherits
            && names.insert(name.to_ascii_lowercase())
            && let Some(template) = lookup_ascii_template(registry, name)
        {
            chain.push(template.clone());
            inherits = template.inherits.as_deref();
        }
    });
    chain.reverse();
    chain
}

fn merge_texture_template_chain(texture: &TextureXml, templates: &[TextureXml]) -> TextureXml {
    let Some((base, derived)) = templates.split_first() else {
        return texture.clone();
    };
    let mut merged = base.clone();
    for template in derived {
        merge_texture_fields(&mut merged, template);
    }
    merge_texture_fields(&mut merged, texture);

    merged.name = texture.name.clone();
    merged.is_virtual = texture.is_virtual;
    merged.inherits = texture.inherits.clone();
    merged.masked_textures = texture.masked_textures.clone();
    merged
}

/// Overlay `src` fields onto `dst` where `src` has a value.
fn merge_texture_fields(dst: &mut TextureXml, src: &TextureXml) {
    macro_rules! merge_opt {
        ($field:ident) => {
            if src.$field.is_some() {
                dst.$field = src.$field.clone();
            }
        };
    }
    merge_opt!(file);
    merge_opt!(vector_file);
    merge_opt!(atlas);
    merge_opt!(use_atlas_size);
    merge_opt!(tex_coords);
    merge_opt!(radial_progress_bar);
    merge_opt!(size);
    merge_opt!(color);
    merge_opt!(gradient);
    merge_opt!(texel_snapping_bias);
    merge_opt!(snap_to_pixel_grid);
    merge_opt!(ignore_parent_alpha);
    merge_opt!(ignore_parent_scale);
    merge_opt!(collapses_layout);
    merge_opt!(round_layout_to_nearest_pixel);
    merge_opt!(horiz_tile);
    merge_opt!(vert_tile);
    merge_opt!(h_wrap_mode);
    merge_opt!(v_wrap_mode);
    merge_opt!(mask);
    merge_opt!(thickness);
    merge_opt!(hidden);
    merge_opt!(alpha);
    merge_opt!(desaturated);
    merge_opt!(rotation);
    merge_opt!(scale);
    merge_opt!(parent_key);
    merge_opt!(parent_array);
    merge_opt!(start_anchor);
    merge_opt!(end_anchor);
    merge_opt!(mixin);
    merge_texture_key_values(dst, src);
    merge_texture_blend_mode(dst, src);
    merge_texture_scripts(dst, src);
    if let Some(own) = &src.animations {
        let inherited = dst.animations.get_or_insert_default();
        inherited.animations.extend(own.animations.iter().cloned());
    }
}

fn merge_texture_scripts(dst: &mut TextureXml, src: &TextureXml) {
    let Some(own) = &src.scripts else {
        return;
    };
    match &mut dst.scripts {
        Some(inherited) => inherited.merge_from(own),
        None => dst.scripts = Some(own.clone()),
    }
}

fn merge_texture_key_values(dst: &mut TextureXml, src: &TextureXml) {
    let Some(values) = &src.key_values else {
        return;
    };
    match &mut dst.key_values {
        Some(inherited) => inherited.values.extend(values.values.iter().cloned()),
        None => dst.key_values = Some(values.clone()),
    }
}

fn merge_texture_blend_mode(dst: &mut TextureXml, src: &TextureXml) {
    let Some(mode) = src.effective_blend_mode() else {
        return;
    };
    let mode = mode.to_string();
    dst.alpha_mode = Some(mode.clone());
    dst.blend_mode = Some(mode);
}

/// Collect all mixins for a texture by resolving its `inherits` chain.
pub fn collect_texture_mixins(texture: &TextureXml) -> Vec<String> {
    let templates = texture_templates(texture);
    let mut mixins = Vec::new();
    let mut seen_mixins = HashSet::new();
    for node in templates.iter().chain([texture]) {
        append_unique_mixins(&mut mixins, &mut seen_mixins, node.mixin.as_deref());
    }
    mixins
}

// ---------------------------------------------------------------------------
// AnimationGroup template registry (virtual animation groups with mixin)
// ---------------------------------------------------------------------------

/// Register a virtual AnimationGroup template.
pub fn register_anim_group_template(name: &str, anim_group: AnimationGroupXml) {
    with_anim_group_template_registry_mut(|registry| {
        registry.insert(name.to_ascii_lowercase(), anim_group);
    });
}

pub fn get_anim_group_template(name: &str) -> Option<AnimationGroupXml> {
    with_anim_group_template_registry(|registry| lookup_ascii_template(registry, name).cloned())
}

/// Resolve group inheritance: apply the nodes of all templates, each after its own templates, and
/// then the element. A later looping mode and final alpha win; parent links, mixins, scripts, key
/// values and animations of every node stay (clean-room answer 478, Q1).
pub fn resolve_anim_group_inheritance(group: &AnimationGroupXml) -> AnimationGroupXml {
    let mut merged = AnimationGroupXml::default();
    let mut nodes = Vec::new();
    let missing = &mut merged.missing_templates;
    add_anim_group_templates(group, &mut nodes, missing, &mut Vec::new());
    nodes.push(group.clone());
    let mut mixins = Vec::new();
    let mut seen_mixins = HashSet::new();
    for node in nodes {
        append_unique_mixins(&mut mixins, &mut seen_mixins, node.mixin.as_deref());
        merged.parent_links.push(ParentLink {
            key: node.parent_key,
            array: node.parent_array,
        });
        let looping = node.looping.filter(|mode| is_looping_mode(mode));
        merged.looping = looping.or(merged.looping);
        merged.set_to_final_alpha = node.set_to_final_alpha.or(merged.set_to_final_alpha);
        merged.elements.extend(node.elements);
    }
    merged.name = group.name.clone();
    merged.is_virtual = group.is_virtual;
    merged.inherits = group.inherits.clone();
    merged.mixin = (!mixins.is_empty()).then(|| mixins.join(","));
    merged
}

/// The XML check reports any other value; the earlier mode stays.
fn is_looping_mode(mode: &str) -> bool {
    ["NONE", "REPEAT", "BOUNCE"]
        .iter()
        .any(|known| known.eq_ignore_ascii_case(mode))
}

/// `inherits` of a group is a list with commas and spaces between the names. Every name loads
/// completely, also a base that two names share; a name in `path` is a cycle.
fn add_anim_group_templates(
    node: &AnimationGroupXml,
    nodes: &mut Vec<AnimationGroupXml>,
    missing: &mut Vec<String>,
    path: &mut Vec<String>,
) {
    let names = node.inherits.iter().flat_map(|list| list.split([',', ' ']));
    for name in names.filter(|name| !name.is_empty()) {
        let key = name.to_ascii_lowercase();
        if path.contains(&key) {
            continue;
        }
        if let Some(template) = get_anim_group_template(name) {
            path.push(key);
            add_anim_group_templates(&template, nodes, missing, path);
            path.pop();
            nodes.push(template);
        } else {
            missing.push(name.to_string());
        }
    }
}

/// Parse an XML inheritance list, not a Lua factory's literal name.
pub fn xml_template_names(inherits: Option<&str>) -> impl Iterator<Item = &str> + Clone {
    inherits
        .into_iter()
        .flat_map(|names| names.split(',').map(str::trim))
        .filter(|name| !name.is_empty())
}

/// Append unique mixin names from a comma-separated string.
pub(super) fn append_unique_mixins(
    mixins: &mut Vec<String>,
    seen_mixins: &mut HashSet<String>,
    attr: Option<&str>,
) {
    let Some(attr) = attr else { return };
    for name in attr.split(',').map(|s| s.trim()) {
        if !name.is_empty() && seen_mixins.insert(name.to_string()) {
            mixins.push(name.to_string());
        }
    }
}
