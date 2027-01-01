#[cfg(modern_retail_api)]
use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[cfg(modern_retail_api)]
use sim_data_profile::spell_secrecy as attributes;

#[cfg(modern_retail_api)]
pub const NEVER_SECRET: i32 = 0;
#[cfg(modern_retail_api)]
pub const ALWAYS_SECRET: i32 = 1;
#[cfg(modern_retail_api)]
pub const CONTEXTUALLY_SECRET: i32 = 2;

/// Push only a concrete Rust-computed stat result, never an arbitrary Lua value.
/// Host production preserves caller taint; profiles without this policy stay plain.
pub fn push_stat_number(state: &mut LuaState, number: f64) -> LuaResult<()> {
    #[cfg(modern_retail_api)]
    let restricted = borrow_state(state)?.unit_stats_restricted;
    #[cfg(modern_retail_api)]
    let value = if restricted {
        rilua::table_security::wrap_host_secret_number(state, number)
    } else {
        Val::Num(number)
    };
    #[cfg(not(modern_retail_api))]
    let value = Val::Num(number);
    state.push(value);
    Ok(())
}

#[cfg(modern_retail_api)]
pub fn classify_cast_secrecy(spell_id: u32) -> i32 {
    secrecy_level(
        spell_id,
        attributes::CAST_ALWAYS_SECRET,
        attributes::CAST_NEVER_SECRET,
    )
}

#[cfg(modern_retail_api)]
pub fn secrecy_level(spell_id: u32, always: u32, never: u32) -> i32 {
    let table = attributes::SPELL_SECRECY_FLAGS;
    let flags = table
        .binary_search_by_key(&spell_id, |&(id, _)| id)
        .map_or(0, |index| table[index].1);
    if flags & always != 0 {
        ALWAYS_SECRET
    } else if flags & never != 0 {
        NEVER_SECRET
    } else {
        CONTEXTUALLY_SECRET
    }
}
