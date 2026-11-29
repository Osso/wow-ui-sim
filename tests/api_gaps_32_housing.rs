#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[cfg(feature = "client-retail")]
use crate::common::blizzard_addon_harness::{
    load_blizzard_addon_closure_into_env, new_blizzard_addon_env,
};
use wow_ui_sim::lua_api::WowLuaEnv;

// HouseEditor.toc:5 restricts to standard; Forever selects camelot/mainline.
#[cfg(feature = "client-retail")]
fn house_editor() -> WowLuaEnv {
    let ui = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
    let env = new_blizzard_addon_env(&ui);
    crate::common::load_game_startup_inventory(&env);
    load_blizzard_addon_closure_into_env(&env, &ui, &["Blizzard_HouseEditor"], &[]);
    env
}

#[cfg(feature = "client-retail")]
#[test]
fn housing_grid_buttons_share_grid_preferences() {
    house_editor().exec(GRID_CASE).unwrap();
}

#[cfg(feature = "client-retail")]
const GRID_CASE: &str = r#"
    local grid = CreateFromMixins(HouseEditorGridVisibilityButtonMixin)
    local snap = CreateFromMixins(HouseEditorSnapButtonMixin)
    grid:EnterMode()
    assert(grid:IsActive() and C_HousingDecor.IsGridVisible())
    assert(C_HousingExpertMode.IsGridVisible())
    C_HousingDecor.SetGridVisible(false)
    assert(not grid:IsActive() and not C_HousingExpertMode.IsGridVisible())
    C_HousingExpertMode.SetGridVisible(true)
    assert(grid:IsActive() and C_HousingDecor.IsGridVisible())
    grid:LeaveMode()
    assert(not C_HousingDecor.IsGridVisible())
    snap:EnterMode()
    assert(snap:IsActive() and not grid:IsActive())
    snap:LeaveMode()
    assert(not snap:IsActive())
"#;

#[cfg(feature = "client-retail")]
#[test]
fn housing_floor_line_tracks_allowed_floor_selection() {
    let env = house_editor();
    env.state().borrow_mut().housing.viewed_floor_permissions =
        [(0, true), (1, true), (2, false)].into_iter().collect();
    env.exec(FLOOR_CASE).unwrap();
}

#[cfg(feature = "client-retail")]
const FLOOR_CASE: &str = r#"
    local ground = CreateFromMixins(HouseEditorLayoutFloorLineMixin)
    local upper = CreateFromMixins(HouseEditorLayoutFloorLineMixin)
    ground.floorIndex, upper.floorIndex = 0, 1
    ground:OnClick()
    assert(ground:IsActive() and not upper:IsActive())
    upper:OnClick()
    assert(upper:IsActive() and not ground:IsActive())
    C_HousingLayout.SetViewedFloor(2)
    assert(upper:IsActive())
    ground:OnClick()
    assert(ground:IsActive() and not upper:IsActive())
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_housing_grid_preferences_are_shared() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(FOREVER_GRID_CASE).unwrap();
}

#[cfg(feature = "client-wowforever")]
const FOREVER_GRID_CASE: &str = r#"
    C_HousingBasicMode.SetGridVisible(true)
    assert(C_HousingBasicMode.IsGridVisible() and C_HousingExpertMode.IsGridVisible())
    assert(C_HousingDecor.IsGridVisible())
    C_HousingExpertMode.SetGridVisible(false)
    assert(not C_HousingBasicMode.IsGridVisible() and not C_HousingDecor.IsGridVisible())
    C_HousingDecor.SetGridVisible(true)
    assert(C_HousingBasicMode.IsGridVisible() and C_HousingExpertMode.IsGridVisible())
    C_HousingBasicMode.SetGridSnapEnabled(true)
    assert(C_HousingBasicMode.IsGridSnapEnabled())
    C_HousingBasicMode.SetGridSnapEnabled(false)
    assert(not C_HousingBasicMode.IsGridSnapEnabled())
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_housing_layout_tracks_allowed_floor_selection() {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().housing.viewed_floor_permissions =
        [(0, true), (1, true), (2, false)].into_iter().collect();
    env.exec(r#"
        C_HousingLayout.SetViewedFloor(1)
        assert(C_HousingLayout.GetViewedFloor() == 1)
        C_HousingLayout.SetViewedFloor(2)
        assert(C_HousingLayout.GetViewedFloor() == 1)
        C_HousingLayout.SetViewedFloor(0)
        assert(C_HousingLayout.GetViewedFloor() == 0)
    "#).unwrap();
}
