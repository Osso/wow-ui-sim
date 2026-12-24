//! Tracked-achievement list of the old achievement UI: Wrath and Mists.
//!
//! The mutation rules are those of Wrath build 12340; INFERRED for Mists.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

const MAX_TRACKED_ACHIEVEMENTS: usize = 10;

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetTrackedAchievements", get_tracked_achievements)?;
    LuaApiMut::register_function(
        lua,
        "GetNumTrackedAchievements",
        get_num_tracked_achievements,
    )?;
    LuaApiMut::register_function(lua, "IsTrackedAchievement", is_tracked_achievement)?;
    LuaApiMut::register_function(lua, "AddTrackedAchievement", add_tracked_achievement)?;
    LuaApiMut::register_function(lua, "RemoveTrackedAchievement", remove_tracked_achievement)?;
    Ok(())
}

/// Mists sends `TRACKED_ACHIEVEMENT_LIST_CHANGED(achievementID, added)`
/// (AchievementInfoDocumentation.lua:171) and keeps `TRACKED_ACHIEVEMENT_UPDATE` for
/// timed criteria.
fn report_tracking_change(state: &mut LuaState, id: i32, added: bool) -> LuaResult<()> {
    let id = Val::Num(f64::from(id));
    if ACTIVE == ClientProfile::Mists {
        let arguments = [id, Val::Bool(added)];
        return dispatch_event_now(state, "TRACKED_ACHIEVEMENT_LIST_CHANGED", &arguments);
    }
    dispatch_event_now(state, "TRACKED_ACHIEVEMENT_UPDATE", &[id])
}

fn get_tracked_achievements(state: &mut LuaState) -> LuaResult<u32> {
    let ids = borrow_state(state)?.tracked_achievements.clone();
    let count = ids.len() as u32;
    for id in ids {
        state.push(Val::Num(f64::from(id)));
    }
    Ok(count)
}

fn get_num_tracked_achievements(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.tracked_achievements.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn tracked_achievement_id(state: &mut LuaState) -> LuaResult<i32> {
    let argument = stack_val(state, 1);
    let original_base = state.base;
    let original_top = state.top;
    // Use the VM's numeric conversion, isolated from extras and global overrides.
    state.base = original_top;
    state.push(argument);
    let converted = rilua::stdlib::base::lua_tonumber(state)
        .map(|_| state.stack_get(original_top + 1).as_number().unwrap_or(0.0) as i32);
    state.base = original_base;
    state.top = original_top;
    converted
}

fn is_tracked_achievement(state: &mut LuaState) -> LuaResult<u32> {
    let id = tracked_achievement_id(state)?;
    let tracked = id != 0 && borrow_state(state)?.tracked_achievements.contains(&id);
    state.push(Val::Bool(tracked));
    Ok(1)
}

fn add_tracked_achievement(state: &mut LuaState) -> LuaResult<u32> {
    let id = tracked_achievement_id(state)?;
    {
        let mut sim = borrow_state_mut(state)?;
        if id == 0 || !sim.achievements.contains_key(&id) {
            return Err(runtime_error("Usage: AddTrackedAchievement(achievementID)"));
        }
        if !sim.tracked_achievements.contains(&id) {
            if sim.tracked_achievements.len() >= MAX_TRACKED_ACHIEVEMENTS {
                return Ok(0);
            }
            sim.tracked_achievements.push(id);
        }
    }
    // Build 12340 also dispatches for duplicate adds, including at capacity.
    report_tracking_change(state, id, true)?;
    Ok(0)
}

fn remove_tracked_achievement(state: &mut LuaState) -> LuaResult<u32> {
    let id = tracked_achievement_id(state)?;
    if id == 0 {
        return Err(runtime_error(
            "Usage: RemoveTrackedAchievement(achievementID)",
        ));
    }
    let removed = {
        let mut sim = borrow_state_mut(state)?;
        let previous_count = sim.tracked_achievements.len();
        sim.tracked_achievements
            .retain(|tracked_id| *tracked_id != id);
        sim.tracked_achievements.len() != previous_count
    };
    if removed {
        report_tracking_change(state, id, false)?;
    }
    Ok(0)
}

#[cfg(all(test, feature = "client-mists"))]
mod tests {
    #[test]
    fn mists_tracking_sends_the_list_event_with_the_direction() {
        let env = crate::lua_api::WowLuaEnv::new().unwrap();
        env.exec(
            r##"
            local events = {}
            local observer = CreateFrame("Frame")
            observer:RegisterEvent("TRACKED_ACHIEVEMENT_LIST_CHANGED")
            observer:RegisterEvent("TRACKED_ACHIEVEMENT_UPDATE")
            observer:SetScript("OnEvent", function(_, event, id, added)
                table.insert(events, event .. ":" .. id .. ":" .. tostring(added))
            end)
            assert(select("#", GetTrackedAchievements()) == 0)
            AddTrackedAchievement(6)
            assert(IsTrackedAchievement(6) and GetTrackedAchievements() == 6)
            RemoveTrackedAchievement(6)
            assert(GetNumTrackedAchievements() == 0)
            assert(table.concat(events, ",") ==
                "TRACKED_ACHIEVEMENT_LIST_CHANGED:6:true,TRACKED_ACHIEVEMENT_LIST_CHANGED:6:false")
            "##,
        )
        .expect("the Mists list event carries the achievement and the direction");
    }
}
