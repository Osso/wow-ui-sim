//! Typed host observations for otherwise unmodeled client services.
//! See docs/admin-api/scenario-observations.md for the input contracts.
//! The empty observation is not a claim about native login state.
use super::helpers::register_methods;
use crate::lua_api::methods::borrow_state;
#[cfg(feature = "retail-12-1-5")]
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::TableBuilder;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_quests::c_api::scenario_observations::register_activity_observations;
#[cfg(feature = "client-wowforever")]
use sim_quests::c_api::scenario_observations::register_forever_observation_admin;
use sim_quests::c_api::scenario_observations::register_presentation;
mod activity_catalog;
mod activity_readings;
mod advancement_readings;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod anima_display;
#[cfg(modern_retail_api)]
pub(crate) mod bulletin;
mod catalog_readings;
mod client_catalog;
mod console_catalog;
mod content_availability;
mod covenant_renown;
mod gamepad_bindings;
#[cfg(feature = "client-wowforever")]
mod gamepad_raw;
#[cfg(ptr_forever_api)]
mod gamepad_targeting;
pub(crate) mod group_activity;
mod housing_observation;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod inspect_guild;
mod interaction_catalog;
mod layout_catalog;
mod minimap_presentation;
mod model_projections;
mod modeled_reads;
#[cfg(modern_retail_api)]
pub(crate) mod mount_equipment;
mod party_pose;
mod pet_displays;
mod player_features;
mod pvp_progress;
mod quest_observation;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod sanctum_catalog;
mod service_catalog;
mod splash_screen;
mod trait_operations;
mod upgrades;
mod weekly_reward_status;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_first_observations(state)?;
    register_second_observations(state)
}

fn register_first_observations(state: &mut LuaState) -> LuaResult<()> {
    quest_observation::register(state)?;
    register_activity_observations(state)?;
    advancement_readings::register(state)?;
    catalog_readings::register(state)?;
    player_features::register(state)?;
    register_presentation(state)?;
    group_activity::register(state)?;
    pvp_progress::register(state)?;
    weekly_reward_status::register(state)?;
    content_availability::register(state)?;
    minimap_presentation::register(state)?;
    housing_observation::register(state)?;
    Ok(())
}

fn register_second_observations(state: &mut LuaState) -> LuaResult<()> {
    modeled_reads::register(state)?;
    gamepad_bindings::register(state)?;
    pet_displays::register(state)?;
    activity_catalog::register(state)?;
    layout_catalog::register(state)?;
    client_catalog::register(state)?;
    console_catalog::register(state)?;
    interaction_catalog::register(state)?;
    model_projections::register(state)?;
    upgrades::register(state)?;
    service_catalog::register(state)?;
    #[cfg(feature = "client-wowforever")]
    gamepad_raw::register(state)?;
    #[cfg(ptr_forever_api)]
    gamepad_targeting::register(state)?;
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    let builder = builder.set_function("SetPlayerFeatureState", player_features::supply)?;
    let builder = builder.set_function("SetGroupActivityState", group_activity::supply)?;
    let builder = builder.set_function("SetPvpProgressState", pvp_progress::supply)?;
    let builder = builder.set_function("SetWeeklyRewardStatus", weekly_reward_status::supply)?;
    let builder =
        builder.set_function("SetWorldContentAvailability", content_availability::supply)?;
    let builder =
        builder.set_function("SetMinimapPresentationState", minimap_presentation::supply)?;
    let builder =
        builder.set_function("SetHousingEditorObservation", housing_observation::supply)?;
    let builder = register_more_observations(builder)?;
    let builder = covenant_renown::register_admin(builder)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    let builder = sanctum_catalog::register_admin(builder)?;
    #[cfg(feature = "retail-12-1-5")]
    let builder = advancement_readings::register_inspect_admin(builder)?;
    let builder = anima_display::register_admin(builder)?;
    #[cfg(modern_retail_api)]
    let builder = mount_equipment::register_admin(builder)?;
    #[cfg(modern_retail_api)]
    let builder = builder.set_function("SetNeighborhoodBulletinReply", bulletin::supply)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    let builder = inspect_guild::register_admin(builder)?;
    let builder = modeled_reads::register_admin(builder)?;
    let builder = model_projections::register_admin(builder)?;
    register_catalog_admin(builder)
}

fn register_catalog_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    #[cfg(feature = "client-wowforever")]
    let builder = builder.set_function("SetGamePadRawDevices", gamepad_raw::supply)?;
    #[cfg(ptr_forever_api)]
    let builder = builder.set_function(
        "ObserveGamepadTargetSelection",
        gamepad_targeting::observe_selection,
    )?;
    #[cfg(modern_retail_api)]
    let builder = crate::c_api::gamepad_runtime::register_admin(builder)?;
    let builder = builder.set_function(
        "SetCharacterlessLoginActive",
        super::game_mode_display::set_characterless_login,
    )?;
    let builder = party_pose::register_admin(builder)?;
    let builder = splash_screen::register_admin(builder)?;
    let builder = builder.set_function(
        "SetRecentAllyPinExpiration",
        super::c_recent_allies::supply_pin_expiration,
    )?;
    let builder = super::c_artifact_ui::supplement::register_admin(builder)?;
    #[cfg(feature = "client-wowforever")]
    let builder = register_forever_observation_admin(builder)?;
    builder
        .set_function("SetTraitOperations", trait_operations::supply)?
        .set_function("SetGamePadBindings", gamepad_bindings::supply)?
        .set_function("SetPetDisplayCatalog", pet_displays::supply)?
        .set_function(
            "SetGamePadConfigurationIDs",
            crate::c_api::gamepad_configuration::supply,
        )
}

#[cfg(test)]
mod tests;

fn register_more_observations(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetQuestContentObservation", quest_observation::supply)?
        .set_function("SetActivityReadings", activity_readings::supply)?
        .set_function("SetAdvancementReadings", advancement_readings::supply)?
        .set_function("SetCatalogReadings", catalog_readings::supply)?
        .set_function("SetActivityCatalog", activity_catalog::supply)?
        .set_function("SetHousingLayoutCatalog", layout_catalog::supply)?
        .set_function("SetClientCatalog", client_catalog::supply)?
        .set_function("SetConsoleCollectionCatalog", console_catalog::supply)?
        .set_function("SetInteractionCatalog", interaction_catalog::supply)?
        .set_function("SetItemUpgradeWatermarks", upgrades::supply)?
        .set_function("SetServiceCatalog", service_catalog::supply)
}
