//! The templates that are being applied, for frames that are made at that time.
//! See docs/specs/recursive-template.md.
use super::template_scope::creation_error;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::xml::{
    TemplateEntry, get_open_templates, get_registered_template_name, get_template_chain,
    list_without_open_templates,
};
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use std::rc::Rc;
use std::sync::Arc;

/// The template of `chain` whose content is being applied to a frame. `inherits` is the list that
/// gave the chain.
pub(crate) struct TemplateUse {
    inherits: Rc<str>,
    chain: Arc<Vec<Arc<TemplateEntry>>>,
    index: usize,
}

impl TemplateUse {
    /// A quick test. The templates that inherit another one come after it in the chain.
    fn can_have_open(&self, name: &str) -> bool {
        self.chain[self.index..]
            .iter()
            .any(|entry| entry.name == name)
    }

    fn open_templates(&self) -> Vec<String> {
        get_open_templates(&self.inherits, &self.chain[self.index].name)
    }
}

/// Run `apply` for the content of one template of `chain`. The template and those through which
/// the list reaches it are being applied during that time only. An error of `apply` ends it too.
pub(super) fn with_template_in_use<T>(
    state: &mut LuaState,
    inherits: &Rc<str>,
    chain: &Arc<Vec<Arc<TemplateEntry>>>,
    index: usize,
    apply: impl FnOnce(&mut LuaState) -> LuaResult<T>,
) -> LuaResult<T> {
    borrow_state_mut(state)?.templates_in_use.push(TemplateUse {
        inherits: Rc::clone(inherits),
        chain: Arc::clone(chain),
        index,
    });
    let result = apply(state);
    borrow_state_mut(state)?.templates_in_use.pop();
    result
}

/// The templates of `names` that are being applied. `names` are registered names.
fn templates_in_use(state: &LuaState, names: &[&str]) -> LuaResult<Vec<String>> {
    let sim = borrow_state(state)?;
    let mut open: Vec<String> = sim
        .templates_in_use
        .iter()
        .filter(|used| names.iter().any(|name| used.can_have_open(name)))
        .flat_map(TemplateUse::open_templates)
        .collect();
    open.retain(|name| names.contains(&name.as_str()));
    open.sort();
    open.dedup();
    Ok(open)
}

/// The template list for a new frame that must skip templates that are being applied, or `None`
/// if `inherits` reaches no such template. VERIFIED (request 439) on Retail and Mists.
pub(super) fn list_without_templates_in_use(
    state: &LuaState,
    inherits: Option<&str>,
) -> LuaResult<Option<String>> {
    let Some(list) = inherits else {
        return Ok(None);
    };
    if borrow_state(state)?.templates_in_use.is_empty() {
        return Ok(None);
    }
    let chain = get_template_chain(list);
    let names: Vec<&str> = chain.iter().map(|entry| entry.name.as_str()).collect();
    let open = templates_in_use(state, &names)?;
    Ok((!open.is_empty()).then(|| list_without_open_templates(list, &open)))
}

/// Refuse a call that names a template in use. VERIFIED (request 438) on Retail and Mists;
/// ASSUMPTION: PTR and Forever have the Retail text, Wrath, Era and Anniversary the Mists text.
pub(super) fn refuse_template_in_use(
    state: &LuaState,
    function: &str,
    names: &[&str],
) -> LuaResult<()> {
    if borrow_state(state)?.templates_in_use.is_empty() {
        return Ok(());
    }
    for name in names {
        let Some(registered) = get_registered_template_name(name) else {
            continue;
        };
        if !templates_in_use(state, &[&registered])?.is_empty() {
            return Err(recursion_error(state, function, name));
        }
    }
    Ok(())
}

fn recursion_error(state: &LuaState, function: &str, name: &str) -> rilua::LuaError {
    let quote = if crate::xml::runtime().create_frame_taint {
        '\''
    } else {
        '"'
    };
    let message = format!("{function}(): Recursively inherited node {quote}{name}{quote}");
    creation_error(state, message)
}
