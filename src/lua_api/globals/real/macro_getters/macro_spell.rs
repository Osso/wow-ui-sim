//! `GetMacroSpell(macro)` of Mists, Era and Anniversary: the spell that a macro
//! would cast now. See `docs/specs/macro-getters.md`.

use crate::c_api::action_macros::macro_cast_name;
use crate::lua_api::globals::combat_verbs::resolve_spell_id_by_name;
use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn get_macro_spell(state: &mut LuaState) -> LuaResult<u32> {
    let row = super::macro_argument(state)?;
    let name = match row {
        Some(row) => macro_cast_name(&row.body, &*borrow_state(state)?),
        None => None,
    };
    let spell = name.and_then(|name| resolve_spell_id_by_name(state, &name));
    state.push(spell.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}
