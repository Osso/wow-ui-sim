//! The health bar of a unit tooltip on Mists, Era, Anniversary and Wrath: the client drives the
//! global `<tooltip name>StatusBar`. VERIFIED on Mists (clean room answer 339, part 2), INFERRED on
//! the other three. Retail, PTR and Forever drive their bar in Lua (`healthGUID`).

use super::super::slider::set_statusbar_health;
use crate::client_profile::ACTIVE;
use crate::lua_api::frame::methods::core_state::show_or_hide;
use crate::lua_api::globals::missing_surface::tooltip_info::unit_guid;
use crate::lua_api::globals::utility_system_spell::unit_health_values;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::SimState;
use crate::widget::WidgetType;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// The client looks the bar up once, when it initializes the tooltip. A later bar is not found.
pub(crate) fn find_health_bar(sim: &mut SimState, tooltip_id: u64) {
    if !ACTIVE.is_classic() {
        return;
    }
    let Some(frame) = sim.widgets.get(tooltip_id) else {
        return;
    };
    if frame.widget_type != WidgetType::GameTooltip {
        return;
    }
    let Some(name) = &frame.name else {
        return;
    };
    let bar_id = sim
        .widgets
        .get_id_by_name(&format!("{name}StatusBar"))
        .filter(|&id| {
            let bar = sim.widgets.get(id);
            bar.is_some_and(|bar| bar.widget_type == WidgetType::StatusBar)
        });
    if bar_id.is_some() {
        sim.tooltips.entry(tooltip_id).or_default().health_bar_id = bar_id;
    }
}

/// Set and show the bar. The tooltip does not follow the unit before `follow_unit_health`.
pub(super) fn show_health_bar(state: &mut LuaState, tooltip_id: u64, unit: &str) -> LuaResult<()> {
    let bar_id = borrow_state(state)?
        .tooltips
        .get(&tooltip_id)
        .and_then(|td| td.health_bar_id);
    let (Some(bar_id), Some(_)) = (bar_id, unit_guid(state, unit)) else {
        return Ok(());
    };
    let Some((health, maximum)) = unit_health_values(state, unit) else {
        return Ok(());
    };
    set_statusbar_health(state, bar_id, health, maximum)?;
    show_or_hide(state, bar_id, true)
}

/// From now on the bar follows this unit, also when its token names another unit.
pub(super) fn follow_unit_health(
    state: &mut LuaState,
    tooltip_id: u64,
    unit: &str,
) -> LuaResult<()> {
    let guid = unit_guid(state, unit);
    if let Some(td) = borrow_state_mut(state)?.tooltips.get_mut(&tooltip_id)
        && td.health_bar_id.is_some()
    {
        td.health_bar_guid = guid;
    }
    Ok(())
}

/// A clear ends the watch of the unit and hides its bar, also when the bar was shown again by Lua.
/// A bar of a tooltip without a watched unit stays. `OnHide` runs here if the bar was visible, thus
/// before `OnTooltipCleared`. VERIFIED on Mists (clean room answer 343, part 3a).
pub(crate) fn hide_health_bar(state: &mut LuaState, tooltip_id: u64) -> LuaResult<()> {
    let bar_id = borrow_state_mut(state)?
        .tooltips
        .get_mut(&tooltip_id)
        .and_then(|td| td.health_bar_guid.take().and(td.health_bar_id));
    match bar_id {
        Some(bar_id) => show_or_hide(state, bar_id, false),
        None => Ok(()),
    }
}

/// The health or the maximum health of `unit` changed: new values, no `Show` and no `Hide`.
pub(crate) fn update_health_bars(state: &mut LuaState, unit: &str) -> LuaResult<()> {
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
