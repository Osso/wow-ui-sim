#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use crate::common::blizzard_addon_harness::{
    load_blizzard_addon_closure_into_env, new_blizzard_addon_env,
};
use wow_ui_sim::lua_api::WowLuaEnv;

fn house_editor() -> WowLuaEnv {
    let ui = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
    let env = new_blizzard_addon_env(&ui);
    crate::common::load_game_startup_inventory(&env);
    load_blizzard_addon_closure_into_env(&env, &ui, &["Blizzard_HouseEditor"], &[]);
    env
}

#[test]
fn housing_grid_buttons_share_grid_preferences() {
    house_editor().exec(GRID_CASE).unwrap();
}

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

#[test]
fn housing_floor_line_tracks_allowed_floor_selection() {
    let env = house_editor();
    env.state().borrow_mut().housing.viewed_floor_permissions =
        [(0, true), (1, true), (2, false)].into_iter().collect();
    env.exec(FLOOR_CASE).unwrap();
}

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
