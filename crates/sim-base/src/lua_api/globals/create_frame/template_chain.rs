use super::helpers::apply_frame_mixins;
use super::helpers::resolve_local_template_path;
use super::helpers::resolve_xml_global;
use crate::loader::stack_taint::with_source;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::call_function_state;
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::frame_ref;
use crate::lua_api::methods::registry_get;
use crate::lua_api::methods::val_to_string;
use crate::xml::values::{XmlValue, is_zero};
use rilua::vm::callinfo::TaintName;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

// ---------------------------------------------------------------------------
// Public entry point
// ---------------------------------------------------------------------------

pub fn unknown_child_template(name: &str) -> rilua::LuaError {
    rilua::runtime_error(format!("Couldn't find inherited node \"{name}\""))
}

pub fn validate_optional_child_template<'a>(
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

pub fn has_named_font_global(state: &mut LuaState, name: &str) -> bool {
    let global = Val::Table(state.global);
    let candidate = crate::lua_api::methods::table_get(state, global, name);
    matches!(candidate, Val::Table(_))
        && !matches!(
            crate::lua_api::globals::font_strings_collection::fonts::font_get(
                state, candidate, "__name"
            ),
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

pub fn apply_template_key_values<'a>(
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
            let helper = registry_get(state, "__wow_xml_set_key_value");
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
pub fn template_source(
    state: &LuaState,
    entry: &crate::xml::TemplateEntry,
) -> LuaResult<Option<TaintName>> {
    declaration_source(
        state,
        entry.declaration_taint.as_deref(),
        entry.frame.allow_untainted_creation,
    )
}

pub fn declaration_source(
    state: &LuaState,
    declaration_taint: Option<&str>,
    allow_untainted_creation: bool,
) -> LuaResult<Option<TaintName>> {
    if let Some(taint) = declaration_taint {
        return Ok(Some(taint.into()));
    }
    if allow_untainted_creation || !borrow_state(state)?.in_combat_lockdown() {
        return Ok(None);
    }
    Ok(crate::lua_api::taint::current_stack_taint(state))
}

/// Run one step of a template's application under [`template_source`].
pub fn with_template_source<T>(
    state: &mut LuaState,
    entry: &crate::xml::TemplateEntry,
    apply: impl FnOnce(&mut LuaState) -> LuaResult<T>,
) -> LuaResult<T> {
    let source = template_source(state, entry)?;
    with_template_environment(state, entry, |state| {
        with_source(state, source.as_deref(), apply)
    })
}

/// Look up the global names of a template in the environment of its declaration, also when the
/// template is applied after its add-on has loaded or by another add-on.
pub fn with_template_environment<T>(
    state: &mut LuaState,
    entry: &crate::xml::TemplateEntry,
    apply: impl FnOnce(&mut LuaState) -> LuaResult<T>,
) -> LuaResult<T> {
    let previous = borrow_state_mut(state)?
        .loading_addon_secure_env
        .replace(entry.frame.secure_env);
    let result = apply(state);
    borrow_state_mut(state)?.loading_addon_secure_env = previous;
    result
}

/// The key and the value of an entry as Lua values, or `None` if the client skips the entry.
fn key_value_to_val(state: &mut LuaState, entry: &crate::xml::KeyValueXml) -> Option<(Val, Val)> {
    let (key, value) = crate::xml::values::key_value(entry)?;
    let key = xml_value_to_val(state, key);
    keeps_key(state, key).then(|| (key, xml_value_to_val(state, value)))
}

/// The client skips a looked-up key that is nil or a number that is 0 as an integer.
fn keeps_key(state: &LuaState, key: Val) -> bool {
    match key {
        Val::Nil => false,
        Val::Num(number) => !is_zero(&XmlValue::Number(number)),
        Val::Str(_) => {
            val_to_string(state, key).is_none_or(|text| !is_zero(&XmlValue::Text(&text)))
        }
        _ => true,
    }
}

fn xml_value_to_val(state: &mut LuaState, value: XmlValue<'_>) -> Val {
    match value {
        XmlValue::Nil => Val::Nil,
        XmlValue::Number(number) => Val::Num(number),
        XmlValue::Boolean(boolean) => Val::Bool(boolean),
        XmlValue::Text(text) => create_string(state, text),
        XmlValue::Global(path) => resolve_xml_global(state, path),
        XmlValue::Local(path) => resolve_local_template_path(state, path),
    }
}
