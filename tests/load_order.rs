//! Tests for Blizzard addon load order.
//!
//! Verifies that transitive dependencies are loaded before the addons that
//! need them, even when the dependency chain crosses base UI addon boundaries.

use crate::common;
use crate::common::blizzard_ui_dir;

use wow_ui_sim::loader::{
    StartupAddonLoadKind, discover_blizzard_addons, discover_blizzard_startup_addons_for_screen,
    load_addon,
};
use wow_ui_sim::lua_api::WowLuaEnv;

post_wrath_ui_fixture! {
/// Blizzard_ObjectAPI (which defines ItemMixin) must load before Blizzard_FrameXML
/// (which uses ItemMixin in EventToastManager.lua:669).
#[test]
fn test_object_api_loads_before_frame_xml() {
    test_timeout! {
        let ui = blizzard_ui_dir();
        let addons = discover_blizzard_addons(&ui);

        let names: Vec<&str> = addons.iter().map(|(n, _)| n.as_str()).collect();

        let obj_api_pos = names.iter().position(|&n| n == "Blizzard_ObjectAPI");
        let frame_xml_pos = names.iter().position(|&n| n == "Blizzard_FrameXML");

        assert!(
            obj_api_pos.is_some(),
            "Blizzard_ObjectAPI should be in the addon list"
        );
        assert!(
            frame_xml_pos.is_some(),
            "Blizzard_FrameXML should be in the addon list"
        );

        assert!(
            obj_api_pos.unwrap() < frame_xml_pos.unwrap(),
            "Blizzard_ObjectAPI (pos {}) must load before Blizzard_FrameXML (pos {})\n\
             Load order: {:?}",
            obj_api_pos.unwrap(),
            frame_xml_pos.unwrap(),
            &names[..std::cmp::min(names.len(), 10)],
        );
    }
}
}

post_wrath_ui_fixture! {
/// ItemMixin (from Blizzard_ObjectAPI) must be defined when Blizzard_FrameXML loads.
/// EventToastManager.lua:669 does `CreateFromMixins(..., ItemMixin)` at file scope.
#[test]
fn test_item_mixin_available_for_event_toast_manager() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("Failed to create Lua environment");
        let ui = blizzard_ui_dir();
        let addons = discover_blizzard_addons(&ui);

        for (name, toc_path) in &addons {
            load_addon(&env.loader_env(), toc_path).ok();
            if name == "Blizzard_FrameXML" {
                break;
            }
        }

        let has_item_mixin: bool = env
            .eval("return type(ItemMixin) == 'table'")
            .unwrap_or(false);
        assert!(
            has_item_mixin,
            "ItemMixin should be defined before Blizzard_FrameXML finishes loading"
        );
    }
}
}

post_wrath_ui_fixture! {
/// Blizzard_UIPanels_Game (which defines PaperDollItemSlotButton_OnLoad) must
/// load before Blizzard_MainMenuBarBagButtons (whose OnLoad calls it).
/// ActionBar depends on UIPanels_Game, and ActionBar sorts before BagButtons
/// alphabetically, so the dependency chain pulls UIPanels_Game in first.
#[test]
fn test_uipanels_game_loads_before_bag_buttons() {
    test_timeout! {
        let ui = blizzard_ui_dir();
        let addons = discover_blizzard_addons(&ui);

        let names: Vec<&str> = addons.iter().map(|(n, _)| n.as_str()).collect();

        let uipanels_pos = names.iter().position(|&n| n == "Blizzard_UIPanels_Game");
        let bags_pos = names.iter().position(|&n| n == "Blizzard_MainMenuBarBagButtons");

        assert!(uipanels_pos.is_some(), "Blizzard_UIPanels_Game should be in the addon list");
        assert!(bags_pos.is_some(), "Blizzard_MainMenuBarBagButtons should be in the addon list");

        assert!(
            uipanels_pos.unwrap() < bags_pos.unwrap(),
            "Blizzard_UIPanels_Game (pos {}) must load before Blizzard_MainMenuBarBagButtons (pos {})",
            uipanels_pos.unwrap(),
            bags_pos.unwrap(),
        );
    }
}
}

post_wrath_ui_fixture! {
/// Blizzard_ItemButton and Blizzard_FrameXMLUtil must both load before
/// Blizzard_FrameXML, which uses surfaces from each addon.
#[test]
fn test_item_button_and_framexmlutil_load_before_framexml() {
    test_timeout! {
        let ui = blizzard_ui_dir();
        let addons = discover_blizzard_addons(&ui);
        let names: Vec<&str> = addons.iter().map(|(n, _)| n.as_str()).collect();

        let framexml_position = names
            .iter()
            .position(|name| *name == "Blizzard_FrameXML")
            .expect("Blizzard_FrameXML should be in the addon list");

        for addon in ["Blizzard_ItemButton", "Blizzard_FrameXMLUtil"] {
            let addon_position = names
                .iter()
                .position(|name| *name == addon)
                .unwrap_or_else(|| panic!("{addon} should be in the addon list"));

            assert!(
                addon_position < framexml_position,
                "{addon} (pos {addon_position}) must load before Blizzard_FrameXML (pos {framexml_position})"
            );
        }
    }
}
}

post_wrath_ui_fixture! {
/// Startup consumers must pull their load-on-demand publisher addons without
/// promoting unrelated load-on-demand addons into eager discovery.
#[test]
fn test_startup_publishers_load_before_consumers() {
    test_timeout! {
        let ui = blizzard_ui_dir();
        let addons = discover_blizzard_addons(&ui);
        let names: Vec<&str> = addons.iter().map(|(name, _)| name.as_str()).collect();

        for (publisher, consumer) in [
            ("Blizzard_TimeManager", "Blizzard_Game"),
            ("Blizzard_CooldownBroadcaster", "Blizzard_Game"),
            ("Blizzard_BoostTutorial", "Blizzard_Game"),
            ("Blizzard_CombatLog", "Blizzard_Game"),
            ("Blizzard_RaidFrame", "Blizzard_RaidUI"),
        ] {
            let publisher_position = names
                .iter()
                .position(|name| *name == publisher)
                .unwrap_or_else(|| panic!("{publisher} should be discovered"));
            let consumer_position = names
                .iter()
                .position(|name| *name == consumer)
                .unwrap_or_else(|| panic!("{consumer} should be discovered"));

            assert!(
                publisher_position < consumer_position,
                "{publisher} must load before {consumer}"
            );
        }

        assert!(
            names.contains(&"Deprecated_PaperDoll"),
            "built-in non-LoD Deprecated_PaperDoll is a Game startup addon"
        );
    }
}
}

/// The client starts only the `[Bootstrap]` files of these load-on-demand addons. TOCs
/// without such files do not start: there UIParent.lua defines the functions that load them.
#[test]
fn load_on_demand_panels_start_only_their_bootstrap_files() {
    use wow_ui_sim::loader::find_toc_file;
    use wow_ui_sim::screen::ScreenKind;
    use wow_ui_sim::toc::TocFile;

    let ui = blizzard_ui_dir();
    for name in [
        "Blizzard_AchievementUI",
        "Blizzard_ArdenwealdGardening",
        "Blizzard_MacroUI",
        "Blizzard_TrainerUI",
        "Blizzard_Transmog",
    ] {
        let has_bootstrap = find_toc_file(&ui.join(name)).is_some_and(|path| {
            let toc = TocFile::from_file(&path).expect("selected TOC parses");
            assert!(toc.is_load_on_demand(), "{name}");
            toc.has_bootstrap_files()
        });
        let game_kind = has_bootstrap.then_some(StartupAddonLoadKind::BootstrapOnly);
        assert_eq!(
            startup_kind(&ui, ScreenKind::Game, name),
            game_kind,
            "{name}"
        );
        for screen in [
            ScreenKind::Login,
            ScreenKind::CharacterSelect,
            ScreenKind::CharacterCreate,
        ] {
            assert_eq!(
                startup_kind(&ui, screen, name),
                None,
                "{name} on {screen:?}"
            );
        }
    }
}

fn startup_kind(
    ui: &std::path::Path,
    screen: wow_ui_sim::screen::ScreenKind,
    name: &str,
) -> Option<StartupAddonLoadKind> {
    discover_blizzard_startup_addons_for_screen(ui, screen)
        .into_iter()
        .find(|addon| addon.name == name)
        .map(|addon| addon.kind)
}

/// Snapshot of the full resolved Blizzard addon load order.
///
/// If the topological sort algorithm changes and reorders addons, this test
/// catches it. Update the snapshot deliberately when the order changes for a
/// good reason (e.g. new addon added, wow-ui-source updated, dependency changed).
///
/// To regenerate: `cargo test --test integration load_order::dump_load_order -- --ignored --nocapture`
#[cfg(not(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
)))]
#[test]
fn test_blizzard_addon_load_order_snapshot() {
    test_timeout! {
        let ui = blizzard_ui_dir();
        let addons = discover_blizzard_addons(&ui);
        let names: Vec<&str> = addons.iter().map(|(n, _)| n.as_str()).collect();

        if cfg!(feature = "client-wrath") {
            assert_eq!(names, ["Blizzard_RaidUI", "Blizzard_TokenUI"]);
            let toc = common::native_framexml_toc();
            assert_eq!(toc.metadata.get("Interface").map(String::as_str), Some("30300"));
            assert!(toc.files.first().is_some_and(|file| file == std::path::Path::new("GlobalStrings.lua")));
            return;
        }

        // PTR 12.1.7.70668 snapshot from the selected pinned AddOns cache.
        #[cfg(feature = "client-ptr")]
        let expected: Vec<&str> = include_str!("fixtures/ptr-12-1-7-eager-load-order.txt")
            .lines()
            .collect();
        // Forever 1.60.1.70707: independently derived from selected Game TOCs,
        // then checked for all required edges and stable dependency-first order.
        #[cfg(feature = "client-wowforever")]
        let expected: Vec<&str> = include_str!("fixtures/forever-1-60-1-eager-load-order.txt")
            .lines()
            .collect();
        #[cfg(not(any(feature = "client-ptr", feature = "client-wowforever")))]
        #[rustfmt::skip]
        let expected: &[&str] = &[
            "Blizzard_ProjectConstants",
            "Blizzard_LoadLocale",
            "Blizzard_Fonts_Shared",
            "Blizzard_ScriptErrors",
            "Blizzard_SharedXMLBase",
            "Blizzard_PrintHandler",
            "Blizzard_Menu",
            "Blizzard_Colors",
            "Blizzard_HelpPlate",
            "Blizzard_Narration",
            "Blizzard_SharedXML",
            "Blizzard_SharedXMLGame",
            "Blizzard_FrameXMLBase",
            "Blizzard_ObjectAPI",
            "Blizzard_StaticPopup",
            "Blizzard_FrameXMLUtil",
            "Blizzard_UIPanelTemplates",
            "Blizzard_ManagedFrameSystem",
            "Blizzard_GameMenuEsc",
            "Blizzard_UIParentUtil",
            "Blizzard_EditMode",
            "Blizzard_GarrisonBase",
            "Blizzard_GameTooltip",
            "Blizzard_RaidWarning",
            "Blizzard_VisualAlerts",
            "Blizzard_PrivateAurasUI",
            "Blizzard_AuraContainer",
            "Blizzard_AuthChallengeUI",
            "Blizzard_CatalogShopSharedUtil",
            "Blizzard_CatalogShopSharedTemplates",
            "Blizzard_CatalogShop",
            "Blizzard_AsyncRequest",
            "Blizzard_CatalogShopRefundFlow",
            "Blizzard_CatalogShopTopUpFlow",
            "Blizzard_ClassTrialSecure",
            "Blizzard_CombatLogBase",
            "Blizzard_CombatLogProcessor",
            "Blizzard_CommunitiesSecure",
            "Blizzard_DebugUtil",
            "Blizzard_UIErrorsFrame",
            "Blizzard_UIParentPanelManager",
            "Blizzard_ItemButton",
            "Blizzard_AutoComplete",
            "Blizzard_MoneyFrame",
            "Blizzard_AccessibilityTemplates",
            "Blizzard_StaticPopup_Game",
            "Blizzard_Settings_Shared",
            "Blizzard_TextStatusBar",
            "Blizzard_SettingsDefinitions_Shared",
            "Blizzard_SettingsDefinitions_Frame",
            "Blizzard_TransmogShared",
            "Blizzard_LFGUtil",
            "Blizzard_FrameXML",
            "Blizzard_RestrictedAddOnEnvironment",
            "Blizzard_SimpleCheckout",
            "Blizzard_StoreUI",
            "Blizzard_QuickKeybind",
            "Blizzard_POIButton",
            "Blizzard_UIPanels_Game",
            "Blizzard_Flyout",
            "Blizzard_GuildControlUI",
            "Blizzard_TimerunningUtil",
            "Blizzard_ChatFrameBase",
            "Blizzard_VoiceToggleButton",
            "Blizzard_ChatFrame",
            "Blizzard_Communities",
            "Blizzard_MicroMenu",
            "Blizzard_PingUI",
            "Blizzard_ActionBar",
            "Blizzard_Minimap",
            "Blizzard_BuffFrame",
            "Blizzard_SpellDiminishUI",
            "Blizzard_ColorPickerFrame",
            "Blizzard_StatusTrayManager",
            "Blizzard_UnitFrame",
            "Blizzard_ScriptErrorsFrame",
            "Blizzard_EnvironmentCleanup",
            "Blizzard_TimeManager",
            "Blizzard_CooldownBroadcaster",
            "middleclass",
            "Blizzard_TutorialTemplates",
            "Blizzard_Dispatcher",
            "Blizzard_BoostTutorial",
            "Blizzard_CombatLog",
            "Blizzard_Game",
            "Blizzard_MapCanvasSecureUtil",
            "Blizzard_SecureTransferUI",
            "Blizzard_WowTokenUI",
            "Blizzard_AccountStore",
            "Blizzard_OverrideActionBar",
            "Blizzard_ActionBarController",
            "Blizzard_ActionStatus",
            "Blizzard_AddFriend",
            "Blizzard_AddOnList",
            "Blizzard_AddOnPerformance",
            "Blizzard_AnimatedShine",
            "Blizzard_SocialToast",
            "Blizzard_SocialUIShared",
            "Blizzard_BNet",
            "Blizzard_ButtonPulse",
            "Blizzard_CUFProfiles",
            "Blizzard_Channels",
            "Blizzard_ChatBubble",
            "Blizzard_ChatFrameUtil",
            "Blizzard_ClassMenu",
            "Blizzard_ClassTrial",
            "Blizzard_ClientSavedVariables",
            "Blizzard_UIModes",
            "Blizzard_ClientSceneVisManager",
            "Blizzard_CodeOfConduct",
            "Blizzard_CombatAudioAlerts",
            "Blizzard_CommandLineUtil",
            "Blizzard_UnitPopupShared",
            "Blizzard_RecentAllies",
            "Blizzard_UnitPopup",
            "Blizzard_FriendsFrame",
            "Blizzard_RaidFrame",
            "Blizzard_CompactRaidFrames",
            "Blizzard_Console",
            "Blizzard_UIFrameManager",
            "Blizzard_MawBuffs",
            "Blizzard_SpellSearch",
            "Blizzard_SharedTalentUI",
            "Blizzard_TieredEntranceTraits",
            "Blizzard_UIWidgets",
            "Blizzard_ObjectiveTracker",
            "Blizzard_ContentTracking",
            "Blizzard_CooldownViewer",
            "Blizzard_CovenantToasts",
            "Blizzard_DamageMeter",
            "Blizzard_DeclensionFrame",
            "Blizzard_PagedContent",
            "Blizzard_DelvesCompanionConfiguration",
            "Blizzard_DelvesToast",
            "Blizzard_Deprecated",
            "Blizzard_DeprecatedActionBar",
            "Blizzard_DeprecatedAuraFilters",
            "Blizzard_DeprecatedAutoComplete",
            "Blizzard_DeprecatedBattleNet",
            "Blizzard_DeprecatedChatInfo",
            "Blizzard_DeprecatedCombatLog",
            "Blizzard_DeprecatedGuildScript",
            "Blizzard_DeprecatedInstanceEncounter",
            "Blizzard_DeprecatedPartyInfo",
            "Blizzard_DeprecatedRaidWarning",
            "Blizzard_DeprecatedSpecialization",
            "Blizzard_DeprecatedSpellBook",
            "Blizzard_DeprecatedSpellScript",
            "Blizzard_DeprecatedUnitScript",
            "Blizzard_DurabilityFrame",
            "Blizzard_Deprecated_ArenaUI",
            "Blizzard_EncounterTimeline",
            "Blizzard_EncounterWarnings",
            "Blizzard_ExpansionLandingPage",
            "Blizzard_FrameEffects",
            "Blizzard_FrameStack",
            "Blizzard_FramerateFrame",
            "Blizzard_FullscreenBrowser",
            "Blizzard_GameMenu",
            "Blizzard_GlobalFXModelScenes",
            "Blizzard_GroupFinder",
            "Blizzard_GuildRename",
            "Blizzard_HelpFrame",
            "Blizzard_HousingEventHandler",
            "Blizzard_HousingTemplates",
            "Blizzard_TutorialManager",
            "Blizzard_Tutorials",
            "Blizzard_HousingTutorials",
            "Blizzard_IME",
            "Blizzard_MailFrame",
            "Blizzard_MainMenuBarBagButtons",
            "Blizzard_MajorFactions",
            "Blizzard_MapCanvas",
            "Blizzard_MatchmakingQueueDisplay",
            "Blizzard_MirrorTimer",
            "Blizzard_MoneyReceipt",
            "Blizzard_NamePlates",
            "Blizzard_Notification",
            "Blizzard_PVPMatch",
            "Blizzard_PerformanceBar",
            "Blizzard_PersonalResourceDisplay",
            "Blizzard_PetBattleUI",
            "Blizzard_PhotoSharing",
            "Blizzard_QuestNavigation",
            "Blizzard_QueueStatusFrame",
            "Blizzard_QuickJoin",
            "Blizzard_RPE_TurnStrafe",
            "Blizzard_RaidUI",
            "Blizzard_RecruitAFriend",
            "Blizzard_ReportFrameShared",
            "Blizzard_ReportFrame",
            "Blizzard_SavedSets",
            "Blizzard_ShakeUtil",
            "Blizzard_SharedMapDataProviders",
            "Blizzard_SharedWidgetFrames",
            "Blizzard_SocialUI",
            "Blizzard_SplashFrame",
            "Blizzard_StableUI",
            "Blizzard_Subtitles",
            "Blizzard_TokenUI",
            "Blizzard_TransformManipulator",
            "Blizzard_UIParent",
            "Blizzard_WeeklyRewardsUtil",
            "Blizzard_WorldMap",
            "Blizzard_ZoneAbility",
            "Deprecated_PaperDoll",
        ];

        assert_eq!(
            names, expected,
            "Blizzard addon load order changed. If intentional, update the snapshot.\n\
             To regenerate: cargo test --test integration load_order::dump_load_order -- --ignored --nocapture"
        );
    }
}

/// The Forever fixture is a valid selected Game dependency order, not just an
/// accepted copy of the simulator's current output.
#[cfg(feature = "client-wowforever")]
#[test]
fn forever_fixture_orders_selected_required_publishers_before_consumers() {
    use std::collections::HashMap;
    use wow_ui_sim::screen::ScreenKind;
    use wow_ui_sim::toc::TocFile;

    let ui = blizzard_ui_dir();
    let positions: HashMap<&str, usize> =
        include_str!("fixtures/forever-1-60-1-eager-load-order.txt")
            .lines()
            .enumerate()
            .map(|(index, name)| (name, index))
            .collect();
    assert_eq!(positions.len(), 206);
    for (&name, &position) in &positions {
        let path = wow_ui_sim::loader::find_toc_file(&ui.join(name))
            .unwrap_or_else(|| panic!("fixture addon {name} must have a selected TOC"));
        let toc = TocFile::from_file(&path).unwrap();
        assert!(
            toc.allows_screen(ScreenKind::Game),
            "{name}: Game TOC required"
        );
        assert!(
            !toc.is_game_type_restricted(),
            "{name}: selected game type required"
        );
        for dependency in toc
            .dependencies_for_screen(ScreenKind::Game)
            .into_iter()
            .chain(toc.load_managers())
        {
            let dependency_position = positions.get(dependency.as_str()).unwrap_or_else(|| {
                panic!("{name} requires missing fixture publisher {dependency}")
            });
            assert!(
                *dependency_position < position,
                "{dependency} must precede {name}"
            );
        }
    }
}

/// PaperDollItemSlotButton_OnLoad must exist when Blizzard_MainMenuBarBagButtons loads.
#[test]
fn test_paperdoll_onload_exists_for_bag_buttons() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("Failed to create Lua environment");
        common::load_profile_framexml(&env);
        let ui = blizzard_ui_dir();
        let addons = discover_blizzard_addons(&ui);

        for (name, toc_path) in &addons {
            load_addon(&env.loader_env(), toc_path).ok();
            if name == "Blizzard_MainMenuBarBagButtons" {
                break;
            }
        }

        let exists: bool = env
            .eval("return type(PaperDollItemSlotButton_OnLoad) == 'function'")
            .unwrap_or(false);
        assert!(
            exists,
            "PaperDollItemSlotButton_OnLoad should be defined before Blizzard_MainMenuBarBagButtons loads"
        );
    }
}

/// Bootstrap-only discovery must not fully load a dependency until its owner is explicitly loaded.
// No TOC of these clients has a `[Bootstrap]` file.
#[cfg(not(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
)))]
#[test]
fn bootstrap_owner_dependency_waits_for_full_load() {
    use wow_ui_sim::loader::{
        StartupAddonLoadKind, discover_blizzard_startup_addons_for_screen, load_startup_addon,
    };
    use wow_ui_sim::screen::ScreenKind;

    let root = tempfile::tempdir().unwrap();
    let write_addon = |name: &str, metadata: &str, files: &[(&str, &str)]| {
        let dir = root.path().join(name);
        std::fs::create_dir(&dir).unwrap();
        let mut toc = format!("## Title: {name}\n{metadata}");
        for (file, contents) in files {
            toc.push_str(file);
            toc.push('\n');
            std::fs::write(dir.join(file.split(' ').next().unwrap()), contents).unwrap();
        }
        std::fs::write(dir.join(format!("{name}.toc")), toc).unwrap();
    };
    write_addon(
        "Blizzard_A_Eager",
        "## Dependencies: Blizzard_Z_EagerDep\n",
        &[("Eager.lua", "table.insert(startupEvents, 'eager')")],
    );
    write_addon(
        "Blizzard_Z_EagerDep",
        "## LoadOnDemand: 1\n",
        &[("Dep.lua", "table.insert(startupEvents, 'eager-dep')")],
    );
    write_addon(
        "Blizzard_B_BootstrapOwner",
        "## LoadOnDemand: 1\n## Dependencies: Blizzard_C_VisualDep\n",
        &[
            (
                "Bootstrap.lua [Bootstrap]",
                "bootstrapCount = bootstrapCount + 1; function BootstrapExport() return 42 end",
            ),
            ("Owner.lua", "table.insert(startupEvents, 'owner')"),
        ],
    );
    write_addon(
        "Blizzard_C_VisualDep",
        "## LoadOnDemand: 1\n",
        &[(
            "Visual.lua",
            "CharCustomizeFrame = CreateFrame('Frame', 'CharCustomizeFrame', UIParent); table.insert(startupEvents, 'visual-dep')",
        )],
    );

    let env = WowLuaEnv::new().expect("create fixture environment");
    env.state().borrow_mut().addon_base_paths = vec![root.path().to_path_buf()];
    env.exec("startupEvents = {}; bootstrapCount = 0").unwrap();
    for addon in discover_blizzard_startup_addons_for_screen(root.path(), ScreenKind::Game) {
        let result = load_startup_addon(&env.loader_env(), &addon.toc_path, addon.kind, None)
            .expect("load discovered startup addon");
        assert!(
            result.warnings.is_empty(),
            "{}: {:?}",
            addon.name,
            result.warnings
        );
        if addon.name == "Blizzard_B_BootstrapOwner" {
            assert_eq!(addon.kind, StartupAddonLoadKind::BootstrapOnly);
        }
    }
    env.exec(
        r#"
        assert(BootstrapExport() == 42 and bootstrapCount == 1)
        assert(CharCustomizeFrame == nil, 'bootstrap dependency created a visible frame at startup')
        assert(table.concat(startupEvents, ',') == 'eager-dep,eager')
        "#,
    )
    .expect("only eager hard dependencies execute at startup");
    env.exec("assert(C_AddOns.LoadAddOn('Blizzard_B_BootstrapOwner'))")
        .expect("full owner load");
    env.exec(
        r#"
        assert(CharCustomizeFrame and CharCustomizeFrame:IsShown())
        assert(table.concat(startupEvents, ',') == 'eager-dep,eager,visual-dep,owner')
        assert(bootstrapCount == 1, 'bootstrap must run exactly once')
        "#,
    )
    .expect("dependency loads before owner only on explicit full load");
}

/// PTR 69594: bootstrap publication is not full addon completion, and later
/// explicit loading skips the already executed bootstrap file.
#[test]
fn lod_bootstrap_lifecycle_publishes_once_before_full_load() {
    let directory = tempfile::tempdir().unwrap();
    let toc = write_bootstrap_lifecycle_addon(directory.path(), "BootstrapLifecycleB", true);
    let env = bootstrap_lifecycle_environment();
    env.state().borrow_mut().addon_base_paths = vec![directory.path().to_path_buf()];
    let result = wow_ui_sim::loader::load_addon_bootstrap_from_toc(&env.loader_env(), &toc)
        .expect("load bootstrap files");
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    env.exec(
        r#"
        assert(type(BootstrapExport) == 'function', 'bootstrap must publish its exported function')
        assert(BootstrapExport() == 42)
        assert(table.concat(bootstrapEvents, ',') == 'BootstrapLifecycleB:bootstrap',
            'bootstrap-only load must not execute normal files')
        assert(bootstrapCount == 1)
        assert(bootstrapStates[1].loaded == true and bootstrapStates[1].finished == false,
            'bootstrap file observes an active, unfinished load')
        local loaded, finished = C_AddOns.IsAddOnLoaded('BootstrapLifecycleB')
        assert(loaded == false and finished == false, 'bootstrap publication is not full loading')
        "#,
    )
    .expect("bootstrap-only lifecycle");

    env.exec("assert(C_AddOns.LoadAddOn('BootstrapLifecycleB'))")
        .expect("runtime full load after bootstrap");
    env.exec(
        r#"
        assert(table.concat(bootstrapEvents, ',') ==
            'BootstrapLifecycleB:bootstrap,BootstrapLifecycleB:before,BootstrapLifecycleB:after')
        assert(bootstrapCount == 1, 'full loading must not execute bootstrap twice')
        for index = 2, 3 do
            assert(bootstrapStates[index].loaded == true and bootstrapStates[index].finished == false)
        end
        local loaded, finished = C_AddOns.IsAddOnLoaded('BootstrapLifecycleB')
        assert(loaded == true and finished == true, 'full load completes the addon')
        "#,
    )
    .expect("full loading after bootstrap");
    env.exec("assert(C_AddOns.LoadAddOn('BootstrapLifecycleB'))")
        .expect("repeated runtime full load");
    env.exec("assert(#bootstrapEvents == 3 and bootstrapCount == 1, 'repeated full loading runs no files')")
        .expect("repeated full load is inert");
}

/// This exercises ordered loader operations, not discovery or startup wiring.
#[test]
fn lod_bootstrap_lifecycle_preserves_mixed_stream_order() {
    let directory = tempfile::tempdir().unwrap();
    let eager_a = write_bootstrap_lifecycle_addon(directory.path(), "BootstrapLifecycleA", false);
    let lazy_b = write_bootstrap_lifecycle_addon(directory.path(), "BootstrapLifecycleB", true);
    let eager_c = write_bootstrap_lifecycle_addon(directory.path(), "BootstrapLifecycleC", false);
    let env = bootstrap_lifecycle_environment();
    load_bootstrap_lifecycle_full(&env, &eager_a);
    let result = wow_ui_sim::loader::load_addon_bootstrap_from_toc(&env.loader_env(), &lazy_b)
        .expect("load interleaved bootstrap");
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    load_bootstrap_lifecycle_full(&env, &eager_c);
    env.exec(
        r#"
        assert(table.concat(bootstrapEvents, ',') ==
            'BootstrapLifecycleA:before,BootstrapLifecycleA:bootstrap,BootstrapLifecycleA:after,' ..
            'BootstrapLifecycleB:bootstrap,' ..
            'BootstrapLifecycleC:before,BootstrapLifecycleC:bootstrap,BootstrapLifecycleC:after',
            'bootstrap runs between eager addons, without a global pre-pass')
        local loaded, finished = C_AddOns.IsAddOnLoaded('BootstrapLifecycleB')
        assert(loaded == false and finished == false)
        "#,
    )
    .expect("mixed stream execution order");
}

#[test]
fn lod_bootstrap_lifecycle_eager_files_keep_literal_toc_order() {
    let directory = tempfile::tempdir().unwrap();
    let toc = write_bootstrap_lifecycle_addon(directory.path(), "BootstrapLifecycleD", false);
    let env = bootstrap_lifecycle_environment();
    load_bootstrap_lifecycle_full(&env, &toc);
    env.exec(
        r#"
        assert(table.concat(bootstrapEvents, ',') ==
            'BootstrapLifecycleD:before,BootstrapLifecycleD:bootstrap,BootstrapLifecycleD:after')
        assert(bootstrapCount == 1)
        local loaded, finished = C_AddOns.IsAddOnLoaded('BootstrapLifecycleD')
        assert(loaded == true and finished == true)
        "#,
    )
    .expect("eager addon preserves annotated file position");
}

fn bootstrap_lifecycle_environment() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create bootstrap lifecycle environment");
    env.exec(
        r#"
        bootstrapEvents, bootstrapStates, bootstrapCount = {}, {}, 0
        function RecordBootstrapLifecycle(addon, stage)
            local loaded, finished = C_AddOns.IsAddOnLoaded(addon)
            table.insert(bootstrapEvents, addon .. ':' .. stage)
            table.insert(bootstrapStates, { loaded = loaded, finished = finished })
        end
        "#,
    )
    .expect("install event recorder");
    env
}

fn write_bootstrap_lifecycle_addon(
    root: &std::path::Path,
    name: &str,
    load_on_demand: bool,
) -> wow_ui_sim::toc::TocFile {
    let directory = root.join(name);
    std::fs::create_dir(&directory).unwrap();
    let metadata = if load_on_demand {
        "## LoadOnDemand: 1\n"
    } else {
        ""
    };
    let toc_path = directory.join(format!("{name}.toc"));
    std::fs::write(
        &toc_path,
        format!("## Title: {name}\n{metadata}Before.lua\nBootstrap.lua [Bootstrap]\nAfter.lua\n"),
    )
    .unwrap();
    for (file, stage) in [("Before.lua", "before"), ("After.lua", "after")] {
        std::fs::write(
            directory.join(file),
            format!("local addon = ...; RecordBootstrapLifecycle(addon, '{stage}')"),
        )
        .unwrap();
    }
    std::fs::write(
        directory.join("Bootstrap.lua"),
        "local addon = ...; RecordBootstrapLifecycle(addon, 'bootstrap'); bootstrapCount = bootstrapCount + 1; function BootstrapExport() return 42 end",
    )
    .unwrap();
    wow_ui_sim::toc::TocFile::from_file(&toc_path).expect("parse concrete fixture TOC")
}

fn load_bootstrap_lifecycle_full(env: &WowLuaEnv, toc: &wow_ui_sim::toc::TocFile) {
    let result = wow_ui_sim::loader::load_addon_from_toc(&env.loader_env(), toc)
        .expect("load complete fixture addon");
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
}
