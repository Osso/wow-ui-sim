//! Typed host observations for otherwise unmodeled client services.
//! See docs/admin-api/scenario-observations.md for the input contracts.
//! The empty observation is not a claim about native login state.
use super::helpers::register_methods;
use super::helpers::set_table_array;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::create_table;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub mod activity_catalog;
pub mod activity_readings;
pub mod advancement_readings;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod anima_display;
#[cfg(modern_retail_api)]
pub mod bulletin;
pub mod catalog_readings;
pub mod client_catalog;
pub mod console_catalog;
pub mod content_availability;
pub mod covenant_renown;
pub mod gamepad_bindings;
#[cfg(feature = "client-wowforever")]
pub mod gamepad_raw;
#[cfg(ptr_forever_api)]
pub mod gamepad_targeting;
pub mod group_activity;
pub mod housing_observation;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod inspect_guild;
pub mod interaction_catalog;
pub mod layout_catalog;
pub mod minimap_presentation;
#[cfg(modern_retail_api)]
pub mod mount_equipment;
pub mod party_pose;
pub mod pet_displays;
pub mod player_features;
pub mod pvp_progress;
pub mod quest_observation;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod sanctum_catalog;
pub mod service_catalog;
pub mod splash_screen;
pub mod trait_operations;
pub mod upgrades;
pub mod weekly_reward_status;

#[derive(Debug, Default)]
pub struct Observations {
    #[cfg(feature = "client-wowforever")]
    pub area_poi_timers: std::collections::BTreeMap<i32, bool>,
    #[cfg(feature = "client-wowforever")]
    pub dungeon_score_color_bands: std::collections::BTreeMap<u32, [u8; 3]>,
    pub event_toasts: super::event_toasts::ToastSnapshot,
    pub artifacts: super::c_artifact_ui::supplement::ArtifactObservations,
    pub activity_catalog: activity_catalog::ActivityCatalog,
    pub party_pose: party_pose::PartyPoseState,
    pub splash_screen: splash_screen::SplashState,
    #[cfg(modern_retail_api)]
    pub bulletin: Option<bulletin::Bulletin>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub anima_display: anima_display::AnimaDisplay,
    pub upgrades: upgrades::Upgrades,
    pub service_catalog: service_catalog::ServiceCatalog,
    pub client_catalog: client_catalog::ClientCatalog,
    pub console_catalog: console_catalog::ConsoleCatalog,
    pub interaction_catalog: interaction_catalog::InteractionCatalog,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub inspect_guilds: std::collections::BTreeMap<String, inspect_guild::InspectGuild>,
    #[cfg(modern_retail_api)]
    pub inspect_talent_loadout: crate::lua_api::talent_state::TalentLoadoutState,
    pub layout_catalog: layout_catalog::LayoutCatalog,
    pub quest_observation: quest_observation::QuestObservation,
    pub activity_readings: activity_readings::ActivityReadings,
    pub advancement_readings: advancement_readings::AdvancementReadings,
    pub trait_operations: trait_operations::TraitOperations,
    pub catalog_readings: catalog_readings::CatalogReadings,
    pub player_features: player_features::PlayerFeatures,
    pub group_activity: group_activity::GroupActivity,
    pub pvp_progress: pvp_progress::PvpProgress,
    pub weekly_reward_status: weekly_reward_status::WeeklyRewardStatus,
    pub content_availability: content_availability::ContentAvailability,
    pub covenant_renown: covenant_renown::CovenantRenown,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub sanctum_catalog: sanctum_catalog::SanctumCatalog,
    pub minimap_presentation: minimap_presentation::MinimapPresentation,
    #[cfg(modern_retail_api)]
    pub mount_equipment: mount_equipment::MountEquipment,
    pub housing_observation: housing_observation::HousingObservation,
    pub gamepad_bindings: gamepad_bindings::GamepadBindings,
    pub pet_displays: pet_displays::PetDisplays,
    #[cfg(feature = "client-wowforever")]
    pub gamepad_raw_devices: Vec<gamepad_raw::RawDevice>,
    #[cfg(ptr_forever_api)]
    pub gamepad_targeting: gamepad_targeting::Targeting,
}

pub fn project(state: &mut LuaState, value: impl FnOnce(&Observations) -> Val) -> LuaResult<u32> {
    let result = value(&borrow_state(state)?.scenario_observations);
    state.push(result);
    Ok(1)
}

pub fn numbers(state: &mut LuaState, values: Vec<u32>) -> LuaResult<u32> {
    let result = create_table(state);
    for (index, value) in values.into_iter().enumerate() {
        set_table_array(state, result, index as i64 + 1, Val::Num(f64::from(value)));
    }
    state.push(result);
    Ok(1)
}
