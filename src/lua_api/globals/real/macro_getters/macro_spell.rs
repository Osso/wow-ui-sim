//! `GetMacroSpell(macro)` of Mists, Era and Anniversary: the spell that a macro
//! would cast now. See `docs/specs/macro-getters.md`.

use crate::c_api::action_macros::macro_tooltip_directive;
use crate::lua_api::globals::combat_verbs::resolve_spell_id_by_name;
use crate::lua_api::globals::security::resolve_cmd_option;
use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn get_macro_spell(state: &mut LuaState) -> LuaResult<u32> {
    let row = super::macro_argument(state)?;
    let name = match row.as_ref().and_then(|row| spell_options(&row.body)) {
        Some(options) => {
            let sim = borrow_state(state)?;
            resolve_cmd_option(options, &sim).map(|value| value.trim_start_matches('!').to_owned())
        }
        None => None,
    };
    let spell = name.and_then(|name| resolve_spell_id_by_name(state, &name));
    state.push(spell.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

/// The argument of `#showtooltip` names the spell, else the first cast line does.
fn spell_options(body: &str) -> Option<&str> {
    macro_tooltip_directive(body)
        .filter(|options| !options.is_empty())
        .or_else(|| body.lines().find_map(cast_arguments))
}

fn cast_arguments(line: &str) -> Option<&str> {
    let (command, arguments) = line.trim().split_once(char::is_whitespace)?;
    ["/cast", "/spell", "/use"]
        .iter()
        .any(|cast| command.eq_ignore_ascii_case(cast))
        .then_some(arguments.trim())
}
