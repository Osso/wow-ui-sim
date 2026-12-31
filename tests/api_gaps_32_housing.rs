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
fn housing_pet_filters_restore_original_search_text() {
    house_editor()
        .exec(
            r#"
        local pane = CreateFromMixins(CustomizeDecorPetFrameMixin)
        for _, term in ipairs({'aNiCaL sQu', 'HaTcHl'}) do
            C_PetJournal.SetSearchFilter(term)
            pane:CachePetJournalFilters()
            assert(pane.cachedFilters.searchText == term)
            pane:SetHousingPetFilters()
            pane:RestorePetJournalFilters()
            pane:CachePetJournalFilters()
            assert(pane.cachedFilters.searchText == term)
        end
    "#,
        )
        .unwrap();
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
    env.exec(
        r#"
        C_HousingLayout.SetViewedFloor(1)
        assert(C_HousingLayout.GetViewedFloor() == 1)
        C_HousingLayout.SetViewedFloor(2)
        assert(C_HousingLayout.GetViewedFloor() == 1)
        C_HousingLayout.SetViewedFloor(0)
        assert(C_HousingLayout.GetViewedFloor() == 0)
    "#,
    )
    .unwrap();
}

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

#[cfg(feature = "client-retail")]
fn neighborhood_ui() -> WowLuaEnv {
    selected_game_ui::load_selected_game_ui("", &["Blizzard_HousingEventHandler"])
}

#[cfg(feature = "client-retail")]
#[test]
fn original_cornerstone_projects_purchase_and_move_observations() {
    neighborhood_ui()
        .exec(include_str!("fixtures/neighborhood_cornerstone.lua"))
        .unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn the_purchase_window_buys_the_plot_with_a_click() {
    let env = neighborhood_ui();
    env.exec(
        r#"
        C_AddOns.LoadAddOn('Blizzard_HousingCornerstone')
        A_Admin.SetMoney(50000)
        A_Admin.SetHousingNeighborhoodState([[{"cornerstone":{"house":{"plotID":17,"plotCost":20000},
            "neighborhood":{"neighborhoodType":2,"neighborhoodOwnerType":0,"neighborhoodName":"Amber Hollow",
            "neighborhoodGUID":"Neighborhood-59","ownerGUID":""},"purchaseMode":0,"discountedMovePrice":0,
            "moveCooldownTime":0,"previousHouseIdentifier":"","cantPurchaseReason":0,
            "plotAvailable":true,"plotOwned":false}}]])
        HousingEventHandlerMixin:OpenCornerstone()
        HousingCornerstonePurchaseFrame.BuyButton:Click()
        assert(BuyHouseConfirmationDialog:IsShown())
        BuyHouseConfirmationDialog.ConfirmButton:Click()
        assert(not HousingCornerstonePurchaseFrame:IsShown() and GetMoney() == 50000)
    "#,
    )
    .unwrap();
    env.process_timers().unwrap();
    let money: i64 = env.eval("return GetMoney()").unwrap();
    assert_eq!(money, 30000);
    let sim = env.state().borrow();
    let house = &sim.housing.owned_houses[0];
    assert_eq!(
        (house.plot_id, house.neighborhood_name.as_deref()),
        (17.0, Some("Amber Hollow"))
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn original_neighborhood_map_projects_plots_and_names() {
    let env = neighborhood_ui();
    env.state()
        .borrow_mut()
        .housing
        .location
        .on_neighborhood_map = true;
    env.exec(include_str!("fixtures/neighborhood_map.lua"))
        .unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn original_neighborhood_visit_and_roster_use_supplied_permissions() {
    let env = neighborhood_ui();
    env.state()
        .borrow_mut()
        .housing
        .location
        .current_neighborhood_guid = Some("Neighborhood-59".into());
    env.exec(include_str!("fixtures/neighborhood_visit.lua"))
        .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_cornerstone_and_neighborhood_snapshots_share_contract() {
    let env = selected_game_ui::load_selected_game_ui("", &[]);
    env.exec(include_str!("fixtures/neighborhood_shared.lua"))
        .unwrap();
}

#[test]
fn supplied_catalog_shop_observations_are_independent() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(CATALOG_OBSERVATIONS).unwrap();
}

const CATALOG_OBSERVATIONS: &str = r#"
    A_Admin.SetCatalogShopObservations('{"balances":{"XVV":"100","ALT":"200"},"currencyOffers":[{"productId":81,"currencyCode":"XVV","amount":100},{"productId":82,"currencyCode":"XVV","amount":200}],"availabilitySeconds":{"81":60,"82":0},"spellVisuals":{"81":{"animId":7},"82":{"spellVisualKitId":9}},"refundableDecors":[{"productId":81,"decorGuid":"Decor-1-000000000001","timeRemainingSeconds":30,"name":"Chair","price":"12"},{"productId":82,"decorGuid":"Decor-1-000000000002","timeRemainingSeconds":90,"name":"Lamp","price":"28"}],"showHousingWarning":true}')
    assert(C_CatalogShop.GetVirtualCurrencyBalance('XVV') == '100')
    assert(C_CatalogShop.GetVirtualCurrencyBalance('ALT') == '200')
    assert(C_CatalogShop.FindBestCurrencyProductForNeededAmount('XVV',90) == 81)
    assert(C_CatalogShop.FindBestCurrencyProductForNeededAmount('XVV',110) == 82)
    assert(C_CatalogShop.GetProductAvailabilityTimeRemainingSecs(81) == 60)
    assert(C_CatalogShop.GetProductAvailabilityTimeRemainingSecs(82) == 0)
    assert(C_CatalogShop.GetSpellVisualInfoForMount(81).animID == 7)
    assert(C_CatalogShop.GetSpellVisualInfoForMount(82).spellVisualKitID == 9)
    local rows, seconds = C_CatalogShop.GetRefundableDecors(81)
    assert(#rows == 1 and rows[1].name == 'Chair' and seconds == 30)
    rows, seconds = C_CatalogShop.GetRefundableDecors(82)
    assert(#rows == 1 and rows[1].name == 'Lamp' and seconds == 90)
    assert(C_CatalogShop.ShouldShowHousingWarning())
    A_Admin.SetCatalogShopObservations('{}')
    assert(not C_CatalogShop.ShouldShowHousingWarning())
    assert(C_CatalogShop.GetVirtualCurrencyBalance('XVV') == nil)
    assert(C_CatalogShop.GetProductAvailabilityTimeRemainingSecs(81) == nil)
    rows, seconds = C_CatalogShop.GetRefundableDecors()
    assert(#rows == 0 and seconds == 0)
"#;

#[cfg(feature = "client-retail")]
const BASE_CORE: i32 = 9; // PlayerHousingConstantsDocumentation.lua:190.

#[cfg(feature = "client-retail")]
const CORE_PANEL: &str = "HouseEditorFrame.ExteriorCustomizationModeFrame.CoreOptionsPanel";

#[cfg(feature = "client-retail")]
fn supply_core_styles(env: &WowLuaEnv, options: &[(u32, u32, &str)]) {
    use wow_ui_sim::c_api::c_housing::exterior::{ExteriorCoreFixture, ExteriorCoreFixtureOption};
    let mut sim = env.state().borrow_mut();
    sim.housing.inside_owned_plot = true;
    sim.housing.active_house_editor_mode = 6;
    sim.housing.exterior.core_fixtures.insert(
        BASE_CORE,
        ExteriorCoreFixture {
            selected_fixture_id: options[0].0,
            options: options
                .iter()
                .map(
                    |&(fixture_id, owner_hash, name)| ExteriorCoreFixtureOption {
                        fixture_id,
                        owner_hash,
                        name: name.into(),
                        ..Default::default()
                    },
                )
                .collect(),
        },
    );
}

#[cfg(feature = "client-retail")]
fn refresh_core_style(env: &WowLuaEnv) -> (bool, String) {
    env.eval(
        r#"
        local mode = HouseEditorFrame.ExteriorCustomizationModeFrame
        mode:UpdateCoreFixtureOptions(true)
        local style = mode.CoreOptionsPanel.BaseStyleOption
        local first = style.options and style.options[1]
        return style:IsShown(), first and first.name or ''
    "#,
    )
    .unwrap()
}

#[cfg(feature = "client-retail")]
#[test]
fn original_house_editor_updates_the_base_style_dropdown_from_options() {
    let env = house_editor();
    let one = (9101, 11, "Birch base");
    supply_core_styles(&env, &[one]);
    let single = refresh_core_style(&env);
    supply_core_styles(&env, &[one, (9102, 12, "Slate base")]);
    let multiple = refresh_core_style(&env);
    assert_eq!(
        [single, multiple],
        [(false, String::new()), (true, "Birch base".into())]
    );
}

#[cfg(feature = "client-retail")]
fn choose_base_style(env: &WowLuaEnv) -> bool {
    env.eval(&format!(
        r#"
        local style = {CORE_PANEL}.BaseStyleOption
        style:OnSelectChoice({{fixtureID = 9101}})
        local dialog = StaticPopup_FindVisible('HOUSING_FIXTURE_DECOR_ACTION_CONFIRM')
        if dialog then StaticPopup_Hide('HOUSING_FIXTURE_DECOR_ACTION_CONFIRM') end
        return dialog ~= nil
    "#
    ))
    .unwrap()
}

#[cfg(feature = "client-retail")]
#[test]
fn original_house_editor_confirms_only_when_the_current_core_has_decor() {
    use wow_ui_sim::c_api::c_housing::{
        catalog::HousingCatalogEntryVariantID, exterior::ExteriorDecorPlacement,
    };
    let env = house_editor();
    supply_core_styles(&env, &[(9101, 11, "Birch base")]);
    let unoccupied = choose_base_style(&env);
    env.state().borrow_mut().housing.exterior.decor.insert(
        "lamp".into(),
        ExteriorDecorPlacement {
            variant_id: HousingCatalogEntryVariantID {
                record_id: 7101,
                entry_type: 1,
                variant_identifier: 0,
            },
            position: [1.0, 2.0, 3.0],
            fixture_point_owner_hash: Some(11),
        },
    );
    let occupied = choose_base_style(&env);
    assert_eq!([unoccupied, occupied], [false, true]);
}

#[cfg(feature = "client-retail")]
fn request_preview_exit(env: &WowLuaEnv, count: u32) -> bool {
    env.exec("C_HousingDecor.EnterPreviewState()").unwrap();
    crate::common::placed_decor::add_preview_chairs(env, count);
    env.eval(
        r#"
        HousingFramesUtil.LeaveHouseEditor()
        local dialog = StaticPopup_FindVisible('CONFIRM_DESTROY_PREVIEW_DECOR')
        if dialog then StaticPopup_Hide('CONFIRM_DESTROY_PREVIEW_DECOR') end
        return dialog ~= nil
    "#,
    )
    .unwrap()
}

#[cfg(feature = "client-retail")]
#[test]
fn original_house_editor_exit_confirms_only_when_preview_has_placements() {
    let env = house_editor();
    assert_eq!(
        [request_preview_exit(&env, 0), request_preview_exit(&env, 2)],
        [false, true]
    );
}
