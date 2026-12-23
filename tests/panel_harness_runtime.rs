use crate::common;

use std::path::PathBuf;
use wow_ui_sim::loader::{find_toc_file, load_addon};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

// Keep startup order explicit; let the loader select each profile's TOC.
const PANEL_HARNESS_ADDONS: &[&str] = &[
    "Blizzard_SharedXMLBase",
    "Blizzard_Colors",
    "Blizzard_SharedXML",
    "Blizzard_SharedXMLGame",
    "Blizzard_UIPanelTemplates",
    "Blizzard_FrameXMLBase",
    "Blizzard_FrameEffects",
    "Blizzard_LoadLocale",
    "Blizzard_Fonts_Shared",
    "Blizzard_HelpPlate",
    "Blizzard_AccessibilityTemplates",
    "Blizzard_ObjectAPI",
    "Blizzard_UIParent",
    "Blizzard_TextStatusBar",
    "Blizzard_MoneyFrame",
    "Blizzard_POIButton",
    "Blizzard_Flyout",
    "Blizzard_StoreUI",
    "Blizzard_MicroMenu",
    "Blizzard_EditMode",
    "Blizzard_GarrisonBase",
    "Blizzard_GameTooltip",
    "Blizzard_ManagedFrameSystem",
    "Blizzard_GameMenuEsc",
    "Blizzard_UIParentPanelManager",
    "Blizzard_Settings_Shared",
    "Blizzard_SettingsDefinitions_Shared",
    "Blizzard_SettingsDefinitions_Frame",
    "Blizzard_FrameXMLUtil",
    "Blizzard_Menu",
    "Blizzard_Minimap",
    "Blizzard_StaticPopup",
    "Blizzard_TimeManager",
    "Blizzard_TimerunningUtil",
    "Blizzard_ItemButton",
    "Blizzard_QuickKeybind",
    "Blizzard_FrameXML",
    "Blizzard_UIPanels_Game",
];

fn blizzard_ui_dir() -> PathBuf {
    wow_ui_sim::paths::default_blizzard_ui_addons_path()
        .expect("Blizzard UI cache should be synced")
}

/// Whether the active profile's pinned Blizzard UI tree ships `addon_name`.
///
/// The manifest mirrors the client's own `Interface/AddOns` tree, so it is the
/// authority for addon membership. Mists/Era/Anniversary do not ship
/// `Blizzard_POIButton`, `Blizzard_GarrisonBase`, `Blizzard_ManagedFrameSystem`
/// or `Blizzard_GameMenuEsc` (their manifests contain no entry, and the
/// `wow_classic` CASC root has no `Blizzard_POIButton` fileDataIDs), so a
/// harness that demands them describes the Retail client, not the active one.
fn profile_ships_addon(addon_name: &str) -> bool {
    wow_ui_sim::blizzard_ui_sync::manifest_entries().any(|entry| {
        entry
            .split_once('/')
            .is_some_and(|(folder, _)| folder == addon_name)
    })
}

fn load_blizzard_addon(env: &WowLuaEnv, addon_name: &str) {
    let addon_dir = blizzard_ui_dir().join(addon_name);
    let toc_path = find_toc_file(&addon_dir)
        .unwrap_or_else(|| panic!("{addon_name} TOC for active profile should exist"));
    load_addon(&env.loader_env(), &toc_path)
        .unwrap_or_else(|error| panic!("{addon_name} should load in panel harness: {error}"));
    env.apply_runtime_addon_load_workarounds(addon_name);
    common::fire_addon_loaded(env, addon_name);
}

fn load_panel_harness(env: &WowLuaEnv) {
    let ui = blizzard_ui_dir();
    load_panel_harness_addons(env, &ui);

    // Pinned PTR 12.1.7 adds Blizzard_GamepadSoftCursor. Blizzard_MapCanvas
    // reads its `SoftCursor` frame and bounds helpers when a map scroll
    // container refreshes, so the harness must publish that producer before
    // any MapCanvas consumer loads.
    if ui.join("Blizzard_GamepadSoftCursor").is_dir() {
        load_blizzard_addon(env, "Blizzard_GamepadSoftCursor");
    }

    for addon_name in [
        "Blizzard_MapCanvas",
        "Blizzard_SharedTalentUI",
        "Blizzard_PlayerSpells",
    ] {
        env.apply_runtime_addon_load_workarounds(addon_name);
    }
    common::panel_fixtures::load_panel_startup_publishers(env, &ui);
    common::panel_fixtures::install_lua_harness_stubs(env);
    env.apply_post_load_workarounds();
    fire_panel_harness_startup_events(env);
}

/// Pinned Blizzard_EncounterJournal/Blizzard_EncounterJournal.toc:7 allows only
/// `standard, classic`. The Forever client mask is mainline+camelot
/// (docs/wiki/reference/toc-game-type-tokens.md), so its LoadOnDemand panel
/// cannot load on that profile.
fn forever_without_encounter_journal(env: &WowLuaEnv) -> bool {
    if !cfg!(feature = "client-wowforever") {
        return false;
    }
    let loaded: bool = env
        .eval(r#"return (C_AddOns.LoadAddOn("Blizzard_EncounterJournal"))"#)
        .expect("encounter journal gate probe should return");
    assert!(
        !loaded,
        "pinned Forever TOC should reject Blizzard_EncounterJournal"
    );
    true
}

fn load_achievement_ui_consumer() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.set_screen_mode(ScreenKind::Game);
    common::panel_fixtures::seed_addon_search_paths(&env);
    wow_ui_sim::xml::register_intrinsic_templates();
    env.exec("A_Admin.SetAchievementEarned(6, true)")
        .expect("earned achievement input should be accepted");
    let ui = blizzard_ui_dir();
    load_panel_harness_addons(&env, &ui);
    common::panel_fixtures::load_panel_startup_publishers(&env, &ui);
    env.apply_post_load_workarounds();
    fire_panel_harness_startup_events(&env);
    env
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn account_store_consumer_retains_distinct_storefront_ids() {
    let env = load_achievement_ui_consumer();
    let loaded: bool = env
        .eval(r#"return C_AddOns.LoadAddOn("Blizzard_AccountStore") == true"#)
        .expect("AccountStore load result should be readable");
    assert_eq!(loaded, cfg!(feature = "client-retail"));
    if !loaded {
        return;
    }
    env.exec(
        r#"AccountStoreFrame:SetStoreFrontID(37)
           assert(AccountStoreFrame.storeFrontID == 37)
           AccountStoreFrame:SetStoreFrontID(81)
           assert(AccountStoreFrame.storeFrontID == 81)"#,
    )
    .expect("the original AccountStore consumer should retain both storefront inputs");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn achievement_search_consumer_handles_two_empty_result_selections() {
    let env = load_achievement_ui_consumer();
    env.exec(r#"assert(C_AddOns.LoadAddOn("Blizzard_AchievementUI"))"#)
        .expect("the original AchievementUI consumer should load");
    env.exec(
        r#"local searchBox = AchievementFrame.HeaderDetails.Filters.SearchBox
           local previews = searchBox.SearchPreviewContainer.searchPreviews
           SetAchievementSearchString("frame-repairs-no-such-achievement-981743")
           AchievementFrame_ShowSearchPreviewResults()
           AchievementFrame_SetSearchPreviewSelection(1)
           assert(searchBox.selectedIndex == 1)
           AchievementFrame_SetSearchPreviewSelection(2)
           assert(searchBox.selectedIndex == 1)
           assert(not previews[1]:IsShown() and previews[1].achievementID == nil)"#,
    )
    .expect("the original achievement search consumer should handle both selections");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn global_placeholder_tables_are_published_by_original_consumers() {
    let env = load_achievement_ui_consumer();
    env.exec(
        r#"assert(C_AddOns.LoadAddOn("Blizzard_UIParentPanelManager"))
           assert(UISpecialFrames[1] == "ItemRefTooltip")
           assert(C_AddOns.LoadAddOn("Blizzard_AuctionHouseUI"))
           assert(type(StaticPopupDialogs["BUYOUT_AUCTION"]) == "table")
           assert(type(StaticPopupDialogs["BID_AUCTION"]) == "table")
           assert(type(SOUNDKIT) == "table")"#,
    )
    .expect("original consumers should publish their registries");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn pet_collection_consumer_uses_profile_selected_surface() {
    let env = load_achievement_ui_consumer();
    if cfg!(feature = "client-wowforever") {
        env.exec(
            r#"A_Admin.SetSummonedBattlePetGUID("BattlePet-1")
               assert(C_AddOns.LoadAddOn("Blizzard_Collections"))
               assert(C_AddOns.IsAddOnLoaded("Blizzard_Collections"))
               assert(PetJournal)
               assert(C_PetJournal.IsCurrentlySummoned("BattlePet-1"))
               assert(not C_PetJournal.IsCurrentlySummoned("BattlePet-2"))"#,
        )
        .expect("Forever Collections should load its selected pet-journal consumer");
        return;
    }
    env.exec(
        r#"assert(C_AddOns.LoadAddOn("Blizzard_Collections"))
           A_Admin.SetAchievementEarned(6, true)
           assert(CanShowAchievementUI())
           A_Admin.SetCanShowAchievementUI(false)
           PetJournalAchievementStatus_OnClick()
           assert(not C_AddOns.IsAddOnLoaded("Blizzard_AchievementUI"))
           A_Admin.SetCanShowAchievementUI(true)
           PetJournalAchievementStatus_OnClick()
           assert(C_AddOns.IsAddOnLoaded("Blizzard_AchievementUI"))"#,
    )
    .expect("Retail pet collection consumer should follow supplied UI access");
}

/// Blizzard_GroupFinder.toc:10 excludes camelot, so AJ_DUNGEON_ACTION has no LFD
/// consumer. The group finder button opens the Blizzard_GroupFinder_VanillaStyle frame.
#[cfg(feature = "client-wowforever")]
#[test]
fn adventure_journal_dungeon_action_opens_lfd_without_recursing() {
    let env = common::forever_game_env();
    env.exec(
        r#"
        assert(not C_AddOns.LoadAddOn("Blizzard_GroupFinder"))
        assert(PVEFrame == nil and LFDParentFrame == nil)
        assert(C_AddOns.IsAddOnLoaded("Blizzard_GroupFinder_VanillaStyle"))
        assert(LFDMicroButton:IsVisible() and not LFGParentFrame:IsVisible())
        "#,
    )
    .expect("Forever group finder selection");
    env.state().borrow_mut().lua_errors.clear();
    env.fire_event_with_args("AJ_DUNGEON_ACTION", &[rilua::Val::Num(1201.0)])
        .expect("AJ_DUNGEON_ACTION without a consumer");
    env.exec(
        r#"
        assert(not LFGParentFrame:IsVisible(), "the event must open nothing")
        LFDMicroButton:Click()
        assert(LFGParentFrame:IsVisible(), "the button must open the group finder")
        "#,
    )
    .expect("Forever group finder button");
    let errors = env.state().borrow().lua_errors.clone();
    assert!(errors.is_empty(), "group finder Lua errors: {errors:?}");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn achievement_microbutton_uses_supplied_ui_access() {
    let env = load_achievement_ui_consumer();
    env.exec(
        r#"
        -- The consumer env earned achievement 6 before load. On Forever a new
        -- ACHIEVEMENT_EARNED makes AlertFrames.lua:543 load the panel itself.
        assert(HasCompletedAnyAchievement())
        assert(CanShowAchievementUI())
        A_Admin.SetCanShowAchievementUI(false)
        AchievementMicroButton:Click()
        assert(not C_AddOns.IsAddOnLoaded("Blizzard_AchievementUI"))
        A_Admin.SetCanShowAchievementUI(true)
        AchievementMicroButton:Click()
        assert(C_AddOns.IsAddOnLoaded("Blizzard_AchievementUI"))
        "#,
    )
    .expect("achievement microbutton should follow supplied UI access");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn achievement_microbutton_uses_earned_achievement_state() {
    let env = load_achievement_ui_consumer();
    env.exec(
        r#"
        A_Admin.ClearGuild()
        A_Admin.SetCanShowAchievementUI(true)
        A_Admin.SetAchievementEarned(6, false)
        assert(not IsInGuild())
        assert(not HasCompletedAnyAchievement())
        AchievementMicroButton:Click()
        assert(not C_AddOns.IsAddOnLoaded("Blizzard_AchievementUI"),
            "no earned achievement must keep the panel closed")
        A_Admin.SetAchievementEarned(6, true)
        assert(HasCompletedAnyAchievement())
        AchievementMicroButton:Click()
        assert(C_AddOns.IsAddOnLoaded("Blizzard_AchievementUI"),
            "an earned achievement must open the panel")
        "#,
    )
    .expect("achievement microbutton should follow earned achievement state");
}

#[test]
fn achievement_addon_reports_runtime_load_reason() {
    if crate::common::wrath_achievement_fixtures::assert_lazy(
        r#"
        assert(not IsAddOnLoaded("Blizzard_AchievementUI"))
        local loaded, reason = LoadAddOn("Blizzard_AchievementUI")
        assert(loaded, tostring(reason))
        assert(AchievementFrame and AchievementFrame.selectedTab == 1)
        assert(IsAddOnLoaded("Blizzard_AchievementUI"))
        "#,
    ) {
        return;
    }
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.state().borrow_mut().addon_base_paths = vec![blizzard_ui_dir()];
    load_panel_harness(&env);

    let (loaded, reason, frame_exists): (bool, Option<String>, bool) = env
        .eval(
            r#"
            local loaded, reason = C_AddOns.LoadAddOn("Blizzard_AchievementUI")
            return loaded, reason, AchievementFrame ~= nil
            "#,
        )
        .expect("LoadAddOn should return");

    assert!(
        loaded,
        "Blizzard_AchievementUI should load in the panel harness, reason: {}",
        reason.unwrap_or_else(|| "<nil>".to_string())
    );
    assert!(
        frame_exists,
        "Blizzard_AchievementUI should create AchievementFrame when loaded"
    );
}

#[test]
fn achievement_error_handling_load_matches_raw_load_addon() {
    if crate::common::wrath_achievement_fixtures::assert_lazy(
        r#"
        assert(AchievementFrame == nil)
        AchievementFrame_LoadUI()
        assert(IsAddOnLoaded("Blizzard_AchievementUI"))
        assert(AchievementFrame and type(AchievementFrame_OnLoad) == "function")
        -- Native UIParentLoadAddOn is the error-reporting wrapper in this profile.
        local loaded, reason = LoadAddOn("Blizzard_AchievementUI")
        assert(loaded, tostring(reason))
        assert(not AchievementFrame:IsShown())
        "#,
    ) {
        return;
    }
    let error_handling_env = WowLuaEnv::new().expect("Failed to create Lua environment");
    error_handling_env.set_screen_size(1024.0, 768.0);
    error_handling_env.state().borrow_mut().addon_base_paths = vec![blizzard_ui_dir()];
    load_panel_harness(&error_handling_env);

    let (error_handling_loaded, error_handling_is_loaded): (bool, bool) = error_handling_env
        .eval(
            r#"
            return LoadAddOnWithErrorHandling("Blizzard_AchievementUI"), C_AddOns.IsAddOnLoaded("Blizzard_AchievementUI")
            "#,
        )
        .expect("load comparison should return");

    assert!(
        error_handling_loaded,
        "LoadAddOnWithErrorHandling should succeed in a fresh panel harness"
    );
    assert!(
        error_handling_is_loaded,
        "LoadAddOnWithErrorHandling should mark the addon loaded"
    );

    let raw_env = WowLuaEnv::new().expect("Failed to create Lua environment");
    raw_env.set_screen_size(1024.0, 768.0);
    raw_env.state().borrow_mut().addon_base_paths = vec![blizzard_ui_dir()];
    load_panel_harness(&raw_env);

    let (raw_loaded, raw_is_loaded): (bool, bool) = raw_env
        .eval(
            r#"
            local loaded = C_AddOns.LoadAddOn("Blizzard_AchievementUI")
            return loaded, C_AddOns.IsAddOnLoaded("Blizzard_AchievementUI")
            "#,
        )
        .expect("raw load comparison should return");

    assert!(raw_loaded, "raw C_AddOns.LoadAddOn should succeed");
    assert!(raw_is_loaded, "raw load should mark the addon loaded");
}

#[cfg(feature = "client-retail")]
const MOUNT_FILTER_LOGIN_AND_RESET: &str = r#"
        assert(C_AddOns.LoadAddOn("Blizzard_Collections"))
        assert(C_MountJournal.IsUsingDefaultFilters(), "login initializes defaults")
        assert(C_MountJournal.GetCollectedFilterSetting(0), "login collected bit")
        assert(C_MountJournal.IsTypeChecked(3), "login type bit")
        local dropdown = MountJournal.FilterDropdown
        dropdown.defaultCallback()
        assert(C_MountJournal.IsUsingDefaultFilters(), "consumer reset sets defaults")
        assert(C_MountJournal.GetCollectedFilterSetting(0))
        assert(C_MountJournal.GetCollectedFilterSetting(1))
        assert(not C_MountJournal.GetCollectedFilterSetting(2))
        assert(not C_MountJournal.IsValidTypeFilter(3))
        assert(C_MountJournal.IsTypeChecked(3))
        assert(not pcall(C_MountJournal.SetTypeFilter, 3, false))
        C_MountJournal.SetTypeFilter(31, true)
        assert(C_MountJournal.IsTypeChecked(31))
        assert(not C_MountJournal.IsUsingDefaultFilters())
        C_MountJournal.SetAllTypeFilters(true)
        assert(C_MountJournal.IsUsingDefaultFilters())
        C_MountJournal.SetSearch("not-a-real-mount-name")
        C_MountJournal.SetDefaultFilters()
        assert(C_MountJournal.IsUsingDefaultFilters())
        assert(C_MountJournal.GetNumDisplayedMounts() == 0)
    "#;

#[cfg(feature = "client-retail")]
#[test]
fn mount_filter_native_initial_and_reset_consumer() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(
        r#"
        assert(not C_MountJournal.IsUsingDefaultFilters())
        assert(not C_MountJournal.GetCollectedFilterSetting(0))
        assert(not C_MountJournal.IsTypeChecked(3))
    "#,
    )
    .unwrap();
    env.set_screen_size(1024.0, 768.0);
    common::panel_fixtures::seed_addon_search_paths(&env);
    load_panel_harness(&env);
    env.exec(MOUNT_FILTER_LOGIN_AND_RESET).unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn mount_filter_reset_consumer_restores_defaults() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.state().borrow_mut().addon_base_paths = vec![blizzard_ui_dir()];
    load_panel_harness(&env);
    env.exec(
        r#"
        assert(C_AddOns.LoadAddOn("Blizzard_Collections"))
        assert(MountJournal and MountJournal.FilterDropdown, "mount consumer loaded")
        local dropdown = MountJournal.FilterDropdown
        MountJournal_InitFilterButton(MountJournal)
        C_MountJournal.SetDefaultFilters()
        dropdown:ValidateResetState()
        assert(C_MountJournal.IsUsingDefaultFilters(), "initial defaults")
        assert(not dropdown.ResetButton:IsShown(), "reset hidden at defaults")
        MountJournal_SetCollectedFilter(false)
        dropdown:ValidateResetState()
        assert(not C_MountJournal.IsUsingDefaultFilters(), "changed filter is not default")
        assert(dropdown.ResetButton:IsShown(), "consumer exposes reset")
        MountJournal_SetNotCollectedFilter(false)
        MountJournal_SetUnusableFilter(false)
        C_MountJournal.SetSourceFilter(0, false)
        C_MountJournal.SetTypeFilter(1, false)
        dropdown.defaultCallback()
        dropdown:ValidateResetState()
        assert(C_MountJournal.IsUsingDefaultFilters(), "reset restores default state")
        assert(not dropdown.ResetButton:IsShown(), "consumer hides reset")
        assert(MountJournal_GetCollectedFilter(), "collected restored")
        assert(not MountJournal_GetNotCollectedFilter(), "not-collected bit is clear")
        assert(not MountJournal_GetUnusableFilter(), "unusable bit is clear")
        assert(C_MountJournal.IsSourceChecked(0), "source restored")
        assert(C_MountJournal.IsTypeChecked(1), "type restored")
        local count = C_MountJournal.GetNumDisplayedMounts()
        C_MountJournal.SetSearch("not-a-real-mount-name")
        assert(C_MountJournal.IsUsingDefaultFilters(), "search is not a dropdown filter")
        assert(C_MountJournal.GetNumDisplayedMounts() == 0, "search filters displayed mounts")
        C_MountJournal.SetDefaultFilters()
        assert(C_MountJournal.GetNumDisplayedMounts() == 0, "filter reset preserves search")
        C_MountJournal.SetSearch("")
        assert(C_MountJournal.GetNumDisplayedMounts() == count, "clearing search restores list")
        for i = 0, 11 do assert(C_MountJournal.IsSourceChecked(i) == C_MountJournal.IsValidSourceFilter(i), "valid source defaults") end
        for i = 0, 4 do assert(C_MountJournal.IsTypeChecked(i), "all type defaults") end
        C_MountJournal.SetAllSourceFilters(false)
        assert(C_MountJournal.GetNumDisplayedMounts() == 0, "sources filter displayed mounts")
        assert(not C_MountJournal.IsUsingDefaultFilters(), "sources alter defaults")
        C_MountJournal.SetAllSourceFilters(true)
        assert(C_MountJournal.IsUsingDefaultFilters(), "all sources restored")
        C_MountJournal.SetAllTypeFilters(false)
        assert(C_MountJournal.GetNumDisplayedMounts() == 0, "types filter displayed mounts")
        assert(not C_MountJournal.IsUsingDefaultFilters(), "types alter defaults")
        C_MountJournal.SetAllTypeFilters(true)
        assert(C_MountJournal.IsUsingDefaultFilters(), "all types restored")
        for index = 0, 1 do
            C_MountJournal.SetCollectedFilterSetting(index, false)
            assert(not C_MountJournal.IsUsingDefaultFilters())
            C_MountJournal.SetCollectedFilterSetting(index, true)
            assert(C_MountJournal.IsUsingDefaultFilters())
        end
        C_MountJournal.SetSourceFilter(0, false)
        assert(not C_MountJournal.IsUsingDefaultFilters())
        C_MountJournal.SetSourceFilter(0, true)
        assert(C_MountJournal.IsUsingDefaultFilters())
        for index = 0, 4 do
            if C_MountJournal.IsValidTypeFilter(index) then
                C_MountJournal.SetTypeFilter(index, false)
                assert(not C_MountJournal.IsUsingDefaultFilters())
                C_MountJournal.SetTypeFilter(index, true)
                assert(C_MountJournal.IsUsingDefaultFilters())
            end
        end
    "#,
    )
    .expect("mount filter consumer should reset filters");
}

poi_button_panel_fixture! {
post_wrath_ui_fixture! {
#[test]
fn collections_addon_load_creates_collections_journal() {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.state().borrow_mut().addon_base_paths = vec![blizzard_ui_dir()];
    load_panel_harness(&env);

    let (loaded, reason, frame_exists): (bool, Option<String>, bool) = env
        .eval(
            r#"
            local loaded, reason = C_AddOns.LoadAddOn("Blizzard_Collections")
            return loaded, reason, CollectionsJournal ~= nil
            "#,
        )
        .expect("collections load should return");

    assert!(
        loaded,
        "Blizzard_Collections should load in the panel harness, reason: {}",
        reason.unwrap_or_else(|| "<nil>".to_string())
    );
    assert!(
        frame_exists,
        "Blizzard_Collections should create CollectionsJournal when loaded"
    );
}
}
}

post_wrath_ui_fixture! {
#[test]
fn encounter_journal_addon_load_creates_frame() {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.state().borrow_mut().addon_base_paths = vec![blizzard_ui_dir()];
    load_panel_harness(&env);

    load_blizzard_addon(&env, "Blizzard_EncounterJournal");

    let frame_exists: bool = env
        .eval(
            r#"
            return EncounterJournal ~= nil
            "#,
        )
        .expect("encounter journal load probe should return");

    assert!(
        frame_exists,
        "Blizzard_EncounterJournal should create EncounterJournal when loaded"
    );
}
}

post_wrath_ui_fixture! {
#[test]
fn compact_unit_frame_runtime_template_keeps_over_heal_absorb_glow_child() {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.state().borrow_mut().addon_base_paths = vec![blizzard_ui_dir()];
    load_panel_harness(&env);
    load_blizzard_addon(&env, "Blizzard_BuffFrame");
    load_blizzard_addon(&env, "Blizzard_UnitFrame");

    let has_glow: bool = env
        .eval(
            r#"
            local frame = CreateFrame("Button", "CompactUnitRuntimeProbe", UIParent, "CompactUnitFrameTemplate")
            return frame.overHealAbsorbGlow ~= nil
                and CompactUnitRuntimeProbeOverHealAbsorbGlow == frame.overHealAbsorbGlow
            "#,
        )
        .expect("compact unit frame probe should return");

    assert!(
        has_glow,
        "CompactUnitFrameTemplate should attach overHealAbsorbGlow as a parentKey child"
    );
}
}

post_wrath_ui_fixture! {
#[test]
fn deprecated_arena_match_frame_keeps_over_heal_absorb_glow_named_from_ancestor() {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.state().borrow_mut().addon_base_paths = vec![blizzard_ui_dir()];
    load_panel_harness(&env);
    load_blizzard_addon(&env, "Blizzard_BuffFrame");
    load_blizzard_addon(&env, "Blizzard_UnitFrame");
    load_blizzard_addon(&env, "Blizzard_Deprecated_ArenaUI");

    let has_glow: bool = env
        .eval(
            r#"
            local frame = ArenaEnemyMatchFrame1
            local glow = ArenaEnemyMatchFrame1OverHealAbsorbGlow
            return frame ~= nil
                and glow ~= nil
                and frame.overHealAbsorbGlow == glow
                and glow:GetParent() ~= nil
            "#,
        )
        .expect("deprecated arena frame probe should return");

    assert!(
        has_glow,
        "ArenaEnemyMatchFrame1 should keep its named overHealAbsorbGlow through anonymous XML wrapper frames"
    );
}
}

post_wrath_ui_fixture! {
#[test]
fn group_members_pin_acquire_keeps_data_provider_on_pin() {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.state().borrow_mut().addon_base_paths = vec![blizzard_ui_dir()];
    load_panel_harness(&env);
    load_blizzard_addon(&env, "Blizzard_MapCanvasSecureUtil");
    load_blizzard_addon(&env, "Blizzard_MapCanvas");
    // Eager base addons in the game UI provide SoftCursor and SlashCommandUtil,
    // which the pinned Forever/PTR map consumers index directly.
    #[cfg(any(feature = "client-wowforever", feature = "client-ptr"))]
    load_blizzard_addon(&env, "Blizzard_GamepadSoftCursor");
    #[cfg(any(feature = "client-wowforever", feature = "client-ptr"))]
    load_blizzard_addon(&env, "Blizzard_ChatFrameBase");
    load_blizzard_addon(&env, "Blizzard_SharedMapDataProviders");
    load_blizzard_addon(&env, "Blizzard_BattlefieldMap");

    let probe: String = env
        .eval(
            r#"
            local map = BattlefieldMapFrame
            if not (map and map.ScrollContainer and map.ScrollContainer.Child) then
                return "missing_map"
            end
            map:SetMapID(C_Map.GetCurrentMapID())

            local provider = CreateFromMixins(GroupMembersDataProviderMixin)
            map:AddDataProvider(provider)

            local pin = provider.pin
            local has_pin = pin ~= nil
            local has_backref = false
            local backref_type = "nil"
            if has_pin then
                has_backref = pin.dataProvider == provider
                backref_type = type(pin.dataProvider)
            end
            return string.format("pin=%s pin_type=%s backref=%s backref_type=%s",
                tostring(has_pin), type(pin), tostring(has_backref), backref_type)
            "#,
        )
        .expect("group members pin probe should return");

    assert!(
        probe.contains("pin=true") && probe.contains("backref=true"),
        "GroupMembersDataProvider should keep the acquired pin wired to its data provider ({probe})"
    );
}
}

#[test]
fn achievement_toggle_loads_and_shows_frame() {
    if crate::common::wrath_achievement_fixtures::assert_lazy(
        r#"
        A_Admin.SetAchievementEarned(6, true)
        assert(AchievementFrame == nil)
        ToggleAchievementFrame()
        assert(IsAddOnLoaded("Blizzard_AchievementUI"))
        assert(AchievementFrame and AchievementFrame:IsShown())
        assert(AchievementFrameSummary:IsShown())
        ToggleAchievementFrame()
        assert(not AchievementFrame:IsShown())
        "#,
    ) {
        return;
    }
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.state().borrow_mut().addon_base_paths = vec![blizzard_ui_dir()];
    load_panel_harness(&env);

    if cfg!(feature = "client-wowforever") {
        // Pinned Blizzard_AchievementUI/Camelot/Blizzard_AchievementUI.lua:13
        // replaces AchievementFrame_ToggleAchievementFrame with
        // ToggleLegacyChallenges(), so the AchievementFrame panel never opens.
        let loaded: bool = env
            .eval(
                r#"
                ToggleAchievementFrame()
                return C_AddOns.IsAddOnLoaded("Blizzard_AchievementUI")
                "#,
            )
            .expect("forever achievement toggle probe should return");
        assert!(
            loaded,
            "ToggleAchievementFrame should load Blizzard_AchievementUI through its Camelot override"
        );
        return;
    }

    let (pre_toggle_source, pre_toggle_line): (Option<String>, i64) = env
        .eval(
            r#"
            local info = debug.getinfo(ToggleAchievementFrame)
            return info and info.short_src or nil, info and info.linedefined or 0
            "#,
        )
        .expect("pre-wrap toggle info should return");

    env.exec(
        r#"
        __achievement_toggle_called_load_ui = false
        __achievement_toggle_called_uiparent_load_addon = nil
        __achievement_toggle_called_toggle = false
        __achievement_toggle_called_kiosk = false
        __achievement_toggle_called_completed_any = false
        __achievement_toggle_called_can_show = false
        __achievement_toggle_called_c_addons_load_addon = nil
        __achievement_toggle_c_addons_load_result = false

        local originalCAddOnsLoadAddOn = C_AddOns.LoadAddOn
        C_AddOns.LoadAddOn = function(name, ...)
            __achievement_toggle_called_c_addons_load_addon = name
            local loaded = originalCAddOnsLoadAddOn(name, ...)
            __achievement_toggle_c_addons_load_result = loaded == true
            return loaded
        end

        local originalToggleAchievementFrame = ToggleAchievementFrame
        ToggleAchievementFrame = function(...)
            __achievement_toggle_called_toggle = true
            return originalToggleAchievementFrame(...)
        end

        local originalKioskIsEnabled = Kiosk.IsEnabled
        Kiosk.IsEnabled = function(...)
            __achievement_toggle_called_kiosk = true
            return originalKioskIsEnabled(...)
        end

        local originalHasCompletedAnyAchievement = HasCompletedAnyAchievement
        HasCompletedAnyAchievement = function(...)
            __achievement_toggle_called_completed_any = true
            return originalHasCompletedAnyAchievement(...)
        end

        local originalCanShowAchievementUI = CanShowAchievementUI
        CanShowAchievementUI = function(...)
            __achievement_toggle_called_can_show = true
            return originalCanShowAchievementUI(...)
        end

        local originalAchievementFrameLoadUI = AchievementFrame_LoadUI
        AchievementFrame_LoadUI = function(...)
            __achievement_toggle_called_load_ui = true
            return originalAchievementFrameLoadUI(...)
        end

        local originalUIParentLoadAddOn = UIParentLoadAddOn
        UIParentLoadAddOn = function(name, ...)
            __achievement_toggle_called_uiparent_load_addon = name
            return originalUIParentLoadAddOn(name, ...)
        end
        "#,
    )
    .expect("achievement toggle instrumentation should install");

    env.exec("ToggleAchievementFrame()")
        .expect("ToggleAchievementFrame should execute");

    let probe = format!(
        r#"
            local toggleInfo = debug.getinfo(ToggleAchievementFrame)
            local loadUIInfo = debug.getinfo(AchievementFrame_LoadUI)
            local toggleEnv = debug.getfenv(ToggleAchievementFrame)
            local loaded = C_AddOns.IsAddOnLoaded("Blizzard_AchievementUI")
            local shown = AchievementFrame and AchievementFrame:IsShown() or false
            local summary = string.format(
                "pre=%s:%d toggle=%s:%d load_ui=%s called_toggle=%s called_kiosk=%s called_completed=%s called_can_show=%s c_addons=%s c_addons_result=%s patch=%s toggle_env_is_global=%s toggle_env_completed=%s toggle_env_can_show=%s called_load_ui=%s called_uiparent=%s kiosk=%s disallow=%s completed=%s in_guild=%s can_show=%s",
                tostring({pre_toggle_source}),
                {pre_toggle_line},
                tostring(toggleInfo and toggleInfo.short_src or nil),
                toggleInfo and toggleInfo.linedefined or 0,
                tostring(loadUIInfo and loadUIInfo.short_src or nil),
                tostring(__achievement_toggle_called_toggle),
                tostring(__achievement_toggle_called_kiosk),
                tostring(__achievement_toggle_called_completed_any),
                tostring(__achievement_toggle_called_can_show),
                tostring(__achievement_toggle_called_c_addons_load_addon),
                tostring(__achievement_toggle_c_addons_load_result),
                tostring(__wow_toggle_achievement_patch_applied == true),
                tostring(toggleEnv == _G),
                tostring(toggleEnv and toggleEnv.HasCompletedAnyAchievement and toggleEnv.HasCompletedAnyAchievement() or false),
                tostring(toggleEnv and toggleEnv.CanShowAchievementUI and toggleEnv.CanShowAchievementUI() or false),
                tostring(__achievement_toggle_called_load_ui),
                tostring(__achievement_toggle_called_uiparent_load_addon),
                tostring(Kiosk.IsEnabled()),
                tostring(DISALLOW_FRAME_TOGGLING == true),
                tostring(HasCompletedAnyAchievement()),
                tostring(IsInGuild()),
                tostring(CanShowAchievementUI())
            )
            return loaded, shown, summary
            "#,
        pre_toggle_source = format!("{:?}", pre_toggle_source.as_deref().unwrap_or("<nil>")),
        pre_toggle_line = pre_toggle_line,
    );
    let (loaded, shown, summary): (bool, bool, String) = env
        .eval(&probe)
        .expect("achievement toggle probe should return");

    assert!(
        loaded,
        "achievement toggle should load the addon ({summary})"
    );
    assert!(
        shown,
        "achievement toggle should show the frame ({summary})"
    );
}

poi_button_panel_fixture! {
post_wrath_ui_fixture! {
#[test]
fn collections_toggle_loads_and_shows_frame() {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.state().borrow_mut().addon_base_paths = vec![blizzard_ui_dir()];
    load_panel_harness(&env);

    let toggle_type: String = env
        .eval(r#"return type(ToggleCollectionsJournal)"#)
        .expect("collections toggle type probe should return");
    assert_eq!(
        toggle_type, "function",
        "ToggleCollectionsJournal should be registered before the toggle test runs"
    );

    env.exec("ToggleCollectionsJournal(COLLECTIONS_JOURNAL_TAB_INDEX_MOUNTS)")
        .expect("ToggleCollectionsJournal should execute");

    let (loaded, shown): (bool, bool) = env
        .eval(
            r#"return C_AddOns.IsAddOnLoaded("Blizzard_Collections"), CollectionsJournal and CollectionsJournal:IsShown() or false"#,
        )
        .expect("collections toggle probe should return");

    assert!(loaded, "collections toggle should load the addon");
    assert!(shown, "collections toggle should show the frame");
}
}
}

post_wrath_ui_fixture! {
#[test]
fn encounter_toggle_loads_and_shows_frame() {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.state().borrow_mut().addon_base_paths = vec![blizzard_ui_dir()];
    load_panel_harness(&env);

    env.exec("ToggleEncounterJournal()")
        .expect("ToggleEncounterJournal should execute");

    if forever_without_encounter_journal(&env) {
        return;
    }

    let (loaded, shown): (bool, bool) = env
        .eval(
            r#"return C_AddOns.IsAddOnLoaded("Blizzard_EncounterJournal"), EncounterJournal and EncounterJournal:IsShown() or false"#,
        )
        .expect("encounter journal toggle probe should return");

    assert!(loaded, "encounter journal toggle should load the addon");
    assert!(shown, "encounter journal toggle should show the frame");
}
}

post_wrath_ui_fixture! {
#[cfg(not(feature = "client-wowforever"))]
#[test]
fn adventure_journal_dungeon_action_opens_lfd_without_recursing() {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.state().borrow_mut().addon_base_paths = vec![blizzard_ui_dir()];
    load_panel_harness(&env);
    load_blizzard_addon(&env, "Blizzard_RaidWarning");
    load_blizzard_addon(&env, "Blizzard_LFGUtil");
    load_blizzard_addon(&env, "Blizzard_GroupFinder");

    let dungeon_id = if cfg!(feature = "client-retail") { 2604 } else { 1201 };
    env.fire_event_with_args("AJ_DUNGEON_ACTION", &[rilua::Val::Num(dungeon_id as f64)])
        .expect("AJ_DUNGEON_ACTION should not overflow or error");

    let (shown, selected_lfd, dungeon_type): (bool, bool, i32) = env
        .eval(
            r#"
            return PVEFrame and PVEFrame:IsShown() or false,
                   GroupFinderFrame and GroupFinderFrame.selection == LFDParentFrame or false,
                   type(LFDQueueFrame.type) == "number" and LFDQueueFrame.type or 0
            "#,
        )
        .expect("LFD handoff probe should return");

    assert!(shown, "AJ_DUNGEON_ACTION should show the PVE frame");
    assert!(selected_lfd, "AJ_DUNGEON_ACTION should select the LFD parent frame");
    assert_eq!(dungeon_type, dungeon_id, "linked dungeon should become LFD type");
}
}

post_wrath_ui_fixture! {
#[test]
fn encounter_journal_display_dungeon_instance_does_not_recurse() {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.state().borrow_mut().addon_base_paths = vec![blizzard_ui_dir()];
    load_panel_harness(&env);

    if forever_without_encounter_journal(&env) {
        return;
    }

    env.exec("ToggleEncounterJournal()")
        .expect("ToggleEncounterJournal should execute");
    env.exec("EncounterJournal_DisplayInstance(1271)")
        .expect("displaying a linked dungeon instance should not overflow or error");

    let (instance_id, encounter_shown): (i32, bool) = env
        .eval(
            r#"
            return EncounterJournal.instanceID or 0,
                   EncounterJournal.encounter and EncounterJournal.encounter:IsShown() or false
            "#,
        )
        .expect("display instance probe should return");

    assert_eq!(instance_id, 1271);
    assert!(
        encounter_shown,
        "dungeon display should show the encounter panel"
    );
}
}

// The Journeys panel is mainline content: only the Retail, PTR and Forever
// caches ship `Blizzard_EncounterJournal/Mainline/Blizzard_Journeys.lua` and
// `.xml` (`data/blizzard-ui-files/{retail,ptr,wowforever}.txt`). The Mists,
// Era and Anniversary caches contain only `Localization.lua` plus the
// `Cata`/`Mists` subdirectories, so they have no `JourneysFrame` and cannot
// seed a current-tier row. Gate on the profiles whose pinned caches ship
// those files.
retail_ptr_forever_toc_fixture! {
#[test]
fn encounter_journal_journeys_frame_seeds_current_major_factions_without_tww_leak() {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.state().borrow_mut().addon_base_paths = vec![blizzard_ui_dir()];
    load_panel_harness(&env);

    env.exec("ToggleEncounterJournal()")
        .expect("ToggleEncounterJournal should execute");

    if forever_without_encounter_journal(&env) {
        return;
    }

    let (count, names, expansion): (i32, String, i32) = env
        .eval(
            r#"
            local frame = EncounterJournal and EncounterJournal.JourneysFrame
            if not frame then
                return -1, "", -1
            end
            frame:Refresh()
            local out = {}
            for _, entry in ipairs(frame.renownJourneyData) do
                out[#out + 1] = entry.name
            end
            return #frame.renownJourneyData, table.concat(out, "|"), frame.expansionFilter or LE_EXPANSION_LEVEL_CURRENT
            "#,
        )
        .expect("Journeys frame probe should return");

    assert_eq!(expansion, 11, "current Journeys tier should be Midnight");
    assert_eq!(
        count, 4,
        "current Midnight Journeys should show the four major-faction rows: {names}"
    );
    assert!(
        names.contains("Silvermoon Court")
            && names.contains("Amani Tribe")
            && names.contains("Hara'ti")
            && names.contains("The Singularity"),
        "current Midnight Journeys should show current faction rows: {names}"
    );
    assert_eq!(
        names.contains("Hallowfall Arathi")
            || names.contains("Council of Dornogal")
            || names.contains("The Assembly of the Deeps")
            || names.contains("The Severed Threads"),
        false,
        "current Midnight Journeys must not show War Within rows; count={count}, names={names}"
    );
}
}

#[cfg(feature = "client-retail")]
#[test]
fn mount_filter_events_follow_displayed_list_changes() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec("C_MountJournal.SetDefaultFilters()").unwrap();
    env.state().borrow_mut().events.drain();
    env.exec("C_MountJournal.SetCollectedFilterSetting(1, false)")
        .unwrap();
    let events = env.state().borrow_mut().events.drain();
    assert_eq!(
        events
            .iter()
            .filter(|event| event.name == "MOUNT_JOURNAL_SEARCH_UPDATED")
            .count(),
        1
    );
    env.exec("C_MountJournal.SetCollectedFilterSetting(1, false)")
        .unwrap();
    assert!(
        env.state()
            .borrow()
            .events
            .pending()
            .iter()
            .all(|event| event.name != "MOUNT_JOURNAL_SEARCH_UPDATED")
    );
    env.exec("C_MountJournal.SetDefaultFilters()").unwrap();
    let events = env.state().borrow_mut().events.drain();
    assert_eq!(
        events
            .iter()
            .filter(|event| event.name == "MOUNT_JOURNAL_SEARCH_UPDATED")
            .count(),
        1
    );
    env.exec("C_MountJournal.SetSearch('not-a-real-mount-name')")
        .unwrap();
    let events = env.state().borrow_mut().events.drain();
    assert_eq!(
        events
            .iter()
            .filter(|event| event.name == "MOUNT_JOURNAL_SEARCH_UPDATED")
            .count(),
        1
    );
}

#[test]
fn mail_frame_runtime_load_skips_glue_only_dependency() {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.state().borrow_mut().addon_base_paths = vec![blizzard_ui_dir()];
    load_panel_harness(&env);

    let (loaded, reason, mail_frame, unit_popup_shared, glue_xml): (
        bool,
        Option<String>,
        bool,
        bool,
        bool,
    ) = env
        .eval(
            r#"
            local loaded, reason = C_AddOns.LoadAddOn("Blizzard_MailFrame")
            return loaded,
                   reason,
                   MailFrame ~= nil,
                   C_AddOns.IsAddOnLoaded("Blizzard_UnitPopupShared"),
                   C_AddOns.IsAddOnLoaded("Blizzard_GlueXML")
            "#,
        )
        .expect("MailFrame runtime load should return");

    assert!(
        loaded,
        "Blizzard_MailFrame should load when its dependency chain contains a Glue-only \
         dependency, reason: {}",
        reason.unwrap_or_else(|| "<nil>".to_string())
    );
    assert!(mail_frame, "Blizzard_MailFrame XML should create MailFrame");
    assert!(
        unit_popup_shared,
        "Blizzard_UnitPopupShared should load through FriendsFrame's optional dependency list"
    );
    assert!(
        !glue_xml,
        "Blizzard_GlueXML declares `## AllowLoad: Glue` and must not load on the Game screen"
    );
}

fn fire_panel_harness_startup_events(env: &WowLuaEnv) {
    common::fire_addon_loaded(env, "WoWUISim");
    for event in ["VARIABLES_LOADED", "PLAYER_LOGIN"] {
        let _ = env.fire_event(event);
    }
    common::fire_player_entering_world(env, true, false);
    for event in [
        "UPDATE_BINDINGS",
        "DISPLAY_SIZE_CHANGED",
        "UI_SCALE_CHANGED",
    ] {
        let _ = env.fire_event(event);
    }
}

fn load_panel_harness_addons(env: &WowLuaEnv, ui: &std::path::Path) {
    for addon_name in PANEL_HARNESS_ADDONS {
        if !profile_ships_addon(addon_name) {
            continue;
        }
        let toc_path = find_toc_file(&ui.join(addon_name))
            .unwrap_or_else(|| panic!("{addon_name} TOC for active profile should exist"));
        load_addon(&env.loader_env(), &toc_path)
            .unwrap_or_else(|error| panic!("{addon_name} should load in panel harness: {error}"));
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_class_color_cache_uses_base_color_bytes() {
    let env = load_achievement_ui_consumer();
    let count = if cfg!(feature = "client-wowforever") {
        9
    } else {
        15
    };
    env.exec(&format!("expectedClassCount={count}")).unwrap();
    env.exec(r#"
        local function check(class, expected)
            local r,g,b,hex = GetClassColor(class)
            assert(math.floor(r*255+.5)==expected[1], class .. " red byte: " .. r)
            assert(math.floor(g*255+.5)==expected[2], class .. " green byte: " .. g)
            assert(math.floor(b*255+.5)==expected[3], class .. " blue byte: " .. b)
            assert(hex == expected[4], class .. ': ' .. tostring(hex))
        end
        check('PALADIN', {244,140,186,'fff48cba'})
        check('MAGE', {63,199,235,'ff3fc7eb'})
        assert(select('#', C_ClassColor.GetClassColor('NOT_A_CLASS')) == 0)
        check('NOT_A_CLASS', {255,255,255,'ffffffff'})
        local count = 0
        for _ in pairs(RAID_CLASS_COLORS) do count=count+1 end
        assert(count == expectedClassCount, 'class count: '..count)
        local tr,tg,tb = C_ClassColor.GetClassColor('PALADIN', CreateColor(128/255,1,0)):GetRGBAsBytes()
        assert(tr==122 and tg==140 and tb==0, 'tint must not change the class cache')
        check('PALADIN', {244,140,186,'fff48cba'})
    "#).unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_class_color_cache_uses_profile_channel_precision() {
    let env = load_achievement_ui_consumer();
    // INFERRED class-color publication: use the verified ordinary packed RGB
    // arithmetic from Retail 70688 and Forever 70707, not binary64 division.
    let actual: ((f64, f64, f64), (f64, f64, f64)) = (
        env.eval("local r,g,b = GetClassColor('PALADIN'); return r,g,b")
            .unwrap(),
        env.eval("local r,g,b = GetClassColor('MAGE'); return r,g,b")
            .unwrap(),
    );
    let expected = if cfg!(feature = "client-wowforever") {
        (
            (0.95686274766922, 0.5490196347236633, 0.729411780834198),
            (0.24705882370471954, 0.7803921699523926, 0.9215686321258545),
        )
    } else {
        (
            (0.9568628072738647, 0.5490196347236633, 0.729411780834198),
            (0.24705883860588074, 0.7803922295570374, 0.9215686917304993),
        )
    };
    assert_eq!(actual, expected);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_forever_pet_card_empty_base_text_and_tuple_counts() {
    let env = load_achievement_ui_consumer();
    env.state().borrow_mut().world.pets[0].custom_name = Some("Sprocket".into());
    env.exec(FOREVER_PET_CARD).unwrap();
    let pet_id = {
        let mut state = env.state().borrow_mut();
        let pet = &mut state.world.pets[0];
        pet.species_id = 0;
        pet.pet_id.clone()
    };
    env.exec(&format!(
        "assert(select('#', C_PetJournal.GetPetInfoByPetID({pet_id:?})) == 7)"
    ))
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
const FOREVER_PET_CARD: &str = r#"
        assert(C_AddOns.LoadAddOn('Blizzard_Collections'))
        A_Admin.SetManualClock(100)
        ToggleCollectionsJournal(2)
        for _, row in ipairs({{39,'Mechanical Squirrel','Sprocket'}, {40,'Bombay','Bombay'}}) do
            C_PetJournal.SetSearchFilter(row[2]); A_Admin.AdvanceTime(.4)
            local id, species = C_PetJournal.GetPetInfoByIndex(1)
            assert(species == row[1] and id)
            PetJournal_ShowPetCardByID(id)
            local card = PetJournalPetCard.PetInfo
            assert(card.name:GetText() == row[3] and card.sourceText == '' and card.description == nil)
            assert(card.subName:IsShown() == (row[2] ~= row[3]))
            if card.subName:IsShown() then assert(card.subName:GetText() == row[2]) end
            local button = PetJournal.ScrollBox:FindFrameByPredicate(function(_,data) return data.index==1 end)
            assert(button and button.name:GetText() == row[3])
            assert(select('#', C_PetJournal.GetPetInfoByIndex(1)) == 18)
            GameTooltip:Hide(); card:GetScript('OnEnter')(card)
            assert(not GameTooltip:IsShown(), 'empty source must not open portrait tooltip')
            assert(select('#', C_PetJournal.GetPetInfoByPetID(id)) == 18, 'found pet tuple count: '..row[2])
        end
        assert(select('#', C_PetJournal.GetPetInfoByPetID('missing')) == 0)
    "#;

#[cfg(feature = "client-retail")]
#[test]
fn original_retail_pet_card_preserves_item_text_and_flag_order() {
    let env = load_achievement_ui_consumer();
    env.exec(RETAIL_PET_CARD).unwrap();
}

#[cfg(feature = "client-retail")]
const RETAIL_PET_CARD: &str = r#"
    assert(C_AddOns.LoadAddOn('Blizzard_Collections'))
    A_Admin.SetManualClock(100)
    ToggleCollectionsJournal(2)
    local cases = {
        {39, 4401, 'Mechanical Squirrel', 2671, 7937, true, false, 'Engineering'},
        {40, 8485, 'Bombay Cat', 7385, 5556, true, false, 'Donni Anthania'},
        {1266, 101771, 'Xu-Fu, Cub of Xuen', 71942, 49846, false, true, 'Tournament of Celestials'},
    }
    for _, row in ipairs(cases) do
        local name, _, _, creature, source, description, _, _, tradable, unique, _, display, species = C_PetJournal.GetPetInfoByItemID(row[2])
        assert(name==row[3] and species==row[1] and creature==row[4] and display==row[5])
        assert(tradable==row[6] and unique==row[7] and source:find(row[8],1,true))
        local _,_,_,_,_,_,_,_,speciesTrade,speciesUnique = C_PetJournal.GetPetInfoBySpeciesID(species)
        assert(speciesTrade==tradable and speciesUnique==unique)
        C_PetJournal.SetSearchFilter(name); A_Admin.AdvanceTime(.4)
        local id = C_PetJournal.GetPetInfoByIndex(1)
        PetJournal_ShowPetCardByID(id)
        local card = PetJournalPetCard.PetInfo
        assert(card.name:GetText()==name and card.sourceText==source and card.description:find(description,1,true))
        GameTooltip:Hide(); GameTooltip:ClearLines()
        card:GetScript('OnEnter')(card)
        assert(GameTooltip:IsShown())
        local notTrade, uniqueLine
        for i=1,GameTooltip:NumLines() do
            local text=GameTooltip:GetLeftLine(i):GetText()
            if text==BATTLE_PET_NOT_TRADABLE then notTrade=i end
            if text==ITEM_UNIQUE then uniqueLine=i end
        end
        assert((notTrade~=nil)==(not tradable) and (uniqueLine~=nil)==unique)
        if uniqueLine and notTrade then assert(notTrade<uniqueLine) end
    end
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_pet_card_owned_and_species_tradability() {
    use wow_ui_sim::lua_api::state::PetJournalOwnedFlags;
    let env = load_achievement_ui_consumer();
    env.exec("assert(C_AddOns.LoadAddOn('Blizzard_Collections')); A_Admin.SetManualClock(100); ToggleCollectionsJournal(2)").unwrap();
    for (species_flags, instance_flags, secondary, tradable, unique) in [
        (2, 1 << 9, Some(39), false, false),
        (2, 0, Some(39), true, false),
        (66, 0, Some(40), false, true),
        (2, 0, None, false, false),
    ] {
        let id = {
            let mut sim = env.state().borrow_mut();
            sim.world
                .pets
                .iter_mut()
                .find(|pet| pet.species_id == 40)
                .unwrap()
                .journal_species_flags = Some(16);
            let pet = &mut sim.world.pets[0];
            pet.journal_species_flags = Some(species_flags);
            pet.journal_owned_flags = Some(PetJournalOwnedFlags {
                instance_flags,
                secondary_species_id: secondary,
            });
            pet.pet_id.clone()
        };
        env.exec(&format!(
            "local id, ownedTrade, unique = {id:?}, {tradable}, {unique}; {PET_TRADABILITY}"
        ))
        .unwrap();
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const PET_TRADABILITY: &str = r#"
    PetJournal_ShowPetCardByID(id)
    local card = PetJournalPetCard.PetInfo
    assert(card.tradable == ownedTrade and card.unique == unique, 'owned card flags')
    PetJournal_ShowPetCardBySpeciesID(39)
    assert(card.tradable == true and card.unique == unique, 'unowned card flags')
"#;

#[cfg(feature = "client-retail")]
#[test]
fn original_lfg_reward_hover_reads_supplied_encounters() {
    use wow_ui_sim::lua_api::state::LfgProposalState;
    let env = load_achievement_ui_consumer();
    env.exec("assert(C_AddOns.LoadAddOn('Blizzard_GroupFinder'))")
        .unwrap();
    env.state().borrow_mut().lfg_active_proposal = Some(LfgProposalState {
        category: 1,
        dungeon_id: 2604,
        encounters: supplied_reward_encounters(true),
    });
    for (killed, mask) in [(true, 4), (true, 8), (false, 0)] {
        {
            let mut sim = env.state().borrow_mut();
            sim.lfg_proposal_encounters
                .insert(2604, supplied_reward_encounters(killed));
            sim.lfg_encounter_masks.insert(2604, (mask, vec![4, 8]));
        }
        env.exec(&format!(
            "local killed, mask={killed}, {mask}; {LFG_REWARD_HOVER}"
        ))
        .unwrap();
    }
}

#[cfg(feature = "client-retail")]
fn supplied_reward_encounters(
    killed: bool,
) -> Vec<wow_ui_sim::lua_api::state::LfgProposalEncounter> {
    use wow_ui_sim::lua_api::state::LfgProposalEncounter;
    vec![
        LfgProposalEncounter {
            name: "Supplied Zulu".into(),
            killed,
        },
        LfgProposalEncounter {
            name: "Supplied Alpha".into(),
            killed: false,
        },
    ]
}

#[cfg(feature = "client-retail")]
const LFG_REWARD_HOVER: &str = r#"
    local icon = CreateFrame('Frame', nil, UIParent)
    icon.dungeonID = 2604
    GameTooltip:Hide(); GameTooltip:ClearLines()
    LFGRewardsFrameEncounterList_OnEnter(icon)
    assert(GameTooltip:IsShown() == killed, 'reward hover visibility')
    if killed then
        assert(GameTooltip:NumLines() == 3, 'reward line count')
        assert(GameTooltip:GetLeftLine(1):GetText() == format(ERR_LOOT_GONE, 1, 2))
        for index, expected in ipairs({'Supplied Zulu', 'Supplied Alpha'}) do
            local line = GameTooltip:GetLeftLine(index + 1)
            assert(line:GetText() == expected, 'reward row order')
            local color = index == 1 and RED_FONT_COLOR or NORMAL_FONT_COLOR
            local r,g,b = line:GetTextColor()
            assert(math.abs(r-color.r)<.01 and math.abs(g-color.g)<.01 and math.abs(b-color.b)<.01)
        end
    end
    local name, texture, dead, flag = GetLFGDungeonEncounterInfo(2604,1)
    assert(name == 'Supplied Zulu' and texture == nil and dead == killed and flag == (mask == 4), 'first encounter tuple')
    local name, texture, dead, flag = GetLFGDungeonEncounterInfo(2604,2)
    assert(name == 'Supplied Alpha' and texture == nil and dead == false and flag == (mask == 8), 'second encounter tuple')
    assert(select(4,GetLFGProposalEncounter(1)) == (mask==4))
    assert(select(4,GetLFGProposalEncounter(2)) == (mask==8))
    local a,b,c,d = GetLFGDungeonEncounterInfo(2604,3)
    assert(select('#',GetLFGDungeonEncounterInfo(2604,3)) == 4 and a==nil and b==nil and c==nil and d==nil)
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_listing_hover_shows_zero_and_positive_counts() {
    let env = load_achievement_ui_consumer();
    env.exec(FOREVER_LISTING_COUNTS).unwrap();
}

#[cfg(feature = "client-wowforever")]
const FOREVER_LISTING_COUNTS: &str = r#"
    assert(C_AddOns.LoadAddOn('Blizzard_GroupFinder_VanillaStyle'))
    local row=CreateFrame('Frame', 'Km75ListingRow', UIParent, 'LFGListingActivityRowTemplate')
    local icon=row.InstanceLockWarningIcon
    for _, counts in ipairs({{0,0},{2,4}}) do
        icon.encountersCompleted,icon.encountersTotal=counts[1],counts[2]
        GameTooltip:Hide(); GameTooltip:ClearLines()
        icon:GetScript('OnEnter')(icon)
        assert(GameTooltip:IsShown() and GameTooltip:NumLines()==1)
        assert(GameTooltip:GetLeftLine(1):GetText()==format(BOSSES_KILLED,unpack(counts)))
        icon:GetScript('OnLeave')(icon)
        assert(not GameTooltip:IsShown())
    end
"#;

#[cfg(feature = "client-retail")]
#[test]
fn achievement_original_guild_reputation_row_follows_supplied_requirement() {
    use wow_ui_sim::lua_api::state::AchievementGuildRep;
    let env = load_achievement_ui_consumer();
    env.exec(r#"assert(C_AddOns.LoadAddOn('Blizzard_AchievementUI'))"#)
        .unwrap();
    for (has_rep, rep_level) in [(false, 5), (true, 7)] {
        env.state().borrow_mut().achievement_guild_rep.insert(
            6,
            AchievementGuildRep {
                requires_rep: true,
                has_rep,
                rep_level: Some(rep_level),
            },
        );
        let script = include_str!("fixtures/keep_models_77/guild-reputation.lua");
        env.exec(&format!(
            "local has_rep, rep_level = {has_rep}, {rep_level}\n{script}"
        ))
        .unwrap();
    }
    env.state().borrow_mut().achievement_guild_rep.clear();
    env.exec(
        r#"
        local objectives = AchievementFrameAchievementsObjectives
        objectives:Clear()
        objectives.completed = false
        AchievementObjectives_DisplayCriteria(objectives, 6)
        assert(not objectives.RepCriteria:IsShown())
        assert(select('#', GetAchievementGuildRep(6)) == 1, 'absent requirement returns one false')
    "#,
    )
    .unwrap();
}
