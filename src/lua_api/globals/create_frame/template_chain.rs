//! Runtime template chain application: applies XML template inheritance to
//! frames created via `CreateFrame("Frame", name, parent, "TemplateName")`.

mod attributes;
mod builders;
mod fast_types;
#[cfg(test)]
mod gc_root_tests;
mod parser;
mod runtime;
mod runtime_loader_effects;
mod runtime_synthetic_children;

pub(super) use fast_types::{FastHandlerRef, FastLiteralValue, FastScriptInstall};

use super::helpers::{
    append_parent_array_entry, apply_frame_mixin_with_partitions, apply_frame_mixins,
    resolve_global_path, resolve_local_template_path, resolve_xml_global,
};
use super::template_use::{list_without_templates_in_use, with_template_in_use};
use crate::loader::stack_taint::with_source;
use crate::lua_api::frame::methods::widgets::find_health_bar;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, create_string, frame_ref, table_get,
};
use crate::xml::values::XmlValue;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use rustc_hash::FxHashSet;
use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

#[derive(Clone, Copy)]
enum RuntimeTemplateOverrides<'a> {
    None,
    Frame(&'a crate::xml::FrameXml),
    Initializer(Val),
    Options(super::InitialFrameFlags),
    /// Child frame of a template: its own node and the `$parent` text of its name.
    Child(&'a crate::xml::FrameXml, &'a str),
}

// ---------------------------------------------------------------------------
// Public entry point
// ---------------------------------------------------------------------------

pub(crate) fn unknown_child_template(name: &str) -> rilua::LuaError {
    rilua::runtime_error(format!("unknown template {name}"))
}

pub(crate) fn validate_optional_child_template<'a>(
    state: &mut LuaState,
    name: Option<&'a str>,
) -> LuaResult<Option<&'a str>> {
    let Some(name) = name else {
        return Ok(None);
    };
    if crate::xml::has_child_object_template(name) || has_named_font_global(state, name) {
        Ok(Some(name))
    } else {
        Err(unknown_child_template(name))
    }
}

pub(crate) fn has_named_font_global(state: &mut LuaState, name: &str) -> bool {
    let global = Val::Table(state.global);
    let candidate = crate::lua_api::methods::table_get(state, global, name);
    matches!(candidate, Val::Table(_))
        && !matches!(
            crate::lua_api::methods::table_get(state, candidate, "__name"),
            Val::Nil
        )
}

pub(crate) fn apply_child_object_template(
    state: &mut LuaState,
    child_id: u64,
    name: &str,
) -> LuaResult<()> {
    let chain = crate::xml::get_template_chain(name);
    for entry in chain.iter() {
        with_template_source(state, entry, |state| {
            apply_frame_mixins(state, child_id, entry.frame.combined_mixin().as_deref())?;
            apply_template_key_values(state, child_id, entry.frame.all_key_values());
            Ok(())
        })?;
    }
    Ok(())
}

pub(crate) fn apply_runtime_template_chain(
    state: &mut LuaState,
    frame_id: u64,
    inherits: Option<&str>,
    fire_on_load: bool,
) -> LuaResult<()> {
    let overrides = RuntimeTemplateOverrides::None;
    apply_runtime_template_chain_impl(state, frame_id, inherits, fire_on_load, overrides)
}

/// Apply the chain of a template child and the data of its own node. `name_parent` is the
/// `$parent` text of its name.
fn apply_child_template_chain(
    state: &mut LuaState,
    child_id: u64,
    frame: &crate::xml::FrameXml,
    inherits: Option<&str>,
    name_parent: &str,
) -> LuaResult<()> {
    let overrides = RuntimeTemplateOverrides::Child(frame, name_parent);
    apply_runtime_template_chain_impl(state, child_id, inherits, false, overrides)
}

pub(crate) fn replay_runtime_template_parent_links(
    state: &mut LuaState,
    frame_id: u64,
    inherits: Option<&str>,
) -> LuaResult<()> {
    let Some(inherits) = inherits.filter(|value| !value.trim().is_empty()) else {
        return Ok(());
    };
    let chain = crate::xml::get_template_chain(inherits);
    if chain.is_empty() {
        return Ok(());
    }
    apply_template_parent_links(state, frame_id, &chain)
}

pub(crate) fn fire_template_on_load(state: &mut LuaState, frame_id: u64) -> LuaResult<()> {
    runtime::fire_frame_on_load_reporting_errors(state, frame_id)
}

pub(crate) use runtime_synthetic_children::ensure_runtime_slider_children;

pub(crate) fn apply_runtime_template_chain_with_frame_overrides(
    state: &mut LuaState,
    frame_id: u64,
    inherits: Option<&str>,
    fire_on_load: bool,
    frame: &crate::xml::FrameXml,
) -> LuaResult<()> {
    let overrides = RuntimeTemplateOverrides::Frame(frame);
    apply_runtime_template_chain_impl(state, frame_id, inherits, fire_on_load, overrides)
}

pub(super) fn apply_runtime_template_chain_with_initializer(
    state: &mut LuaState,
    frame_id: u64,
    inherits: Option<&str>,
    fire_on_load: bool,
    initializer: Val,
    initial_flags: Option<super::InitialFrameFlags>,
) -> LuaResult<()> {
    let overrides = match (initial_flags, initializer) {
        (Some(flags), _) => RuntimeTemplateOverrides::Options(flags),
        (None, Val::Function(_)) => RuntimeTemplateOverrides::Initializer(initializer),
        _ => RuntimeTemplateOverrides::None,
    };
    apply_runtime_template_chain_impl(state, frame_id, inherits, fire_on_load, overrides)
}

fn apply_runtime_template_chain_impl(
    state: &mut LuaState,
    frame_id: u64,
    inherits: Option<&str>,
    fire_on_load: bool,
    overrides: RuntimeTemplateOverrides<'_>,
) -> LuaResult<()> {
    let inherits = inherits.unwrap_or("");
    let chain = crate::xml::get_template_chain(inherits);
    if chain.is_empty() {
        apply_own_node_data(state, frame_id, overrides)?;
        find_health_bar(&mut *borrow_state_mut(state)?, frame_id);
        return apply_options_hidden(state, frame_id, overrides);
    }
    let list: Rc<str> = Rc::from(inherits);
    let state_rc = sim_state_rc(state)?;
    let frame_name = template_substitution_name(state, frame_id)?;
    apply_template_parent_links(state, frame_id, &chain)?;
    // As in the client (answer 446): the data of all nodes, the element last, then the scripts,
    // so that a script `method` of a template finds the last mixin.
    apply_chain_data(state, frame_id, &chain)?;
    apply_own_node_data(state, frame_id, overrides)?;
    apply_chain_scripts(state, &state_rc, frame_id, &chain)?;
    runtime::apply_template_widget_properties(&state_rc, frame_id, inherits);
    let name_parent = anchor_name_parent(state, frame_id, overrides)?;
    let names = (&*frame_name, &*name_parent);
    apply_template_nodes(state, &state_rc, frame_id, names, &list, &chain)?;
    // Animations, bar and thumb textures follow all entries, and
    // the key repair needs the regions of every entry.
    apply_runtime_template_loader_effects(state, frame_id, inherits, &frame_name, &chain)?;
    apply_options_hidden(state, frame_id, overrides)?;
    finalize_template_frame(state, frame_id, fire_on_load, overrides)
}

/// Apply the data of the element itself: mixins, then key values. Its attributes and flags are
/// properties, which follow the templates.
fn apply_own_node_data(
    state: &mut LuaState,
    frame_id: u64,
    overrides: RuntimeTemplateOverrides<'_>,
) -> LuaResult<()> {
    match overrides {
        RuntimeTemplateOverrides::None => Ok(()),
        RuntimeTemplateOverrides::Options(flags) => flags.apply_forbidden(state, frame_id),
        RuntimeTemplateOverrides::Frame(frame) | RuntimeTemplateOverrides::Child(frame, _) => {
            crate::lua_api::frame::methods::forbidden_aspects::apply_xml_forbidden_aspects(
                state, frame_id, frame,
            )?;
            apply_template_partition_marker(state, frame_id, frame);
            apply_frame_mixins(state, frame_id, frame.combined_mixin().as_deref())?;
            apply_node_tables(state, frame_id, frame)
        }
        RuntimeTemplateOverrides::Initializer(initializer) => {
            let frame = frame_ref(state, frame_id)?;
            crate::lua_api::script_helpers::call_void_function_state(state, initializer, &[frame])
                .map_err(rilua::runtime_error)
        }
    }
}

fn apply_options_hidden(
    state: &mut LuaState,
    frame_id: u64,
    overrides: RuntimeTemplateOverrides<'_>,
) -> LuaResult<()> {
    match overrides {
        RuntimeTemplateOverrides::Options(flags) => flags.apply_hidden(state, frame_id),
        _ => Ok(()),
    }
}

/// `$parent` text for the anchors of the frame itself: the one that named it.
fn anchor_name_parent<'a>(
    state: &LuaState,
    frame_id: u64,
    overrides: RuntimeTemplateOverrides<'a>,
) -> LuaResult<Cow<'a, str>> {
    if let RuntimeTemplateOverrides::Child(_, name_parent) = overrides {
        return Ok(Cow::Borrowed(name_parent));
    }
    let sim = borrow_state(state)?;
    let parent_id = super::naming_parent(&sim, frame_id);
    Ok(super::expand_parent_name(&sim, parent_id, "$parent"))
}

/// Apply the layout, regions and child frames of each template node before the
/// next node, as the native client does. `frame_name` is the `$parent` text for
/// the content of the frame, `name_parent` the one for its own anchors.
fn apply_template_nodes(
    state: &mut LuaState,
    state_rc: &Rc<RefCell<crate::lua_api::SimState>>,
    frame_id: u64,
    names: (&str, &str),
    inherits: &Rc<str>,
    chain: &Arc<Vec<Arc<crate::xml::TemplateEntry>>>,
) -> LuaResult<()> {
    // Only the last node with anchors positions the frame.
    let anchor_node = chain
        .iter()
        .rposition(|entry| entry.frame.anchors().is_some());
    // One ButtonText region, made with the first entry that declares one, so
    // that the regions of later entries can anchor to it.
    let text_entry = chain
        .iter()
        .position(|entry| entry.frame.button_text().is_some());
    for (index, entry) in chain.iter().enumerate() {
        with_template_in_use(state, inherits, chain, index, |state| {
            let positions_frame = anchor_node == Some(index);
            let text_inherits = (text_entry == Some(index)).then_some(&**inherits);
            apply_template_node(
                state,
                state_rc,
                frame_id,
                names,
                entry,
                positions_frame,
                text_inherits,
            )
        })?;
    }
    Ok(())
}

/// Apply one template entry. `text_inherits` is the inheritance list when this entry makes the
/// ButtonText of the chain.
fn apply_template_node(
    state: &mut LuaState,
    state_rc: &Rc<RefCell<crate::lua_api::SimState>>,
    frame_id: u64,
    (frame_name, name_parent): (&str, &str),
    entry: &crate::xml::TemplateEntry,
    positions_frame: bool,
    text_inherits: Option<&str>,
) -> LuaResult<()> {
    let node = &entry.frame;
    runtime::apply_template_node_layout(
        state,
        state_rc,
        frame_id,
        node,
        name_parent,
        positions_frame,
    )?;
    let source = template_source(state, entry)?;
    let source = source.as_deref();
    with_source(state, source, |state| {
        create_entry_regions(state, state_rc, frame_id, frame_name, node, source)
    })?;
    if let Some(inherits) = text_inherits {
        runtime::create_chain_button_text(state, frame_id, frame_name, inherits)?;
    }
    // After the ButtonText: the textures of its entry can anchor to it.
    with_source(state, source, |state| {
        runtime::apply_template_button_textures(state, frame_id, frame_name, node)
    })
}

/// Create the regions, child frames and button texture slots of one template entry.
fn create_entry_regions(
    state: &mut LuaState,
    state_rc: &Rc<RefCell<crate::lua_api::SimState>>,
    frame_id: u64,
    frame_name: &str,
    node: &crate::xml::FrameXml,
    source: Option<&str>,
) -> LuaResult<()> {
    // Taken before the regions: a slot draws below the regions of its own
    // entry and above those of earlier entries.
    let slot_order = crate::widget::next_region_order();
    create_template_node(state, state_rc, frame_id, frame_name, node, Some(source))?;
    runtime::ensure_runtime_button_texture_slots(state, frame_id, frame_name, node, slot_order)
}

fn create_template_node(
    state: &mut LuaState,
    state_rc: &Rc<RefCell<crate::lua_api::SimState>>,
    frame_id: u64,
    frame_name: &str,
    node: &crate::xml::FrameXml,
    layer_source: Option<Option<&str>>,
) -> LuaResult<()> {
    let lookup_name = frame_lookup_name(state, frame_id);
    let node_frame = runtime::NodeFrame {
        id: frame_id,
        lookup_name: &lookup_name,
        subst_parent: frame_name,
    };
    let mut deferred_on_loads = Vec::new();
    runtime::create_template_node_content(
        state,
        state_rc,
        node_frame,
        node,
        layer_source,
        &mut deferred_on_loads,
    )?;
    fire_deferred_child_on_loads(state, &deferred_on_loads)
}

fn fire_deferred_child_on_loads(state: &mut LuaState, child_ids: &[u64]) -> LuaResult<()> {
    for child_id in child_ids {
        runtime::fire_frame_on_load(state, *child_id)?;
        runtime::fire_frame_on_show(state, *child_id)?;
        reindex_runtime_template_anchors(state, *child_id)?;
    }
    Ok(())
}

fn apply_runtime_template_loader_effects(
    state: &mut LuaState,
    frame_id: u64,
    inherits: &str,
    frame_name: &str,
    chain: &[Arc<crate::xml::TemplateEntry>],
) -> LuaResult<()> {
    let runtime_frame = crate::xml::FrameXml::default();
    runtime::apply_runtime_template_loader_effects(
        state,
        frame_id,
        &frame_lookup_name(state, frame_id),
        frame_name,
        &runtime_frame,
        Some(inherits),
    )?;
    runtime::repair_runtime_template_chain_layer_parent_keys(state, frame_id, frame_name, chain)
}

// ---------------------------------------------------------------------------
// Chain application
// ---------------------------------------------------------------------------

/// The innermost template with a parentKey declares it under its own source.
fn declare_template_parent_key(
    state: &mut LuaState,
    parent_id: u64,
    frame_id: u64,
    chain: &[Arc<crate::xml::TemplateEntry>],
) -> LuaResult<()> {
    let declared = chain.iter().rev().find_map(|entry| {
        let parent_key = entry.frame.parent_key.as_deref()?;
        Some((entry, parent_key))
    });
    let Some((entry, parent_key)) = declared else {
        return Ok(());
    };
    with_template_source(state, entry, |state| {
        crate::lua_api::globals::template::declare_parent_key(
            state, parent_id, parent_key, frame_id,
        )
    })
}

fn apply_template_parent_links(
    state: &mut LuaState,
    frame_id: u64,
    chain: &[Arc<crate::xml::TemplateEntry>],
) -> LuaResult<()> {
    let template_parent_array = chain
        .iter()
        .rev()
        .find_map(|entry| entry.frame.parent_array.as_deref());
    let parent_id = borrow_state(state)
        .ok()
        .and_then(|sim| sim.widgets.get(frame_id).and_then(|frame| frame.parent_id));
    let Some(parent_id) = parent_id else {
        return Ok(());
    };
    declare_template_parent_key(state, parent_id, frame_id, chain)?;
    if let Some(parent_array) = template_parent_array {
        append_parent_array_entry(state, parent_id, parent_array, frame_id);
    }
    Ok(())
}

fn apply_chain_data(
    state: &mut LuaState,
    frame_id: u64,
    chain: &[Arc<crate::xml::TemplateEntry>],
) -> LuaResult<()> {
    for entry in chain {
        crate::lua_api::frame::methods::forbidden_aspects::apply_xml_forbidden_aspects(
            state,
            frame_id,
            &entry.frame,
        )?;
    }
    for entry in chain {
        with_template_source(state, entry, |state| {
            apply_template_entry_data(state, frame_id, entry)
        })?;
    }
    Ok(())
}

fn apply_chain_scripts(
    state: &mut LuaState,
    state_rc: &Rc<RefCell<crate::lua_api::SimState>>,
    frame_id: u64,
    chain: &[Arc<crate::xml::TemplateEntry>],
) -> LuaResult<()> {
    for entry in chain {
        with_template_source(state, entry, |state| {
            apply_template_entry_scripts(state, state_rc, frame_id, entry)
        })?;
    }
    Ok(())
}

fn apply_template_entry_data(
    state: &mut LuaState,
    frame_id: u64,
    entry: &crate::xml::TemplateEntry,
) -> LuaResult<()> {
    apply_template_partition_marker(state, frame_id, &entry.frame);
    apply_frame_mixins(state, frame_id, entry.frame.combined_mixin().as_deref())?;
    let previous_local_source = install_template_local_source(state, entry.local_source);
    apply_node_tables(state, frame_id, &entry.frame)?;
    attributes::apply_xml_attributes(state, frame_id, &entry.frame)?;
    restore_template_local_source(state, previous_local_source);
    crate::lua_api::globals::template::direct::apply_node_flags(
        &mut *borrow_state_mut(state)?,
        frame_id,
        &entry.frame,
    );
    Ok(())
}

/// Apply the `<Mixins>` and `<KeyValues>` blocks of one node.
fn apply_node_tables(
    state: &mut LuaState,
    frame_id: u64,
    frame: &crate::xml::FrameXml,
) -> LuaResult<()> {
    apply_block_mixins(state, frame_id, frame.mixins())?;
    apply_template_key_values(state, frame_id, frame.all_key_values());
    Ok(())
}

fn apply_template_entry_scripts(
    state: &mut LuaState,
    state_rc: &Rc<RefCell<crate::lua_api::SimState>>,
    frame_id: u64,
    entry: &crate::xml::TemplateEntry,
) -> LuaResult<()> {
    use crate::lua_api::globals::template::direct;
    direct::apply_xml_frame_level(state_rc, frame_id, &entry.frame, "");
    direct::apply_xml_frame_strata(state_rc, frame_id, &entry.frame, "");
    let entry_is_intrinsic = entry.frame.intrinsic == Some(true);
    for warning in &entry.frame.dynamic_intrinsic_warnings {
        crate::lua_api::warnings::queue_operation_warning_state(
            state,
            format!("Unknown frame type: {warning}"),
        );
    }
    if let Some(scripts) = entry.frame.scripts_merged() {
        apply_template_scripts_impl(state, frame_id, &scripts, entry_is_intrinsic)?;
    }
    Ok(())
}

fn finalize_template_frame(
    state: &mut LuaState,
    frame_id: u64,
    fire_on_load: bool,
    overrides: RuntimeTemplateOverrides<'_>,
) -> LuaResult<()> {
    if let RuntimeTemplateOverrides::Options(flags) = overrides {
        flags.apply_forbidden(state, frame_id)?;
    }
    repair_template_frame_aliases(state, frame_id)?;
    reindex_runtime_template_anchors(state, frame_id)?;
    find_health_bar(&mut *borrow_state_mut(state)?, frame_id);
    if fire_on_load {
        runtime::fire_frame_on_load_reporting_errors(state, frame_id)?;
        if !dispatches_initial_show_separately(overrides) {
            runtime::fire_frame_on_show(state, frame_id)?;
        }
    }

    // `OnLoad` handlers can change anchors.
    reindex_runtime_template_anchors(state, frame_id)?;
    Ok(())
}

fn repair_template_frame_aliases(state: &mut LuaState, frame_id: u64) -> LuaResult<()> {
    crate::lua_api::globals::template::repair_direct_child_parent_keys(state, frame_id)?;
    crate::lua_api::globals::template::repair_transparent_descendant_parent_key_aliases(
        state, frame_id,
    )?;
    crate::lua_api::globals::template::repair_descendant_name_aliases(state, frame_id)
}

fn dispatches_initial_show_separately(overrides: RuntimeTemplateOverrides<'_>) -> bool {
    matches!(overrides, RuntimeTemplateOverrides::Options(_))
        || crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever
}

/// Index the anchor dependents of a runtime template subtree and mark its
/// rectangles dirty. Each anchor has its final target already.
pub(crate) fn reindex_runtime_template_anchors(
    state: &mut LuaState,
    frame_id: u64,
) -> LuaResult<()> {
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)
        .map_err(|error| rilua::runtime_error(error.to_string()))?;
    let mut todo = vec![frame_id];
    let mut seen = FxHashSet::default();
    while let Some(current_id) = todo.pop() {
        if !seen.insert(current_id) {
            continue;
        }
        sim.widgets.reindex_anchor_dependents_for_frame(current_id);
        sim.widgets.mark_rect_dirty(current_id);
        let child_ids = sim
            .widgets
            .get(current_id)
            .map(|frame| frame.children.clone())
            .unwrap_or_default();
        todo.extend(child_ids);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Script helpers
// ---------------------------------------------------------------------------

pub(super) fn apply_template_partition_marker(
    state: &mut LuaState,
    frame_id: u64,
    frame: &crate::xml::FrameXml,
) {
    if frame.use_forbidden_object_table {
        crate::lua_api::globals::create_frame::mark_frame_uses_forbidden_object_table(
            state, frame_id,
        );
    }
}

fn install_template_local_source(state: &mut LuaState, local_source: Option<Val>) -> Val {
    let globals = Val::Table(state.global);
    let previous =
        crate::lua_api::methods::table_get_static(state, globals, "__wow_loading_addon_table");
    if let Some(local_source) = local_source {
        crate::lua_api::methods::table_set_static(
            state,
            globals,
            "__wow_loading_addon_table",
            local_source,
        );
    }
    previous
}

fn restore_template_local_source(state: &mut LuaState, previous: Val) {
    let globals = Val::Table(state.global);
    crate::lua_api::methods::table_set_static(
        state,
        globals,
        "__wow_loading_addon_table",
        previous,
    );
}

pub(super) fn apply_block_mixins(
    state: &mut LuaState,
    frame_id: u64,
    mixins: Option<&crate::xml::MixinsXml>,
) -> LuaResult<()> {
    let Some(mixins) = mixins else {
        return Ok(());
    };
    for mixin in &mixins.entries {
        apply_frame_mixin_with_partitions(
            state,
            frame_id,
            &mixin.key,
            mixin.source.as_deref(),
            mixin.target_partition.as_deref(),
            mixin.inbound_partition.as_deref(),
            mixin.secure_delegates.unwrap_or(false),
        )?;
    }
    Ok(())
}

fn apply_template_key_values<'a>(
    state: &mut LuaState,
    frame_id: u64,
    key_values: impl Iterator<Item = &'a crate::xml::KeyValuesXml>,
) {
    let frame = frame_ref(state, frame_id).ok();
    let Some(frame) = frame else { return };

    for key_block in key_values {
        for entry in &key_block.values {
            let Some((key, value)) = key_value_to_val(state, entry) else {
                continue;
            };
            let helper = resolve_global_path(state, "__wow_xml_set_key_value");
            let _ = call_function_state(state, helper, &[frame, key, value]);
        }
    }
}

/// The source under which a template is applied: the one of its declaration.
///
/// VERIFIED (request 80, Q1 and Q6): the client switches the source once around
/// the whole template load, so data, scripts and children share it. In combat
/// lockdown it does not switch from a tainted caller to a secure template,
/// unless `allowUntaintedCreation` is set.
pub(crate) fn template_source(
    state: &LuaState,
    entry: &crate::xml::TemplateEntry,
) -> LuaResult<Option<String>> {
    declaration_source(
        state,
        entry.declaration_taint.as_deref(),
        entry.frame.allow_untainted_creation,
    )
}

pub(crate) fn declaration_source(
    state: &LuaState,
    declaration_taint: Option<&str>,
    allow_untainted_creation: bool,
) -> LuaResult<Option<String>> {
    if let Some(taint) = declaration_taint {
        return Ok(Some(taint.to_owned()));
    }
    if allow_untainted_creation || !borrow_state(state)?.in_combat_lockdown() {
        return Ok(None);
    }
    Ok(crate::lua_api::taint::current_stack_taint(state))
}

/// Run one step of a template's application under [`template_source`].
fn with_template_source<T>(
    state: &mut LuaState,
    entry: &crate::xml::TemplateEntry,
    apply: impl FnOnce(&mut LuaState) -> LuaResult<T>,
) -> LuaResult<T> {
    let source = template_source(state, entry)?;
    with_source(state, source.as_deref(), apply)
}

pub(crate) fn apply_template_scripts(
    state: &mut LuaState,
    frame_id: u64,
    scripts: &crate::xml::ScriptsXml,
) -> LuaResult<()> {
    apply_template_scripts_impl(state, frame_id, scripts, false)
}

/// Install the scripts of an `<Actor>`, which has no script methods.
pub(crate) fn apply_actor_scripts(
    state: &mut LuaState,
    actor_id: u64,
    scripts: &crate::xml::ScriptsXml,
) -> LuaResult<()> {
    if apply_fast_scripts(state, actor_id, scripts, false)? {
        return Ok(());
    }
    let code = crate::loader::helpers::generate_methodless_scripts_code(scripts);
    install_generated_scripts(state, actor_id, &code)
}

fn apply_template_scripts_impl(
    state: &mut LuaState,
    frame_id: u64,
    scripts: &crate::xml::ScriptsXml,
    intrinsic_default_scripts: bool,
) -> LuaResult<()> {
    crate::lua_api::frame::methods::text_attribute_event::script_input::switch_on_xml_script_input(
        &mut *borrow_state_mut(state)?,
        frame_id,
        scripts,
    );
    if apply_fast_scripts(state, frame_id, scripts, intrinsic_default_scripts)? {
        return Ok(());
    }

    let script_code = if intrinsic_default_scripts {
        crate::loader::helpers::generate_intrinsic_scripts_code(scripts)
    } else {
        crate::loader::helpers::generate_scripts_code(scripts)
    };
    if script_code.trim().is_empty() {
        return Ok(());
    }

    install_generated_scripts(state, frame_id, &script_code)
}

fn install_generated_scripts(
    state: &mut LuaState,
    frame_id: u64,
    script_code: &str,
) -> LuaResult<()> {
    let chunk = format!(
        "local frame, {} = ...\n{script_code}",
        crate::loader::helpers::XML_HELPER_LOCALS
    );
    let saved_slots = state.global_slots.take();
    let func =
        crate::loader::chunk_cache::load_chunk(state, &chunk, "template-scripts-no-global-slots")
            .map_err(|error| rilua::runtime_error(error.to_string()));
    state.global_slots = saved_slots;
    let func = func?;
    crate::lua_api::loader_env::apply_loading_scoped_fenv_state(state, &func)
        .map_err(|error| rilua::runtime_error(error.to_string()))?;
    let frame = frame_ref(state, frame_id)?;
    let args = crate::lua_api::globals::loader_script_bindings::xml_chunk_arguments(state, frame)?;
    crate::lua_api::script_helpers::call_void_function_state(
        state,
        Val::Function(func.gc_ref()),
        &args,
    )
    .map_err(rilua::runtime_error)
}

pub(crate) fn scripts_support_fast_install(scripts: &crate::xml::ScriptsXml) -> bool {
    collect_fast_handlers(scripts, false).is_some()
}

pub(crate) fn first_fast_install_miss(scripts: &crate::xml::ScriptsXml) -> Option<String> {
    crate::loader::helpers::installed_scripts(scripts)
        .into_iter()
        .find(|&(name, script)| fast_script_install(name, script, false).is_none())
        .map(|(name, script)| describe_fast_script_miss(name, script))
}

fn apply_fast_scripts(
    state: &mut LuaState,
    frame_id: u64,
    scripts: &crate::xml::ScriptsXml,
    intrinsic_default_scripts: bool,
) -> LuaResult<bool> {
    let Some(installs) = collect_fast_handlers(scripts, intrinsic_default_scripts) else {
        return Ok(false);
    };
    if installs.is_empty() {
        return Ok(true);
    }

    for (handler_name, install) in installs {
        use crate::lua_api::frame::methods::text_attribute_event::accept_xml_script;
        if accept_xml_script(state, frame_id, handler_name)? {
            builders::install_fast_handler(state, frame_id, handler_name, install)?;
        }
    }

    Ok(true)
}

/// The function that the `method` or `function` of an XML script names now. The client keeps this
/// value, not the name. For a missing one it warns and the script gets no handler (answer 446).
/// `named` is the attribute and its value.
pub(crate) fn resolve_named_handler(
    state: &mut LuaState,
    frame_id: u64,
    element: &str,
    named: (&str, &str),
) -> LuaResult<Option<Val>> {
    let (kind, name) = named;
    let handler = if kind == "method" {
        resolve_xml_method(state, frame_id, name)?
    } else {
        resolve_xml_global(state, name)
    };
    if matches!(handler, Val::Function(_)) {
        return Ok(Some(handler));
    }
    // The text on Wrath is UNKNOWN.
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        use crate::lua_api::frame::methods::text_attribute_event::script_owner_label;
        let owner = script_owner_label(state, frame_id);
        crate::lua_api::warnings::queue_warning_state(
            state,
            format!("Frame {owner}: Unknown {kind} {name} in element {element}"),
        );
    }
    Ok(None)
}

/// A normal read of the object. The binder also knows the methods of a forbidden object table.
fn resolve_xml_method(state: &mut LuaState, frame_id: u64, method: &str) -> LuaResult<Val> {
    let frame = frame_ref(state, frame_id)?;
    let own = table_get(state, frame, method);
    if matches!(own, Val::Function(_)) {
        return Ok(own);
    }
    let binder = table_get(state, Val::Table(state.global), "__wow_bind_xml_method");
    let method = create_string(state, method);
    call_function_state(state, binder, &[frame, method, Val::Bool(true)])
}

type FastInstallEntry<'a> = (&'static str, FastScriptInstall<'a>);

fn collect_fast_handlers(
    scripts: &crate::xml::ScriptsXml,
    intrinsic_default_scripts: bool,
) -> Option<Vec<FastInstallEntry<'_>>> {
    if !scripts.precompile.is_empty() {
        return None;
    }
    crate::loader::helpers::installed_scripts(scripts)
        .into_iter()
        .map(|(name, script)| {
            let install = fast_script_install(name, script, intrinsic_default_scripts)?;
            Some((name, install))
        })
        .collect()
}

fn fast_script_install<'a>(
    handler_name: &'static str,
    script: &'a crate::xml::ScriptBodyXml,
    intrinsic_default_scripts: bool,
) -> Option<FastScriptInstall<'a>> {
    let handler = fast_handler_ref(handler_name, script)?;
    if matches!(handler, FastHandlerRef::NoOp) {
        let binding =
            crate::loader::helpers::intrinsic_binding_index(script.intrinsic_order.as_deref())
                .or(intrinsic_default_scripts.then_some(0));
        return Some(match binding {
            Some(binding) => FastScriptInstall::Intrinsic {
                handler,
                new_first: binding == 0,
            },
            None => FastScriptInstall::Set(handler),
        });
    }
    match script.intrinsic_order.as_deref() {
        Some("precall") => Some(FastScriptInstall::Intrinsic {
            handler,
            new_first: true,
        }),
        Some("postcall") => Some(FastScriptInstall::Intrinsic {
            handler,
            new_first: false,
        }),
        Some(_) => None,
        None => match script.inherit.as_deref() {
            Some("append") => Some(FastScriptInstall::Chain {
                handler,
                new_first: true,
            }),
            Some("prepend") => Some(FastScriptInstall::Chain {
                handler,
                new_first: false,
            }),
            Some(_) => None,
            None if intrinsic_default_scripts => Some(FastScriptInstall::Intrinsic {
                handler,
                new_first: true,
            }),
            None => Some(FastScriptInstall::Set(handler)),
        },
    }
}

fn fast_handler_ref<'a>(
    handler_name: &'static str,
    script: &'a crate::xml::ScriptBodyXml,
) -> Option<FastHandlerRef<'a>> {
    if crate::loader::helpers::script_clears_handler(script) {
        return Some(FastHandlerRef::NoOp);
    }
    if let Some((kind, name)) = crate::loader::helpers::named_handler(script) {
        return Some(FastHandlerRef::Named { kind, name });
    }
    if let Some(body) = script.body.as_deref() {
        return parser::parse_inline_fast_handler(handler_name, body);
    }
    Some(FastHandlerRef::NoOp)
}

fn describe_fast_script_miss(handler_name: &str, script: &crate::xml::ScriptBodyXml) -> String {
    let body = script.body.as_deref().unwrap_or("");
    let body = body.trim().replace('\n', " ");
    if let Some(intrinsic_order) = script.intrinsic_order.as_deref() {
        format!("{handler_name}|intrinsic={intrinsic_order}|{body}")
    } else if let Some(inherit) = script.inherit.as_deref() {
        format!("{handler_name}|inherit={inherit}|{body}")
    } else if let Some(method_name) = script.method.as_deref() {
        format!("{handler_name}|method={method_name}|{body}")
    } else if let Some(function_name) = script.function.as_deref() {
        format!("{handler_name}|function={function_name}|{body}")
    } else {
        format!("{handler_name}|{body}")
    }
}

pub(crate) fn is_actor_script_handler(handler: &str) -> bool {
    matches!(
        handler,
        "OnLoad"
            | "OnUpdate"
            | "OnAnimFinished"
            | "OnModelCleared"
            | "OnModelLoaded"
            | "OnModelLoading"
    )
}

/// The key and the value of an entry as Lua values, or `None` if the client skips the entry.
pub(crate) fn key_value_to_val(
    state: &mut LuaState,
    entry: &crate::xml::KeyValueXml,
) -> Option<(Val, Val)> {
    let (key, value) = crate::xml::values::key_value(entry)?;
    Some((xml_value_to_val(state, key), xml_value_to_val(state, value)))
}

fn xml_value_to_val(state: &mut LuaState, value: XmlValue<'_>) -> Val {
    match value {
        XmlValue::Nil => Val::Nil,
        XmlValue::Number(number) => Val::Num(number),
        XmlValue::Boolean(boolean) => Val::Bool(boolean),
        XmlValue::Text(text) => create_string(state, text),
        XmlValue::Global(path) => resolve_global_path(state, path),
        XmlValue::Local(path) => resolve_local_template_path(state, path),
    }
}

#[cfg(test)]
mod tests {
    use super::{first_fast_install_miss, parser, scripts_support_fast_install};
    use crate::xml::{ScriptBodyXml, ScriptsXml};

    #[test]
    fn scripts_support_fast_install_for_character_frame_tooltip_body() {
        let body = r#"
                        GameTooltip:SetOwner(self, "ANCHOR_RIGHT");
                        GameTooltip:SetText(MicroButtonTooltipText(CHARACTER_INFO, "TOGGLECHARACTER0"), 1.0,1.0,1.0 );
                    "#;
        assert!(
            parser::parse_inline_fast_handler("OnEnter", body).is_some(),
            "parser miss"
        );
        let scripts = ScriptsXml {
            on_enter: vec![ScriptBodyXml {
                body: Some(body.to_string()),
                ..Default::default()
            }],
            ..Default::default()
        };
        assert!(
            scripts_support_fast_install(&scripts),
            "miss={:?}",
            first_fast_install_miss(&scripts)
        );
    }
}

// ---------------------------------------------------------------------------
// Small utility helpers
// ---------------------------------------------------------------------------

pub(super) fn template_child_name(name: Option<&str>, subst_parent: &str) -> String {
    name.map(|name| super::replace_parent_prefix(name, subst_parent).into_owned())
        .unwrap_or_else(|| format!("__tpl_{}", crate::loader::helpers::rand_id()))
}

pub(super) fn build_child_inherits(
    intrinsic: Option<&str>,
    inherits: Option<&str>,
) -> Option<String> {
    match (intrinsic, inherits.filter(|value| !value.trim().is_empty())) {
        (Some(base), Some(inherits)) => Some(format!("{base}, {inherits}")),
        (Some(base), None) => Some(base.to_string()),
        (None, Some(inherits)) => Some(inherits.to_string()),
        (None, None) => None,
    }
}

fn template_substitution_name(state: &LuaState, id: u64) -> LuaResult<String> {
    if !crate::loader::helpers::private_xml_children() {
        return Ok(frame_lookup_name(state, id));
    }
    let sim = borrow_state(state)?;
    Ok(super::expand_parent_name(&sim, Some(id), "$parent").into_owned())
}

pub(super) fn frame_lookup_name(state: &LuaState, frame_id: u64) -> String {
    borrow_state(state)
        .ok()
        .and_then(|sim| {
            sim.widgets
                .get(frame_id)
                .and_then(|frame| frame.name.clone())
        })
        .unwrap_or_else(|| format!("__frame_{frame_id}"))
}

pub(super) fn sim_state_rc(state: &LuaState) -> LuaResult<Rc<RefCell<crate::lua_api::SimState>>> {
    state
        .app_data::<crate::lua_api::env::WowLuaAppData>()
        .map(|app| app.sim_state.clone())
        .ok_or_else(|| rilua::runtime_error("missing WowLuaAppData"))
}

fn resolve_inherited_string(
    frame: &crate::xml::FrameXml,
    project: impl Fn(&crate::xml::FrameXml) -> Option<&String>,
) -> Option<String> {
    if let Some(value) = project(frame) {
        return Some(value.clone());
    }
    let inherits = frame.inherits.as_deref()?;
    crate::xml::get_template_chain(inherits)
        .iter()
        .find_map(|entry| project(&entry.frame).cloned())
}
