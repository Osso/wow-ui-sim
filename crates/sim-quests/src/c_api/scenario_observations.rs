//! Typed host observations for otherwise unmodeled client services.
//! See docs/admin-api/scenario-observations.md for the input contracts.
//! The empty observation is not a claim about native login state.
use super::helpers::{read_input, register_methods, set_table_array};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, create_table};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_base::c_api::scenario_observations::numbers;
use sim_base::c_api::scenario_observations::project;
pub mod activity_catalog;
pub mod activity_readings;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod anima_display;
pub mod covenant_renown;
pub mod minimap_presentation;
pub mod party_pose;
pub mod quest_observation;
mod renown_levels;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod sanctum_catalog;
pub mod splash_screen;
pub mod trait_operations;

pub fn register_presentation(state: &mut LuaState) -> LuaResult<()> {
    party_pose::register(state)?;
    splash_screen::register(state)?;
    register_methods(
        state,
        "C_GameRules",
        &[(
            "IsCharacterlessLoginActive",
            super::game_mode_display::characterless_login,
        )],
    )
}

pub fn register_activity_observations(state: &mut LuaState) -> LuaResult<()> {
    activity_readings::register(state)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    {
        sanctum_catalog::register(state)?;
        super::c_garrison_talents::register(state)?;
    }
    anima_display::register(state)?;
    Ok(())
}

#[cfg(feature = "client-wowforever")]
pub fn register_forever_observation_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function(
            "SetAreaPoiTimerMetadata",
            super::c_area_poi_info::supply_timer_metadata,
        )?
        .set_function("SetWarModeCurrencyObservation", supply_war_mode_currency)?
        .set_function("SetQuestWarModeEligibility", supply_quest_war_mode)?
        .set_function("SetSurnameDisplayPolicy", supply_surname_policy)?
        .set_function(
            "SetWeeklyRewardProgress",
            super::c_weekly_rewards::supply_progress,
        )
}

#[cfg(feature = "client-wowforever")]
fn supply_war_mode_currency(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let applies = Option::<bool>::from_stack(state, 2)?;
    let once = Option::<bool>::from_stack(state, 3)?;
    let faction = Option::<i32>::from_stack(state, 4)?;
    let mut sim = borrow_state_mut(state)?;
    sim.currency_war_mode_bonus.insert(id, (applies, once));
    if let Some(faction) = faction {
        sim.currency_faction_grants.insert(id, faction);
    } else {
        sim.currency_faction_grants.remove(&id);
    }
    Ok(0)
}

#[cfg(feature = "client-wowforever")]
fn supply_quest_war_mode(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let eligible = bool::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    if eligible {
        sim.quest_war_mode_eligibility.insert(id);
    } else {
        sim.quest_war_mode_eligibility.remove(&id);
    }
    Ok(0)
}

#[cfg(feature = "client-wowforever")]
fn supply_surname_policy(state: &mut LuaState) -> LuaResult<u32> {
    let display = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.player.should_display_surname = Some(display);
    Ok(0)
}
