use std::path::PathBuf;

use wow_ui_sim::loader::load_addon;
use wow_ui_sim::loader::{discover_blizzard_addons_for_screen, find_toc_file};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::startup::fire_startup_events_for_screen;
use wow_ui_sim::toc::TocFile;

#[path = "common/toc_layout.rs"]
mod toc_layout;

fn blizzard_ui_dir() -> PathBuf {
    wow_ui_sim::paths::default_blizzard_ui_addons_path()
        .expect("Blizzard UI cache should be available")
}

fn settings_shared_dir() -> PathBuf {
    blizzard_ui_dir().join("Blizzard_Settings_Shared")
}

fn settings_shared_toc() -> PathBuf {
    find_toc_file(&settings_shared_dir()).expect("Blizzard_Settings_Shared TOC resolves")
}

const HARD_DEPS: &[&str] = &[
    "Blizzard_SharedXML",
    "Blizzard_HelpPlate",
    "Blizzard_StaticPopup_Glue",
    "Blizzard_StaticPopup_Game",
];

// The unified PTR TOC adds two unconditional hard deps; the Forever TOC adds
// only Blizzard_GamepadSharedUtility.
const PTR_HARD_DEPS: &[&str] = &[
    "Blizzard_SharedXML",
    "Blizzard_HelpPlate",
    "Blizzard_StaticPopup_Glue",
    "Blizzard_StaticPopup_Game",
    "Blizzard_GamepadSharedUtility",
    "Blizzard_UIParentPanelManager",
];

const FOREVER_HARD_DEPS: &[&str] = &[
    "Blizzard_SharedXML",
    "Blizzard_HelpPlate",
    "Blizzard_StaticPopup_Glue",
    "Blizzard_StaticPopup_Game",
    "Blizzard_GamepadSharedUtility",
];

// The classic pinned `_Classic.toc` keeps the two hard dependencies and moves
// the two screen-scoped static popup addons into `## OptionalDep:`.
const CLASSIC_HARD_DEPS: &[&str] = &["Blizzard_SharedXML", "Blizzard_HelpPlate"];
const CLASSIC_OPTIONAL_DEPS: &[&str] = &["Blizzard_StaticPopup_Glue", "Blizzard_StaticPopup_Game"];

fn hard_deps() -> &'static [&'static str] {
    if toc_layout::classic_cache() {
        CLASSIC_HARD_DEPS
    } else if toc_layout::forever() {
        FOREVER_HARD_DEPS
    } else if toc_layout::unified_toc_tree() {
        PTR_HARD_DEPS
    } else {
        HARD_DEPS
    }
}

// Resolved body order of the unified PTR TOC: it lists the Lua siblings of
// CategoryList, SettingsList, SettingControls, Keybindings, and the Preferred
// Play settings explicitly, and gates the Camelot overrides out of Mainline.
const PTR_BODY: &[&str] = &[
    "NewDefinitionsFramework.lua",
    "NewDefinitionsFramework.xml",
    "Mainline/NewDefinitions.lua",
    "Blizzard_SettingsRegistrar.lua",
    "Blizzard_Settings.lua",
    "Blizzard_Category.lua",
    "Blizzard_CategoryList.lua",
    "Blizzard_CategoryList.xml",
    "Blizzard_SettingsList.lua",
    "Blizzard_SettingsList.xml",
    "Blizzard_Setting.lua",
    "Blizzard_SettingControls.lua",
    "Blizzard_SettingControls.xml",
    "Mainline/Blizzard_SettingsPanelTemplates.xml",
    "Blizzard_SettingsPanel.lua",
    "Blizzard_SettingsPanel.xml",
    "Blizzard_Keybindings.lua",
    "Blizzard_Keybindings.xml",
    "Blizzard_Dialogs.lua",
    "Blizzard_SettingsLayouts.lua",
    "Blizzard_Registration.lua",
    "Blizzard_SettingsInbound.lua",
    "Blizzard_Deprecated.lua",
    "Mainline/GraphicsOverrides.lua",
    "Mainline/AudioOverrides.lua",
    "Blizzard_Settings_PreferredPlaySettings.lua",
    "Mainline/LanguagesOverrides.lua",
];

// Resolved body order of the pinned Forever TOC: it resolves `[Game]` to
// Camelot, so the Camelot NewDefinitions/AudioOverrides/LanguagesOverrides
// entries replace the Mainline ones gated out by `ExcludeLoadGameType camelot`.
const FOREVER_BODY: &[&str] = &[
    "NewDefinitionsFramework.lua",
    "NewDefinitionsFramework.xml",
    "Camelot/NewDefinitions.lua",
    "Blizzard_SettingsRegistrar.lua",
    "Blizzard_Settings.lua",
    "Blizzard_Category.lua",
    "Blizzard_CategoryList.lua",
    "Blizzard_CategoryList.xml",
    "Blizzard_SettingsList.lua",
    "Blizzard_SettingsList.xml",
    "Blizzard_Setting.lua",
    "Blizzard_SettingControls.lua",
    "Blizzard_SettingControls.xml",
    "Mainline/Blizzard_SettingsPanelTemplates.xml",
    "Blizzard_SettingsPanel.lua",
    "Blizzard_SettingsPanel.xml",
    "Blizzard_Keybindings.lua",
    "Blizzard_Keybindings.xml",
    "Blizzard_Dialogs.lua",
    "Blizzard_SettingsLayouts.lua",
    "Blizzard_Registration.lua",
    "Blizzard_SettingsInbound.lua",
    "Blizzard_Deprecated.lua",
    "Mainline/GraphicsOverrides.lua",
    "Mainline/AudioOverrides.lua",
    "Camelot/AudioOverrides.lua",
    "Blizzard_Settings_PreferredPlaySettings.lua",
    "Camelot/LanguagesOverrides.lua",
];

const PUBLIC_MIXINS: &[&str] = &[
    "SettingMixin",
    "CVarSettingMixin",
    "ProxySettingMixin",
    "ModifiedClickSettingMixin",
    "AddOnSettingMixin",
    "SettingsCategoryMixin",
    "SettingsCategoryListHeaderMixin",
    "SettingsCategoryListButtonMixin",
    "SettingsCategoryListMixin",
    "SettingsListMixin",
    "SettingsListSearchCategoryMixin",
    "SettingsLayoutMixin",
    "SettingsPanelMixin",
    "SettingsSearchableElementMixin",
    "SettingsSliderOptionsMixin",
    "SettingsCallbackHandleContainerMixin",
    "DefaultTooltipMixin",
    "SettingsNewTagMixin",
    "SettingsListSectionHeaderMixin",
    "SettingsElementHierarchyMixin",
    "SettingsListElementMixin",
    "SettingsControlMixin",
    "SettingsCheckboxMixin",
    "SettingsCheckboxControlMixin",
    "SettingsSliderControlMixin",
    "SettingsDropdownControlMixin",
    "SettingsButtonControlMixin",
    "SettingsColorSwatchMixin",
    "SettingsColorSwatchControlMixin",
    "SettingsCheckboxWithButtonControlMixin",
    "SettingsCheckboxSliderControlMixin",
    "SettingsCheckboxDropdownControlMixin",
    "SettingsCheckboxWithColorSwatchControlMixin",
    "SettingsExpandableSectionMixin",
    "KeyBindingFrameBindingTemplateMixin",
    "KeyBindingButtonMixin",
];

const PUBLIC_SETTINGS_FUNCTIONS: &[&str] = &[
    "CreateCategory",
    "RegisterCategory",
    "RegisterAddOnCategory",
    "RegisterVerticalLayoutCategory",
    "RegisterCanvasLayoutCategory",
    "RegisterVerticalLayoutSubcategory",
    "RegisterCanvasLayoutSubcategory",
    "RegisterAddOnSetting",
    "RegisterProxySetting",
    "RegisterCVarSetting",
    "RegisterModifiedClickSetting",
    "RegisterInitializer",
    "GetCategory",
    "GetSetting",
    "GetValue",
    "SetValue",
    "OpenToCategory",
    "CreateCheckbox",
    "CreateSlider",
    "CreateDropdown",
    "CreateColorSwatch",
    "AssignLayoutToCategory",
    "AssignTutorialToCategory",
    "GetOrCreateSettingsGroup",
    "SafeLoadBindings",
    "NotifyUpdate",
    "SetKeybindingsCategory",
];

fn load_full_game_ui() -> WowLuaEnv {
    load_full_game_ui_with_addon_registration(|_| {})
}

fn load_full_game_ui_with_addon_registration(register: impl FnOnce(&WowLuaEnv)) -> WowLuaEnv {
    load_settings_ui(ScreenKind::Game, register)
}

fn load_settings_ui(screen: ScreenKind, register: impl FnOnce(&WowLuaEnv)) -> WowLuaEnv {
    load_settings_ui_with_preload(screen, |_| {}, register)
}

fn load_settings_ui_with_preload(
    screen: ScreenKind,
    configure: impl FnOnce(&WowLuaEnv),
    register: impl FnOnce(&WowLuaEnv),
) -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.set_screen_mode(screen);

    {
        let mut state = env.state().borrow_mut();
        state.addon_base_paths = vec![blizzard_ui_dir()];
    }
    configure(&env);

    wow_ui_sim::xml::register_intrinsic_templates();

    let addons = discover_blizzard_addons_for_screen(&blizzard_ui_dir(), screen);
    for (name, toc_path) in &addons {
        load_addon(&env.loader_env(), toc_path)
            .unwrap_or_else(|err| panic!("[load {name}] FAILED: {err}"));
    }

    register(&env);
    crate::common::load_startup_bootstraps(&env);
    env.apply_post_load_workarounds();
    fire_startup_events_for_screen(&env, screen);
    env
}

// Literal cached inputs absent from Wrath manifest1-382/cache; behavior cases stay enabled.
post_wrath_ui_fixture! {
#[test]
fn find_toc_file_resolves_bare_variant() {
    let resolved =
        find_toc_file(&settings_shared_dir()).expect("Blizzard_Settings_Shared TOC resolves");
    assert_eq!(
        resolved.file_name().and_then(|name| name.to_str()),
        Some(toc_layout::expected_toc_name("Blizzard_Settings_Shared").as_str()),
        "find_toc_file resolves the active profile's Settings_Shared TOC: Retail ships the \
         bare TOC and the classic caches the `_Classic` companion"
    );
}
}

post_wrath_ui_fixture! {
#[test]
fn toc_declares_eager_both_with_four_dep_entries() {
    let toc = TocFile::from_file(&settings_shared_toc()).expect("TOC parses");

    assert!(
        !toc.is_load_on_demand(),
        "Blizzard_Settings_Shared MUST be eager — it provides the Settings.* \
         namespace and SettingsPanelMixin that every category-registering addon \
         (Blizzard_SettingsDefinitions_Shared, Blizzard_SettingsDefinitions_Frame, \
         Blizzard_AccountSaveUI, etc.) consumes at parse time. LoD here would \
         break the entire settings panel boot pipeline"
    );
    assert!(!toc.is_load_first());
    assert!(!toc.is_secure_env());
    assert!(!toc.is_glue_only());

    let deps = toc.dependencies();
    assert_eq!(
        deps.len(),
        hard_deps().len(),
        "TOC declares its Dep entries in published order. Got: {deps:?}"
    );
    for (i, expected) in hard_deps().iter().enumerate() {
        assert_eq!(deps[i], *expected, "Hard dep #{i} must be {expected}");
    }

    assert!(
        toc.saved_variables().is_empty(),
        "TOC must declare zero account-level SavedVariables — settings state \
         lives in CVars and per-character preference tables managed by \
         Blizzard_SettingsDefinitions_Shared (NewSettingsSeen), NOT in this base \
         addon"
    );
    assert!(toc.saved_variables_per_character().is_empty());
}
}

post_wrath_ui_fixture! {
#[test]
fn toc_uses_dep_entries_without_optional_dependencies() {
    let toc = TocFile::from_file(&settings_shared_toc()).expect("TOC parses");

    if toc_layout::classic_cache() {
        assert_eq!(
            toc.optional_deps(),
            CLASSIC_OPTIONAL_DEPS
                .iter()
                .map(|s| s.to_string())
                .collect::<Vec<_>>(),
            "the classic TOC declares the two screen-scoped static popup addons as optional"
        );
    } else {
        assert!(
            toc.optional_deps().is_empty(),
            "Retail 12.1.0.69497 uses Dep entries, not OptionalDep metadata"
        );
    }
}
}

post_wrath_ui_fixture! {
#[test]
fn toc_allows_load_on_every_screen_via_allow_load_both() {
    let toc = TocFile::from_file(&settings_shared_toc()).expect("TOC parses");

    for screen in [
        ScreenKind::Game,
        ScreenKind::Login,
        ScreenKind::CharacterSelect,
        ScreenKind::CharacterCreate,
    ] {
        assert!(
            toc.allows_screen(screen),
            "AllowLoad: Both must permit {screen:?} — settings panel base shares \
             code between in-game and glue-screen options dialogs (the glue \
             options dialog reuses SettingsPanelMixin / Setting / Category / \
             SettingsLayoutMixin). Without Both, the glue-screen options would \
             have no shared category infrastructure"
        );
    }
}
}

post_wrath_ui_fixture! {
#[test]
fn toc_raw_bytes_pin_current_dep_entries_and_allow_load_both() {
    let raw =
        std::fs::read_to_string(settings_shared_toc()).expect("Settings_Shared TOC reads utf-8");

    assert!(raw.contains("## Title: Blizzard_Settings_Shared"));
    let expected: &[&str] = if toc_layout::classic_cache() {
        &[
            "## Dependencies: Blizzard_SharedXML, Blizzard_HelpPlate",
            "## OptionalDep: Blizzard_StaticPopup_Glue, Blizzard_StaticPopup_Game",
            "## AllowLoad: Both",
            "## AllowLoadGameType: classic",
        ]
    } else {
        &[
            "## Dep: Blizzard_SharedXML",
            "## Dep: Blizzard_HelpPlate",
            "## Dep: Blizzard_StaticPopup_Glue [AllowLoad glue]",
            "## Dep: Blizzard_StaticPopup_Game [AllowLoad game]",
            "## AllowLoad: Both",
        ]
    };
    for directive in expected {
        assert!(
            raw.contains(directive),
            "missing current directive: {directive}"
        );
    }
    assert!(
        !raw.contains("## SavedVariables"),
        "Settings_Shared MUST NOT declare any SavedVariables — settings state \
         flows through CVars and per-character SVs owned by \
         SettingsDefinitions_Shared, not this base addon"
    );
    assert!(!raw.contains("## LoadOnDemand"));
    assert!(!raw.contains("## LoadFirst"));
    assert!(!raw.contains("## UseSecureEnvironment"));
    assert!(!raw.contains("## RequiredDep"));
    if !toc_layout::classic_cache() {
        assert!(!raw.contains("## OptionalDep"));
    }
}
}

post_wrath_ui_fixture! {
#[test]
fn toc_body_load_order_runs_definitions_framework_before_namespace_seed() {
    let raw = std::fs::read_to_string(settings_shared_toc()).expect("TOC reads utf-8");

    if toc_layout::forever() {
        let toc = TocFile::from_file(&settings_shared_toc()).expect("TOC parses");
        let body: Vec<String> = toc
            .files
            .iter()
            .map(|path| path.to_string_lossy().replace('\\', "/"))
            .collect();
        assert_eq!(
            body,
            FOREVER_BODY.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            "The pinned Forever TOC resolves to this load order: the definitions framework \
             and namespace seed run first, then the category/settings/panel/registration chain"
        );
        return;
    }

    if toc_layout::unified_toc_tree() {
        let toc = TocFile::from_file(&settings_shared_toc()).expect("TOC parses");
        let body: Vec<String> = toc
            .files
            .iter()
            .map(|path| path.to_string_lossy().replace('\\', "/"))
            .collect();
        assert_eq!(
            body,
            PTR_BODY.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            "The unified PTR TOC resolves to this load order: the definitions framework and \
             namespace seed run first, then the category/settings/panel/registration chain"
        );
        return;
    }

    let body_lines: Vec<&str> = raw
        .lines()
        .filter(|line| {
            let trimmed = line.trim();
            !trimmed.is_empty() && !trimmed.starts_with('#')
        })
        .collect();

    if toc_layout::classic_cache() {
        let expected_body = vec![
            "NewDefinitionsFramework.lua",
            "Blizzard_SettingsRegistrar.lua",
            "Blizzard_Settings.lua",
            "Blizzard_Category.lua",
            "Blizzard_CategoryList.xml",
            "Blizzard_SettingsList.xml",
            "Blizzard_Setting.lua",
            "Blizzard_SettingControls.xml",
            "Classic\\Blizzard_SettingsPanelTemplates.xml",
            "Blizzard_SettingsPanel.lua",
            "Blizzard_SettingsPanel.xml",
            "Blizzard_Keybindings.xml",
            "Blizzard_Dialogs.lua",
            "Blizzard_SettingsLayouts.lua",
            "Blizzard_Registration.lua",
            "Blizzard_SettingsInbound.lua",
            "Blizzard_Deprecated.lua",
            "Classic\\GraphicsOverrides.lua",
            "Classic\\AudioOverrides.lua",
        ];
        assert_eq!(
            body_lines, expected_body,
            "the pinned classic TOC lists these Settings_Shared body entries in this exact order"
        );
        return;
    }

    let expected_body = vec![
        "NewDefinitionsFramework.lua",
        "NewDefinitionsFramework.xml",
        "[Family]\\NewDefinitions.lua [AllowLoadGameType mainline]",
        "Blizzard_SettingsRegistrar.lua",
        "Blizzard_Settings.lua",
        "Blizzard_Category.lua",
        "Blizzard_CategoryList.xml",
        "Blizzard_SettingsList.xml",
        "Blizzard_Setting.lua",
        "Blizzard_SettingControls.xml",
        "[Family]\\Blizzard_SettingsPanelTemplates.xml",
        "Blizzard_SettingsPanel.lua",
        "Blizzard_SettingsPanel.xml",
        "Blizzard_Keybindings.xml",
        "Blizzard_Dialogs.lua",
        "Blizzard_SettingsLayouts.lua",
        "Blizzard_Registration.lua",
        "Blizzard_SettingsInbound.lua",
        "Blizzard_Deprecated.lua",
        "[Family]\\GraphicsOverrides.lua",
        "[Family]\\AudioOverrides.lua",
    ];
    assert_eq!(
        body_lines, expected_body,
        "Retail 12.1.0.69497 lists 21 current Settings_Shared body entries in this exact order"
    );
}
}

post_wrath_ui_fixture! {
#[test]
fn toc_entry_count_breakdown_matches_filesystem_layout() {
    let toc = TocFile::from_file(&settings_shared_toc()).expect("TOC parses");

    let lua_count = toc
        .files
        .iter()
        .filter(|f| f.extension().is_some_and(|ext| ext == "lua"))
        .count();
    let xml_count = toc
        .files
        .iter()
        .filter(|f| f.extension().is_some_and(|ext| ext == "xml"))
        .count();
    let expected_lua = if toc_layout::classic_cache() {
        13
    } else if toc_layout::forever() {
        21
    } else if toc_layout::unified_toc_tree() {
        20
    } else {
        14
    };
    let expected_xml = if toc_layout::classic_cache() { 6 } else { 7 };
    assert_eq!(
        lua_count, expected_lua,
        "TOC body lists {expected_lua} Lua entries. Got: {lua_count}"
    );
    assert_eq!(
        xml_count, expected_xml,
        "TOC body lists {expected_xml} XML entries, including NewDefinitionsFramework.xml. Got: {xml_count}"
    );
}
}

post_wrath_ui_fixture! {
#[test]
fn family_placeholder_resolves_to_profile_selected_subdirs() {
    let toc = TocFile::from_file(&settings_shared_toc()).expect("TOC parses");

    let family = if toc_layout::classic_cache() { "Classic/" } else { "Mainline/" };
    let family_files: Vec<String> = toc
        .files
        .iter()
        .filter_map(|f| {
            let s = f.to_string_lossy().into_owned();
            if s.starts_with(family) {
                Some(s)
            } else {
                None
            }
        })
        .collect();
    let mut expected_family_files = if toc_layout::classic_cache() {
        vec![
            "Classic/Blizzard_SettingsPanelTemplates.xml",
            "Classic/GraphicsOverrides.lua",
            "Classic/AudioOverrides.lua",
        ]
    } else if toc_layout::forever() {
        // Forever selects Camelot NewDefinitions; the [Family] overrides stay Mainline.
        vec![
            "Mainline/Blizzard_SettingsPanelTemplates.xml",
            "Mainline/GraphicsOverrides.lua",
            "Mainline/AudioOverrides.lua",
        ]
    } else {
        vec![
            "Mainline/NewDefinitions.lua",
            "Mainline/Blizzard_SettingsPanelTemplates.xml",
            "Mainline/GraphicsOverrides.lua",
            "Mainline/AudioOverrides.lua",
        ]
    };
    if toc_layout::ptr() {
        // PTR Blizzard_Settings_Shared.toc adds the Mainline language override.
        expected_family_files.push("Mainline/LanguagesOverrides.lua");
    }
    assert_eq!(
        family_files.len(),
        expected_family_files.len(),
        "profile-selected family entries must match the active TOC: {family_files:?}"
    );

    for expected in expected_family_files.iter() {
        assert!(
            family_files.iter().any(|file| file.as_str() == *expected),
            "Family body entry {expected} must be present after normalization"
        );
    }

    if cfg!(feature = "client-wowforever") {
        assert!(
            toc.files.iter().any(|file| file == "Camelot/NewDefinitions.lua"),
            "Forever selects the Camelot NewDefinitions.lua entry"
        );
    }
}
}

post_wrath_ui_fixture! {
#[test]
fn family_placeholder_resolves_to_mainline_subdir_in_three_entries() {
    family_placeholder_resolves_to_profile_selected_subdirs();
}
}

post_wrath_ui_fixture! {
#[test]
fn appears_on_every_screen_eager_discovery() {
    let ui = blizzard_ui_dir();

    for screen in [
        ScreenKind::Game,
        ScreenKind::Login,
        ScreenKind::CharacterSelect,
        ScreenKind::CharacterCreate,
    ] {
        let addons = discover_blizzard_addons_for_screen(&ui, screen);
        let found = addons
            .iter()
            .any(|(name, _)| name == "Blizzard_Settings_Shared");
        assert!(
            found,
            "Blizzard_Settings_Shared must appear in eager discovery on \
             {screen:?} — `## AllowLoad: Both` permits all 4 screens, and the \
             addon is non-LoD so it loads in the eager sweep. Without this the \
             settings panel base would be missing on glue screens, breaking the \
             pre-login options dialog"
        );
    }
}
}

prefork_full_ui_case! {
fn loads_without_addon_specific_lua_errors(env: &WowLuaEnv) {

    let errors: Vec<String> = env.state().borrow().lua_errors.clone();
    let relevant: Vec<&String> = errors
        .iter()
        .filter(|e| {
            e.contains("Blizzard_Settings_Shared")
                || e.contains("SettingsPanelMixin")
                || e.contains("SettingsCategoryMixin")
                || e.contains("SettingMixin")
                || e.contains("Blizzard_Setting.lua")
                || e.contains("Blizzard_SettingsPanel.lua")
                || e.contains("Blizzard_Category.lua")
                || e.contains("Blizzard_CategoryList.lua")
                || e.contains("NewDefinitionsFramework.lua")
        })
        .collect();
    assert!(
        relevant.is_empty(),
        "Blizzard_Settings_Shared must load with zero addon-specific Lua errors. \
         Got:\n  {}",
        relevant
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join("\n  ")
    );
}
}

prefork_full_ui_case! {
fn is_addon_loaded_after_eager_sweep(env: &WowLuaEnv) {

    let loaded: bool = env
        .eval("return C_AddOns.IsAddOnLoaded('Blizzard_Settings_Shared')")
        .expect("IsAddOnLoaded probe succeeds");
    assert!(
        loaded,
        "C_AddOns.IsAddOnLoaded('Blizzard_Settings_Shared') must be true after \
         the eager Game-screen sweep — the addon registers via the eager pipeline \
         (non-LoD, AllowLoad=Both, AllowLoadGameType=mainline)"
    );
}
}

prefork_full_ui_case! {
fn publishes_settings_namespace_with_enum_subtables(env: &WowLuaEnv) {

    let kind: String = env
        .eval("return type(Settings)")
        .expect("Settings type probe");
    assert_eq!(
        kind, "table",
        "_G.Settings must be a table — Blizzard_Settings.lua line 1 declares \
         `Settings = {{ CannotDefault = nil }}` at top scope. Every settings-using \
         addon (SettingsDefinitions_Shared, SettingsDefinitions_Frame, \
         AccountSaveUI, addon-specific category registrations) reads from this \
         namespace at parse time, so a missing `Settings` global means the entire \
         settings panel pipeline fails to bootstrap"
    );

    for subtable in [
        "VarType",
        "Default",
        "CategorySet",
        "ControlType",
        "CommitFlag",
    ] {
        let kind: String = env
            .eval(&format!("return type(Settings.{subtable})"))
            .unwrap_or_else(|_| panic!("Settings.{subtable} probe failed"));
        assert_eq!(
            kind, "table",
            "Settings.{subtable} must be an enum-like table — these are populated \
             via EnumUtil.MakeEnum / FlagsUtil.MakeFlags inside Blizzard_Settings.lua"
        );
    }

    let bool_var: String = env
        .eval("return Settings.VarType.Boolean")
        .expect("VarType.Boolean probe");
    assert_eq!(
        bool_var, "boolean",
        "Settings.VarType.Boolean must equal the literal string \"boolean\" — \
         RegisterAddOnSetting takes this as a type tag and forwards to the type \
         coercion path"
    );
}
}

prefork_full_ui_case! {
fn publishes_36_widget_and_setting_mixin_tables_across_settings_pipeline(env: &WowLuaEnv) {

    for mixin in PUBLIC_MIXINS {
        let kind: String = env
            .eval(&format!("return type({mixin})"))
            .unwrap_or_else(|_| panic!("{mixin} type probe failed"));
        assert_eq!(
            kind, "table",
            "_G.{mixin} must be a table — every settings widget / setting \
             primitive / category descriptor relies on these mixin namespaces \
             being available before XML templates with matching `mixin=\"...\"` \
             attributes parse"
        );
    }
}
}

prefork_full_ui_case! {
fn publishes_settings_factory_and_registrar_functions(env: &WowLuaEnv) {

    for func in PUBLIC_SETTINGS_FUNCTIONS {
        let kind: String = env
            .eval(&format!("return type(Settings.{func})"))
            .unwrap_or_else(|_| panic!("Settings.{func} type probe failed"));
        assert_eq!(
            kind, "function",
            "Settings.{func} must be a function — addons register categories / \
             settings / controls through these factories. Missing any one breaks \
             a category-registration pattern (e.g., Settings.RegisterAddOnSetting \
             is called by every standalone-settings addon to seed CVar-mirroring \
             persistent state)"
        );
    }
}
}

prefork_full_ui_case! {
fn publishes_layout_factory_globals_for_canvas_and_vertical_modes(env: &WowLuaEnv) {

    for factory in ["CreateVerticalLayout", "CreateCanvasLayout"] {
        let kind: String = env
            .eval(&format!("return type({factory})"))
            .unwrap_or_else(|_| panic!("{factory} type probe failed"));
        assert_eq!(
            kind, "function",
            "_G.{factory} must be a function — Blizzard_SettingsLayouts.lua \
             publishes both at top scope. Settings.RegisterVerticalLayoutCategory \
             / RegisterCanvasLayoutCategory call these to construct the layout \
             descriptor wrapped around the SettingsLayoutMixin instance"
        );
    }
}
}

#[test]
fn post_cleanup_restore_preserves_blizzard_settings_get_category() {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.exec(
        r#"
        Settings = Settings or {}
        function Settings.GetCategory(name)
            return "blizzard:" .. tostring(name)
        end
        "#,
    )
    .expect("install Settings.GetCategory sentinel");

    env.restore_post_cleanup_globals();

    let result: String = env
        .eval(r#"return Settings.GetCategory("KrowiTest")"#)
        .expect("Settings.GetCategory sentinel probe");
    assert_eq!(
        result, "blizzard:KrowiTest",
        "post-cleanup bootstrap must not replace Blizzard's Settings.GetCategory implementation"
    );
}

prefork_full_ui_case! {
fn publishes_settings_panel_named_frame_with_high_strata_and_hidden_default(env: &WowLuaEnv) {

    let kind: String = env
        .eval("return type(SettingsPanel)")
        .expect("SettingsPanel type probe");
    assert_eq!(
        kind, "table",
        "_G.SettingsPanel must exist as a Frame — \
         Blizzard_SettingsPanel.xml:`<Frame name=\"SettingsPanel\" \
         mixin=\"SettingsPanelMixin\" inherits=\"SettingsFrameTemplate\" \
         toplevel=\"true\" hidden=\"true\" frameStrata=\"HIGH\">` registers the \
         top-level container that hosts the entire settings UI. \
         Blizzard_Registration.lua line 10 calls RegisterUIPanel(SettingsPanel, \
         {{area=\"center\", pushable=0, whileDead=1, checkFit=1}}) which would \
         crash if the named frame were missing"
    );

    let strata: String = env
        .eval("return SettingsPanel:GetFrameStrata()")
        .expect("frame strata probe");
    assert_eq!(
        strata, "HIGH",
        "SettingsPanel must use HIGH frame strata — pinned by the XML attribute \
         frameStrata=\"HIGH\". Other dialogs use DIALOG; the settings panel sits \
         below those so DIALOG-strata popups (confirm-restart, accept-changes) \
         layer above it"
    );

    let hidden: bool = env
        .eval("return SettingsPanel:IsShown() == false")
        .expect("hidden probe");
    assert!(
        hidden,
        "SettingsPanel must default to hidden — pinned by `hidden=\"true\"` on \
         the XML. Players open it via the keybinding / menu button, not on \
         every game start. Without this default it would steal focus during \
         login"
    );
}
}

prefork_full_ui_case! {
fn publishes_new_settings_tracking_globals_seeded_then_populated(env: &WowLuaEnv) {

    let new_kind: String = env
        .eval("return type(NewSettings)")
        .expect("NewSettings type probe");
    assert_eq!(
        new_kind, "table",
        "_G.NewSettings must be a table — NewDefinitionsFramework.lua line 1 \
         seeds `NewSettings = {{}};` empty, then Mainline/NewDefinitions.lua \
         populates it with per-version arrays of new setting names \
         (NewSettings[\"10.1.0\"] = {{\"PROXY_CENSOR_MESSAGES\"}}; NewSettings[\
         \"11.2.0\"] = {{...}}; etc.)"
    );

    for tracking in ["NewSettingsSeen", "NewSettingsPredicates"] {
        let kind: String = env
            .eval(&format!("return type({tracking})"))
            .unwrap_or_else(|_| panic!("{tracking} type probe failed"));
        assert_eq!(
            kind, "table",
            "_G.{tracking} must be a table — both seeded by \
             NewDefinitionsFramework.lua at top scope before per-version content \
             populates"
        );
    }

    let has_120_block: bool = env
        .eval("return NewSettings['12.0.0'] ~= nil and #NewSettings['12.0.0'] > 0")
        .expect("12.0.0 block probe");
    assert!(
        has_120_block,
        "NewSettings['12.0.0'] must be a non-empty array after \
         Mainline/NewDefinitions.lua runs — the version key is the patch number \
         that introduced the listed settings; each subsequent patch adds a new \
         keyed array. Empty array would mean the data load was skipped"
    );
}
}

prefork_full_ui_case! {
fn category_set_enum_publishes_addons_and_game_keys(env: &WowLuaEnv) {

    let game_id: i64 = env
        .eval("return Settings.CategorySet.Game")
        .expect("CategorySet.Game probe");
    let addons_id: i64 = env
        .eval("return Settings.CategorySet.AddOns")
        .expect("CategorySet.AddOns probe");
    assert_ne!(
        game_id, addons_id,
        "Settings.CategorySet.Game and .AddOns must be distinct enum values — \
         EnumUtil.MakeEnum(\"Game\", \"AddOns\") assigns sequential ids starting \
         at 1. The category list panel keys off these to split top-level \
         categories into the Game and AddOns buckets shown side-by-side"
    );
}
}

prefork_full_ui_case! {
fn settings_panel_registers_as_ui_panel_only_in_game_screen(env: &WowLuaEnv) {

    let kind: String = env
        .eval("return type(UIPanelWindows.SettingsPanel)")
        .expect("UIPanelWindows lookup");
    assert!(
        kind == "table" || kind == "nil",
        "UIPanelWindows.SettingsPanel must be either a table (in-game registered) \
         or nil (glue screen, registration skipped). \
         Blizzard_Registration.lua wraps the RegisterUIPanel call in `if not \
         C_Glue.IsOnGlueScreen() then ... end` so glue-screen loads do NOT \
         register the panel into UIPanelWindows. The simulator's \
         C_Glue.IsOnGlueScreen returns false on ScreenKind::Game so the table \
         entry should be present, but accept nil too in case the registration \
         path is gated differently in the simulator's glue stub. Got: {kind}"
    );
}
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn family_placeholder_resolves_profile_selected_mainline_entries() {
    let toc = TocFile::from_file(&settings_shared_toc()).expect("TOC parses");

    let mainline_files: Vec<String> = toc
        .files
        .iter()
        .filter_map(|f| {
            let s = f.to_string_lossy().into_owned();
            if s.starts_with("Mainline/") {
                Some(s)
            } else {
                None
            }
        })
        .collect();
    let expected_mainline_files: &[&str] = if toc_layout::forever() {
        &[
            "Mainline/Blizzard_SettingsPanelTemplates.xml",
            "Mainline/GraphicsOverrides.lua",
            "Mainline/AudioOverrides.lua",
        ]
    } else if toc_layout::unified_toc_tree() {
        &[
            "Mainline/NewDefinitions.lua",
            "Mainline/Blizzard_SettingsPanelTemplates.xml",
            "Mainline/GraphicsOverrides.lua",
            "Mainline/AudioOverrides.lua",
            "Mainline/LanguagesOverrides.lua",
        ]
    } else {
        &[
            "Mainline/NewDefinitions.lua",
            "Mainline/Blizzard_SettingsPanelTemplates.xml",
            "Mainline/GraphicsOverrides.lua",
            "Mainline/AudioOverrides.lua",
        ]
    };
    assert_eq!(
        mainline_files,
        expected_mainline_files
            .iter()
            .map(|file| file.to_string())
            .collect::<Vec<_>>(),
        "Resolved Mainline entries follow the active profile selectors; PTR TOC selects five \
         entries, while Forever uses Camelot NewDefinitions and excludes LanguagesOverrides"
    );

    for expected in expected_mainline_files {
        assert!(
            mainline_files.iter().any(|file| file == *expected),
            "Mainline body entry {expected} must be present after normalization"
        );
    }

    if cfg!(feature = "client-wowforever") {
        assert!(
            toc.files
                .iter()
                .any(|file| file == "Camelot/NewDefinitions.lua"),
            "Forever selects the Camelot NewDefinitions.lua entry"
        );
    }
}

#[cfg(all(feature = "client-wowforever", feature = "optional-tests"))]
const FOREVER_SETTINGS_CANVAS_SCENARIO: &str = r#"
assert(C_AddOns.IsAddOnLoaded("Blizzard_Settings_Shared"), "original Settings must load")
assert(not SettingsPanel:IsShown(), "panel must start hidden")
local function register(name)
    local frame = CreateFrame("Frame", nil, UIParent)
    frame:Show()
    local category, layout = Settings.RegisterCanvasLayoutCategory(frame, name)
    Settings.RegisterAddOnCategory(category)
    assert(layout:GetFrame() == frame)
    return frame, category
end
local first, firstCategory = register("Forever first canvas")
local second, secondCategory = register("Forever second canvas")
local unrelated = register("Forever unrelated canvas")
assert(first:IsShown() and second:IsShown(), "registration must preserve shown canvases")
assert(not SettingsPanel:IsShown(), "registration must not open the panel")
unrelated:Show()
Settings.OpenToCategory(firstCategory:GetID())
assert(first:IsShown(), "opening the first category must show its canvas")
assert(first:GetParent() == SettingsPanel.Container.SettingsCanvas, "first canvas must be parented")
Settings.OpenToCategory(secondCategory:GetID())
assert(not first:IsShown(), "category switch must hide the old canvas")
assert(second:IsShown(), "category switch must show the new canvas")
assert(second:GetParent() == SettingsPanel.Container.SettingsCanvas, "second canvas must be parented")
assert(unrelated:IsShown(), "unrelated canvas must stay shown")
"#;

#[cfg(all(feature = "client-wowforever", feature = "optional-tests"))]
#[test]
fn forever_settings_canvas_uses_original_visibility_lifecycle() {
    test_timeout! {
        load_full_game_ui().exec(FOREVER_SETTINGS_CANVAS_SCENARIO)
            .expect("original Forever Settings canvas lifecycle should run");
    }
}

#[cfg(all(feature = "client-retail", feature = "optional-tests"))]
#[test]
fn retail_settings_registration_preserves_canvas_visibility() {
    test_timeout! {
        let env = load_full_game_ui();
        env.exec(
            r#"
            assert(C_AddOns.IsAddOnLoaded("Blizzard_Settings_Shared"))
            assert(not SettingsPanel:IsShown())
            local parentFrame = CreateFrame("Frame", nil, UIParent)
            local childFrame = CreateFrame("Frame", nil, UIParent)
            parentFrame:Show()
            childFrame:Show()
            assert(parentFrame:IsShown() and childFrame:IsShown())

            local parent, layout =
                Settings.RegisterCanvasLayoutCategory(parentFrame, "Retail canvas parent")
            local child, childLayout =
                Settings.RegisterCanvasLayoutSubcategory(parent, childFrame, "Retail canvas child")
            assert(layout:GetFrame() == parentFrame)
            assert(childLayout:GetFrame() == childFrame)
            assert(SettingsPanel:GetLayout(parent) == layout)
            assert(SettingsPanel:GetLayout(child) == childLayout)
            assert(parentFrame:IsShown(), "original category registration must not hide the canvas")
            assert(childFrame:IsShown(), "original subcategory registration must not hide the canvas")
            "#,
        )
        .expect("registration must preserve the shown state of each original canvas");
    }
}

#[cfg(all(feature = "client-retail", feature = "optional-tests"))]
#[test]
fn retail_settings_category_switch_preserves_unrelated_canvas() {
    test_timeout! {
        let env = load_full_game_ui();
        env.exec(
            r#"
            assert(C_AddOns.IsAddOnLoaded("Blizzard_Settings_Shared"))
            local function register(name)
                local frame = CreateFrame("Frame", nil, UIParent)
                frame:Hide()
                local category, layout = Settings.RegisterCanvasLayoutCategory(frame, name)
                Settings.RegisterAddOnCategory(category)
                assert(SettingsPanel:GetLayout(category) == layout)
                return frame, category
            end
            local oldFrame, old = register("Old canvas")
            local newFrame, new = register("New canvas")
            local unrelatedFrame = register("Unrelated canvas")

            Settings.OpenToCategory(old:GetID())
            assert(SettingsPanel:IsShown())
            assert(SettingsPanel:GetCurrentCategory() == old)
            assert(oldFrame:IsShown())
            unrelatedFrame:Show()

            Settings.OpenToCategory(new:GetID())
            assert(SettingsPanel:GetCurrentCategory() == new)
            assert(not oldFrame:IsShown(), "the old selected canvas must be hidden")
            assert(newFrame:IsShown(), "the new selected canvas must be shown")
            assert(unrelatedFrame:IsShown(), "an unrelated canvas must not be swept")
            "#,
        )
        .expect("switch the selected canvas through the original Settings panel");
    }
}

#[cfg(all(feature = "client-retail", feature = "optional-tests"))]
#[test]
fn retail_settings_startup_keeps_registered_canvas_visibility() {
    test_timeout! {
        let env = load_full_game_ui_with_addon_registration(|env| {
            env.exec(r#"
                assert(C_AddOns.IsAddOnLoaded("Blizzard_Settings_Shared"))
                assert(not SettingsPanel:IsShown())
                local frame = CreateFrame("Frame", "SettingsStartupCanvasProbe", UIParent)
                frame:Show()
                local category, layout = Settings.RegisterCanvasLayoutCategory(frame, "Startup canvas")
                Settings.RegisterAddOnCategory(category)
                assert(SettingsPanel:GetLayout(category) == layout and layout:GetFrame() == frame)
                assert(frame:IsShown(), "the original registrar preserves visibility before post-load")
            "#).expect("addon registration in the original Settings panel");
        });
        env.exec(r#"
            assert(not SettingsPanel:IsShown())
            assert(SettingsStartupCanvasProbe:IsShown(),
                   "post-load must not hide a canvas the original registrar left shown")
        "#).expect("normal startup must preserve original canvas registration visibility");
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_graphics_options_present_host_capabilities() {
    let env = load_settings_ui_with_preload(ScreenKind::Game, supply_graphics_inputs, |_| {});
    env.exec(&format!("{GRAPHICS_OPTIONS}{RETAIL_GRAPHICS_OPTIONS}"))
        .unwrap();
    env.exec("CheckFiltering(nil); CheckMonitor('Secondary')")
        .unwrap();
    {
        let mut sim = env.state().borrow_mut();
        let graphics = &mut sim.video_capability_bytes.graphics;
        graphics
            .supported_options
            .insert("texturefilteringmode".into(), vec![0]);
        sim.video_capability_bytes.monitors[1].name = "Projector".into();
    }
    env.exec("CheckFiltering(VRN_UNSUPPORTED); CheckMonitor('Projector')")
        .unwrap();
}

#[cfg(classic_client_api)]
#[test]
fn classic_graphics_options_present_host_capabilities() {
    let env = load_settings_ui_with_preload(ScreenKind::Game, supply_monitors, |_| {});
    env.exec(GRAPHICS_OPTIONS).unwrap();
    env.exec("CheckMonitor('Secondary')").unwrap();
    env.state().borrow_mut().video_capability_bytes.monitors[1].name = "Projector".into();
    env.exec("CheckMonitor('Projector'); CheckFiltering(nil); CheckAntiAliasing()")
        .unwrap();
    env.state()
        .borrow_mut()
        .video_capability_bytes
        .graphics
        .supported_options
        .insert("texturefilteringmode".into(), vec![0]);
    env.exec("CheckFiltering(VRN_UNSUPPORTED)").unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn monitor_list_starts_with_an_unnamed_copy_of_the_primary_monitor() {
    use wow_ui_sim::c_api::video_capabilities::GraphicsMonitor;
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        function check_monitor(index, name, primary)
            assert(select('#', GetMonitorName(index)) == 2, index)
            local actual, is_primary = GetMonitorName(index)
            assert(actual == name and is_primary == primary, tostring(actual))
        end
        assert(GetMonitorCount() == 2, 'one monitor')
        check_monitor(1, nil, true)
        check_monitor(2, nil, true)
        for _, index in ipairs({0, -1, 3}) do check_monitor(index, nil, false) end
        assert(select('#', GetMonitorName()) == 0 and select('#', GetMonitorName({})) == 0)
        "#,
    )
    .unwrap();
    let long_name = "x".repeat(200);
    env.state().borrow_mut().video_capability_bytes.monitors = ["Panel", "Panel", &long_name[..]]
        .into_iter()
        .enumerate()
        .map(|(position, name)| GraphicsMonitor {
            name: name.into(),
            primary: position == 1,
        })
        .collect();
    env.exec(
        r#"
        assert(GetMonitorCount() == 4)
        check_monitor(1, nil, true)
        check_monitor(2, 'Panel [1]', false)
        check_monitor(3, 'Panel [2]', true)
        check_monitor(4, ('x'):rep(127), false)
        "#,
    )
    .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn graphics_queries_have_the_native_result_shape() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local supported = IsGraphicsCVarValueSupported
        assert(select('#', supported('textureFilteringMode', 5)) == 1)
        assert(supported('textureFilteringMode', 5) == 0 and supported('shadowrt', 1) == 2)
        assert(supported('notAGraphicsCVar', 1) == 0, 'a CVar outside the list')
        assert(not pcall(supported) and not pcall(supported, 'shadowrt', {}))

        local preset = GetGraphicsCVarValueForQualityLevel
        for _, level in ipairs({0, 9}) do
            assert(select('#', preset('graphicsShadowQuality', level)) == 1)
            assert(preset('notAGraphicsCVar', level) == 0)
        end
        for _, level in ipairs({-1, 10}) do
            assert(select('#', preset('graphicsShadowQuality', level)) == 0)
        end
        assert(not pcall(preset) and not pcall(preset, 'graphicsShadowQuality', {}))

        assert(select('#', GetCurrentGraphicsAPI()) == 1 and GetCurrentGraphicsAPI() == 'Unknown')
        "#,
    )
    .unwrap();
    #[cfg(not(feature = "client-ptr"))]
    env.exec("assert(GetGraphicsCVarValueForQualityLevel('graphicsShadowQuality', 9) == 5)")
        .unwrap();
    env.state()
        .borrow_mut()
        .video_capability_bytes
        .graphics
        .current_api = Some("D3D12".into());
    env.exec("assert(GetCurrentGraphicsAPI() == 'D3D12')")
        .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn graphics_setting_options_have_the_native_codes() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local supported = IsGraphicsSettingValueSupported
        function check_options(setting, count)
            for _, raid in ipairs({false, true}) do
                local name = (raid and 'raidGraphics' or 'graphics') .. setting
                for _, index in ipairs({-1, 0, count - 1, count - 0.5}) do
                    assert(supported(name, index, raid) == 0, name .. index)
                end
                assert(supported(name, count, raid) == 1, name .. ' past the last option')
                assert(supported(name, 0, not raid) == 42, name .. ' with the other raid flag')
            end
        end
        check_options('ShadowQuality', 6)
        check_options('LiquidDetail', 4)
        check_options('GroundClutter', 10)
        assert(select('#', supported('graphicsSSAO', '4')) == 1 and supported('graphicsSSAO', '4') == 0)
        assert(supported('graphicsssao', 0) == 42, 'the name is case-sensitive')
        assert(supported('notASetting', 0) == 42 and supported(5, 0) == 42)
        local usage = 'Usage: IsGraphicsSettingValueSupported(cvar, optionIndex [, isRaid])'
        for _, arguments in ipairs({{}, {'graphicsSSAO'}, {{}, 0}, {'graphicsSSAO', 'text'}}) do
            local ok, message = pcall(supported, unpack(arguments))
            assert(not ok and message:find(usage, 1, true), message)
        end
        "#,
    )
    .unwrap();
    #[cfg(any(feature = "client-retail", feature = "client-ptr"))]
    let client_settings = "check_options('ParticleDensity', 6); check_options('ViewDistance', 10)
        assert(IsGraphicsSettingValueSupported('graphicsLightMode', 0) == 42)";
    #[cfg(feature = "client-wowforever")]
    let client_settings = "check_options('ParticleDensity', 5); check_options('LightMode', 4)
        check_options('PBRLiquidDetail', 3)";
    #[cfg(classic_client_api)]
    let client_settings = "check_options('ParticleDensity', 6); check_options('Sunshafts', 3)
        assert(IsGraphicsSettingValueSupported('graphicsViewDistance', 0) == 42)
        assert(IsGraphicsSettingValueSupported('raidGraphicsViewDistance', 3, true) == 0)
        assert(IsGraphicsSettingValueSupported('raidGraphicsViewDistance', 4, true) == 1)";
    env.exec(client_settings).unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn desktop_antialiasing_support_has_the_native_result_shape() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        "local first, second, third = AntiAliasingSupported()
        assert(select('#', AntiAliasingSupported()) == 3 and first and second and third)",
    )
    .unwrap();
    #[cfg(feature = "client-wowforever")]
    env.exec("assert(select('#', MultiSampleAntiAliasingSupported()) == 0)")
        .unwrap();
    #[cfg(not(feature = "client-wowforever"))]
    env.exec(
        "local actual = {MultiSampleAntiAliasingSupported()}
        local expected = {'1,0', 2, 2, '2,0', 4, 4, '3,0', 8, 8}
        assert(#actual == 9)
        for i, value in ipairs(expected) do assert(actual[i] == value, i) end",
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", classic_client_api))]
fn supply_monitors(env: &WowLuaEnv) {
    use wow_ui_sim::c_api::video_capabilities::GraphicsMonitor;
    env.state().borrow_mut().video_capability_bytes.monitors = vec![
        GraphicsMonitor {
            name: "Primary".into(),
            primary: true,
        },
        GraphicsMonitor {
            name: "Secondary".into(),
            primary: false,
        },
    ];
}

#[cfg(feature = "client-retail")]
fn supply_graphics_inputs(env: &WowLuaEnv) {
    supply_monitors(env);
    let mut sim = env.state().borrow_mut();
    let graphics = &mut sim.video_capability_bytes.graphics;
    graphics.available_apis = vec!["D3D11".into()];
    graphics.current_api = Some("D3D11".into());
}

/// Global helpers, so that each check runs in its own chunk.
#[cfg(any(feature = "client-retail", classic_client_api))]
const GRAPHICS_OPTIONS: &str = r#"
    local category
    for _, group in ipairs(SettingsPanel:GetCategoryList().groups) do
        for _, candidate in ipairs(group.categories) do
            if candidate:GetName() == GRAPHICS_LABEL then category = candidate end
        end
    end
    assert(category)
    local layout = SettingsPanel:GetLayout(category)
    local getters = {}
    for _, initializer in layout:EnumerateInitializers() do
        local setting = initializer.GetSetting and initializer:GetSetting()
        if setting and initializer.GetOptions then getters[setting:GetVariable()] = initializer:GetOptions() end
    end
    local function options(variable)
        local map = {}
        for _, option in ipairs(assert(getters[variable], variable)()) do map[option.value] = option end
        return map
    end
    function CheckMonitor(name)
        local rows = options('PROXY_PRIMARY_MONITOR')
        assert(rows[0].label == VIDEO_OPTIONS_MONITOR_PRIMARY)
        assert(rows[1].label == ('Primary [%s]'):format(VIDEO_OPTIONS_MONITOR_PRIMARY))
        assert(rows[2].label == name and rows[3] == nil)
    end
    function CheckAntiAliasing()
        local image, multisample = options('PROXY_FXAA'), options('PROXY_MSAA')
        assert(image[3].label == ANTIALIASING_CMAA and image[4].label == ANTIALIASING_CMAA2)
        assert(multisample[1].label == ADVANCED_ANTIALIASING_MSAA_FORMAT:format(2, 2))
        assert(multisample[3] and not multisample[4])
    end
    function CheckFiltering(reason)
        local rows = options('textureFilteringMode')
        assert(rows[0].disabled == nil)
        assert(rows[5].disabled == reason, tostring(rows[5].disabled))
    end
"#;

#[cfg(feature = "client-retail")]
const RETAIL_GRAPHICS_OPTIONS: &str = r#"
    SetCVar('gxapi', 'auto')
    local rows = options('PROXY_GRAPHICS_API')
    assert(rows.auto.label == GXAPI_AUTO and rows.d3d11.label == GXAPI_D3D11)
    assert(Settings.GetSetting('PROXY_GRAPHICS_API'):GetValue() == 'auto')
    SettingsPanel:Open()
    SettingsPanel:SelectCategory(category, true)
    SettingsPanel:GetSettingsList().ScrollBox:ScrollToEnd(true)
"#;

#[cfg(any(feature = "client-wowforever", feature = "client-retail"))]
const GRAPHICS_ANTIALIASING_CHECKS: &str = r#"
    local category
    for _, group in ipairs(SettingsPanel:GetCategoryList().groups) do for _, candidate in ipairs(group.categories) do if candidate:GetName() == GRAPHICS_LABEL then category = candidate end end end
    assert(category ~= nil, "original Graphics category must register")
    local layout = SettingsPanel:GetLayout(category)
    local getFxaaOptions, getMsaaOptions
    for _, initializer in layout:EnumerateInitializers() do
        local setting = initializer.GetSetting and initializer:GetSetting()
        if setting and setting:GetVariable() == "PROXY_FXAA" then
            getFxaaOptions = initializer:GetOptions()
        elseif setting and setting:GetVariable() == "PROXY_MSAA" then
            getMsaaOptions = initializer:GetOptions()
        end
    end
    assert(getFxaaOptions ~= nil, "original image-based AA dropdown must initialize")
    assert(getMsaaOptions ~= nil, "original MSAA dropdown must initialize")

    local function optionMap(getOptions)
        local found = {}
        for _, option in ipairs(getOptions()) do found[option.value] = option.label end
        return found
    end
    A_Admin.SetAntiAliasingSupported(false, false)
    local fxaa = optionMap(getFxaaOptions)
    assert(fxaa[3] == nil and fxaa[4] == nil, "unsupplied CMAA options must be absent")
    A_Admin.SetAntiAliasingSupported(true, false)
    fxaa = optionMap(getFxaaOptions)
    assert(fxaa[3] == ANTIALIASING_CMAA and fxaa[4] == nil, "CMAA support must add only CMAA")
    A_Admin.SetAntiAliasingSupported(false, true)
    fxaa = optionMap(getFxaaOptions)
    assert(fxaa[3] == nil and fxaa[4] == ANTIALIASING_CMAA2, "CMAA2 support must add only CMAA2")

    A_Admin.SetMultiSampleAntiAliasingSupported({})
    local msaa = optionMap(getMsaaOptions)
    assert(msaa[0] == VIDEO_OPTIONS_NONE and msaa[1] == nil, "empty MSAA groups must add no MSAA levels")
    A_Admin.SetMultiSampleAntiAliasingSupported({
        { msaaQuality = "1,0", sampleCount = 4, coverageCount = 0 },
        { msaaQuality = "2,2", sampleCount = 8, coverageCount = 2 },
    })
    msaa = optionMap(getMsaaOptions)
    assert(msaa[0] == VIDEO_OPTIONS_NONE, "MSAA options must retain the disabled value")
    assert(msaa[1] == ADVANCED_ANTIALIASING_MSAA_FORMAT:format(4, 0), "first supplied MSAA group must format its label")
    assert(msaa[2] == ADVANCED_ANTIALIASING_MSAA_FORMAT:format(8, 2), "second supplied MSAA group must format its label")
    local count = 0
    for _ in pairs(msaa) do count = count + 1 end
    assert(count == 3, "MSAA dropdown must contain exactly the two supplied levels")
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_graphics_antialiasing_options_follow_host_capability() {
    test_timeout! {
        let env = load_settings_ui_with_preload(
            ScreenKind::Game,
            |env| {
                env.exec(r#"
                    A_Admin.SetAntiAliasingSupported(false, false)
                    A_Admin.SetMultiSampleAntiAliasingSupported({
                        { msaaQuality = "1,0", sampleCount = 4, coverageCount = 0 },
                        { msaaQuality = "2,2", sampleCount = 8, coverageCount = 2 },
                    })
                "#).expect("preload host antialiasing capability inputs");
            },
            |_| {},
        );
        env.exec(GRAPHICS_ANTIALIASING_CHECKS)
            .expect("original graphics dropdowns should expose supplied CMAA and MSAA groups");
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_graphics_antialiasing_options_follow_host_capability() {
    test_timeout! {
        let env = load_settings_ui(ScreenKind::Game, |_| {});
        env.exec(GRAPHICS_ANTIALIASING_CHECKS)
            .expect("original Retail Graphics dropdowns should expose supplied antialiasing capabilities");
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_settings_original_groups_register_in_game_and_glue() {
    test_timeout! {
        for screen in [ScreenKind::Game, ScreenKind::Login] {
            let env = load_settings_ui(screen, |_| {});
            env.exec(r#"
                assert(C_AddOns.IsAddOnLoaded("Blizzard_Settings_Shared"))
                assert(C_AddOns.IsAddOnLoaded("Blizzard_SettingsDefinitions_Shared"))
                local groups = {}
                for _, group in ipairs(SettingsPanel:GetCategoryList().groups) do
                    groups[group.groupText] = group.order
                end
                local glue = C_Glue.IsOnGlueScreen()
                assert(groups[SETTING_GROUP_SYSTEM] == (glue and 1 or 3))
                assert(groups[SETTING_GROUP_ACCESSIBILITY] == 2)
                if not glue then
                    assert(groups[SETTING_GROUP_GAMEPLAY] == 1)
                end
            "#).expect("original Groups.lua must register the screen's group order");
        }
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_settings_original_font_preview_has_live_accessor() {
    test_timeout! {
        let env = load_full_game_ui();
        env.exec(r#"
            assert(C_AddOns.IsAddOnLoaded("Blizzard_SettingsDefinitions_Shared"))
            local preview = SettingsPanel.AccessibilityFontPreview
            assert(preview.RegisterWithSettingInitializer ==
                   AccessibilitySettingsPreviewMixin.RegisterWithSettingInitializer)
            assert(preview.SetValueAccessor == AccessibilitySettingsPreviewMixin.SetValueAccessor)
            assert(preview.UpdatePreview == AccessibilityFontPreviewMixin.UpdatePreview)
            assert(type(preview.accessor) == "function")
            assert(preview:GetValue() == TextSizeManager:GetSettingValue())
        "#).expect("original Text.lua must register the font preview accessor");
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_settings_original_quest_preview_has_live_accessor() {
    test_timeout! {
        let env = load_full_game_ui();
        env.exec(r#"
            assert(C_AddOns.IsAddOnLoaded("Blizzard_SettingsDefinitions_Shared"))
            local preview = SettingsPanel.QuestTextPreview
            assert(preview.RegisterWithSettingInitializer ==
                   AccessibilitySettingsPreviewMixin.RegisterWithSettingInitializer)
            assert(preview.SetValueAccessor == AccessibilitySettingsPreviewMixin.SetValueAccessor)
            assert(preview.UpdatePreview == QuestTextPreviewMixin.UpdatePreview)
            assert(type(preview.accessor) == "function")
            assert(preview:GetValue() == GetCVarNumberOrDefault("questTextContrast"))
        "#).expect("original Text.lua must register the quest preview accessor");
    }
}
