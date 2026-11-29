//! Integration tests for ShowUIPanel toggle and interaction behaviors.
//!
//! Tests panel displacement, coexistence, and toggling via Blizzard global functions.

use crate::common;

use std::path::PathBuf;
use wow_ui_sim::loader::{discover_blizzard_addon_closure_for_screen, load_addon};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

fn blizzard_ui_dir() -> PathBuf {
    wow_ui_sim::client_profile::blizzard_ui_addons_dir_under(std::path::Path::new(env!(
        "CARGO_MANIFEST_DIR"
    )))
}

/// Load PlayerSpells through the runtime API so declared dependencies and
/// `ADDON_LOADED` behavior match the client.
fn load_player_spells(env: &WowLuaEnv) {
    let (loaded, reason): (bool, Option<String>) = env
        .eval(r#"return C_AddOns.LoadAddOn("Blizzard_PlayerSpells")"#)
        .expect("Blizzard_PlayerSpells load should return");
    assert!(loaded, "Blizzard_PlayerSpells should load: {reason:?}");
}

/// Eager panel publishers. The loader resolves each root's declared TOC
/// dependencies and the real `LoadFirst`/dependency order, so the fixture does
/// not hand-order the shared FrameXML / ChatFrame / AutoComplete chain.
const PANEL_ADDONS: &[&str] = &[
    "Blizzard_SharedXMLBase",
    "Blizzard_Colors",
    "Blizzard_SharedXML",
    "Blizzard_Menu",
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
    "Blizzard_GameMenuEsc",
    "Blizzard_UIParentUtil",
    "Blizzard_Game",
    "Blizzard_ChatFrameBase",
    "Blizzard_ChatFrame",
    "Blizzard_GuildControlUI",
    "Blizzard_TimerunningUtil",
    "Blizzard_FrameXMLUtil",
    "Blizzard_Communities",
    "Blizzard_StoreUI",
    "Blizzard_MicroMenu",
    "Blizzard_ManagedFrameSystem",
    "Blizzard_EditMode",
    "Blizzard_GarrisonBase",
    "Blizzard_GameTooltip",
    "Blizzard_StaticPopup_Game",
    "Blizzard_TransmogShared",
    "Blizzard_UIParentPanelManager",
    "Blizzard_Settings_Shared",
    "Blizzard_SettingsDefinitions_Shared",
    "Blizzard_SettingsDefinitions_Frame",
    "Blizzard_ItemButton",
    "Blizzard_QuickKeybind",
    "Blizzard_FrameXML",
    "Blizzard_UIPanels_Game",
    "Blizzard_ActionBar",
    "Blizzard_UnitFrame",
    "Blizzard_TokenUI",
    "Blizzard_HousingTemplates",
    "Blizzard_HousingModelPreview",
    "Blizzard_HousingBlueprint",
];

fn setup_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);

    {
        let mut state = env.state().borrow_mut();
        state.addon_base_paths = vec![blizzard_ui_dir()];
    }

    if cfg!(feature = "client-wrath") {
        common::panel_fixtures::load_wrath_panel_core(&env);
        env.apply_post_load_workarounds();
        fire_startup_events(&env);
        return env;
    }

    load_panel_publishers(&env);

    env.apply_post_load_workarounds();
    env.exec(r#"CHARACTERFRAME_SUBFRAMES = { "PaperDollFrame", "ReputationFrame", "TokenFrame" }"#)
        .expect("character subframe fixture should restore cleanup-pruned constant");
    fire_startup_events(&env);
    env
}

fn load_panel_publishers(env: &WowLuaEnv) {
    let ui = blizzard_ui_dir();
    let mut roots = PANEL_ADDONS.to_vec();
    if wow_ui_sim::client_profile::ACTIVE == wow_ui_sim::client_profile::ClientProfile::Retail {
        roots.push("Blizzard_HousingTutorials");
    }
    for (name, toc_path) in
        discover_blizzard_addon_closure_for_screen(&ui, ScreenKind::Game, &roots)
    {
        load_addon(&env.loader_env(), &toc_path)
            .unwrap_or_else(|error| panic!("[load {name}] FAILED: {error}"));
        // The low-level loader does not dispatch startup's ADDON_LOADED event.
        // ContainerFrameSettingsManager creates its original token tracker when
        // Blizzard_TokenUI finishes, before VARIABLES_LOADED configures bags.
        let arguments = wow_ui_sim::loader::addon_loaded_arguments(
            &env.state().borrow(),
            &name,
            env.lua_string(&name),
        );
        env.fire_event_with_args("ADDON_LOADED", &arguments)
            .expect("original panel owners receive their load-completion event");
    }
    load_lod_bootstrap(env, &ui, "Blizzard_Collections");
    load_lod_bootstrap(env, &ui, "Blizzard_Professions");

    load_achievement_bootstrap(env, &ui);
}

fn load_lod_bootstrap(env: &WowLuaEnv, ui: &std::path::Path, addon_name: &str) {
    let relative = format!("{addon_name}/{addon_name}_Bootstrap.lua");
    // Only mainline clients split the LoD publisher into a `_Bootstrap.lua`.
    // The classic TOCs load `Classic\Blizzard_Collections.lua` directly and
    // ship no such file (`data/blizzard-ui-files/{mists,era,anniversary}.txt`
    // contain no entry; only retail/ptr/wowforever do), so requiring it here
    // would assert the Retail client's file layout on classic profiles.
    let ships_bootstrap =
        wow_ui_sim::blizzard_ui_sync::manifest_entries().any(|entry| entry == relative.as_str());
    if !ships_bootstrap {
        return;
    }
    let path = ui
        .join(addon_name)
        .join(format!("{addon_name}_Bootstrap.lua"));
    let source = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
    let source = source.replacen(
        "local AddonName = ...;",
        &format!("local AddonName = {addon_name:?};"),
        1,
    );
    env.exec(&source)
        .unwrap_or_else(|error| panic!("failed to load {}: {error}", path.display()));
}

fn load_achievement_bootstrap(env: &WowLuaEnv, ui: &std::path::Path) {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
    // Forever's Camelot toggle calls ToggleLegacyChallenges, published by the
    // Blizzard_LegacySystem bootstrap (the 9003cf923b-retired toggle copy used
    // to stand in for both bootstraps).
    let owners: &[&str] = match ACTIVE {
        ClientProfile::Retail => &["Blizzard_AchievementUI"],
        ClientProfile::WowForever => &["Blizzard_AchievementUI", "Blizzard_LegacySystem"],
        _ => return,
    };
    let startup =
        wow_ui_sim::loader::discover_blizzard_startup_addons_for_screen(ui, ScreenKind::Game);
    if ACTIVE == ClientProfile::Retail {
        assert_housing_startup_owner(&startup);
    }
    for owner in owners {
        load_startup_bootstrap(env, &startup, owner);
    }
}

fn load_startup_bootstrap(
    env: &WowLuaEnv,
    startup: &[wow_ui_sim::loader::StartupAddon],
    owner: &str,
) {
    let addon = startup
        .iter()
        .find(|addon| addon.name == owner)
        .unwrap_or_else(|| panic!("normal startup includes the original {owner} bootstrap"));
    // Full startup promotes this owner via implicit prerequisites; the partial
    // fixture needs only its original TOC bootstrap before the lazy toggle.
    let toc = wow_ui_sim::toc::TocFile::from_file(&addon.toc_path).unwrap();
    assert!(toc.is_load_on_demand() && toc.has_bootstrap_files());
    wow_ui_sim::loader::load_addon_bootstrap_from_toc(&env.loader_env(), &toc)
        .unwrap_or_else(|error| panic!("original {owner} bootstrap loads: {error}"));
}

fn assert_housing_startup_owner(startup: &[wow_ui_sim::loader::StartupAddon]) {
    let tutorials = startup
        .iter()
        .position(|addon| addon.name == "Blizzard_Tutorials")
        .expect("original Tutorials dependency is selected");
    let housing = startup
        .iter()
        .position(|addon| addon.name == "Blizzard_HousingTutorials")
        .expect("standard Game housing tutorials are selected by normal Retail startup");
    assert!(
        tutorials < housing,
        "original dependency precedes housing tutorial owner"
    );
    assert_eq!(
        startup[housing].kind,
        wow_ui_sim::loader::StartupAddonLoadKind::Full
    );
}

fn assert_retail_provider(env: &WowLuaEnv, function: &str, suffix: &str) {
    if wow_ui_sim::client_profile::ACTIVE != wow_ui_sim::client_profile::ClientProfile::Retail {
        return;
    }
    env.exec(&format!(
        r#"
        local info = debug.getinfo({function}, 'S')
        assert(info and info.what == 'Lua', 'original Lua provider required')
        local source = info.source:gsub('\\', '/')
        local suffix = {suffix:?}
        assert(source:sub(-#suffix) == suffix, source)
    "#
    ))
    .expect("selected original provider source ownership");
}

fn fire_startup_events(env: &WowLuaEnv) {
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

#[test]
fn show_ui_panel_displaces_previous_occupant() {
    test_timeout! {
        let env = setup_env();
        // UIParentPanelManager manages left/center/right slots. When two panels both
        // have pushable=0 and a left slot is occupied, the new panel replaces the old.
        // CharacterFrame (pushable=3) gets pushed to center instead of replaced.
        //
        // Test 1: Pushable panel gets pushed to center (not closed)
        // CharacterFrame (pushable=3) in left, then FriendsFrame (pushable=0) opens
        // → CharacterFrame pushed to center, both visible
        let result: String = env.eval(r#"
            if not CharacterFrame or not FriendsFrame then
                return "missing_frames"
            end
            ShowUIPanel(CharacterFrame)
            if not CharacterFrame:IsShown() then return "char_not_shown" end
            ShowUIPanel(FriendsFrame)
            if not FriendsFrame:IsShown() then return "friends_not_shown" end
            -- CharacterFrame should be pushed to center, still visible
            if not CharacterFrame:IsShown() then return "char_should_be_pushed_not_closed" end
            return "ok"
        "#).unwrap();
        assert_eq!(result, "ok", "Pushable panel should be pushed to center, not closed: {result}");

        // Test 2: Non-pushable panel replaces another non-pushable panel
        // When both panels have pushable=0, the old one is replaced (hidden).
        let result: String = env.eval(r#"
            -- Close everything first
            CloseAllWindows()
            -- Register two test panels with pushable=0
            local a = CreateFrame("Frame", "TestPanelA", UIParent)
            a:SetSize(300, 400)
            a:Hide()
            UIPanelWindows["TestPanelA"] = { area = "left", pushable = 0, whileDead = 1 }
            local b = CreateFrame("Frame", "TestPanelB", UIParent)
            b:SetSize(300, 400)
            b:Hide()
            UIPanelWindows["TestPanelB"] = { area = "left", pushable = 0, whileDead = 1 }

            ShowUIPanel(a)
            if not a:IsShown() then return "a_not_shown" end
            ShowUIPanel(b)
            if not b:IsShown() then return "b_not_shown" end
            if a:IsShown() then return "a_not_replaced" end
            return "ok"
        "#).unwrap();
        assert_eq!(result, "ok", "Non-pushable panel should replace previous non-pushable occupant: {result}");
    }
}

#[test]
fn player_spells_panel_replaces_character_frame() {
    test_timeout! {
        let env = setup_env();
        if cfg!(feature = "client-wrath") {
            env.exec(r#"
                ShowUIPanel(CharacterFrame)
                assert(CharacterFrame:IsShown())
                ShowUIPanel(SpellBookFrame)
                assert(SpellBookFrame:IsShown(), "legacy spellbook should open")
                assert(CharacterFrame:IsShown(), "legacy character panel is pushable")
                assert(GetUIPanel("left") == SpellBookFrame)
                assert(GetUIPanel("center") == CharacterFrame)
            "#).expect("native spellbook displaces the left slot, not the pushable character panel");
            return;
        }
        load_player_spells(&env);

        // Retail 12.1.0.69497 closes CharacterFrame when PlayerSpells opens.
        let result: String = env.eval(r#"
            if not CharacterFrame then return "no_char_frame" end
            if not PlayerSpellsFrame then return "no_spellbook_frame" end

            ShowUIPanel(CharacterFrame)
            if not CharacterFrame:IsShown() then return "char_not_shown" end

            ShowUIPanel(PlayerSpellsFrame)
            if not PlayerSpellsFrame:IsShown() then return "spellbook_not_shown" end
            if CharacterFrame:IsShown() then return "char_not_closed" end
            return "ok"
        "#).unwrap();
        assert_eq!(result, "ok", "PlayerSpells should replace CharacterFrame: {result}");
    }
}

#[test]
fn toggle_spellbook_legacy_global_opens_and_closes_spellbook_panel() {
    test_timeout! {
        let env = setup_env();
        if cfg!(feature = "client-wrath") {
            env.exec(r#"
                ToggleSpellBook(BOOKTYPE_SPELL)
                assert(SpellBookFrame:IsShown() and SpellBookFrame.bookType == BOOKTYPE_SPELL)
                ToggleSpellBook(BOOKTYPE_SPELL)
                assert(not SpellBookFrame:IsShown())
            "#).expect("native spellbook toggle");
            return;
        }
        load_player_spells(&env);

        let result: String = env.eval(r#"
            if not ToggleSpellBook then
                return "missing_toggle_spellbook"
            end

            ToggleSpellBook(BOOKTYPE_SPELL)
            if not PlayerSpellsFrame or not PlayerSpellsFrame:IsShown() then
                return "spellbook_not_shown"
            end
            if not PlayerSpellsFrame.SpellBookFrame or not PlayerSpellsFrame.SpellBookFrame:IsShown() then
                return "spellbook_tab_not_shown"
            end

            ToggleSpellBook(BOOKTYPE_SPELL)
            if PlayerSpellsFrame:IsShown() then
                return "spellbook_not_hidden"
            end

            return "ok"
        "#).unwrap();
        assert_eq!(
            result,
            "ok",
            "ToggleSpellBook(BOOKTYPE_SPELL) should toggle the spellbook panel: {result}"
        );
    }
}

#[test]
fn toggle_player_spells_frame_opens_and_closes_talent_panel() {
    test_timeout! {
        let env = setup_env();
        if cfg!(feature = "client-wrath") {
            env.exec(r#"
                ToggleTalentFrame()
                assert(PlayerTalentFrame:IsShown(), "native talent panel should open")
                print('talent diagnostic after open', GetNumTalentTabs(), PanelTemplates_GetSelectedTab(PlayerTalentFrame), PlayerTalentFrameTab1:IsShown())
                ToggleTalentFrame()
                print('talent diagnostic after close', PlayerTalentFrame:IsShown())
                assert(not PlayerTalentFrame:IsShown(), "native talent panel should close")
                assert(GetNumTalentTabs() == 3)
                local name, icon, _, background = GetTalentTabInfo(1)
                assert(name == 'Retribution' and icon == 135873 and background == 'PaladinCombat')
                local talent, talentIcon, tier, column, _, maximum = GetTalentInfo(1, 1)
                assert(talent == 'Improved Blessing of Might' and talentIcon == 135906)
                assert(tier == 2 and column == 3 and maximum == 2)
                assert(GetNumTalents(1) == 26 and GetNumTalents(2) == 26)
            "#).expect("native talent lazy loader and toggle");
            return;
        }
        load_player_spells(&env);

        let result: String = env.eval(r#"
            if not PlayerSpellsUtil or not PlayerSpellsUtil.TogglePlayerSpellsFrame then
                return "missing_toggle_player_spells_frame"
            end

            PlayerSpellsUtil.TogglePlayerSpellsFrame()
            if not PlayerSpellsFrame or not PlayerSpellsFrame:IsShown() then
                return "player_spells_not_shown"
            end

            PlayerSpellsUtil.TogglePlayerSpellsFrame()
            if PlayerSpellsFrame:IsShown() then
                return "player_spells_not_hidden"
            end

            return "ok"
        "#).unwrap();
        assert_eq!(
            result,
            "ok",
            "PlayerSpellsUtil.TogglePlayerSpellsFrame() should toggle the talent panel: {result}"
        );
    }
}

poi_button_panel_fixture! {
post_wrath_ui_fixture! {
#[test]
fn toggle_collections_journal_opens_mounts_pets_and_toys_tabs_and_accepts_search_text() {
    test_timeout! {
        let env = setup_env();

        let result: String = env.eval(r#"
            if not ToggleCollectionsJournal then
                return "missing_toggle_collections_journal"
            end

            local cases = {
                { COLLECTIONS_JOURNAL_TAB_INDEX_MOUNTS, "MountJournal", "searchBox", "gryphon" },
                { COLLECTIONS_JOURNAL_TAB_INDEX_PETS, "PetJournal", "searchBox", "cat" },
                { COLLECTIONS_JOURNAL_TAB_INDEX_TOYS, "ToyBox", "searchBox", "ball" },
            }

            for _, case in ipairs(cases) do
                local tabIndex, childName, searchKey, searchText = case[1], case[2], case[3], case[4]
                ToggleCollectionsJournal(tabIndex)

                if not CollectionsJournal or not CollectionsJournal:IsShown() then
                    return "journal_not_shown_" .. tostring(tabIndex)
                end
                if CollectionsJournal_GetTab(CollectionsJournal) ~= tabIndex then
                    return "wrong_tab_" .. tostring(tabIndex) .. "_" .. tostring(CollectionsJournal_GetTab(CollectionsJournal))
                end

                local child = _G[childName]
                if not child or not child:IsShown() then
                    return "child_not_shown_" .. childName
                end
                local searchBox = child[searchKey]
                if not searchBox then
                    return "search_box_missing_" .. childName
                end
                searchBox:SetText(searchText)
                if searchBox:GetText() ~= searchText then
                    return "search_text_not_set_" .. childName
                end

                -- The pinned PTR/WowForever Collections code stores the selected
                -- tab on `CollectionsJournal.TabContainer`, while
                -- ToggleCollectionsJournal compares the journal frame's own
                -- `selectedTab`. The micro button therefore closes with no tab
                -- argument (MainMenuBarMicroButtons.lua:1730 PTR / :1643
                -- WowForever); passing the tab index keeps the journal open.
                ToggleCollectionsJournal()
                if CollectionsJournal:IsShown() then
                    return "journal_not_hidden_" .. tostring(tabIndex)
                end
            end

            return "ok"
        "#).unwrap();
        assert_eq!(
            result,
            "ok",
            "ToggleCollectionsJournal(tab) should open, switch tabs, accept search text, and close for mounts, pets, and toys: {result}"
        );
    }
}

/// The PTR 12.1.5 and WowForever 1.60.1 pins declare
/// `C_HeirloomInfo.HeirloomsAvailable` at
/// `Blizzard_APIDocumentationGenerated/HeirloomInfoDocumentation.lua:29`.
/// The original consumer is
/// `Blizzard_Collections/Shared/Blizzard_Collections.lua:25` (PTR) / `:21`
/// (WowForever), which decides whether the Heirlooms tab exists.
#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
#[test]
fn collections_heirloom_tab_follows_heirlooms_available() {
    test_timeout! {
        let env = setup_env();
        // Open the journal once so Blizzard_Collections is loaded and defines
        // CollectionsJournal_ValidateTab, then supply both availability values.
        let opened: bool = env
            .eval(
                r#"
                ToggleCollectionsJournal(COLLECTIONS_JOURNAL_TAB_INDEX_MOUNTS)
                return CollectionsJournal ~= nil and CollectionsJournal:IsShown()
                "#,
            )
            .expect("collections journal should open with the scenario default");
        assert!(opened, "collections journal should open before tab validation");

        env.state()
            .borrow_mut()
            .world
            .collections_availability
            .heirlooms = false;
        let hidden: bool = env
            .eval(
                r#"
                return not CollectionsJournal_ValidateTab(COLLECTIONS_JOURNAL_TAB_INDEX_HEIRLOOMS)
                "#,
            )
            .expect("heirloom tab validation should run with supplied availability");
        assert!(
            hidden,
            "supplied heirlooms-unavailable state must hide the Heirlooms tab"
        );

        env.state()
            .borrow_mut()
            .world
            .collections_availability
            .heirlooms = true;
        let shown: bool = env
            .eval(
                r#"
                return CollectionsJournal_ValidateTab(COLLECTIONS_JOURNAL_TAB_INDEX_HEIRLOOMS)
                "#,
            )
            .expect("heirloom tab validation should run with supplied availability");
        assert!(
            shown,
            "supplied heirlooms-available state must show the Heirlooms tab"
        );
    }
}

/// The PTR 12.1.5 and WowForever 1.60.1 pins declare
/// `C_MountJournal.MountEquipmentAvailable` at
/// `Blizzard_APIDocumentationGenerated/MountJournalDocumentation.lua:498`.
/// The original consumer is
/// `Blizzard_Collections/Mainline/Blizzard_MountCollection.lua:161`
/// (`MountJournal_OnLoad`), which wires the equipment inset when the getter is
/// true and hides `BottomLeftInset` when it is false.
#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
#[test]
fn collections_mount_equipment_inset_follows_availability() {
    test_timeout! {
        let available_env = setup_env();
        available_env
            .state()
            .borrow_mut()
            .world
            .collections_availability
            .mount_equipment = true;
        let available: String = available_env
            .eval(
                r#"
                if type(C_MountJournal.MountEquipmentAvailable) ~= "function" then
                    return "missing_mount_equipment_available"
                end
                if not C_MountJournal.MountEquipmentAvailable() then
                    return "available_state_not_read"
                end
                ToggleCollectionsJournal(COLLECTIONS_JOURNAL_TAB_INDEX_MOUNTS)
                if not MountJournal.BottomLeftInset:IsShown() then return "inset_hidden" end
                if not MountJournal.SlotButton then return "slot_button_missing" end
                return "ok"
                "#,
            )
            .expect("mount journal should open with mount equipment available");
        assert_eq!(
            available, "ok",
            "available state must keep the equipment inset wired: {available}"
        );
        drop(available_env);

        let unavailable_env = setup_env();
        unavailable_env
            .state()
            .borrow_mut()
            .world
            .collections_availability
            .mount_equipment = false;
        let unavailable: String = unavailable_env
            .eval(
                r#"
                if C_MountJournal.MountEquipmentAvailable() then
                    return "unavailable_state_not_read"
                end
                ToggleCollectionsJournal(COLLECTIONS_JOURNAL_TAB_INDEX_MOUNTS)
                if MountJournal.BottomLeftInset:IsShown() then return "inset_shown" end
                if MountJournal.SlotButton ~= nil then return "slot_button_wired" end
                return "ok"
                "#,
            )
            .expect("mount journal should open with mount equipment unavailable");
        assert_eq!(
            unavailable, "ok",
            "unavailable state must hide the equipment inset: {unavailable}"
        );
    }
}

/// The PTR 12.1.5 and WowForever 1.60.1 pins declare
/// `C_WarbandScene.WarbandScenesAvailable` at
/// `Blizzard_APIDocumentationGenerated/WarbandSceneInfoDocumentation.lua:92`.
/// The original consumer is
/// `Blizzard_Collections/Shared/Blizzard_Collections.lua:29` (PTR) / `:25`
/// (WowForever), which decides whether the Warband Scenes tab exists.
#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
#[test]
fn collections_warband_scene_tab_follows_availability() {
    test_timeout! {
        let env = setup_env();
        // Open the journal once so Blizzard_Collections is loaded and defines
        // CollectionsJournal_ValidateTab, then supply both availability values.
        let opened: bool = env
            .eval(
                r#"
                ToggleCollectionsJournal(COLLECTIONS_JOURNAL_TAB_INDEX_MOUNTS)
                return CollectionsJournal ~= nil and CollectionsJournal:IsShown()
                "#,
            )
            .expect("collections journal should open with the scenario default");
        assert!(opened, "collections journal should open before tab validation");

        env.state()
            .borrow_mut()
            .world
            .collections_availability
            .warband_scenes = false;
        let hidden: bool = env
            .eval(
                r#"
                return not CollectionsJournal_ValidateTab(COLLECTIONS_JOURNAL_TAB_INDEX_WARBAND_SCENES)
                "#,
            )
            .expect("warband scene tab validation should run with supplied availability");
        assert!(
            hidden,
            "supplied warband-scenes-unavailable state must hide the Warband Scenes tab"
        );

        env.state()
            .borrow_mut()
            .world
            .collections_availability
            .warband_scenes = true;
        let shown: bool = env
            .eval(
                r#"
                return CollectionsJournal_ValidateTab(COLLECTIONS_JOURNAL_TAB_INDEX_WARBAND_SCENES)
                "#,
            )
            .expect("warband scene tab validation should run with supplied availability");
        assert!(
            shown,
            "supplied warband-scenes-available state must show the Warband Scenes tab"
        );
    }
}
}
}

poi_button_panel_or_wrath_fixture! {
#[test]
fn collections_mount_list_count_matches_displayed_mount_count() {
    test_timeout! {
        let env = setup_env();
        if cfg!(feature = "client-wrath") {
            // Legacy eligibility is explicit host input, separate from journal ownership.
            #[cfg(feature = "client-wrath")]
            {
                let mut state = env.state().borrow_mut();
                assert!(state.world.mounts.len() >= 2, "two catalog mounts for native fixture");
                for mount in state.world.mounts.iter_mut().take(2) {
                    mount.is_collected = true;
                }
                state.wrath_legacy.eligible_mounts = state.world.mounts.iter().take(2)
                    .map(|mount| mount.mount_id as i32).collect();
                // Creature IDs are synthetic scenario fixture data, not native values.
                let spells = [state.world.mounts[0].spell_id, state.world.mounts[1].spell_id];
                for (spell, creature_id, name) in [(spells[0], 91001, "Zulu"), (spells[1], 91002, "Alpha")] {
                    state.wrath_legacy.companion_metadata.insert(spell,
                        wow_ui_sim::lua_api::globals::real::wrath_legacy_state::CompanionMetadata {
                            creature_id, name: Some(name.into()), icon_path: None, active: false,
                        });
                }
            }
            common::panel_fixtures::clear_recorded_lua_errors(&env);
            env.fire_event("COMPANION_LEARNED").expect("dispatch native companion availability update");
            let errors = common::panel_fixtures::recorded_lua_errors(&env);
            assert!(errors.is_empty(), "native companion update errors: {errors:?}");
            env.exec(include_str!("fixtures/wrath_f03/mount_list.lua"))
                .expect("native companion mount buttons match supplied mount count");
            env.exec(r#"
                assert(CompanionButton1.creatureID == 91002, "first sorted mount creature identity")
                assert(CompanionButton2.creatureID == 91001, "second sorted mount creature identity")
            "#).expect("native mount rows project both supplied creature identities");
            return;
        }

        let result: String = env.eval(r#"
            if not ToggleCollectionsJournal then
                return "missing_toggle_collections_journal"
            end

            ToggleCollectionsJournal(COLLECTIONS_JOURNAL_TAB_INDEX_MOUNTS)

            if not (CollectionsJournal and CollectionsJournal:IsShown()) then
                return "journal_not_shown"
            end
            if not (MountJournal and MountJournal:IsShown()) then
                return "mount_journal_not_shown"
            end
            if not MountJournal.ScrollBox then
                return "missing_mount_scroll_box"
            end

            local dataProvider = MountJournal.ScrollBox:GetDataProvider()
            if not dataProvider then
                return "missing_mount_data_provider"
            end

            local expected = C_MountJournal.GetNumDisplayedMounts()
            local actual = dataProvider:GetSize()
            if actual ~= expected then
                return string.format(
                    "mount_list_count_mismatch_expected_%s_actual_%s",
                    tostring(expected),
                    tostring(actual)
                )
            end

            return "ok"
        "#).unwrap();
        assert_eq!(
            result,
            "ok",
            "MountJournal scrollbox data-provider size should match C_MountJournal.GetNumDisplayedMounts(): {result}"
        );
    }
}
}

#[test]
fn toggle_achievement_frame_opens_and_closes_achievement_panel() {
    test_timeout! {
        let env = setup_env();
        assert_retail_provider(&env, "ToggleAchievementFrame",
            "Blizzard_AchievementUI/Blizzard_AchievementUI_Bootstrap.lua");

        if cfg!(feature = "client-wowforever") {
            assert_achievement_toggle_loads_on_forever(&env);
            return;
        }

        assert_achievement_panel_toggles(&env);
    }
}

fn assert_achievement_toggle_loads_on_forever(env: &WowLuaEnv) {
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
}

fn assert_achievement_panel_toggles(env: &WowLuaEnv) {
    let result = achievement_panel_toggle_result(env);
    assert_eq!(
        result, "ok",
        "ToggleAchievementFrame() should open and close the achievement panel: {result}"
    );
    assert_retail_provider(
        env,
        "AchievementFrame_ToggleAchievementFrame",
        "Blizzard_AchievementUI/Mainline/Blizzard_AchievementUI.lua",
    );
}

fn achievement_panel_toggle_result(env: &WowLuaEnv) -> String {
    env.eval(
        r#"
            if not ToggleAchievementFrame then
                return "missing_toggle_achievement_frame"
            end

            ToggleAchievementFrame()
            if not AchievementFrame or not AchievementFrame:IsShown() then
                return "achievement_not_shown"
            end

            ToggleAchievementFrame()
            if AchievementFrame:IsShown() then
                return "achievement_not_hidden"
            end

            return "ok"
        "#,
    )
    .unwrap()
}

post_wrath_ui_fixture! {
#[test]
fn toggle_encounter_journal_opens_and_closes_panel() {
    test_timeout! {
        let env = setup_env();

        if cfg!(feature = "client-wowforever") {
            // Pinned Blizzard_EncounterJournal/Blizzard_EncounterJournal.toc:7
            // allows `standard, classic`; the Forever client mask is mainline+camelot
            // (docs/wiki/reference/toc-game-type-tokens.md), so the addon cannot load.
            let loaded: bool = env
                .eval(r#"return (C_AddOns.LoadAddOn("Blizzard_EncounterJournal"))"#)
                .expect("forever encounter journal gate probe should return");
            assert!(
                !loaded,
                "pinned Forever TOC should reject Blizzard_EncounterJournal"
            );
            return;
        }

        let result: String = env.eval(r#"
            if not ToggleEncounterJournal then
                return "missing_toggle_encounter_journal"
            end

            ToggleEncounterJournal()
            if not EncounterJournal or not EncounterJournal:IsShown() then
                return "encounter_journal_not_shown"
            end

            ToggleEncounterJournal()
            if EncounterJournal:IsShown() then
                return "encounter_journal_not_hidden"
            end

            return "ok"
        "#).unwrap();
        assert_eq!(
            result,
            "ok",
            "ToggleEncounterJournal() should open and close the encounter journal panel: {result}"
        );
    }
}
}

#[test]
fn wrath_trade_skill_initial_selection_is_empty() {
    if cfg!(feature = "client-wrath") {
        let env = setup_env();
        env.exec(
            r#"
            assert(GetTradeSkillSelectionIndex() == 0, "initial selection")
            SelectTradeSkill(1)
            assert(GetTradeSkillSelectionIndex() == 1, "selection changes")
        "#,
        )
        .expect("initial selection is empty and changes");
    }
}

#[test]
fn open_trade_skill_opens_blacksmithing_panel() {
    test_timeout! {
        let env = setup_env();
        if cfg!(feature = "client-wrath") {
            // Proves native TRADE_SKILL_SHOW consumption after supplying profession state.
            // OpenTradeSkill's ProfessionsFrame-only producer remains a separate finding.
            env.exec("assert(C_TradeSkillUI.OpenTradeSkill(164))")
                .expect("supply selected Blacksmithing model state");
            common::panel_fixtures::clear_recorded_lua_errors(&env);
            env.fire_event("TRADE_SKILL_SHOW")
                .expect("dispatch native trade-skill interaction event");
            let errors = common::panel_fixtures::recorded_lua_errors(&env);
            assert!(errors.is_empty(), "native TRADE_SKILL_SHOW errors: {errors:?}");
            env.exec(r#"
                assert(TradeSkillFrame:IsShown(), "native trade-skill panel should open")
                assert(GetTradeSkillLine() == "Blacksmithing", "selected profession identity")
                local count = GetNumTradeSkills()
                TradeSkillCollapseAllButton:Click()
                assert(GetNumTradeSkills() == count, "collapse without headers keeps recipes")
                TradeSkillCollapseAllButton:Click()
                assert(GetNumTradeSkills() == count, "expand without headers keeps recipes")
                for _, index in ipairs({0, -2147483648}) do
                    local name, difficulty, count, expanded, verb = GetTradeSkillInfo(index)
                    assert(name == nil and difficulty == nil and count == 0 and expanded == nil and verb == nil, "invalid info")
                    GetTradeSkillIcon(index)
                    GetTradeSkillNumMade(index)
                    GetTradeSkillNumReagents(index)
                    GetTradeSkillReagentInfo(index, index)
                    GetTradeSkillDescription(index)
                    GetTradeSkillCooldown(index)
                    GetTradeSkillTools(index)
                end
                SelectTradeSkill(0)
                assert(GetTradeSkillSelectionIndex() == 0, "zero clears selection")
                SelectTradeSkill(1)
                SelectTradeSkill(-2147483648)
                assert(GetTradeSkillSelectionIndex() == 0, "minimum index clears selection")
                TradeSkillFrame_SetSelection(1)
                assert(GetTradeSkillSelectionIndex() == 1, "first selection")
                TradeSkillFrame_SetSelection(2)
                assert(GetTradeSkillSelectionIndex() == 2, "second selection")
                filter_events = 0
                filter_listener = CreateFrame("Frame")
                filter_listener:RegisterEvent("TRADE_SKILL_FILTER_UPDATE")
                filter_listener:SetScript("OnEvent", function() filter_events = filter_events + 1 end)
                TradeSkillFrameEditBox:SetText("rOuGh ShArPeNiNg StOnE")
            "#).expect("native trade-skill event consumer opens Blacksmithing");
            env.fire_on_update(0.016).expect("flush first filter edit");
            env.exec(r#"
                assert(GetNumTradeSkills() == 1, "first filter count")
                assert(GetTradeSkillInfo(1) == "Rough Sharpening Stone", "first filter result")
                assert(filter_events == 1, "changed filter emits event")
                SetTradeSkillItemNameFilter("rOuGh ShArPeNiNg StOnE")
                assert(filter_events == 1, "unchanged filter emits no event")
                TradeSkillFrameEditBox:SetText("no such recipe")
            "#).expect("first filter changes the native list");
            env.fire_on_update(0.016).expect("flush second filter edit");
            env.exec(r#"
                assert(GetNumTradeSkills() == 0, "second filter count")
                assert(filter_events == 2, "second changed filter emits event")
                TradeSkillFrame:Hide()
                SelectTradeSkill(2)
                local selected = GetTradeSkillInfo(2)
                SetTradeSkillItemNameFilter(nil)
                assert(GetNumTradeSkills() > 1, "nil clears filter")
                assert(GetTradeSkillInfo(GetTradeSkillSelectionIndex()) == selected, "selection survives nil clear")
                SetTradeSkillItemNameFilter("no such recipe")
                assert(GetNumTradeSkills() == 0, "filter reapplied")
                assert(GetTradeSkillInfo(GetTradeSkillSelectionIndex()) == selected, "selection survives filtering")
                SetTradeSkillItemNameFilter("")
                assert(GetNumTradeSkills() > 1, "empty string clears filter")
                assert(GetTradeSkillInfo(GetTradeSkillSelectionIndex()) == selected, "selection survives empty clear")
            "#).expect("filter changes preserve selected recipe and clear with nil or empty string");
            let errors = common::panel_fixtures::recorded_lua_errors(&env);
            assert!(errors.is_empty(), "native trade-skill filter errors: {errors:?}");
            return;
        }

        let result: String = env.eval(r#"
            if not C_TradeSkillUI or not C_TradeSkillUI.OpenTradeSkill then
                return "missing_open_trade_skill"
            end

            local opened = C_TradeSkillUI.OpenTradeSkill(164)
            if opened ~= true then
                return "opened=" .. tostring(opened)
            end

            if not ProfessionsFrame or not ProfessionsFrame:IsShown() then
                return "professions_frame_not_shown"
            end

            return "ok"
        "#).unwrap();
        assert_eq!(
            result,
            "ok",
            "C_TradeSkillUI.OpenTradeSkill(164) should open the professions frame: {result}"
        );
    }
}

#[test]
fn toggle_guild_frame_opens_and_closes_communities_panel() {
    test_timeout! {
        let env = setup_env();
        if cfg!(feature = "client-wrath") {
            env.exec(r#"
                local info = debug.getinfo(ToggleFriendsFrame, "S")
                assert(info.source:find("FrameXML/FriendsFrame.lua", 1, true), "original ToggleFriendsFrame source: " .. tostring(info.source))
                assert(info.linedefined == 1426, "original ToggleFriendsFrame line: " .. tostring(info.linedefined))
                A_Admin.SetGuildInfo('Fixture Guild', 'Member', 2)
                ToggleFriendsFrame(3)
                assert(FriendsFrame:IsShown(), "guild member opens friends panel")
                assert(GuildFrame:IsShown(), "guild member opens guild tab")
                assert(PanelTemplates_GetSelectedTab(FriendsFrame) == 3, "guild tab selected")
                ToggleFriendsFrame(3)
                assert(not FriendsFrame:IsShown(), "guild tab toggles panel closed")
                ToggleFriendsFrame(1)
                assert(FriendsFrame:IsShown(), "friends tab opens panel")
                assert(PanelTemplates_GetSelectedTab(FriendsFrame) == 1, "friends tab selected")
                A_Admin.ClearGuild()
                ToggleFriendsFrame(3)
                assert(FriendsFrame:IsShown(), "unguilded guild toggle preserves panel visibility")
                assert(PanelTemplates_GetSelectedTab(FriendsFrame) == 1, "unguilded guild toggle preserves selected tab")
            "#).expect("native guild tab toggles through FriendsFrame");
            return;
        }
        let (loaded, reason): (bool, Option<String>) = env
            .eval(r#"return C_AddOns.LoadAddOn("Blizzard_Communities")"#)
            .expect("Blizzard_Communities load should return");
        assert!(loaded, "Blizzard_Communities should load: {reason:?}");
        common::supply_connected_battle_net(&env);

        let result: String = env.eval(r#"
            if not ToggleGuildFrame then
                return "missing_toggle_guild_frame"
            end

            local opened = ToggleGuildFrame()
            if CommunitiesFrame and not CommunitiesFrame:IsShown() then
                return "communities_frame_not_shown"
            end

            ToggleGuildFrame()
            if CommunitiesFrame and CommunitiesFrame:IsShown() then
                return "communities_frame_not_hidden"
            end

            return tostring(opened == nil or opened == true) == "true" and "ok" or ("opened=" .. tostring(opened))
        "#).unwrap();
        assert_eq!(
            result,
            "ok",
            "ToggleGuildFrame() should open and close the guild/communities panel: {result}"
        );
    }
}

// Forever Blizzard_GroupFinder.toc:10 excludes camelot.
group_finder_ui_fixture! {
#[test]
fn toggle_lfd_parent_frame_opens_and_closes_group_finder_panel() {
    test_timeout! {
        let env = setup_env();
        if cfg!(feature = "client-wrath") {
            env.exec(r#"
                ToggleLFDParentFrame()
                assert(LFDParentFrame:IsShown())
                ToggleLFDParentFrame()
                assert(not LFDParentFrame:IsShown())
            "#).expect("native dungeon finder toggles without a modular addon");
            return;
        }

        let result: String = env.eval(r#"
            local loaded, reason = C_AddOns.LoadAddOn("Blizzard_GroupFinder")
            if not loaded then
                return "group_finder_load_failed:" .. tostring(reason)
            end

            if not ToggleLFDParentFrame then
                return "missing_toggle_lfd_parent_frame"
            end

            ToggleLFDParentFrame()
            if not PVEFrame or not PVEFrame:IsShown() then
                return "pve_frame_not_shown"
            end

            ToggleLFDParentFrame()
            if PVEFrame and PVEFrame:IsShown() then
                return "pve_frame_not_hidden"
            end

            return "ok"
        "#).unwrap();
        assert_eq!(
            result,
            "ok",
            "ToggleLFDParentFrame() should open and close the group finder panel: {result}"
        );
    }
}

}

#[test]
fn toggle_character_reputation_frame_selects_and_toggles_reputation_panel() {
    test_timeout! {
        let env = setup_env();
        if !cfg!(feature = "client-wrath") {
            env.exec(r#"CHARACTERFRAME_SUBFRAMES = { "PaperDollFrame", "ReputationFrame", "TokenFrame" }"#)
                .expect("modern character subframe fixture");
        }

        let result: String = env.eval(r#"
            if not ToggleCharacter then
                return "missing_toggle_character"
            end
            if not ReputationFrame then
                return "missing_reputation_frame"
            end

            ToggleCharacter("ReputationFrame")
            if not CharacterFrame or not CharacterFrame:IsShown() then
                return "character_frame_not_shown"
            end
            if not ReputationFrame:IsShown() then
                return "reputation_frame_not_shown"
            end
            if PaperDollFrame and PaperDollFrame:IsShown() then
                return "paperdoll_should_be_hidden"
            end

            ToggleCharacter("ReputationFrame")
            if CharacterFrame and CharacterFrame:IsShown() then
                return "character_frame_not_hidden"
            end

            return "ok"
        "#).unwrap();
        assert_eq!(
            result,
            "ok",
            "ToggleCharacter(\"ReputationFrame\") should select and toggle the reputation panel: {result}"
        );
    }
}

#[test]
fn character_reputation_tab_click_selects_reputation_panel() {
    test_timeout! {
        let env = setup_env();
        if cfg!(feature = "client-wrath") {
            env.exec(r#"
                ToggleCharacter("PaperDollFrame")
                local tab = CharacterFrameTab3
                tab:GetScript("OnClick")(tab, "LeftButton")
                assert(CharacterFrame:IsShown() and ReputationFrame:IsShown())
                assert(not PaperDollFrame:IsShown())
            "#).expect("native third character tab selects reputation");
            return;
        }
        if cfg!(feature = "client-wowforever") {
            // Pinned Blizzard_UIPanels_Game/Camelot/CharacterFrame.xml:579 exposes the
            // reputation side tab as CharacterFrame.ModeTabs.ReputationTab and routes
            // clicks through CharacterModeTabButtonMixin:OnMouseUp -> OnModeTabClicked
            // (Camelot/CharacterFrame.lua:959,219), not the Retail CharacterFrameTab2.
            let result: String = env
                .eval(r#"
                    CHARACTERFRAME_SUBFRAMES = { "PaperDollFrame", "ReputationFrame", "TokenFrame" }
                    ToggleCharacter("PaperDollFrame", true)
                    local tab = CharacterFrame and CharacterFrame.ModeTabs
                        and CharacterFrame.ModeTabs.ReputationTab
                    if not tab then
                        return "missing_reputation_tab"
                    end

                    tab:OnMouseUp("LeftButton", true)
                    if not CharacterFrame or not CharacterFrame:IsShown() then
                        return "character_frame_not_shown"
                    end
                    if not ReputationFrame or not ReputationFrame:IsShown() then
                        return "reputation_frame_not_shown"
                    end
                    if PaperDollFrame and PaperDollFrame:IsShown() then
                        return "paperdoll_should_be_hidden"
                    end

                    return "ok"
                "#)
                .unwrap();
            assert_eq!(
                result,
                "ok",
                "CharacterFrame.ModeTabs.ReputationTab should select the reputation panel: {result}"
            );
            return;
        }

        let result: String = env.eval(r#"
            CHARACTERFRAME_SUBFRAMES = { "PaperDollFrame", "ReputationFrame", "TokenFrame" }
            ToggleCharacter("PaperDollFrame", true)
            if not CharacterFrameTab2 then
                return "missing_reputation_tab"
            end

            local onClick = CharacterFrameTab2:GetScript("OnClick")
            if type(onClick) ~= "function" then
                return "missing_onclick"
            end

            onClick(CharacterFrameTab2, "LeftButton")
            if not CharacterFrame or not CharacterFrame:IsShown() then
                return "character_frame_not_shown"
            end
            if not ReputationFrame or not ReputationFrame:IsShown() then
                return "reputation_frame_not_shown"
            end
            if PaperDollFrame and PaperDollFrame:IsShown() then
                return "paperdoll_should_be_hidden"
            end

            return "ok"
        "#).unwrap();
        assert_eq!(
            result,
            "ok",
            "CharacterFrameTab2 OnClick should select the reputation panel: {result}"
        );
    }
}

#[test]
fn admin_open_mailbox_opens_and_closes_mail_panel() {
    test_timeout! {
        let env = setup_env();
        if wow_ui_sim::client_profile::ACTIVE == wow_ui_sim::client_profile::ClientProfile::Wrath {
            common::panel_fixtures::clear_recorded_lua_errors(&env);
            // FrameXML/MailFrame.lua:28-30,44-59,79-82 owns these native events.
            // FrameXML/MailFrame.xml:373 declares the initially hidden root.
            env.exec(r#"
                A_Admin.ClearInbox()
                A_Admin.AddMail("Thrall", "Unread Orders", "Meet me in Orgrimmar.")
                assert(not MailFrame:IsShown(), "mailbox starts closed")

                local events = {}
                local observer = CreateFrame("Frame")
                observer:RegisterEvent("MAIL_SHOW")
                observer:RegisterEvent("MAIL_CLOSED")
                observer:SetScript("OnEvent", function(_, event)
                    events[event] = true
                end)

                A_Admin.OpenMailbox()
                assert(events.MAIL_SHOW, "admin open must publish native MAIL_SHOW")
                assert(MailFrame:IsShown() and InboxFrame:IsShown(), "native inbox opens")
                assert(MailFrame.selectedTab == 1, "native open selects inbox tab")
                A_Admin.CloseMailbox()
                assert(events.MAIL_CLOSED, "admin close must publish native MAIL_CLOSED")
                assert(not MailFrame:IsShown(), "native mailbox closes")

                events.MAIL_SHOW = nil
                A_Admin.OpenMailbox()
                assert(events.MAIL_SHOW, "reopen must publish native MAIL_SHOW again")
                assert(MailFrame:IsShown() and InboxFrame:IsShown(), "native inbox reopens")
                events.MAIL_CLOSED = nil
                A_Admin.CloseMailbox()
                assert(events.MAIL_CLOSED, "second close publishes native MAIL_CLOSED")
                assert(not MailFrame:IsShown(), "reopened native mailbox closes")
            "#).expect("native mailbox interaction opens and closes the inbox twice");
            let errors = common::panel_fixtures::recorded_lua_errors(&env);
            assert!(errors.is_empty(), "native mailbox interaction errors: {errors:?}");
            return;
        }

        let result: String = env.eval(r#"
            A_Admin.ClearInbox()
            A_Admin.AddMail("Thrall", "Unread Orders", "Meet me in Orgrimmar.")

            local loaded, reason = C_AddOns.LoadAddOn("Blizzard_MailFrame")
            if not loaded then
                return "mail_load_failed:" .. tostring(reason)
            end

            if not A_Admin.OpenMailbox or not A_Admin.CloseMailbox then
                return "missing_mailbox_admin_api"
            end

            A_Admin.OpenMailbox()
            if not MailFrame or not MailFrame:IsShown() then
                return "mail_frame_not_shown"
            end
            if not InboxFrame or not InboxFrame:IsShown() then
                return "inbox_frame_not_shown"
            end

            A_Admin.CloseMailbox()
            if MailFrame and MailFrame:IsShown() then
                return "mail_frame_not_hidden"
            end

            return "ok"
        "#).unwrap();
        assert_eq!(
            result,
            "ok",
            "A_Admin mailbox interaction should open and close the mail panel: {result}"
        );
    }
}

#[test]
fn wrath_admin_mailbox_drives_original_mail_frame() {
    if wow_ui_sim::client_profile::ACTIVE != wow_ui_sim::client_profile::ClientProfile::Wrath {
        return;
    }
    test_timeout! {
        let env = setup_env();
        env.exec(r#"
            assert(not MailFrame:IsShown(), "mailbox starts closed")
            A_Admin.OpenMailbox()
            assert(MailFrame:IsShown(), "MailFrame MAIL_SHOW consumer opens mailbox")
            assert(InboxFrame:IsShown(), "MailFrame MAIL_SHOW consumer opens inbox")
            A_Admin.CloseMailbox()
            assert(not MailFrame:IsShown(), "MailFrame MAIL_CLOSED consumer closes mailbox")
        "#).expect("original Wrath MailFrame consumes admin mailbox events");
    }
}

#[test]
fn wrath_send_mail_update_renders_empty_and_occupied_attachment_counts() {
    if wow_ui_sim::client_profile::ACTIVE != wow_ui_sim::client_profile::ClientProfile::Wrath {
        return;
    }
    test_timeout! {
        let env = setup_env();
        env.exec(r#"
            A_Admin.ClearBags()
            A_Admin.AddBagItem(0, 1, 6948, 5)
            A_Admin.AddBagItem(0, 2, 6948, 3)
            PickupContainerItem(0, 1)
            ClickSendMailItemButton(2)
            PickupContainerItem(0, 2)
            ClickSendMailItemButton(3)
            SendMailFrame_Update()
            assert(SendMailAttachment1Count:GetText() == "", "empty slot count")
            assert(SendMailAttachment2Count:GetText() == "5", "first occupied slot count")
            assert(SendMailAttachment3Count:GetText() == "3", "second occupied slot count")
        "#).expect("Wrath SendMailFrame_Update renders attachment counts");
    }
}

#[test]
fn open_all_bags_opens_a_bag_frame() {
    test_timeout! {
        let env = setup_env();

        let result: String = env.eval(r#"
            if not OpenAllBags then
                return "missing_open_all_bags"
            end

            OpenAllBags()

            if ContainerFrameCombinedBags and ContainerFrameCombinedBags:IsShown() then
                return "ok"
            end

            for i = 1, 6 do
                local frame = _G["ContainerFrame" .. i]
                if frame and frame:IsShown() then
                    return "ok"
                end
            end

            return "no_bag_frame_shown"
        "#).unwrap();
        assert_eq!(
            result,
            "ok",
            "OpenAllBags() should show a combined or individual bag frame: {result}"
        );
    }
}

fn assert_housing_dashboard_not_loadable_on_forever(env: &WowLuaEnv) {
    // Pinned Blizzard_HousingDashboard/Blizzard_HousingDashboard.toc:5 allows
    // `standard`; the Forever client mask is mainline+camelot
    // (docs/wiki/reference/toc-game-type-tokens.md), so the addon cannot load.
    let loaded: bool = env
        .eval(r#"return (C_AddOns.LoadAddOn("Blizzard_HousingDashboard"))"#)
        .expect("forever housing dashboard gate probe should return");
    assert!(
        !loaded,
        "pinned Forever TOC should reject Blizzard_HousingDashboard"
    );
}

fn housing_dashboard_show_result(env: &WowLuaEnv) -> String {
    env.eval(
        r#"
                    local loaded, reason = C_AddOns.LoadAddOn("Blizzard_HousingDashboard")
                    if not loaded then
                        return "load_failed:" .. tostring(reason)
                    end
                    if not HousingDashboardFrame then
                        return "missing_frame"
                    end

                    local panelEntry = UIPanelWindows["HousingDashboardFrame"]
                    if not panelEntry then
                        return "missing_panel_registration"
                    end

                    local ok, err = pcall(function()
                        ShowUIPanel(HousingDashboardFrame)
                    end)
                    if not ok then
                        return "show_failed:" .. tostring(err)
                    end
                    return HousingDashboardFrame:IsShown() and "shown" or "panel_not_shown"
                "#,
    )
    .unwrap()
}

fn assert_housing_dashboard_empty_state(env: &WowLuaEnv) {
    env.process_timers()
        .expect("owned house response timer should process");
    let result: String = env
        .eval(
            r#"
                    if HousingDashboardFrame.HouseInfoContent.LoadingSpinner:IsShown() then
                        return "spinner_still_shown"
                    end
                    return HousingDashboardFrame.HouseInfoContent.DashboardNoHousesFrame:IsShown()
                        and "ok" or "no_houses_dashboard_not_shown"
                "#,
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "Housing dashboard should show its empty state after the owned-house response: {result}"
    );
}

post_wrath_ui_fixture! {
#[test]
fn housing_dashboard_loads_and_opens_panel() {
    test_timeout! {
        let env = setup_env();
        assert_retail_provider(&env, "HousingTutorialUtil.BoughtHouseQuestComplete",
            "Blizzard_HousingTutorials/Blizzard_HousingTutorialsUtil.lua");
        if cfg!(feature = "client-wowforever") {
            assert_housing_dashboard_not_loadable_on_forever(&env);
            return;
        }
        let result = housing_dashboard_show_result(&env);
        assert_eq!(
            result, "shown",
            "Housing dashboard should load and open via ShowUIPanel: {result}"
        );
        assert_housing_dashboard_empty_state(&env);
    }
}
}

#[test]
fn supplied_reputation_rows_are_indexed_and_preserve_fields() {
    if !cfg!(feature = "client-wrath") {
        return;
    }
    let env = WowLuaEnv::new().unwrap();
    use wow_ui_sim::lua_api::state::FactionEntry;
    let first = FactionEntry {
        faction_id: 101,
        name: "First".into(),
        description: "Description A".into(),
        standing: 4,
        bottom: 100,
        top: 300,
        earned: 150,
        at_war: true,
        can_toggle_at_war: false,
        is_header: true,
        is_collapsed: true,
        has_rep: false,
        is_watched: true,
        is_child: false,
        has_bonus_rep_gain: true,
        can_be_lfg_bonus: false,
    };
    let second = FactionEntry {
        faction_id: 202,
        name: "Second".into(),
        description: "Description B".into(),
        standing: 6,
        bottom: 300,
        top: 900,
        earned: 550,
        at_war: false,
        can_toggle_at_war: true,
        is_header: false,
        is_collapsed: false,
        has_rep: true,
        is_watched: false,
        is_child: true,
        has_bonus_rep_gain: false,
        can_be_lfg_bonus: true,
    };
    env.state().borrow_mut().factions.clear();
    env.exec("assert(GetNumFactions() == 0); assert(select('#', GetFactionInfo(1)) == 0)")
        .unwrap();
    env.state().borrow_mut().factions = vec![first.clone(), second.clone()];
    env.exec(r#"
        assert(GetNumFactions() == 2)
        local function check(index, expected)
            local values = {GetFactionInfo(index)}
            assert(#values == 13)
            for i = 1, 13 do assert(values[i] == expected[i], index .. ':' .. i) end
        end
        check(1, {'First', 'Description A', 4, 100, 300, 150, true, false, true, true, false, true, false})
        check(2, {'Second', 'Description B', 6, 300, 900, 550, false, true, false, false, true, false, true})
        assert(select('#', GetFactionInfo(0)) == 0)
        assert(select('#', GetFactionInfo(-1)) == 0)
        assert(select('#', GetFactionInfo(3)) == 0)
    "#).unwrap();
    env.state().borrow_mut().factions = vec![
        second,
        first,
        FactionEntry {
            name: "Third".into(),
            ..Default::default()
        },
    ];
    env.exec(
        r#"
        assert(GetNumFactions() == 3)
        assert(GetFactionInfo(1) == 'Second')
        assert(GetFactionInfo(2) == 'First')
        assert(GetFactionInfo(3) == 'Third')
        assert(select('#', GetFactionInfo(4)) == 0)
    "#,
    )
    .unwrap();
}

#[test]
fn wrath_reputation_panel_renders_supplied_factions() {
    if !cfg!(feature = "client-wrath") {
        return;
    }
    let env = setup_env();
    for (name, standing, earned) in [("Kirin Tor", 5, 1250), ("Wyrmrest Accord", 6, 3400)] {
        env.state().borrow_mut().factions = vec![wow_ui_sim::lua_api::state::FactionEntry {
            name: name.into(),
            description: "Supplied faction".into(),
            standing,
            bottom: 0,
            top: 12000,
            earned,
            has_rep: true,
            ..Default::default()
        }];
        env.exec("ToggleCharacter('ReputationFrame')")
            .expect("open reputation panel");
        let rendered: String = env
            .eval("return ReputationBar1FactionName:GetText()")
            .unwrap();
        assert_eq!(rendered, name);
        let value: f64 = env
            .eval("return ReputationBar1ReputationBar:GetValue()")
            .unwrap();
        assert_eq!(value, earned as f64);
        env.exec("ToggleCharacter('ReputationFrame')")
            .expect("close reputation panel");
    }
}

/// Overwrite the four modeled collection sets with the first `n` collected
/// entries so a consumer reads supplied state instead of a constant.
#[cfg(any(
    feature = "profile-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn set_journal_collection_counts(
    env: &WowLuaEnv,
    mounts: usize,
    pets: usize,
    toys: usize,
    appearances: usize,
) {
    let mut state = env.state().borrow_mut();
    for (index, mount) in state.world.mounts.iter_mut().enumerate() {
        mount.is_collected = index < mounts;
    }
    for (index, pet) in state.world.pets.iter_mut().enumerate() {
        pet.is_collected = index < pets;
    }
    for (index, toy) in state.world.toys.iter_mut().enumerate() {
        toy.is_collected = index < toys;
    }
    for (index, appearance) in state.world.transmog_appearances.iter_mut().enumerate() {
        appearance.is_collected = index < appearances;
    }
}

/// `onlyShowCollectedItemsInJournal` gates the collected-only tab validation in
/// `Blizzard_Collections/Shared/Blizzard_Collections.lua:32-49` (PTR) /
/// `:28-45` (WowForever). The Retail pin's `CollectionsJournal_ValidateTab`
/// (`Mainline/Blizzard_Collections.lua:13`) does not read the CVar and its
/// `Blizzard_APIDocumentationGenerated` does not declare
/// `C_MountJournal.HasDisplayableMount`, `C_ToyBoxInfo.HasAnyToy` or
/// `C_TransmogCollection.HasAnyAppearance`.
#[cfg(any(
    feature = "profile-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn journal_only_show_collected_cvar_gates_tabs_on_collectible_state() {
    test_timeout! {
        let env = setup_env();
        let loaded: bool = env
            .eval(
                r#"
                ToggleCollectionsJournal(COLLECTIONS_JOURNAL_TAB_INDEX_MOUNTS)
                local loaded = type(CollectionsJournal_ValidateTab) == "function"
                if CollectionsJournal and CollectionsJournal:IsShown() then
                    ToggleCollectionsJournal()
                end
                return loaded
                "#,
            )
            .expect("Blizzard_Collections should load through the native journal toggle");
        assert!(
            loaded,
            "Blizzard_Collections must define CollectionsJournal_ValidateTab"
        );

        let set_counts = |mounts: usize, pets: usize, toys: usize, appearances: usize| {
            set_journal_collection_counts(&env, mounts, pets, toys, appearances);
        };
        let validate_tabs = || -> (bool, bool, bool, bool) {
            env.eval(
                r#"
                return CollectionsJournal_ValidateTab(COLLECTIONS_JOURNAL_TAB_INDEX_MOUNTS),
                       CollectionsJournal_ValidateTab(COLLECTIONS_JOURNAL_TAB_INDEX_PETS),
                       CollectionsJournal_ValidateTab(COLLECTIONS_JOURNAL_TAB_INDEX_TOYS),
                       CollectionsJournal_ValidateTab(COLLECTIONS_JOURNAL_TAB_INDEX_APPEARANCES)
                "#,
            )
            .expect("tab validation should run")
        };
        let set_cvar = |value: &str| {
            env.exec(&format!(
                r#"C_CVar.SetCVar("onlyShowCollectedItemsInJournal", "{value}")"#
            ))
            .expect("the journal CVar should accept the supplied value");
        };

        set_cvar("1");
        assert_eq!(
            validate_tabs(),
            (true, true, true, true),
            "the seeded journal keeps every collected tab visible"
        );

        #[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
        {
            let default: String = env
                .eval(r#"return GetCVarDefault("onlyShowCollectedItemsInJournal")"#)
                .expect("the journal CVar must be registered");
            assert_eq!(default, "1", "pinned CVar dump default is 1");
            let (count, account): (i32, bool) = env
                .eval(
                    r#"
                    local info = { C_CVar.GetCVarInfo("onlyShowCollectedItemsInJournal") }
                    return #info, info[3]
                    "#,
                )
                .expect("pinned CVar info should be readable");
            assert_eq!(count, 7, "the pinned catalog must describe the journal CVar");
            assert!(
                account,
                "the pinned catalog marks the journal CVar as account scoped"
            );
        }
        #[cfg(feature = "profile-retail")]
        {
            let published: (bool, bool, bool) = env
                .eval(
                    r#"
                    return C_MountJournal.HasDisplayableMount ~= nil,
                           C_ToyBoxInfo.HasAnyToy ~= nil,
                           C_TransmogCollection.HasAnyAppearance ~= nil
                    "#,
                )
                .expect("the Retail surface must stay callable");
            assert_eq!(
                published,
                (false, false, false),
                "the Retail pin declares and consumes none of the collected-only predicates"
            );
        }

        // Without a single collected entry, the pinned PTR/WowForever
        // ValidateTab hides Mounts, Pets, Toys and Appearances; the Retail
        // pin has no collected-only branch and keeps every tab visible.
        set_counts(0, 0, 0, 0);
        #[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
        assert_eq!(
            validate_tabs(),
            (false, false, false, false),
            "uncollected journal state must hide the collected-only tabs"
        );
        #[cfg(feature = "profile-retail")]
        assert_eq!(
            validate_tabs(),
            (true, true, true, true),
            "the Retail pin ignores the collected-only CVar"
        );

        for (mounts, pets, toys, appearances) in [
            (1, 0, 0, 0),
            (0, 1, 0, 0),
            (0, 0, 1, 0),
            (0, 0, 0, 1),
        ] {
            set_counts(mounts, pets, toys, appearances);
            #[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
            {
                let expected = (mounts > 0, pets > 0, toys > 0, appearances > 0);
                assert_eq!(
                    validate_tabs(),
                    expected,
                    "each tab must read its own collection with {mounts} mounts, {pets} pets, \
                     {toys} toys and {appearances} appearances"
                );
            }
            #[cfg(feature = "profile-retail")]
            assert_eq!(
                validate_tabs(),
                (true, true, true, true),
                "the Retail pin ignores the collected-only CVar"
            );
        }

        set_counts(0, 0, 0, 0);
        set_cvar("0");
        assert_eq!(
            validate_tabs(),
            (true, true, true, true),
            "an unset collected-only CVar keeps every tab visible"
        );
    }
}

/// Second pinned consumer of the same CVar: `CollectionsUtil.IsJournalDisabled()`
/// (`Blizzard_FrameXMLUtil/CollectionsUtil.lua:543`) disables the Collections
/// micro button from `Blizzard_MicroMenu/Mainline/MainMenuBarMicroButtons.lua:1744`
/// (PTR) and `:1657` (WowForever). Both pins load `CollectionsUtil.lua` through
/// `Blizzard_FrameXMLUtil.toc:42`. The Retail pin ships neither the CVar nor the
/// function, so it is not asserted here.
#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
#[test]
fn journal_collections_util_disables_journal_only_for_empty_collected_state() {
    test_timeout! {
        let env = setup_env();
        let available: bool = env
            .eval(
                r#"
                return type(CollectionsUtil) == "table"
                   and type(CollectionsUtil.IsJournalDisabled) == "function"
                "#,
            )
            .expect("the pinned CollectionsUtil surface should be queryable");
        assert!(
            available,
            "Blizzard_FrameXMLUtil must define CollectionsUtil.IsJournalDisabled"
        );

        let journal_disabled = || -> bool {
            env.eval("return CollectionsUtil.IsJournalDisabled()")
                .expect("the pinned consumer should answer")
        };
        let set_cvar = |value: &str| {
            env.exec(&format!(
                r#"C_CVar.SetCVar("onlyShowCollectedItemsInJournal", "{value}")"#
            ))
            .expect("the journal CVar should accept the supplied value");
        };

        set_journal_collection_counts(&env, 0, 0, 0, 0);
        set_cvar("0");
        assert!(
            !journal_disabled(),
            "a cleared collected-only CVar never disables the journal"
        );

        set_cvar("1");
        assert!(
            journal_disabled(),
            "an empty collected state disables the journal"
        );

        for (mounts, pets, toys, appearances) in [
            (1, 0, 0, 0),
            (0, 1, 0, 0),
            (0, 0, 1, 0),
            (0, 0, 0, 1),
        ] {
            set_journal_collection_counts(&env, mounts, pets, toys, appearances);
            assert!(
                !journal_disabled(),
                "one collected entry keeps the journal enabled with {mounts} mounts, \
                 {pets} pets, {toys} toys and {appearances} appearances"
            );
        }

        set_journal_collection_counts(&env, 0, 0, 0, 0);
        assert!(
            journal_disabled(),
            "an emptied collected state disables the journal again"
        );
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn mount_equipment_requirement_label_wraps_to_resolved_width() {
    let env = setup_env();
    env.exec(
        r#"
        A_Admin.SetPlayerLevel(9)
        ToggleCollectionsJournal(1)
        local label = assert(MountJournal.SlotRequirementLabel)
        assert(label:IsVisible())
        local original = label:GetText()
        assert(original:find("Mount Equipment unlocked at Level", 1, true))
        for _, text in ipairs({original, "Mount Equipment unlocked at Level 60"}) do
            label:SetText(text)
            assert(label:GetStringWidth() > label:GetWidth(), text .. " needs wrapping")
            assert(label:GetNumLines() == 2, text .. " must wrap")
            assert(label:GetStringHeight() <= label:GetHeight(), text .. " must fit vertically")
        end
    "#,
    )
    .unwrap();
}
