#[cfg(modern_retail_api)]
pub(crate) mod presentation;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::val_to_string;
use crate::lua_bridge::stack_val;
use crate::spell_lookup as spells;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_data_profile::spell_table::{self, SpellFlag};
const SPELL_PASSIVE_ATTRIBUTE_MASK: u32 = 64;

pub mod auto_repeat;

/// The time before the end of a cooldown in which a cast waits for it, in milliseconds.
pub fn spell_queue_window_ms(sim: &crate::lua_api::SimState) -> Option<f64> {
    sim.cvars.get("SpellQueueWindow")?.parse().ok()
}

/// The passive attribute: that of a host mask, else that of the client table.
pub fn has_passive_attribute(sim: &crate::lua_api::SimState, spell_id: u32) -> bool {
    match sim.spell_passive_attribute_masks.get(&spell_id) {
        Some(attributes) => attributes & SPELL_PASSIVE_ATTRIBUTE_MASK != 0,
        None => spells::has_flag(spell_id, SpellFlag::Passive),
    }
}

/// The client stores the last added spell with this attribute.
pub fn record_ranged_auto_attack_spell(sim: &mut crate::lua_api::SimState, spell_id: u32) {
    if spells::has_flag(spell_id, SpellFlag::RangedAutoAttack) {
        sim.ranged_auto_attack_spell_id = spell_id;
    }
}

pub fn clear_ranged_auto_attack_spell(sim: &mut crate::lua_api::SimState, spell_id: u32) {
    if sim.ranged_auto_attack_spell_id == spell_id {
        sim.ranged_auto_attack_spell_id = 0;
    }
}

pub fn spell_context_is_null(sim: &crate::lua_api::SimState) -> bool {
    // INFERRED: the shared context resolves to the active player by default.
    sim.spell_cast_context_is_null.unwrap_or(false)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpellTargeting {
    Helpful,
    Harmful,
}

/// The class of a spell; `None` is neither. The supplied class wins over the spell table. The rule is
/// VERIFIED on Retail, PTR, Forever and Mists (clean room answer 324, A); `tools/gen_spell_table.py`
/// applies it.
pub fn spell_targeting(sim: &crate::lua_api::SimState, spell_id: u32) -> Option<SpellTargeting> {
    let supplied = sim.supplied_spell_targeting.get(&spell_id).copied();
    supplied.or_else(|| table_targeting(spell_id, SpellFlag::Harmful, SpellFlag::Helpful))
}

pub fn table_targeting(
    spell_id: u32,
    harmful: SpellFlag,
    helpful: SpellFlag,
) -> Option<SpellTargeting> {
    let row = spell_table::client_table().row(spell_id)?;
    if row.has(harmful) {
        return Some(SpellTargeting::Harmful);
    }
    row.has(helpful).then_some(SpellTargeting::Helpful)
}

fn alias_key_from_input(state: &LuaState, value: Val) -> Option<String> {
    match value {
        Val::Num(n) if n.is_finite() => Some((n as u32).to_string()),
        Val::Str(_) => val_to_string(state, value).map(|s| s.to_lowercase()),
        _ => None,
    }
}

/// Strict public boundary of the functions outside `C_Spell`, which read the host aliases.
pub fn read_public_spell_identifier_at(
    state: &LuaState,
    arg_index: i32,
    api_name: &str,
) -> LuaResult<Option<u32>> {
    require_public_identifier(state, arg_index, api_name)?;
    read_spell_identifier_at(state, arg_index)
}

/// INFERRED conservative rejection, not native AllowedWhenTainted permissions.
/// Never unwrap secrets, inspect private payloads, or change caller taint.
pub fn reject_secret_identifier(state: &LuaState, arg_index: i32, api_name: &str) -> LuaResult<()> {
    if rilua::table_security::is_secret_value(state, stack_val(state, arg_index)) {
        return Err(rilua::runtime_error(format!(
            "{api_name}: secret spell identifier access is not modeled"
        )));
    }
    Ok(())
}

fn require_public_identifier(state: &LuaState, arg_index: i32, api_name: &str) -> LuaResult<()> {
    reject_secret_identifier(state, arg_index, api_name)?;
    let value = stack_val(state, arg_index);
    // INFERRED strict public representations; validate before alias resolution.
    match value {
        Val::Num(number)
            if number.is_finite()
                && number.fract() == 0.0
                && number >= 0.0
                && number <= u32::MAX as f64 =>
        {
            Ok(())
        }
        Val::Str(_) if val_to_string(state, value).is_some() => Ok(()),
        _ => Err(rilua::runtime_error(format!(
            "{api_name}: argument {arg_index} must be a public UTF-8 string or finite integral u32 number"
        ))),
    }
}

/// Shared alias-first resolution; callers own argument and secret validation.
pub fn read_spell_identifier_at(state: &LuaState, arg_index: i32) -> LuaResult<Option<u32>> {
    read_spell_identifier_value(state, stack_val(state, arg_index))
}

/// Alias-first resolution of a value; callers own authentication and validation.
pub fn read_spell_identifier_value(state: &LuaState, raw: Val) -> LuaResult<Option<u32>> {
    let Some(key) = alias_key_from_input(state, raw) else {
        return Ok(None);
    };
    let numeric_id = match raw {
        Val::Num(number) => Some(number as u32),
        _ => None,
    };
    let alias = borrow_state(state)?.spell_id_aliases.get(&key).copied();
    Ok(alias.or(numeric_id))
}
