//! `GetMacroSpell(macro)` of Mists, Era and Anniversary: the spell that a macro
//! would cast now. See `docs/specs/macro-getters.md`.

use crate::c_api::action_macros::{MacroTarget, resolve_macro};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn get_macro_spell(state: &mut LuaState) -> LuaResult<u32> {
    let spell = match super::macro_argument(state)? {
        Some(row) => match resolve_macro(state, &row.body)?.target() {
            Some(MacroTarget::Spell(spell)) => Some(spell),
            Some(MacroTarget::Item(_) | MacroTarget::EquipmentSet(_)) | None => None,
        },
        None => None,
    };
    state.push(spell.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}
