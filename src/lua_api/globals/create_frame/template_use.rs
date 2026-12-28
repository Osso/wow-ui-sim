//! The templates that are being applied, for `CreateFrame` calls from their scripts.
//! See docs/specs/recursive-template.md.
use super::template_scope::creation_error;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::xml::{TemplateEntry, get_open_templates};
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use std::rc::Rc;
use std::sync::Arc;

/// One template of the list `inherits` whose content is being applied to a frame.
pub(crate) struct TemplateUse {
    inherits: Rc<str>,
    template: Arc<TemplateEntry>,
}

/// Run `apply` with `template` in use. An error of `apply` ends the use too.
pub(super) fn with_template_in_use<T>(
    state: &mut LuaState,
    inherits: &Rc<str>,
    template: &Arc<TemplateEntry>,
    apply: impl FnOnce(&mut LuaState) -> LuaResult<T>,
) -> LuaResult<T> {
    borrow_state_mut(state)?.templates_in_use.push(TemplateUse {
        inherits: Rc::clone(inherits),
        template: Arc::clone(template),
    });
    let result = apply(state);
    borrow_state_mut(state)?.templates_in_use.pop();
    result
}

/// Refuse a call that names a template in use. VERIFIED (request 438) on Retail and Mists;
/// ASSUMPTION: PTR and Forever have the Retail text, Wrath, Era and Anniversary the Mists text.
pub(super) fn refuse_template_in_use(
    state: &LuaState,
    function: &str,
    names: &[&str],
) -> LuaResult<()> {
    let open: Vec<String> = borrow_state(state)?
        .templates_in_use
        .iter()
        .flat_map(|used| get_open_templates(&used.inherits, &used.template.name))
        .collect();
    let in_use = |name: &&&str| open.iter().any(|used| used.eq_ignore_ascii_case(name));
    let Some(name) = names.iter().find(in_use) else {
        return Ok(());
    };
    let quote = if crate::xml::runtime().create_frame_taint {
        '\''
    } else {
        '"'
    };
    let message = format!("{function}(): Recursively inherited node {quote}{name}{quote}");
    Err(creation_error(state, message))
}
