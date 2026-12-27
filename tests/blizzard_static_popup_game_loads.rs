use std::path::PathBuf;

use wow_ui_sim::loader::load_addon;
use wow_ui_sim::loader::{discover_blizzard_addons_for_screen, find_toc_file};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::toc::TocFile;

#[path = "common/toc_layout.rs"]
mod toc_layout;

fn blizzard_ui_dir() -> PathBuf {
    wow_ui_sim::paths::default_blizzard_ui_addons_path()
        .expect("Blizzard UI cache should be available")
}

fn static_popup_game_dir() -> PathBuf {
    blizzard_ui_dir().join("Blizzard_StaticPopup_Game")
}

fn static_popup_game_toc() -> PathBuf {
    static_popup_game_dir().join("Blizzard_StaticPopup_Game.toc")
}

const PUBLISHED_MIXINS: &[&str] = &[
    "GameDialogBaseMixin",
    "GameDialogMixin",
    "GameDialogCoverFrameMixin",
    "StaticPopupItemFrameMixin",
];

const BASE_MIXIN_METHODS: &[&str] = &["OnLoad", "SetCloseButtonToMinimize", "SetCloseButtonToHide"];

const GAME_DIALOG_SETUP_METHODS: &[&str] = &[
    "OnLoad",
    "Init",
    "SetupDecorationFrames",
    "SetupText",
    "SetupCloseButton",
    "SetupInsertedFrame",
    "SetupEditBox",
    "SetupDropdown",
    "SetupMoneyFrame",
    "SetupItemFrame",
    "SetupButtons",
    "SetupAlertIcon",
    "SetupStartDelay",
    "SetupExtraButton",
    "SetupProgressBar",
    "SetupAnchor",
    "SetupElementAnchoring",
];

const GAME_DIALOG_ACCESSOR_METHODS: &[&str] = &[
    "GetItemFrame",
    "GetEditBox",
    "GetButton",
    "GetButton1",
    "GetButton2",
    "GetButton3",
    "GetButton4",
    "GetButtons",
    "GetExtraFrame",
    "GetTextFontString",
    "GetButtonSizeInfo",
    "GetInitialWidth",
];

const GAME_DIALOG_LIFECYCLE_METHODS: &[&str] = &[
    "OnUpdate",
    "OnEvent",
    "OnShow",
    "OnHide",
    "OnHyperlinkClick",
    "OnHyperlinkEnter",
    "OnHyperlinkLeave",
    "OnCloseButtonClicked",
    "Resize",
    "SetText",
    "GetText",
    "SetFormattedText",
    "ClearTextScripts",
    "SetTextScripts",
];

const ITEM_FRAME_MIXIN_METHODS: &[&str] = &[
    "OnLoad",
    "OnEvent",
    "OnEnter",
    "OnLeave",
    "SetCustomOnEnter",
    "RetrieveInfo",
    "DisplayInfo",
    "DisplayInfoFromStandardCallback",
];

const COVER_FRAME_MIXIN_METHODS: &[&str] = &["Init", "OnKeyDown"];

const DEFS_UTIL_FUNCTIONS: &[&str] = &[
    "GetSelfResurrectDialogOptions",
    "OnResurrectButtonClick",
    "GetDefaultExpirationText",
];

const VIRTUAL_TEMPLATES: &[&str] = &[
    "StaticPopupButtonTemplate",
    "StaticPopupBaseTemplate",
    "StaticPopupTemplate",
];

const NAMED_DIALOG_SLOTS: &[&str] = &[
    "StaticPopup1",
    "StaticPopup2",
    "StaticPopup3",
    "StaticPopup4",
];

const SHARED_DIALOG_KEYS: &[&str] = &[
    "XP_LOSS_NO_SICKNESS_NO_DURABILITY",
    "OKAY",
    "GENERIC_INPUT_BOX",
    "GENERIC_DROP_DOWN",
    "CONFIRM_OVERWRITE_EQUIPMENT_SET",
    "CONFIRM_SAVE_EQUIPMENT_SET",
    "CONFIRM_DELETE_EQUIPMENT_SET",
    "ERROR_CINEMATIC",
    "TOO_MANY_LUA_ERRORS",
    "USE_GUILDBANK_REPAIR",
];

const ATLAS_GLOBAL_NAMES: &[&str] = &[
    "GameDialogCloseButtonStateNormal",
    "GameDialogCloseButtonStatePressed",
    "GameDialogCloseButtonStateCondensedNormal",
    "GameDialogCloseButtonStateCondensedPressed",
    "GameDialogBackgroundTop",
    "GameDialogAlertTextureName",
];

fn fresh_env(screen: ScreenKind) -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.set_screen_mode(screen);
    {
        let mut state = env.state().borrow_mut();
        state.addon_base_paths = vec![blizzard_ui_dir()];
    }
    wow_ui_sim::xml::register_intrinsic_templates();
    env
}

fn load_full_ui_for(screen: ScreenKind) -> WowLuaEnv {
    let env = fresh_env(screen);
    crate::common::load_profile_framexml(&env);

    let addons = discover_blizzard_addons_for_screen(&blizzard_ui_dir(), screen);
    for (name, toc_path) in &addons {
        load_addon(&env.loader_env(), toc_path)
            .unwrap_or_else(|err| panic!("[load {name}] FAILED: {err}"));
    }

    env.apply_post_load_workarounds();
    env
}

// Literal cached inputs absent from Wrath manifest1-382/cache; behavior cases stay enabled.
post_wrath_ui_fixture! {
#[test]
fn find_toc_file_resolves_bare_toc() {
    let resolved = find_toc_file(&static_popup_game_dir()).expect("StaticPopup_Game TOC resolves");
    assert_eq!(
        resolved,
        static_popup_game_toc(),
        "Bare TOC: per-flavor selection is inline via [Family]/[Game] \
         placeholders + [AllowLoadGameType] annotations (toc.rs:144-146)"
    );
}
}

post_wrath_ui_fixture! {
#[test]
fn dependencies_match_active_profile_plural_toc_directive() {
    let toc = TocFile::from_file(&static_popup_game_toc()).expect("TOC parses");

    let expected_deps: Vec<String> = if toc_layout::classic_cache() {
        [
            "Blizzard_StaticPopup",
            "Blizzard_ItemButton",
            "Blizzard_AutoComplete",
            "Blizzard_MoneyFrame",
            "Blizzard_AccessibilityTemplates",
        ]
        .iter()
        .map(|dependency| dependency.to_string())
        .collect()
    } else {
        let mut dependencies = vec![
            "Blizzard_StaticPopup".to_string(),
            "Blizzard_ItemButton".to_string(),
            "Blizzard_AutoComplete".to_string(),
            "Blizzard_MoneyFrame".to_string(),
            "Blizzard_AccessibilityTemplates".to_string(),
            "Blizzard_GameMenuEsc".to_string(),
        ];
        if toc_layout::unified_toc_tree() {
            // PTR/Forever Blizzard_StaticPopup_Game.toc:2 adds gamepad support.
            dependencies.push("Blizzard_GamepadSharedUtility".to_string());
        }
        dependencies
    };

    assert_eq!(
        toc.dependencies(),
        expected_deps,
        "Plural `## Dependencies:` must match the active pinned TOC. Order is StaticPopup, \
         ItemButton, AutoComplete, MoneyFrame, AccessibilityTemplates and GameMenuEsc; PTR/Forever \
         Blizzard_StaticPopup_Game.toc:2 also adds GamepadSharedUtility. Got: {:?}",
        toc.dependencies()
    );
}
}

post_wrath_ui_fixture! {
#[test]
fn allow_load_game_resolves_to_game_screen_only() {
    let toc = TocFile::from_file(&static_popup_game_toc()).expect("TOC parses");

    assert!(
        toc.allows_screen(ScreenKind::Game),
        "`## AllowLoad: game` matches Game (toc.rs:308, case-insensitive)"
    );
    assert!(
        !toc.allows_screen(ScreenKind::Login),
        "`## AllowLoad: game` excludes glue screens — glue dialogs live in \
         Blizzard_StaticPopup_Glue"
    );
    assert!(!toc.allows_screen(ScreenKind::CharacterSelect));
    assert!(!toc.allows_screen(ScreenKind::CharacterCreate));
}
}

post_wrath_ui_fixture! {
#[test]
fn no_game_type_restriction_at_addon_level() {
    let toc = TocFile::from_file(&static_popup_game_toc()).expect("TOC parses");

    assert!(
        !toc.is_game_type_restricted(),
        "No addon-level `## AllowLoadGameType` — filtering is per-file via \
         inline annotations. None-branch returns false (toc.rs:294-302)"
    );
}
}

post_wrath_ui_fixture! {
#[test]
fn toc_is_eager_with_no_secure_env_or_saved_vars() {
    let toc = TocFile::from_file(&static_popup_game_toc()).expect("TOC parses");

    assert!(
        !toc.is_load_on_demand(),
        "Eager: dialog surface (StaticPopup1..4, GameDialogMixin) must be \
         ready before consumer addons run"
    );
    assert!(!toc.is_load_first());
    assert!(!toc.is_secure_env());
    assert!(toc.saved_variables().is_empty());
    assert!(toc.optional_deps().is_empty());
    assert!(toc.default_enabled());
}
}

post_wrath_ui_fixture! {
#[test]
fn toc_raw_bytes_pin_three_metadata_directives() {
    let raw = std::fs::read_to_string(static_popup_game_toc()).expect("TOC reads utf-8");

    let expected_dependencies = if toc_layout::classic_cache() {
        "## Dependencies: Blizzard_StaticPopup, Blizzard_ItemButton, Blizzard_AutoComplete, Blizzard_MoneyFrame, Blizzard_AccessibilityTemplates"
    } else if toc_layout::unified_toc_tree() {
        "## Dependencies: Blizzard_StaticPopup, Blizzard_ItemButton, Blizzard_AutoComplete, Blizzard_MoneyFrame, Blizzard_AccessibilityTemplates, Blizzard_GameMenuEsc, Blizzard_GamepadSharedUtility"
    } else {
        "## Dependencies: Blizzard_StaticPopup, Blizzard_ItemButton, Blizzard_AutoComplete, Blizzard_MoneyFrame, Blizzard_AccessibilityTemplates, Blizzard_GameMenuEsc"
    };
    let expected_directives = [
        "## Title: Blizzard_StaticPopup_Game",
        expected_dependencies,
        "## AllowLoad: game",
    ];

    for directive in expected_directives {
        assert!(
            raw.contains(directive),
            "Raw TOC must pin `{directive}`; each directive is load-bearing"
        );
    }

    assert!(!raw.contains("## DefaultState"));
    assert!(!raw.contains("## Author"));
    assert!(!raw.contains("## Version"));
    assert!(!raw.contains("## LoadOnDemand"));
    assert!(!raw.contains("## LoadFirst"));
    assert!(!raw.contains("## SavedVariables"));
    assert!(!raw.contains("## RequiredDep"));
    assert!(!raw.contains("## OptionalDep"));
    assert!(!raw.contains("## AllowLoadGameType"));
    assert!(!raw.contains("## UseSecureEnvironment"));
}
}

/// Entries that the one TOC of the Classic clients selects.
const CLASSIC_BODY: &[&str] = &[
    "GameDialogDefsUtil.lua",
    "GameDialogDefs.lua",
    "Classic/GameDialogDefs.lua",
    "GameDialog.lua",
    "Classic/GameDialog.lua",
    "GameDialog.xml",
    #[cfg(feature = "client-mists")]
    "Mists/StaticPopupGlyphs.lua",
    "Classic/StaticPopupSpecial.lua",
    "Classic/StaticPopupSpecial.xml",
    "Classic/InviteConfirmationDialog.lua",
];

post_wrath_ui_fixture! {
#[test]
fn body_selects_active_profile_family_and_game_entries() {
    let toc = TocFile::from_file(&static_popup_game_toc()).expect("TOC parses");

    let body: Vec<String> = toc
        .files
        .iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect();

    let expected: &[&str] = if toc_layout::classic_cache() {
        CLASSIC_BODY
    } else if toc_layout::forever() {
        // The Forever TOC adds [Game] GameDialogDefs.lua for Camelot.
        &[
            "GameDialogDefsUtil.lua",
            "GameDialogDefs.lua",
            "Mainline/GameDialogDefs.lua",
            "Camelot/GameDialogDefs.lua",
            "GameDialog.lua",
            "Mainline/GameDialog.lua",
            "GameDialog.xml",
            "Mainline/StaticPopupSpecial.xml",
        ]
    } else {
        &[
            "GameDialogDefsUtil.lua",
            "GameDialogDefs.lua",
            "Mainline/GameDialogDefs.lua",
            "GameDialog.lua",
            "Mainline/GameDialog.lua",
            "GameDialog.xml",
            "Mainline/StaticPopupSpecial.xml",
        ]
    };

    assert_eq!(
        body.len(),
        expected.len(),
        "selected StaticPopup_Game TOC entries: {body:?}"
    );

    for (i, want) in expected.iter().enumerate() {
        assert_eq!(
            &body[i], want,
            "Body entry {i}: expected {want}, got {}",
            body[i]
        );
    }
}
}

post_wrath_ui_fixture! {
#[test]
fn body_substitutes_family_and_filters_classic_only_entries() {
    body_selects_active_profile_family_and_game_entries();
}
}

post_wrath_ui_fixture! {
#[test]
fn dependencies_chain_pulls_six_blizzard_addons_via_plural_dependencies_key() {
    dependencies_match_active_profile_plural_toc_directive();
}
}

post_wrath_ui_fixture! {
#[test]
fn body_orders_definitions_before_logic_before_layout() {
    let toc = TocFile::from_file(&static_popup_game_toc()).expect("TOC parses");

    let body: Vec<String> = toc
        .files
        .iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect();

    assert_eq!(
        body[0], "GameDialogDefsUtil.lua",
        "DefsUtil first: dialog defs reference its helpers at file scope \
         (eg GetDefaultExpirationText bound to dialogInfo.GetExpirationText)"
    );

    assert!(
        body.iter().position(|f| f == "GameDialog.lua").unwrap()
            > body.iter().position(|f| f == "GameDialogDefs.lua").unwrap(),
        "Defs (data) before GameDialog.lua (logic)"
    );

    let dialog_xml_index = body
        .iter()
        .position(|file| file == "GameDialog.xml")
        .expect("GameDialog.xml is listed");
    let dialog_lua_indices: Vec<usize> = body
        .iter()
        .enumerate()
        .filter_map(|(index, file)| {
            ["GameDialogDefsUtil.lua", "GameDialogDefs.lua", "GameDialog.lua"]
                .iter()
                .any(|suffix| {
                    let suffix = *suffix;
                    file.as_str() == suffix || file.as_str().ends_with(suffix)
                })
                .then_some(index)
        })
        .collect();
    assert!(
        dialog_lua_indices.iter().all(|index| *index < dialog_xml_index),
        "dialog Lua mixins and definitions must load before XML registration: {body:?}"
    );
}
}

post_wrath_ui_fixture! {
#[test]
fn appears_in_eager_discovery_on_game_screen_only() {
    let ui = blizzard_ui_dir();

    let game_addons = discover_blizzard_addons_for_screen(&ui, ScreenKind::Game);
    let game_found = game_addons
        .iter()
        .any(|(name, _)| name == "Blizzard_StaticPopup_Game");
    assert!(
        game_found,
        "Game-screen eager sweep must include StaticPopup_Game"
    );

    for screen in [
        ScreenKind::Login,
        ScreenKind::CharacterSelect,
        ScreenKind::CharacterCreate,
    ] {
        let addons = discover_blizzard_addons_for_screen(&ui, screen);
        let found = addons
            .iter()
            .any(|(name, _)| name == "Blizzard_StaticPopup_Game");
        assert!(!found, "{screen:?} sweep must exclude StaticPopup_Game");
    }
}
}

prefork_full_ui_case! {
fn full_game_load_emits_no_addon_specific_lua_errors(env: &WowLuaEnv) {

    let errors = env.state().borrow().lua_errors.clone();
    let needles = [
        "GameDialog.lua",
        "GameDialogDefs.lua",
        "GameDialogDefsUtil.lua",
        "GameDialog.xml",
        "GameDialogBaseMixin",
        "GameDialogMixin",
        "GameDialogCoverFrameMixin",
        "StaticPopupItemFrameMixin",
        "StaticPopup_Game",
        "Blizzard_StaticPopup_Game",
    ];

    let matched: Vec<&String> = errors
        .iter()
        .filter(|e| needles.iter().any(|n| e.contains(n)))
        .collect();

    assert!(
        matched.is_empty(),
        "Full Game-screen load must emit zero StaticPopup_Game-specific \
         Lua errors. Found {} matching errors: {:#?}",
        matched.len(),
        matched
    );
}
}

#[cfg(not(feature = "client-retail"))]
#[test]
fn full_game_load_emits_no_addon_specific_lua_errors() {
    let env = load_full_ui_for(ScreenKind::Game);
    full_game_load_emits_no_addon_specific_lua_errors::run(&env);
}

prefork_full_ui_case! {
fn is_addon_loaded_reports_true_after_eager_sweep(env: &WowLuaEnv) {

    let loaded: bool = env
        .eval("return C_AddOns.IsAddOnLoaded('Blizzard_StaticPopup_Game')")
        .expect("IsAddOnLoaded query");
    assert!(
        loaded,
        "C_AddOns.IsAddOnLoaded('Blizzard_StaticPopup_Game') = true after eager sweep"
    );
}
}

post_wrath_ui_fixture! {
#[cfg(not(feature = "client-retail"))]
#[test]
fn is_addon_loaded_reports_true_after_eager_sweep() {
    let env = load_full_ui_for(ScreenKind::Game);
    is_addon_loaded_reports_true_after_eager_sweep::run(&env);
}
}

prefork_full_ui_case! {
fn equipment_set_confirmation_popup_resizes_to_compact_dialog(env: &WowLuaEnv) {

    if cfg!(feature = "client-wrath") {
        // 12340 saves immediately; only overwrite/delete have confirmation definitions.
        let (width, height): (f64, f64) = env.eval(r#"
            assert(StaticPopupDialogs.CONFIRM_SAVE_EQUIPMENT_SET == nil)
            local dialog = StaticPopup_Show("CONFIRM_OVERWRITE_EQUIPMENT_SET", "fixture")
            assert(dialog and dialog:IsShown())
            assert(_G[dialog:GetName().."Text"]:GetText() ~= "")
            local width, height = dialog:GetWidth(), dialog:GetHeight()
            StaticPopup_OnClick(dialog, 2)
            assert(not dialog:IsShown())
            return width, height
        "#).expect("native equipment overwrite confirmation lifecycle");
        assert_eq!(width, 320.0, "12340 StaticPopup_Resize default width");
        assert!(height > 0.0 && height <= 180.0, "height={height}");
        return;
    }
    let (width, height, text_width): (f64, f64, f64) = env
        .eval(
            r#"
            local dialog = StaticPopup_Show("CONFIRM_SAVE_EQUIPMENT_SET", "kk", nil, "kk")
            assert(dialog ~= nil, "CONFIRM_SAVE_EQUIPMENT_SET dialog should be shown")
            return dialog:GetWidth(), dialog:GetHeight(), dialog.Text:GetWidth()
            "#,
        )
        .expect("equipment set StaticPopup dimensions");

    assert!(
        (300.0..=380.0).contains(&width),
        "Equipment-set confirmation dialog should keep Blizzard's compact popup width \
         instead of stretching to a viewport-derived size. Got width={width}, \
         text_width={text_width}"
    );
    assert!(
        height <= 180.0,
        "Equipment-set confirmation dialog should be a compact confirmation box, not a \
         screen-tall overlay. Got height={height}, width={width}, text_width={text_width}"
    );
}
}

#[cfg(not(feature = "client-retail"))]
#[test]
fn equipment_set_confirmation_popup_resizes_to_compact_dialog() {
    let env = load_full_ui_for(ScreenKind::Game);
    equipment_set_confirmation_popup_resizes_to_compact_dialog::run(&env);
}

prefork_full_ui_case! {
fn publishes_four_mixin_tables_at_global_scope(env: &WowLuaEnv) {

    for mixin in PUBLISHED_MIXINS {
        let kind: String = env
            .eval(&format!("return type({mixin})"))
            .unwrap_or_else(|err| panic!("{mixin} type probe failed: {err}"));
        assert_eq!(
            kind, "table",
            "{mixin} must publish at _G as a table — GameDialog.lua creates \
             3 ({{}}, CreateFromMixins, {{}}) + StaticPopupItemFrameMixin"
        );
    }
}
}

post_wrath_ui_fixture! {
#[cfg(not(feature = "client-retail"))]
#[test]
fn publishes_four_mixin_tables_at_global_scope() {
    let env = load_full_ui_for(ScreenKind::Game);
    publishes_four_mixin_tables_at_global_scope::run(&env);
}
}

prefork_full_ui_case! {
fn base_mixin_carries_three_close_button_methods(env: &WowLuaEnv) {

    for method in BASE_MIXIN_METHODS {
        let kind: String = env
            .eval(&format!("return type(GameDialogBaseMixin['{method}'])"))
            .unwrap_or_else(|err| panic!("GameDialogBaseMixin.{method} probe failed: {err}"));
        assert_eq!(
            kind, "function",
            "GameDialogBaseMixin.{method} = function — base owns OnLoad \
             (BG atlas), SetCloseButtonTo{{Minimize,Hide}} (atlas pairs)"
        );
    }
}
}

post_wrath_ui_fixture! {
#[cfg(not(feature = "client-retail"))]
#[test]
fn base_mixin_carries_three_close_button_methods() {
    let env = load_full_ui_for(ScreenKind::Game);
    base_mixin_carries_three_close_button_methods::run(&env);
}
}

prefork_full_ui_case! {
fn game_dialog_mixin_inherits_from_base_via_create_from_mixins(env: &WowLuaEnv) {

    for method in BASE_MIXIN_METHODS {
        let kind: String = env
            .eval(&format!("return type(GameDialogMixin['{method}'])"))
            .unwrap_or_else(|err| panic!("GameDialogMixin.{method} probe failed: {err}"));
        assert_eq!(
            kind, "function",
            "GameDialogMixin.{method} inherited via \
             CreateFromMixins(GameDialogBaseMixin) at GameDialog.lua:39"
        );
    }
}
}

post_wrath_ui_fixture! {
#[cfg(not(feature = "client-retail"))]
#[test]
fn game_dialog_mixin_inherits_from_base_via_create_from_mixins() {
    let env = load_full_ui_for(ScreenKind::Game);
    game_dialog_mixin_inherits_from_base_via_create_from_mixins::run(&env);
}
}

prefork_full_ui_case! {
fn game_dialog_mixin_carries_seventeen_setup_methods(env: &WowLuaEnv) {

    for method in GAME_DIALOG_SETUP_METHODS {
        let kind: String = env
            .eval(&format!("return type(GameDialogMixin['{method}'])"))
            .unwrap_or_else(|err| panic!("GameDialogMixin.{method} probe failed: {err}"));
        assert_eq!(
            kind, "function",
            "GameDialogMixin.{method} = function — setup surface \
             decomposes Init() into per-region steps for dialog reuse"
        );
    }
}
}

post_wrath_ui_fixture! {
#[cfg(not(feature = "client-retail"))]
#[test]
fn game_dialog_mixin_carries_seventeen_setup_methods() {
    let env = load_full_ui_for(ScreenKind::Game);
    game_dialog_mixin_carries_seventeen_setup_methods::run(&env);
}
}

prefork_full_ui_case! {
fn game_dialog_mixin_carries_twelve_accessor_methods(env: &WowLuaEnv) {

    for method in GAME_DIALOG_ACCESSOR_METHODS {
        let kind: String = env
            .eval(&format!("return type(GameDialogMixin['{method}'])"))
            .unwrap_or_else(|err| panic!("GameDialogMixin.{method} probe failed: {err}"));
        assert_eq!(
            kind, "function",
            "GameDialogMixin.{method} = function — accessor exposes child \
             frames through stable names for the dispatcher"
        );
    }
}
}

post_wrath_ui_fixture! {
#[cfg(not(feature = "client-retail"))]
#[test]
fn game_dialog_mixin_carries_twelve_accessor_methods() {
    let env = load_full_ui_for(ScreenKind::Game);
    game_dialog_mixin_carries_twelve_accessor_methods::run(&env);
}
}

prefork_full_ui_case! {
fn game_dialog_mixin_carries_fourteen_lifecycle_and_text_methods(env: &WowLuaEnv) {

    for method in GAME_DIALOG_LIFECYCLE_METHODS {
        let kind: String = env
            .eval(&format!("return type(GameDialogMixin['{method}'])"))
            .unwrap_or_else(|err| panic!("GameDialogMixin.{method} probe failed: {err}"));
        assert_eq!(
            kind, "function",
            "GameDialogMixin.{method} = function — lifecycle wires script \
             handlers + hyperlinks + Resize + text accessors"
        );
    }
}
}

post_wrath_ui_fixture! {
#[cfg(not(feature = "client-retail"))]
#[test]
fn game_dialog_mixin_carries_fourteen_lifecycle_and_text_methods() {
    let env = load_full_ui_for(ScreenKind::Game);
    game_dialog_mixin_carries_fourteen_lifecycle_and_text_methods::run(&env);
}
}

prefork_full_ui_case! {
fn item_frame_mixin_carries_eight_methods(env: &WowLuaEnv) {

    for method in ITEM_FRAME_MIXIN_METHODS {
        let kind: String = env
            .eval(&format!(
                "return type(StaticPopupItemFrameMixin['{method}'])"
            ))
            .unwrap_or_else(|err| panic!("StaticPopupItemFrameMixin.{method} probe failed: {err}"));
        assert_eq!(
            kind, "function",
            "StaticPopupItemFrameMixin.{method} = function — handles \
             GET_ITEM_INFO_RECEIVED, tooltip, DisplayInfo variants"
        );
    }
}
}

post_wrath_ui_fixture! {
#[cfg(not(feature = "client-retail"))]
#[test]
fn item_frame_mixin_carries_eight_methods() {
    let env = load_full_ui_for(ScreenKind::Game);
    item_frame_mixin_carries_eight_methods::run(&env);
}
}

prefork_full_ui_case! {
fn cover_frame_mixin_carries_init_and_keydown(env: &WowLuaEnv) {

    for method in COVER_FRAME_MIXIN_METHODS {
        let kind: String = env
            .eval(&format!(
                "return type(GameDialogCoverFrameMixin['{method}'])"
            ))
            .unwrap_or_else(|err| panic!("GameDialogCoverFrameMixin.{method} probe failed: {err}"));
        assert_eq!(
            kind, "function",
            "GameDialogCoverFrameMixin.{method} = function — fullScreenCover \
             Frame; Init stores hideOnEscape, OnKeyDown handles ESCAPE"
        );
    }
}
}

post_wrath_ui_fixture! {
#[cfg(not(feature = "client-retail"))]
#[test]
fn cover_frame_mixin_carries_init_and_keydown() {
    let env = load_full_ui_for(ScreenKind::Game);
    cover_frame_mixin_carries_init_and_keydown::run(&env);
}
}

prefork_full_ui_case! {
fn defs_util_table_carries_three_helper_functions(env: &WowLuaEnv) {

    let kind: String = env
        .eval("return type(GameDialogDefsUtil)")
        .expect("GameDialogDefsUtil probe");
    assert_eq!(
        kind, "table",
        "GameDialogDefsUtil = global table — created at file scope with 3 \
         helpers consumed by GameDialogDefs.lua"
    );

    for helper in DEFS_UTIL_FUNCTIONS {
        let kind: String = env
            .eval(&format!("return type(GameDialogDefsUtil['{helper}'])"))
            .unwrap_or_else(|err| panic!("GameDialogDefsUtil.{helper} probe failed: {err}"));
        assert_eq!(
            kind, "function",
            "GameDialogDefsUtil.{helper} = function — resurrect-dialog \
             helpers + GetDefaultExpirationText time-left formatter"
        );
    }
}
}

post_wrath_ui_fixture! {
#[cfg(not(feature = "client-retail"))]
#[test]
fn defs_util_table_carries_three_helper_functions() {
    let env = load_full_ui_for(ScreenKind::Game);
    defs_util_table_carries_three_helper_functions::run(&env);
}
}

prefork_full_ui_case! {
fn close_button_atlas_globals_publish_as_strings(env: &WowLuaEnv) {

    for name in ATLAS_GLOBAL_NAMES {
        let kind: String = env
            .eval(&format!("return type({name})"))
            .unwrap_or_else(|err| panic!("{name} probe failed: {err}"));
        assert_eq!(
            kind, "string",
            "{name} = string global — atlas/texture path consumed by \
             OnLoad / SetCloseButtonTo* / SetupAlertIcon at runtime"
        );
    }
}
}

post_wrath_ui_fixture! {
#[cfg(not(feature = "client-retail"))]
#[test]
fn close_button_atlas_globals_publish_as_strings() {
    let env = load_full_ui_for(ScreenKind::Game);
    close_button_atlas_globals_publish_as_strings::run(&env);
}
}

prefork_full_ui_case! {
fn money_frame_on_load_global_publishes_as_function(env: &WowLuaEnv) {

    let kind: String = env
        .eval("return type(GameDialog_MoneyFrameOnLoad)")
        .expect("GameDialog_MoneyFrameOnLoad probe");
    assert_eq!(
        kind, "function",
        "GameDialog_MoneyFrameOnLoad = global function — OnLoad shim \
         (GameDialog.lua:844) wired by XML <OnLoad>"
    );
}
}

post_wrath_ui_fixture! {
#[cfg(not(feature = "client-retail"))]
#[test]
fn money_frame_on_load_global_publishes_as_function() {
    let env = load_full_ui_for(ScreenKind::Game);
    money_frame_on_load_global_publishes_as_function::run(&env);
}
}

prefork_full_ui_case! {
fn xml_registers_three_virtual_templates(env: &WowLuaEnv) {

    for template in VIRTUAL_TEMPLATES {
        let probe = format!(
            "local ok, frame = pcall(function() \
                return CreateFrame('Frame', nil, UIParent, {template:?}) \
             end) \
             return ok and frame ~= nil"
        );
        let result: bool = env
            .eval(&probe)
            .unwrap_or_else(|err| panic!("template probe ({template}): {err}"));
        assert!(
            result,
            "Virtual template {template} must materialize via CreateFrame \
             — virtual=\"true\", consumed by inheritance"
        );
    }
}
}

post_wrath_ui_fixture! {
#[cfg(not(feature = "client-retail"))]
#[test]
fn xml_registers_three_virtual_templates() {
    let env = load_full_ui_for(ScreenKind::Game);
    xml_registers_three_virtual_templates::run(&env);
}
}

#[cfg(feature = "client-ptr")]
#[test]
fn create_frame_onload_error_reports_and_preserves_partial_template() {
    let env = load_full_ui_for(ScreenKind::Game);
    let result: String = env
        .eval(
            r#"
            local errors = {}
            local previousErrorHandler = geterrorhandler()
            seterrorhandler(function(message)
                table.insert(errors, tostring(message))
            end)

            local created, frame = pcall(function()
                return CreateFrame("Frame", "PTRStaticPopupBaseProbe", UIParent, "StaticPopupBaseTemplate")
            end)

            local originalOnLoad = GameDialogBaseMixin.OnLoad
            local onShowCalls = 0
            GameDialogBaseMixin.OnLoad = function(self, ...)
                self.beforeGamepadError = true
                self:SetScript("OnShow", function(shownFrame)
                    onShowCalls = onShowCalls + 1
                    shownFrame.onShowAfterError = true
                end)
                originalOnLoad(self, ...)
                self.afterGamepadError = true
            end
            local optionsCreated, visibleFrame = pcall(function()
                return CreateFrameWithOptions({
                    frameType = "Frame",
                    name = "PTRStaticPopupBaseOptionsProbe",
                    parent = UIParent,
                    inherits = { "StaticPopupBaseTemplate" },
                    hidden = false,
                })
            end)

            GameDialogBaseMixin.OnLoad = originalOnLoad
            seterrorhandler(previousErrorHandler)

            assert(created and frame ~= nil, "CreateFrame propagated the template OnLoad error")
            assert(frame.BG ~= nil and frame.CloseButton ~= nil, "parentKey children must survive the error")
            assert(frame.BG.Top:GetAtlas() == GameDialogBackgroundTop, "OnLoad mutations before the error must persist")
            local captured = false
            for _, message in ipairs(errors) do
                if string.find(message, "GamepadSequence", 1, true) then
                    captured = true
                end
            end
            assert(captured, "GamepadSequence error did not reach the installed error handler")
            assert(optionsCreated and visibleFrame ~= nil, "visible options creation should return a frame")
            assert(visibleFrame:IsShown(), "initial visibility should run after failed OnLoad")
            assert(visibleFrame.BG ~= nil and visibleFrame.CloseButton ~= nil, "options frame keeps parentKey children")
            assert(visibleFrame.beforeGamepadError and visibleFrame.afterGamepadError == nil,
                   "OnLoad statements before the error persist and later statements do not run")
            assert(visibleFrame.onShowAfterError and onShowCalls == 1, "initial OnShow should run after failed OnLoad")
            return "ok"
            "#,
        )
        .expect("CreateFrame OnLoad error probe should run");
    assert_eq!(result, "ok");
}

#[cfg(feature = "client-retail")]
fn settle_turn_strafe_startup_dialog(env: &WowLuaEnv) {
    env.exec(
        r#"
        if StaticPopup1:IsShown() then
            assert(StaticPopup1.which == 'RPE_TURNSTRAFE_CHANGED')
            assert(C_KeyBindings.GetTurnStrafeStyle() == Enum.TurnStrafeStyle.Custom)
            assert(not C_CVar.GetCVarBool('accountNeedsTurnStrafeDialog'))
            StaticPopup_Hide('RPE_TURNSTRAFE_CHANGED')
        end
    "#,
    )
    .expect("only the turn/strafe migration may occupy the first startup slot");
}

prefork_full_ui_case! {
fn four_named_dialog_slots_materialize_as_hidden_dialogs(env: &WowLuaEnv) {
    // Login can consume the account's one-shot turn/strafe migration.
    #[cfg(feature = "client-retail")]
    settle_turn_strafe_startup_dialog(env);
    for name in NAMED_DIALOG_SLOTS {
        let hidden: bool = env.eval(&format!("return {name} ~= nil and not {name}:IsShown()")).expect("popup visibility");
        assert!(hidden, "{name} should start hidden");
        let kind: String = env
            .eval(&format!("return type({name})"))
            .unwrap_or_else(|err| panic!("{name} probe failed: {err}"));
        assert_eq!(
            kind, "table",
            "{name} = table — XML declares 4 named StaticPopup1..4 frames \
             inheriting StaticPopupTemplate, hidden=true (4-slot pool)"
        );
    }
}
}

#[cfg(not(feature = "client-retail"))]
#[test]
fn four_named_dialog_slots_materialize_as_hidden_dialogs() {
    let env = load_full_ui_for(ScreenKind::Game);
    four_named_dialog_slots_materialize_as_hidden_dialogs::run(&env);
}

prefork_full_ui_case! {
fn shared_dialog_definitions_seed_into_dispatcher(env: &WowLuaEnv) {

    let keys = if cfg!(feature = "client-wrath") {
        &["XP_LOSS_NO_SICKNESS_NO_DURABILITY", "CONFIRM_OVERWRITE_EQUIPMENT_SET", "CONFIRM_DELETE_EQUIPMENT_SET", "USE_GUILDBANK_REPAIR"][..]
    } else {
        SHARED_DIALOG_KEYS
    };
    for key in keys {
        let kind: String = env
            .eval(&format!("return type(StaticPopupDialogs['{key}'])"))
            .unwrap_or_else(|err| panic!("StaticPopupDialogs[{key}] probe failed: {err}"));
        assert_eq!(
            kind, "table",
            "StaticPopupDialogs['{key}'] seeded — GameDialogDefs.lua \
             injects 186 dialog defs into the dispatcher"
        );
    }
}
}

#[cfg(not(feature = "client-retail"))]
#[test]
fn shared_dialog_definitions_seed_into_dispatcher() {
    let env = load_full_ui_for(ScreenKind::Game);
    shared_dialog_definitions_seed_into_dispatcher::run(&env);
}

prefork_full_ui_case! {
fn pet_battle_queue_ready_frame_materializes_from_mainline_special_xml(env: &WowLuaEnv) {

    let kind: String = env
        .eval("return type(PetBattleQueueReadyFrame)")
        .expect("PetBattleQueueReadyFrame probe");
    assert_eq!(
        kind, "table",
        "PetBattleQueueReadyFrame = frame — Mainline/StaticPopupSpecial.xml \
         is mainline-gated and retained by toc.rs:141-143 body filter"
    );
}
}

post_wrath_ui_fixture! {
#[cfg(not(feature = "client-retail"))]
#[test]
fn pet_battle_queue_ready_frame_materializes_from_mainline_special_xml() {
    let env = load_full_ui_for(ScreenKind::Game);
    pet_battle_queue_ready_frame_materializes_from_mainline_special_xml::run(&env);
}
}

const R72_TYPED_TEMPLATES: &[(&str, &str)] = &[
    ("StaticPopupButtonTemplate", "Button"),
    ("StaticPopupTemplate", "Frame"),
];

prefork_full_ui_case! {
fn xml_registers_button_and_full_dialog_virtual_templates(env: &WowLuaEnv) {
    for (template, frame_type) in R72_TYPED_TEMPLATES {
        // The Wrath money frame of the dialog builds names from its parent's name.
        let name = if cfg!(feature = "client-wrath") {
            format!("\"{template}Probe\"")
        } else {
            "nil".to_string()
        };
        let probe = format!(
            "return CreateFrame({frame_type:?}, {name}, UIParent, {template:?}) ~= nil"
        );
        let result: bool = env
            .eval(&probe)
            .unwrap_or_else(|err| panic!("template probe ({template}): {err}"));
        assert!(
            result,
            "Virtual template {template} must materialize as {frame_type} from the selected XML"
        );
    }
}
}

#[cfg(not(feature = "client-retail"))]
#[test]
fn xml_registers_button_and_full_dialog_virtual_templates() {
    let env = load_full_ui_for(ScreenKind::Game);
    xml_registers_button_and_full_dialog_virtual_templates::run(&env);
}
