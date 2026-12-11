//! Typed host observations for otherwise unmodeled client services.
//! See docs/admin-api/scenario-observations.md for the input contracts.
//! The empty observation is not a claim about native login state.
use super::{ensure_namespace, helpers::set_table_array};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, create_table};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val, runtime_error};
use serde::de::DeserializeOwned;
mod activity_catalog;
mod activity_readings;
mod advancement_readings;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
mod anima_display;
#[cfg(feature = "client-retail")]
mod bulletin;
mod catalog_readings;
#[cfg(feature = "client-retail")]
mod character_service_display;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
mod chat_decoration;
mod client_catalog;
mod collection_illusion;
mod collection_observation;
mod collection_source;
mod commentator_readings;
mod console_catalog;
mod content_availability;
mod covenant_renown;
mod gamepad_bindings;
mod gamepad_configuration;
#[cfg(feature = "client-wowforever")]
mod gamepad_raw;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(crate) mod gamepad_runtime;
#[cfg(feature = "client-wowforever")]
mod gamepad_targeting;
pub(crate) mod group_activity;
mod housing_observation;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(crate) mod inspect_guild;
mod interaction_catalog;
mod layout_catalog;
mod minimap_presentation;
mod model_projections;
mod modeled_reads;
#[cfg(feature = "client-retail")]
pub(crate) mod mount_equipment;
mod party_pose;
mod pet_displays;
mod player_features;
mod pvp_progress;
mod quest_observation;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
mod sanctum_catalog;
mod service_catalog;
mod splash_screen;
mod trait_operations;
mod upgrades;
mod weekly_reward_status;

#[derive(Debug, Default)]
pub(crate) struct Observations {
    #[cfg(feature = "client-wowforever")]
    pub(super) area_poi_timers: std::collections::BTreeMap<i32, bool>,
    #[cfg(feature = "client-wowforever")]
    pub(super) dungeon_score_color_bands: std::collections::BTreeMap<u32, [u8; 3]>,
    pub(super) event_toasts: super::event_toasts::ToastSnapshot,
    pub(super) artifacts: super::c_artifact_ui::supplement::ArtifactObservations,
    activity_catalog: activity_catalog::ActivityCatalog,
    party_pose: party_pose::PartyPoseState,
    splash_screen: splash_screen::SplashState,
    #[cfg(feature = "client-retail")]
    bulletin: Option<bulletin::Bulletin>,
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    chat_timerunning_players: std::collections::HashSet<String>,
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    pub(crate) chat_display_headers:
        Vec<crate::lua_api::globals::real::display_channels::ChatDisplayHeader>,
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    anima_display: anima_display::AnimaDisplay,
    upgrades: upgrades::Upgrades,
    service_catalog: service_catalog::ServiceCatalog,
    #[cfg(feature = "client-retail")]
    character_service_display: Vec<character_service_display::ServiceDisplayRow>,
    client_catalog: client_catalog::ClientCatalog,
    console_catalog: console_catalog::ConsoleCatalog,
    interaction_catalog: interaction_catalog::InteractionCatalog,
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    inspect_guilds: std::collections::BTreeMap<String, inspect_guild::InspectGuild>,
    #[cfg(feature = "client-retail")]
    pub(crate) inspect_talent_loadout: crate::lua_api::talent_state::TalentLoadoutState,
    layout_catalog: layout_catalog::LayoutCatalog,
    quest_observation: quest_observation::QuestObservation,
    activity_readings: activity_readings::ActivityReadings,
    advancement_readings: advancement_readings::AdvancementReadings,
    trait_operations: trait_operations::TraitOperations,
    catalog_readings: catalog_readings::CatalogReadings,
    commentator_readings: commentator_readings::CommentatorReadings,
    player_features: player_features::PlayerFeatures,
    group_activity: group_activity::GroupActivity,
    pvp_progress: pvp_progress::PvpProgress,
    weekly_reward_status: weekly_reward_status::WeeklyRewardStatus,
    content_availability: content_availability::ContentAvailability,
    covenant_renown: covenant_renown::CovenantRenown,
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    sanctum_catalog: sanctum_catalog::SanctumCatalog,
    minimap_presentation: minimap_presentation::MinimapPresentation,
    #[cfg(feature = "client-retail")]
    mount_equipment: mount_equipment::MountEquipment,
    housing_observation: housing_observation::HousingObservation,
    collection_observation: collection_observation::CollectionObservation,
    gamepad_bindings: gamepad_bindings::GamepadBindings,
    pet_displays: pet_displays::PetDisplays,
    gamepad_configuration_ids: Vec<gamepad_configuration::ConfigId>,
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    pub(crate) gamepad_runtime: gamepad_runtime::GamepadRuntime,
    #[cfg(feature = "client-wowforever")]
    gamepad_raw_devices: Vec<gamepad_raw::RawDevice>,
    #[cfg(feature = "client-wowforever")]
    gamepad_targeting: gamepad_targeting::Targeting,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_first_observations(state)?;
    register_second_observations(state)
}

fn register_first_observations(state: &mut LuaState) -> LuaResult<()> {
    quest_observation::register(state)?;
    register_activity_observations(state)?;
    advancement_readings::register(state)?;
    catalog_readings::register(state)?;
    commentator_readings::register(state)?;
    player_features::register(state)?;
    register_presentation(state)?;
    group_activity::register(state)?;
    pvp_progress::register(state)?;
    weekly_reward_status::register(state)?;
    content_availability::register(state)?;
    minimap_presentation::register(state)?;
    housing_observation::register(state)?;
    collection_observation::register(state)?;
    Ok(())
}

fn register_second_observations(state: &mut LuaState) -> LuaResult<()> {
    modeled_reads::register(state)?;
    gamepad_bindings::register(state)?;
    pet_displays::register(state)?;
    gamepad_configuration::register(state)?;
    activity_catalog::register(state)?;
    layout_catalog::register(state)?;
    client_catalog::register(state)?;
    console_catalog::register(state)?;
    interaction_catalog::register(state)?;
    model_projections::register(state)?;
    upgrades::register(state)?;
    service_catalog::register(state)?;
    #[cfg(feature = "client-wowforever")]
    register_forever_gamepad(state)?;
    Ok(())
}

#[cfg(feature = "client-wowforever")]
fn register_forever_gamepad(state: &mut LuaState) -> LuaResult<()> {
    gamepad_raw::register(state)?;
    gamepad_targeting::register(state)
}

fn register_presentation(state: &mut LuaState) -> LuaResult<()> {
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

fn register_activity_observations(state: &mut LuaState) -> LuaResult<()> {
    activity_readings::register(state)?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    {
        sanctum_catalog::register(state)?;
        super::c_garrison_talents::register(state)?;
    }
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    chat_decoration::register(state)?;
    anima_display::register(state)?;
    #[cfg(feature = "client-retail")]
    character_service_display::register(state)?;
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
    let builder = builder.set_function("SetCommentatorReadings", commentator_readings::supply)?;
    let builder = register_more_observations(builder)?;
    let builder = covenant_renown::register_admin(builder)?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    let builder = sanctum_catalog::register_admin(builder)?;
    #[cfg(feature = "client-retail")]
    let builder = advancement_readings::register_inspect_admin(builder)?;
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    let builder = chat_decoration::register_admin(builder)?;
    let builder = anima_display::register_admin(builder)?;
    #[cfg(feature = "client-retail")]
    let builder = register_retail_admin(builder)?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    let builder = inspect_guild::register_admin(builder)?;
    let builder = modeled_reads::register_admin(builder)?;
    let builder = model_projections::register_admin(builder)?;
    register_catalog_admin(builder)
}

#[cfg(feature = "client-retail")]
fn register_retail_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    let builder = mount_equipment::register_admin(builder)?;
    let builder = builder.set_function("SetNeighborhoodBulletinReply", bulletin::supply)?;
    character_service_display::register_admin(builder)
}

fn register_catalog_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    #[cfg(feature = "client-wowforever")]
    let builder = builder.set_function("SetGamePadRawDevices", gamepad_raw::supply)?;
    #[cfg(feature = "client-wowforever")]
    let builder = builder.set_function(
        "ObserveGamepadTargetSelection",
        gamepad_targeting::observe_selection,
    )?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    let builder = gamepad_runtime::register_admin(builder)?;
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
        .set_function("SetCollectionObservation", collection_observation::supply)?
        .set_function("SetGamePadBindings", gamepad_bindings::supply)?
        .set_function("SetPetDisplayCatalog", pet_displays::supply)?
        .set_function("SetGamePadConfigurationIDs", gamepad_configuration::supply)
}

#[cfg(feature = "client-wowforever")]
fn register_forever_observation_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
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

fn read_input<T: DeserializeOwned>(state: &mut LuaState) -> LuaResult<T> {
    let json = String::from_stack(state, 1)?;
    serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("invalid scenario observation: {error}")))
}

fn register_methods(
    state: &mut LuaState,
    namespace: &'static str,
    methods: &[(&'static str, RustFn)],
) -> LuaResult<()> {
    let ns = ensure_namespace(state, namespace)?;
    for &(name, handler) in methods {
        table_set_rust_fn_static(state, ns, name, handler)?;
    }
    Ok(())
}

fn project(state: &mut LuaState, value: impl FnOnce(&Observations) -> Val) -> LuaResult<u32> {
    let result = value(&borrow_state(state)?.scenario_observations);
    state.push(result);
    Ok(1)
}

fn numbers(state: &mut LuaState, values: Vec<u32>) -> LuaResult<u32> {
    let result = create_table(state);
    for (index, value) in values.into_iter().enumerate() {
        set_table_array(state, result, index as i64 + 1, Val::Num(f64::from(value)));
    }
    state.push(result);
    Ok(1)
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
