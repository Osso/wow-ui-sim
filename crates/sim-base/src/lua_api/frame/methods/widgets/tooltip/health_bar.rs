//! The health bar of a unit tooltip on Mists, Era, Anniversary and Wrath: the client drives the
//! global `<tooltip name>StatusBar`. VERIFIED on Mists (clean room answer 339, part 2), INFERRED on
//! the other three. Retail, PTR and Forever drive their bar in Lua (`healthGUID`).

use super::super::slider::set_statusbar_health;
use crate::client_profile::ACTIVE;
use crate::lua_api::globals::missing_surface::tooltip_info::unit_guid;
use crate::lua_api::globals::utility_system_spell::unit_health_values;
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// The health or the maximum health of `unit` changed: new values, no `Show` and no `Hide`.
pub fn update_health_bars(state: &mut LuaState, unit: &str) -> LuaResult<()> {
    if !ACTIVE.is_classic() {
        return Ok(());
    }
    let Some(guid) = unit_guid(state, unit) else {
        return Ok(());
    };
    let bars: Vec<u64> = borrow_state(state)?
        .tooltips
        .values()
        .filter(|td| td.health_bar_guid.as_ref() == Some(&guid))
        .filter_map(|td| td.health_bar_id)
        .collect();
    let Some((health, maximum)) = unit_health_values(state, unit) else {
        return Ok(());
    };
    for bar_id in bars {
        set_statusbar_health(state, bar_id, health, maximum)?;
    }
    Ok(())
}
