//! Player combo points: Retail owns the pool; the older clients assign it to a target.
//!
//! INFERRED for Mists, Era and Anniversary: combo points moved from the target to the
//! player with patch 6.0.2, after these clients. Their Classic/ComboFrame.lua:72 reads
//! `GetComboPoints(self.unit, "target")`.

use crate::client_profile::{ACTIVE, ClientProfile};

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::globals::targeting_verbs::resolve_unit_snapshot;
use crate::lua_api::globals::unit_misc::guid_for_unit;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_api::state::SimState;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

pub(crate) const COMBO_POINTS_POWER_TYPE: i32 = 4;

/// VERIFIED on Forever (clean room 403): game rule 112 binds the points to one unit. INFERRED on
/// Retail and PTR, which start without the rule. The classics always bind the points.
fn uses_target_bound_pool(sim: &SimState) -> bool {
    ACTIVE.is_classic() || sim.game_rules.has_single_target_combo_points()
}

/// Target-bound simulator policy: power input assigns the pool to the selected target.
/// Selection changes alone leave UnitPower's snapshot and this assignment untouched.
pub(crate) fn bind_player_combo_points(sim: &mut SimState) {
    let has_points = sim
        .player
        .secondary_powers
        .get(&COMBO_POINTS_POWER_TYPE)
        .is_some_and(|pool| pool.current != 0);
    let holder = if has_points {
        sim.current_target
            .as_ref()
            .map(|target| target.guid.clone())
    } else {
        None
    };
    if sim.player.combo_points_target_guid != holder {
        sim.player.combo_points_target_guid = holder;
        sim.usability_watch.mark_dirty();
    }
}

/// Send the events that the vendor UI of each target-bound Classic client listens to.
/// VERIFIED for Mists: a changed count sends the update and then the frequent event, and an
/// equal count sends nothing. INFERRED: Era and Anniversary do the same, and the maximum
/// comes before the count. UNKNOWN for Wrath, which sends its event for every input.
pub(crate) fn dispatch_combo_point_events(
    state: &mut LuaState,
    max_changed: bool,
    count_changed: bool,
) -> LuaResult<()> {
    match ACTIVE {
        // FrameXML/ComboFrame.xml:117.
        ClientProfile::Wrath => {
            let unit = create_string(state, "player");
            dispatch_event_now(state, "UNIT_COMBO_POINTS", &[unit])
        }
        // Blizzard_UnitFrame/Classic/ComboFrame.lua:11-12.
        ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary => {
            if max_changed {
                dispatch_combo_power_event(state, "UNIT_MAXPOWER")?;
            }
            if count_changed {
                // Blizzard_CombatText/Shared/CombatText.lua:77-91.
                dispatch_combo_power_event(state, "UNIT_POWER_UPDATE")?;
                dispatch_combo_power_event(state, "UNIT_POWER_FREQUENT")?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

fn dispatch_combo_power_event(state: &mut LuaState, event: &str) -> LuaResult<()> {
    let unit = create_string(state, "player");
    let power = create_string(state, "COMBO_POINTS");
    dispatch_event_now(state, event, &[unit, power])
}

fn read_player_combo_points(sim: &SimState, unit: &str, target: &str) -> LuaResult<i32> {
    let Some(owner) = resolve_unit_snapshot(sim, unit) else {
        return Ok(0);
    };
    let target = if uses_target_bound_pool(sim) {
        let Some(target) = resolve_unit_snapshot(sim, target) else {
            return Ok(0);
        };
        Some(target)
    } else {
        None
    };
    if owner.guid != guid_for_unit(sim, "player") {
        if ACTIVE.shares_retail_12_api() {
            return Err(runtime_error(
                "GetComboPoints currently supports the modeled player owner only",
            ));
        }
        // No supplied nonplayer combo pool; the Classic empty-state policy is zero.
        return Ok(0);
    }
    if let Some(target) = target
        && sim.player.combo_points_target_guid.as_deref() != Some(target.guid.as_str())
    {
        return Ok(0);
    }
    Ok(sim
        .player
        .secondary_powers
        .get(&COMBO_POINTS_POWER_TYPE)
        .map_or(0, |pool| pool.current))
}

fn get_combo_points(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let target = String::from_stack(state, 2)?;
    let sim = borrow_state(state)?;
    let points = read_player_combo_points(&sim, &unit, &target)?;
    drop(sim);
    state.push(Val::Num(points as f64));
    Ok(1)
}

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetComboPoints", get_combo_points)?;
    Ok(())
}
