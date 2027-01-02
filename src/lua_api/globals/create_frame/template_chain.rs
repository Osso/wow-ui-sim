//! Runtime template chain application: applies XML template inheritance to
//! frames created via `CreateFrame("Frame", name, parent, "TemplateName")`.

pub(crate) use sim_base::lua_api::globals::create_frame::template_chain::declaration_source;
pub(crate) use sim_base::lua_api::globals::create_frame::template_chain::has_named_font_global;
pub(crate) use sim_base::lua_api::globals::create_frame::template_chain::template_source;
pub(crate) use sim_base::lua_api::globals::create_frame::template_chain::validate_optional_child_template;
use sim_base::lua_api::globals::create_frame::template_chain::with_template_environment;
use sim_frames::lua_api::globals::create_frame::template_chain::RuntimeTemplateOverrides;
use sim_frames::lua_api::globals::create_frame::template_chain::anchor_name_parent;
use sim_frames::lua_api::globals::create_frame::template_chain::apply_chain_data;
use sim_frames::lua_api::globals::create_frame::template_chain::apply_fast_scripts;
use sim_frames::lua_api::globals::create_frame::template_chain::apply_options_hidden;
use sim_frames::lua_api::globals::create_frame::template_chain::apply_own_node_data;
use sim_frames::lua_api::globals::create_frame::template_chain::apply_template_entry_properties;
use sim_frames::lua_api::globals::create_frame::template_chain::apply_template_parent_links;
pub(super) use sim_frames::lua_api::globals::create_frame::template_chain::build_child_inherits;
use sim_frames::lua_api::globals::create_frame::template_chain::finalize_template_frame;
use sim_frames::lua_api::globals::create_frame::template_chain::fire_deferred_child_on_loads;
pub(crate) use sim_frames::lua_api::globals::create_frame::template_chain::fire_template_on_load;
pub(crate) use sim_frames::lua_api::globals::create_frame::template_chain::first_fast_install_miss;
pub(super) use sim_frames::lua_api::globals::create_frame::template_chain::frame_lookup_name;
use sim_frames::lua_api::globals::create_frame::template_chain::install_generated_scripts;
pub(crate) use sim_frames::lua_api::globals::create_frame::template_chain::is_actor_script_handler;
pub(crate) use sim_frames::lua_api::globals::create_frame::template_chain::reindex_runtime_template_anchors;
pub(crate) use sim_frames::lua_api::globals::create_frame::template_chain::resolve_named_handler;
pub(crate) use sim_frames::lua_api::globals::create_frame::template_chain::scripts_support_fast_install;
pub(super) use sim_frames::lua_api::globals::create_frame::template_chain::sim_state_rc;
pub(super) use sim_frames::lua_api::globals::create_frame::template_chain::template_child_name;
use sim_frames::lua_api::globals::create_frame::template_chain::template_substitution_name;
mod attributes;
mod builders;
mod fast_types;
#[cfg(test)]
mod gc_root_tests;
mod runtime;
mod runtime_loader_effects;

use super::template_use::{list_without_templates_in_use, with_template_in_use};
use crate::loader::stack_taint::with_source;
use crate::lua_api::frame::methods::widgets::find_health_bar;
use crate::lua_api::methods::borrow_state_mut;
#[cfg(test)]
pub(super) use fast_types::FastHandlerRef;
#[cfg(test)]
pub(super) use fast_types::FastLiteralValue;
#[cfg(test)]
pub(super) use fast_types::FastScriptInstall;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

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
    let own = match overrides {
        RuntimeTemplateOverrides::Child(node, _) => Some(node),
        _ => None,
    };
    apply_template_parent_links(state, frame_id, &chain, own)?;
    if chain.is_empty() {
        apply_own_node_data(state, frame_id, overrides)?;
        find_health_bar(&mut *borrow_state_mut(state)?, frame_id);
        return apply_options_hidden(state, frame_id, overrides);
    }
    let list: Rc<str> = Rc::from(inherits);
    let state_rc = sim_state_rc(state)?;
    let frame_name = template_substitution_name(state, frame_id)?;
    // As in the client (answer 446): the data of all nodes, the element last, then the properties
    // and scripts of each node, so that a script `method` of a template finds the last mixin.
    apply_chain_data(state, frame_id, &chain)?;
    apply_own_node_data(state, frame_id, overrides)?;
    apply_chain_levels(&state_rc, frame_id, &chain);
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

/// Apply the layout, attributes, input flags, scripts, regions and child frames of each template
/// node before the next node, as the native client does. `frame_name` is the `$parent` text for
/// the content of the frame, `name_parent` the one for its own anchors.
fn apply_template_nodes(
    state: &mut LuaState,
    state_rc: &Rc<RefCell<crate::lua_api::SimState>>,
    frame_id: u64,
    names: (&str, &str),
    inherits: &Rc<str>,
    chain: &Arc<Vec<Arc<crate::xml::TemplateEntry>>>,
) -> LuaResult<()> {
    // One ButtonText region, made with the first entry that declares one, so
    // that the regions of later entries can anchor to it.
    let text_entry = chain
        .iter()
        .position(|entry| entry.frame.button_text().is_some());
    for (index, entry) in chain.iter().enumerate() {
        with_template_in_use(state, inherits, chain, index, |state| {
            let text_inherits = (text_entry == Some(index)).then_some(&**inherits);
            with_template_environment(state, entry, |state| {
                apply_template_node(state, state_rc, frame_id, names, entry, text_inherits)
            })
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
    text_inherits: Option<&str>,
) -> LuaResult<()> {
    let node = &entry.frame;
    runtime::apply_template_node_layout(state, state_rc, frame_id, node, name_parent)?;
    let source = template_source(state, entry)?;
    let source = source.as_deref();
    with_source(state, source, |state| {
        apply_template_entry_properties(state, frame_id, entry)?;
        apply_template_entry_scripts(state, frame_id, entry)?;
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

/// Known difference: the strata and the level of all templates come before the first child frame.
fn apply_chain_levels(
    state: &Rc<RefCell<crate::lua_api::SimState>>,
    frame_id: u64,
    chain: &[Arc<crate::xml::TemplateEntry>],
) {
    use crate::lua_api::globals::template::direct;
    for entry in chain {
        direct::apply_xml_frame_level(state, frame_id, &entry.frame, "");
        direct::apply_xml_frame_strata(state, frame_id, &entry.frame, "");
    }
}

fn apply_template_entry_scripts(
    state: &mut LuaState,
    frame_id: u64,
    entry: &crate::xml::TemplateEntry,
) -> LuaResult<()> {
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
