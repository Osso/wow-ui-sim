//! `GetSpellBaseCooldown`. See `docs/specs/spell-recovery.md`.

use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetSpellBaseCooldown", get_spell_base_cooldown)?;
    Ok(())
}

/// `GetSpellBaseCooldown(spellID)` returns `(cooldownMS, gcdMS)` without haste and charges.
/// A spell that the client does not have gives nothing (clean room answer 299).
fn get_spell_base_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = u32::from_stack(state, 1)?;
    if !crate::spell_lookup::spell_exists(spell_id) {
        return Ok(0);
    }
    let (cooldown, global) = crate::spell_recovery::base_cooldown_ms(spell_id);
    state.push(Val::Num(f64::from(cooldown)));
    state.push(Val::Num(f64::from(global)));
    Ok(2)
}
