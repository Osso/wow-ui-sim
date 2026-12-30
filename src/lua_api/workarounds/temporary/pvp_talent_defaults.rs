//! Temporary PvP talent slot fallback of Retail, PTR and Forever.

/// Preserve the pre-R73 Retail fallback; Forever mirrors it as INFERRED (R88eq eq1).
pub(crate) fn pvp_slot_default(state: &mut rilua::vm::state::LuaState, index: usize) -> rilua::Val {
    use crate::lua_api::methods::{create_table, table_set};
    use rilua::Val;
    if !(1..=3).contains(&index) {
        return Val::Nil;
    }
    let result = create_table(state);
    table_set(state, result, "enabled", Val::Bool(true));
    table_set(state, result, "locked", Val::Bool(false));
    table_set(state, result, "slotIndex", Val::Num(index as f64));
    let available = create_table(state);
    table_set(state, result, "availableTalentIDs", available);
    result
}
