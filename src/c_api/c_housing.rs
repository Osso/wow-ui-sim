pub use sim_base::c_api::c_housing::HousingArea;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_housing::c_api::c_housing::register_admin;
#[cfg(feature = "housing-room-queries")]
use sim_housing::c_api::c_housing::register_patch_12_0_7_housing_surface;
#[cfg(not(feature = "housing-room-queries"))]
use sim_housing::c_api::c_housing::register_patch_12_0_7_housing_surface;
#[cfg(feature = "housing-blueprints")]
use sim_housing::c_api::c_housing::register_patch_12_1_c_housing_surface;
#[cfg(not(feature = "housing-blueprints"))]
use sim_housing::c_api::c_housing::register_patch_12_1_c_housing_surface;
use sim_housing::c_api::c_housing::register_profile_widget_methods;
pub mod catalog;
mod charter;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod decor_instance;
#[cfg(modern_retail_api)]
pub mod dye_preview;
#[cfg(modern_retail_api)]
pub mod editing_input;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub mod editor;
pub mod exterior;
#[cfg(feature = "housing-inspect-mode")]
pub mod inspect_mode;
#[cfg(modern_retail_api)]
pub mod layout_rooms;
#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
mod layout_tests;
#[cfg(modern_retail_api)]
mod level_rewards;
#[cfg(feature = "housing-host-state")]
pub mod location;
mod market;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod neighborhood;
#[cfg(modern_retail_api)]
mod neighborhood_invites;
#[cfg(modern_retail_api)]
mod neighborhood_roster;
#[cfg(modern_retail_api)]
mod placement;
#[cfg(modern_retail_api)]
mod plot_purchase;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod presentation;
#[cfg(modern_retail_api)]
mod room_requests;
#[cfg(modern_retail_api)]
pub mod service_requests;

pub mod current_house;
#[cfg(not(feature = "client-wrath"))]
pub(crate) mod house_finder;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod house_settings;
#[cfg(not(feature = "client-wrath"))]
pub(crate) mod owned_houses;
#[cfg(modern_retail_api)]
mod preview;
#[cfg(classic_client_api)]
mod without_houses;

use crate::c_api::helpers::ensure_namespace;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(crate) fn register_c_housing_surface(state: &mut LuaState) -> LuaResult<()> {
    register_profile_surface(state)?;
    let housing = ensure_namespace(state, "C_Housing")?;
    if cfg!(any(
        feature = "retail-12-0-0",
        feature = "client-wowforever"
    )) {
        market::register(state, housing)?;
    }
    let blueprints = ensure_namespace(state, "C_HousingBlueprint")?;
    ensure_namespace(state, "C_HouseEditor")?;
    let customize_mode = ensure_namespace(state, "C_HousingCustomizeMode")?;
    let decor = ensure_namespace(state, "C_HousingDecor")?;
    let layout = ensure_namespace(state, "C_HousingLayout")?;
    register_patch_12_0_7_housing_surface(state, customize_mode, layout)?;
    register_patch_12_1_c_housing_surface(state, housing, blueprints, customize_mode, decor, layout)
}

fn register_profile_surface(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    {
        presentation::register(state)?;
        neighborhood::register(state)?;
    }
    catalog::register(state)?;
    #[cfg(modern_retail_api)]
    {
        catalog::market_inputs::register(state)?;
        catalog::products::register(state)?;
    }
    catalog::register_decor_identity(state)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    catalog::register_limits(state)?;
    register_profile_service_methods(state)?;
    register_profile_widget_methods(state)
}

fn register_profile_service_methods(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    house_settings::register(state)?;
    // Forever HousingUIDocumentation.lua declares CanEditCharter and
    // GetCurrentHouseInfo byte-identically to Retail.
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        charter::register(state)?;
    }
    #[cfg(modern_retail_api)]
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        service_requests::register(state)?;
        neighborhood_invites::register(state)?;
        neighborhood_roster::register(state)?;
        plot_purchase::register(state)?;
        editing_input::register(state)?;
        layout_rooms::register(state)?;
        room_requests::register(state)?;
        level_rewards::register(state)?;
        dye_preview::register(state)?;
    }
    #[cfg(classic_client_api)]
    without_houses::register(state)?;
    #[cfg(not(feature = "client-wrath"))]
    {
        current_house::register(state)?;
        owned_houses::register(state)?;
        house_finder::register(state)?;
    }
    // Forever HouseEditorUIDocumentation.lua is byte-identical to Retail's.
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    editor::register(state)?;
    #[cfg(feature = "housing-host-state")]
    location::register(state)?;
    Ok(())
}
