//! Frame name resolution and creation preparation.

use crate::lua_api::LoaderEnv;
pub(super) use sim_loading::loader::xml_frame::preparation::PreparedFrameCreation;
pub(super) use sim_loading::loader::xml_frame::preparation::build_inherits_chain;
use sim_loading::loader::xml_frame::preparation::resolve_frame_name;
use sim_loading::loader::xml_frame::preparation::resolve_subst_parent;

use crate::loader::helpers::report_missing_parent;
use crate::widget::ForbiddenCreation;

pub(super) fn prepare_frame_creation(
    env: &LoaderEnv<'_>,
    frame: &crate::xml::FrameXml,
    parent_override: Option<&str>,
    subst_parent_override: Option<&str>,
    intrinsic_base: Option<&str>,
) -> Option<PreparedFrameCreation> {
    let creator_name = current_loading_addon_name(env);
    let named_parent = crate::xml::resolve_frame_parent(frame);
    let subst_parent_override = named_parent.as_deref().or(subst_parent_override);
    let parent_for_name = subst_parent_override.or(parent_override);
    let name = resolve_frame_name(frame, parent_for_name, creator_name.as_deref())?;
    let subst_parent = resolve_subst_parent(frame, &name, subst_parent_override, parent_override);
    let explicit_parent = match named_parent.as_deref() {
        Some(name) => existing_parent(env, name),
        None => parent_override,
    }
    .map(str::to_string);
    let parent = explicit_parent
        .clone()
        .unwrap_or_else(|| "UIParent".to_string());
    let inherits_buf = build_inherits_chain(frame, intrinsic_base);
    let inherits = inherits_buf
        .as_deref()
        .unwrap_or(frame.inherits.as_deref().unwrap_or(""))
        .to_string();

    let name_parent = parent_for_name.unwrap_or(&parent).to_string();
    Some(PreparedFrameCreation {
        name,
        subst_parent,
        name_parent,
        explicit_parent,
        names_parent: named_parent.is_some(),
        parent,
        inherits,
    })
}

/// A `parent` that names no frame gives an error and no parent (answer 475 Q4).
fn existing_parent<'a>(env: &LoaderEnv<'_>, name: &'a str) -> Option<&'a str> {
    let exists = env.state().borrow().widgets.get_id_by_name(name).is_some();
    if !exists {
        let _ = env.with_state(|state| {
            report_missing_parent(state, name);
            Ok::<(), crate::Error>(())
        });
    }
    exists.then_some(name)
}

pub(super) fn current_loading_addon_name(env: &LoaderEnv<'_>) -> Option<String> {
    let s = env.state().borrow();
    s.loading_addon_index
        .and_then(|idx| s.addons.get(idx as usize))
        .map(|a| a.folder_name.clone())
}

/// Keep the environment of the add-on and the state of the `ScopedModifier` around the declaration
/// with the template.
fn record_loading_scope(env: &LoaderEnv<'_>, registered: &mut crate::xml::FrameXml) {
    let state = env.state().borrow();
    registered.use_forbidden_object_table = state.loading_use_forbidden_object_table;
    registered.allow_untainted_creation = state.loading_allow_untainted_creation;
    registered.secure_env = state.loading_addon_secure_env == Some(true);
    registered.template_scope = crate::xml::TemplateScope {
        forbidden: state.widgets.forbidden_creation == Some(ForbiddenCreation::XmlScope),
        full_lockdown: state.loading_full_lockdown,
        add_to_secure_env: state.loading_add_to_secure_env,
        hide_from_global_env: state.loading_hide_from_global_env,
    };
}

/// Register virtual/intrinsic frames as templates. Returns Some(None) to skip instantiation
/// for top-level virtual frames, or None to continue with normal creation.
pub(super) fn register_virtual_or_intrinsic(
    env: &LoaderEnv<'_>,
    frame: &crate::xml::FrameXml,
    widget_type: &str,
    parent_override: Option<&str>,
    intrinsic_base: Option<&str>,
) -> Option<Option<String>> {
    if frame.is_virtual != Some(true) && frame.intrinsic != Some(true) {
        return None;
    }
    if let Some(ref name) = frame.name {
        // Prepend intrinsic base to inherits so the template chain includes
        // the intrinsic mixin (e.g. DropdownButton → DropdownButtonMixin).
        let mut registered = frame.clone();
        record_loading_scope(env, &mut registered);
        if let Some(base) = intrinsic_base {
            registered.inherits = Some(match &registered.inherits {
                Some(existing) if !existing.is_empty() => format!("{base}, {existing}"),
                _ => base.to_string(),
            });
        }
        let local_source = template_local_source(env);
        let declaration_taint = current_loading_template_taint(env);
        crate::xml::register_template_with_local_source(
            name,
            widget_type,
            registered,
            local_source,
            declaration_taint,
        );
    }
    if let Some(ref sm) = frame.secure_mixin {
        super::secure_mixin::apply_secure_mixins(env, sm);
    }
    if parent_override.is_none() {
        Some(None) // skip instantiation for top-level virtual frames
    } else {
        None // child virtual frames are still created
    }
}

pub(crate) fn current_loading_template_taint(env: &LoaderEnv<'_>) -> Option<String> {
    let state = env.state().borrow();
    let addon = state
        .loading_addon_index
        .and_then(|index| state.addons.get(index as usize))?;
    if crate::toc::addon_loads_as_blizzard_code(
        Some(&addon.folder_name),
        addon.metadata.contains_key("AllowLoad"),
        addon.use_secure_env,
    ) {
        None
    } else {
        Some(addon.folder_name.clone())
    }
}

fn template_local_source(env: &LoaderEnv<'_>) -> Option<rilua::Val> {
    let scoped_env = env.state().borrow().loading_scoped_script_env;
    if scoped_env.is_some() {
        return scoped_env;
    }
    env.with_state(|state| {
        let addon_table = crate::lua_api::methods::registry_get(state, "__wow_loading_addon_table");
        Ok::<rilua::Val, crate::Error>(addon_table)
    })
    .ok()
    .filter(|value| !matches!(value, rilua::Val::Nil))
}
