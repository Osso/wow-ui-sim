//! Integration tests for micro menu button clicks.
//!
//! Loads the base Blizzard UI, fires startup events, then clicks each micro
//! menu button and verifies the corresponding panel frame is shown.

use crate::common;

use std::path::{Path, PathBuf};
#[cfg(all(feature = "client-retail", feature = "retail-12-1-5"))]
use wow_ui_sim::c_api::performance_bar::{PerformanceProtocolTypes, ProtocolCode};
use wow_ui_sim::loader::{find_toc_file, load_addon};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::paths::default_blizzard_ui_addons_path;

#[path = "common/bounded_process.rs"]
mod bounded_process;

fn blizzard_ui_dir() -> PathBuf {
    default_blizzard_ui_addons_path().expect("Blizzard UI cache should be available")
}

/// Blizzard addons in dependency order (mirrors BLIZZARD_ADDONS in main.rs).
const BLIZZARD_ADDONS: &[&str] = &[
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
    "Blizzard_Menu",
    "Blizzard_AccessibilityTemplates",
    "Blizzard_ObjectAPI",
    "Blizzard_UIParent",
    "Blizzard_TextStatusBar",
    "Blizzard_MoneyFrame",
    "Blizzard_POIButton",
    "Blizzard_Flyout",
    "Blizzard_GameTooltip",
    "Blizzard_StaticPopup",
    "Blizzard_GameMenuEsc",
    "Blizzard_StoreUI",
    "Blizzard_Communities",
    "Blizzard_GameMenu",
    "Blizzard_ClassMenu",
    "Blizzard_MicroMenu",
    "Blizzard_ManagedFrameSystem",
    "Blizzard_Game",
    "Blizzard_UIParentUtil",
    "Blizzard_EditMode",
    "Blizzard_GarrisonBase",
    "Blizzard_HousingEventHandler",
    "Blizzard_UIParentPanelManager",
    "Blizzard_Settings_Shared",
    "Blizzard_SettingsDefinitions_Shared",
    "Blizzard_SettingsDefinitions_Frame",
    "Blizzard_FrameXMLUtil",
    "Blizzard_ItemButton",
    "Blizzard_QuickKeybind",
    "Blizzard_FrameXML",
    "Blizzard_UIPanels_Game",
    "Blizzard_TokenUI",
    "Blizzard_MapCanvasSecureUtil",
    "Blizzard_MapCanvas",
    "Blizzard_SharedMapDataProviders",
    "Blizzard_WorldMap",
    "Blizzard_ActionBar",
    "Blizzard_UIWidgets",
    "Blizzard_Minimap",
    "Blizzard_AddOnList",
    "Blizzard_TimerunningUtil",
];

/// Create a fully loaded environment with Blizzard addons and startup events.
fn setup_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.state().borrow_mut().addon_base_paths = vec![blizzard_ui_dir()];

    if cfg!(feature = "client-wrath") {
        common::load_profile_framexml(&env);
        env.apply_post_load_workarounds();
        fire_startup_events(&env);
        return env;
    }

    if !common::load_non_retail_game_startup_inventory(&env) {
        load_micro_menu_fixture_addons(&env);
    }
    env.apply_post_load_workarounds();
    install_fixture_globals(&env);
    fire_startup_events(&env);
    env
}

fn with_grouped_micro_menu(assertions: impl FnOnce(&WowLuaEnv)) {
    common::grouped_fixture::with_env("micro_menu", setup_env, assertions);
}

fn install_professions_book_bootstrap(env: &WowLuaEnv, ui: &Path) {
    let bootstrap_path = ui.join("Blizzard_ProfessionsBook/Blizzard_ProfessionsBook_Bootstrap.lua");
    let source = std::fs::read_to_string(&bootstrap_path).unwrap_or_else(|error| {
        panic!(
            "ProfessionsBook bootstrap source {} should be readable: {error}",
            bootstrap_path.display()
        )
    });
    let loader = format!(
        r#"local chunk, compile_error = loadstring([==[{source}]==], "@Blizzard_ProfessionsBook/Blizzard_ProfessionsBook_Bootstrap.lua")
if not chunk then error("compile ProfessionsBook bootstrap: " .. tostring(compile_error)) end
local ok, runtime_error = pcall(chunk, "Blizzard_ProfessionsBook", {{}})
if not ok then error("run ProfessionsBook bootstrap: " .. tostring(runtime_error)) end"#,
    );
    env.exec(&loader)
        .expect("ProfessionsBook bootstrap should publish ToggleProfessionsBook");
}

fn install_encounter_journal_bootstrap(env: &WowLuaEnv, ui: &Path) {
    let bootstrap_path =
        ui.join("Blizzard_EncounterJournal/Blizzard_EncounterJournal_Bootstrap.lua");
    let source = std::fs::read_to_string(&bootstrap_path).unwrap_or_else(|error| {
        panic!(
            "EncounterJournal bootstrap source {} should be readable: {error}",
            bootstrap_path.display()
        )
    });
    let loader = format!(
        r#"local chunk, compile_error = loadstring([==[{source}]==], "@Blizzard_EncounterJournal/Blizzard_EncounterJournal_Bootstrap.lua")
if not chunk then error("compile EncounterJournal bootstrap: " .. tostring(compile_error)) end
local ok, runtime_error = pcall(chunk, "Blizzard_EncounterJournal", {{}})
if not ok then error("run EncounterJournal bootstrap: " .. tostring(runtime_error)) end"#,
    );
    env.exec(&loader)
        .expect("EncounterJournal bootstrap should publish ToggleEncounterJournal");
}

fn install_fixture_globals(env: &WowLuaEnv) {
    env.exec(
        r#"
        function KeybindFrames_InQuickKeybindMode()
            return false
        end

        function CanShowAchievementUI()
            return true
        end

        Kiosk = Kiosk or {}
        function Kiosk.IsEnabled()
            return false
        end
        "#,
    )
    .expect("failed to install micro-menu fixture globals");
}

/// Fire startup events (same sequence as main.rs).
fn fire_startup_events(env: &WowLuaEnv) {
    common::fire_login_events(env);
    common::call_global_if_present(env, "RequestTimePlayed");
    common::fire_player_entering_world(env, true, false);
    for event in [
        "UPDATE_BINDINGS",
        "DISPLAY_SIZE_CHANGED",
        "UI_SCALE_CHANGED",
        "PLAYER_LEAVING_WORLD",
    ] {
        let _ = env.fire_event(event);
    }
}

/// Simulate clicking a micro menu button by calling its OnClick script.
fn click_button(env: &WowLuaEnv, button_name: &str) -> Result<(), String> {
    let code = format!(
        r#"
        local btn = {button_name}
        if not btn then error("{button_name} does not exist") end
        local onclick = btn:GetScript("OnClick")
        if not onclick then error("{button_name} has no OnClick handler") end
        onclick(btn, "LeftButton", false)
        "#
    );
    env.exec(&code).map_err(|e| format!("{e}"))
}

/// Check whether a global frame exists and is shown.
fn frame_is_shown(env: &WowLuaEnv, frame_name: &str) -> bool {
    let code = format!("return {frame_name} ~= nil and {frame_name}:IsShown() == true");
    env.eval::<bool>(&code).unwrap_or(false)
}

/// Check whether a global frame exists (may not be shown).
fn frame_exists(env: &WowLuaEnv, frame_name: &str) -> bool {
    let code = format!("return {frame_name} ~= nil");
    env.eval::<bool>(&code).unwrap_or(false)
}

/// Return a texture path from a global frame expression, or empty string.
fn texture_path(env: &WowLuaEnv, texture_expr: &str) -> String {
    let code = format!(
        r#"
        local tex = {texture_expr}
        if not tex or not tex.GetTextureFilePath then
            return ""
        end
        return tex:GetTextureFilePath() or ""
        "#
    );
    env.eval::<String>(&code).unwrap_or_default()
}

// No classic cache has Blizzard_ProfessionsBook or Blizzard_HousingDashboard, and
// Classic/MainMenuBarMicroButtons.xml has no button for them.
retail_ptr_forever_toc_fixture! {
/// Camelot/MainMenuBarMicroButtonsOverrides.lua:23-26: "Camelot has no
/// ProfessionsBookFrame; the button toggles ProfessionsFrame instead", and
/// Blizzard_ProfessionsBook_Bootstrap.lua:11-18 shows its book page.
fn professions_book_frame_expr() -> &'static str {
    if cfg!(feature = "client-wowforever") {
        "ProfessionsFrame"
    } else {
        "ProfessionsBookFrame"
    }
}

fn professions_primary_frame_expr() -> &'static str {
    if cfg!(feature = "client-wowforever") {
        // Forever 70707: Blizzard_Professions/Camelot/Blizzard_ProfessionsFrame.xml:79
        // BookPage; Blizzard_ProfessionsBook/Camelot/Blizzard_ProfessionsBookTemplates.xml:223,229.
        "ProfessionsFrame.BookPage.ProfessionsContentFrame.PrimaryProfession1"
    } else if cfg!(feature = "client-ptr") {
        // PTR 70493: Mainline/Blizzard_ProfessionsBookTemplates.xml:166,172.
        "ProfessionsBookFrame.ProfessionsContentFrame.PrimaryProfession1"
    } else {
        // Retail 70575: Blizzard_ProfessionsBook.xml:353,359.
        "PrimaryProfession1"
    }
}

fn professions_primary_spell_button_is_shown(env: &WowLuaEnv, button_name: &str) -> bool {
    let primary_expr = professions_primary_frame_expr();
    let code = format!(
        "local primary = {primary_expr}; return primary and primary.{button_name} and primary.{button_name}:IsShown() or false"
    );
    env.eval::<bool>(&code).unwrap_or(false)
}

fn professions_primary_spell_button_has_texture(env: &WowLuaEnv, button_name: &str) -> bool {
    let primary_expr = professions_primary_frame_expr();
    let code = format!(
        "local primary = {primary_expr}; return primary and primary.{button_name} and primary.{button_name}.IconTexture and primary.{button_name}.IconTexture:GetTexture() ~= nil"
    );
    env.eval::<bool>(&code).unwrap_or(false)
}

fn professions_primary_spell_button_spell_id(env: &WowLuaEnv, button_name: &str) -> i32 {
    let primary_expr = professions_primary_frame_expr();
    let code = format!(
        r#"
        local primary = {primary_expr}
        if not primary or not primary.{button_name} then
            return 0
        end
        local slot = ProfessionsBook_GetSpellBookItemSlot(primary.{button_name})
        if not slot then
            return -1
        end
        local info = C_SpellBook.GetSpellBookItemInfo(slot, Enum.SpellBookSpellBank.Player)
        return info and info.spellID or 0
        "#
    );
    env.eval::<i32>(&code).unwrap_or(0)
}

fn professions_primary_spell_button_nameframe_texture(
    env: &WowLuaEnv,
    button_name: &str,
) -> String {
    let primary_expr = professions_primary_frame_expr();
    let code = format!(
        r#"
        local primary = {primary_expr}
        if not primary or not primary.{button_name} then
            return ""
        end
        for _, region in ipairs({{ primary.{button_name}:GetRegions() }}) do
            if region:GetObjectType() == "Texture" then
                local draw_layer = region:GetDrawLayer()
                local width, height = region:GetSize()
                if draw_layer == "BACKGROUND" and width == 108 and height == 41 then
                    return region:GetTextureFilePath() or "<untextured NameFrame>"
                end
            end
        end
        return ""
        "#
    );
    env.eval::<String>(&code).unwrap_or_default()
}
}

prefork_full_ui_case! {
fn micro_menu_character_button_opens_character_frame(env: &WowLuaEnv) {
    click_button(&env, "CharacterMicroButton").expect("CharacterMicroButton click failed");
    assert!(
        frame_is_shown(&env, "CharacterFrame"),
        "CharacterFrame should be shown after clicking CharacterMicroButton"
    );
}
}

prefork_full_ui_case! {
fn micro_menu_game_menu_button_opens_game_menu(env: &WowLuaEnv) {
    env.exec("A_Admin.SetMouseOverFrame(MainMenuMicroButton)")
        .expect("mouse-over fixture should select MainMenuMicroButton");
    click_button(&env, "MainMenuMicroButton").expect("MainMenuMicroButton click failed");
    assert!(
        frame_is_shown(&env, "GameMenuFrame"),
        "GameMenuFrame should be shown after clicking MainMenuMicroButton"
    );
}
}

#[cfg(feature = "client-wowforever")]
#[test]
fn main_menu_microbutton_click_toggles_game_menu() {
    with_grouped_micro_menu(|env| {
        env.exec("A_Admin.SetMouseOverFrame(MainMenuMicroButton)")
            .expect("mouse-over fixture should select MainMenuMicroButton");
        env.exec("MainMenuMicroButton:Click()")
            .expect("MainMenuMicroButton first click failed");
        assert!(frame_is_shown(env, "GameMenuFrame"));
        env.exec("MainMenuMicroButton:Click()")
            .expect("MainMenuMicroButton second click failed");
        assert!(!frame_is_shown(env, "GameMenuFrame"));
    });
}

#[cfg(any(feature = "client-wowforever", feature = "client-retail"))]
#[test]
fn friends_frame_starts_hidden_and_close_all_windows_hides_it() {
    with_grouped_micro_menu(|env| {
        // The fixture of Retail and PTR has no social add-ons; the other clients load them at startup.
        if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
            env.exec(r#"assert(C_AddOns.LoadAddOn("Blizzard_FriendsFrame"))"#)
                .expect("the stock FriendsFrame add-on should load");
        }
        assert!(frame_exists(env, "FriendsFrame"), "FriendsFrame is missing");
        assert!(
            !frame_is_shown(env, "FriendsFrame"),
            "FriendsFrame should start hidden after startup"
        );
        env.exec("ShowUIPanel(FriendsFrame)")
            .expect("FriendsFrame should open through the original panel manager");
        assert!(
            frame_is_shown(env, "FriendsFrame"),
            "ShowUIPanel should show FriendsFrame"
        );
        env.exec("CloseAllWindows()")
            .expect("CloseAllWindows should run through the original panel manager");
        assert!(
            !frame_is_shown(env, "FriendsFrame"),
            "CloseAllWindows should hide FriendsFrame"
        );
    });
}

#[cfg(all(feature = "client-retail", feature = "optional-tests"))]
prefork_full_ui_case! {
fn retail_main_menu_click_without_mouseover_keeps_game_menu_hidden(env: &WowLuaEnv) {
    env.exec("HideUIPanel(GameMenuFrame); A_Admin.SetMouseOverFrame(nil)")
        .expect("outside-click fixture should reset panel and mouse focus");
    let hovered: bool = env
        .eval("return MainMenuMicroButton:IsMouseOver()")
        .expect("button hover state should be queryable");
    assert!(!hovered, "the simulated click must start outside the button");

    click_button(&env, "MainMenuMicroButton").expect("MainMenuMicroButton click should dispatch");
    assert!(
        !frame_is_shown(env, "GameMenuFrame"),
        "the selected Blizzard OnClick handler must ignore a click outside its button"
    );
}
}

prefork_full_ui_case! {
fn micro_menu_buttons_have_sized_atlas_textures(env: &WowLuaEnv) {
    let (profession_w, profession_h, spells_w, spells_h, menu_w, menu_h): (
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
    ) = env
        .eval(
            r#"
            return ProfessionMicroButton:GetNormalTexture():GetWidth(),
                   ProfessionMicroButton:GetNormalTexture():GetHeight(),
                   PlayerSpellsMicroButton:GetNormalTexture():GetWidth(),
                   PlayerSpellsMicroButton:GetNormalTexture():GetHeight(),
                   MainMenuMicroButton:GetNormalTexture():GetWidth(),
                   MainMenuMicroButton:GetNormalTexture():GetHeight()
            "#,
        )
        .unwrap();

    assert_eq!(
        (profession_w, profession_h),
        (32.0, 40.0),
        "ProfessionMicroButton normal texture should fill the button"
    );
    assert_eq!(
        (spells_w, spells_h),
        (32.0, 40.0),
        "PlayerSpellsMicroButton normal texture should fill the button"
    );
    assert_eq!(
        (menu_w, menu_h),
        (32.0, 40.0),
        "MainMenuMicroButton normal texture should fill the button"
    );
}
}

prefork_full_ui_case! {
fn micro_menu_buttons_restore_normal_texture_after_hover(env: &WowLuaEnv) {
    let failures: String = env
        .eval(
            r#"
            local names = {
                "CharacterMicroButton",
                "ProfessionMicroButton",
                "PlayerSpellsMicroButton",
                "AchievementMicroButton",
                "QuestLogMicroButton",
                "GuildMicroButton",
                "LFDMicroButton",
                "CollectionsMicroButton",
                "EJMicroButton",
                "StoreMicroButton",
                "MainMenuMicroButton",
            }
            local failures = {}
            for _, name in ipairs(names) do
                local button = _G[name]
                if button and button:GetNormalTexture() then
                    local normal = button:GetNormalTexture()
                    normal:SetAlpha(1)

                    local onEnter = button:GetScript("OnEnter")
                    local onLeave = button:GetScript("OnLeave")
                    if onEnter and onLeave then
                        onEnter(button)
                        local enterAlpha = normal:GetAlpha()
                        onLeave(button)
                        local leaveAlpha = normal:GetAlpha()
                        if enterAlpha == 0 and leaveAlpha ~= 1 then
                            table.insert(failures, name .. "=" .. tostring(leaveAlpha))
                        end
                    end
                end
            end
            return table.concat(failures, ",")
            "#,
        )
        .unwrap();

    assert_eq!(
        failures, "",
        "micro buttons that hide their normal texture on hover should restore it on leave"
    );
}
}

/// Retail docks the container inside MicroButtonAndBagsBar (232x80).
#[cfg(not(feature = "client-wowforever"))]
const MICRO_MENU_PLACEMENT_LUA: &str = r#"
local LOCKED_BUTTON_NAMES = {
    "CharacterMicroButton", "ProfessionMicroButton", "PlayerSpellsMicroButton",
    "AchievementMicroButton", "QuestLogMicroButton",
}
local function container_placement_error(containerRect)
    local bar = MicroButtonAndBagsBar
    if not bar then return "bar_missing" end
    local l, b, w, h = bar:GetRect()
    if not (l and b and w and h) then return "bar_missing_rect" end
    if math.abs(w - 232) > 0.1 then return "bar_width=" .. tostring(w) end
    if math.abs(h - 80) > 0.1 then return "bar_height=" .. tostring(h) end
    if l < 0 or b < 0 then return "bar_out_of_bounds=" .. tostring(l) .. "," .. tostring(b) end
    if math.abs(containerRect.r - (l + w)) > 0.75 then return "container_right=" .. tostring(containerRect.r) end
    if math.abs(containerRect.b - b) > 0.75 then return "container_bottom=" .. tostring(containerRect.b) end
    return nil
end
"#;

/// Forever anchors the container BOTTOM to UIParent BOTTOM at (116.5, 6)
/// (Blizzard_EditMode/Camelot/EditModePresetLayoutConstants.lua:37-41) and
/// lists Character, Profession, Spellbook, Talent, Legacy, QuestLog first
/// (Blizzard_MicroMenu/Camelot/MicroMenuContainerOverrides.lua:4-9).
#[cfg(feature = "client-wowforever")]
const MICRO_MENU_PLACEMENT_LUA: &str = r#"
local LOCKED_BUTTON_NAMES = {
    "CharacterMicroButton", "ProfessionMicroButton", "SpellbookMicroButton",
    "TalentMicroButton", "LegacyMicroButton", "QuestLogMicroButton",
}
local function container_placement_error(containerRect)
    local centerX = (containerRect.l + containerRect.r) / 2
    local expectedX = UIParent:GetWidth() / 2 + 116.5
    if math.abs(centerX - expectedX) > 0.75 then return "container_center_x=" .. tostring(centerX) end
    if math.abs(containerRect.b - 6) > 0.75 then return "container_bottom=" .. tostring(containerRect.b) end
    return nil
end
"#;

#[test]
fn micro_menu_layout_stays_locked() {
    with_grouped_micro_menu(|env| {
        if cfg!(feature = "client-wrath") {
            env.exec(include_str!("micro_menu/wrath_layout.lua"))
                .unwrap();
            return;
        }
        if cfg!(classic_client_api) {
            let buttons = if cfg!(feature = "client-mists") {
                include_str!("micro_menu/mists_layout.lua")
            } else {
                include_str!("micro_menu/vanilla_layout.lua")
            };
            let checks = include_str!("micro_menu/classic_layout.lua");
            env.exec(&format!("{buttons}{checks}")).unwrap();
            return;
        }
        let result: String = env
            .eval(&format!(
                "{MICRO_MENU_PLACEMENT_LUA}{}",
                r#"
            local EPS = 0.75

            local function approx(actual, expected, eps)
                if type(actual) ~= "number" or type(expected) ~= "number" then
                    return false
                end
                return math.abs(actual - expected) <= (eps or EPS)
            end

            local function rect(path, frame)
                if type(frame) ~= "table" then
                    return nil, path .. "_missing"
                end
                local l, b, w, h = frame:GetRect()
                if not (l and b and w and h) then
                    return nil, path .. "_missing_rect"
                end
                return { l = l, b = b, w = w, h = h, r = l + w, t = b + h }, nil
            end

            if UpdateMicroButtons then
                UpdateMicroButtons()
            end
            if MicroMenu and MicroMenu.Layout then
                MicroMenu:Layout()
            end
            if MicroMenuContainer and MicroMenuContainer.Layout then
                MicroMenuContainer:Layout()
            end

            local container = MicroMenuContainer
            local menu = MicroMenu
            if not container then return "container_missing" end
            if not menu then return "menu_missing" end

            local containerRect, containerErr = rect("container", container)
            if not containerRect then return containerErr end

            local menuRect, menuErr = rect("menu", menu)
            if not menuRect then return menuErr end

            local placementErr = container_placement_error(containerRect)
            if placementErr then return placementErr end
            if not approx(menuRect.r, containerRect.r) then
                return "menu_right=" .. tostring(menuRect.r)
            end
            if not approx(menuRect.b, containerRect.b) then
                return "menu_bottom=" .. tostring(menuRect.b)
            end
            if containerRect.w + EPS < menuRect.w then
                return "container_width_lt_menu_width"
            end
            if containerRect.h + EPS < menuRect.h then
                return "container_height_lt_menu_height"
            end

            local buttonNames = LOCKED_BUTTON_NAMES

            local buttonRects = {}
            for index, name in ipairs(buttonNames) do
                local button = _G[name]
                local r, e = rect(name, button)
                if not r then return e end
                if not button:IsShown() then
                    return name .. "_hidden"
                end
                if not approx(r.w, 32, 0.1) or not approx(r.h, 40, 0.1) then
                    return name .. "_size=" .. tostring(r.w) .. "x" .. tostring(r.h)
                end
                if not approx(r.b, menuRect.b) then
                    return name .. "_bottom=" .. tostring(r.b)
                end
                buttonRects[index] = r
            end

            for i = 2, #buttonRects do
                local delta = buttonRects[i].l - buttonRects[i - 1].l
                if not approx(delta, 27) then
                    return "button_spacing_" .. tostring(i) .. "=" .. tostring(delta)
                end
            end

            local characterRect = buttonRects[1]
            if not approx(characterRect.l, menuRect.l) then
                return "character_left=" .. tostring(characterRect.l)
            end

            local mainMenuRect, mainMenuErr = rect("MainMenuMicroButton", MainMenuMicroButton)
            if not mainMenuRect then return mainMenuErr end
            if not MainMenuMicroButton:IsShown() then
                return "MainMenuMicroButton_hidden"
            end
            if not approx(mainMenuRect.w, 32, 0.1) or not approx(mainMenuRect.h, 40, 0.1) then
                return "MainMenuMicroButton_size=" .. tostring(mainMenuRect.w) .. "x" .. tostring(mainMenuRect.h)
            end
            if not approx(mainMenuRect.r, menuRect.r) then
                return "MainMenuMicroButton_right=" .. tostring(mainMenuRect.r)
            end
            if not approx(mainMenuRect.b, menuRect.b) then
                return "MainMenuMicroButton_bottom=" .. tostring(mainMenuRect.b)
            end

            return "ok"
            "#,
            ))
            .unwrap();
        assert_eq!(
            result, "ok",
            "Micro menu layout should remain locked: {result}"
        );
    });
}

retail_ptr_forever_toc_fixture! {
#[test]
fn micro_menu_professions_button_loads_and_opens_panel() {
    with_grouped_micro_menu(|env| {
        let book = professions_book_frame_expr();
        assert!(
            !frame_exists(env, book),
            "{book} should not exist before click"
        );
        click_button(env, "ProfessionMicroButton").expect("ProfessionMicroButton click failed");
        assert!(
            frame_is_shown(env, book),
            "{book} should be shown after clicking ProfessionMicroButton"
        );
        if cfg!(feature = "client-wowforever") {
            assert!(
                frame_is_shown(env, "ProfessionsFrame.BookPage")
                    && !frame_is_shown(env, "ProfessionsFrame.CraftingPage"),
                "Forever ProfessionMicroButton should select the ProfessionsFrame book page"
            );
        }

        assert_primary_profession_actions(env);
        assert_primary_profession_parchment(env);
    });
}
}

retail_ptr_forever_toc_fixture! {
fn assert_primary_profession_actions(env: &WowLuaEnv) {
    assert!(professions_primary_spell_button_is_shown(env, "SpellButton1"));
    assert!(professions_primary_spell_button_has_texture(env, "SpellButton1"));
    assert_eq!(professions_primary_spell_button_spell_id(env, "SpellButton1"), 2018);
    assert!(!professions_primary_spell_button_is_shown(env, "SpellButton2"));
}

fn assert_primary_profession_parchment(env: &WowLuaEnv) {
    let first = professions_primary_spell_button_nameframe_texture(env, "SpellButton1");
    let second = professions_primary_spell_button_nameframe_texture(env, "SpellButton2");
    // PTR and Forever use templates without the old Retail NameFrame region.
    let expected = if cfg!(any(feature = "client-ptr", feature = "client-wowforever")) {
        ""
    } else {
        "Interface\\Spellbook\\ProfessionsBook"
    };
    assert_eq!(first, expected, "SpellButton1 parchment");
    assert_eq!(second, expected, "SpellButton2 parchment");
}

}

#[test]
fn micro_menu_player_spells_button_loads_and_opens_panel() {
    with_grouped_micro_menu(|env| {
        // Blizzard_UIPanels_Game/{Vanilla,Mists}/SpellBookFrame.xml: no classic client
        // has PlayerSpellsMicroButton.
        if wow_ui_sim::client_profile::ACTIVE.is_classic() {
            assert!(!frame_is_shown(env, "SpellBookFrame"));
            click_button(env, "SpellbookMicroButton").expect("native spellbook click");
            assert!(frame_is_shown(env, "SpellBookFrame"));
            return;
        }
        assert!(
            !frame_exists(env, "PlayerSpellsFrame"),
            "PlayerSpellsFrame should not exist before click"
        );
        click_button(env, "PlayerSpellsMicroButton").expect("PlayerSpellsMicroButton click failed");
        assert!(
            frame_is_shown(env, "PlayerSpellsFrame"),
            "PlayerSpellsFrame should be shown after clicking PlayerSpellsMicroButton"
        );
    });
}

poi_button_panel_fixture! {
post_wrath_ui_fixture! {
#[test]
fn micro_menu_collections_button_loads_and_opens_panel() {
    with_grouped_micro_menu(|env| {
        assert!(
            !frame_exists(env, "CollectionsJournal"),
            "CollectionsJournal should not exist before click"
        );
        click_button(env, "CollectionsMicroButton").expect("CollectionsMicroButton click failed");
        assert!(
            frame_is_shown(env, "CollectionsJournal"),
            "CollectionsJournal should be shown after clicking CollectionsMicroButton"
        );
    });
}
}
}

retail_ptr_forever_toc_fixture! {
// Forever cannot load the housing dashboard: Blizzard_HousingDashboard.toc:5
// and Blizzard_HousingEventHandler.toc:3 declare `AllowLoadGameType: standard`,
// which Camelot (camelot/mainline game types) does not select.
#[cfg(not(feature = "client-wowforever"))]
#[test]
fn micro_menu_housing_button_loads_and_opens_panel() {
    with_grouped_micro_menu(|env| {
        assert!(
            !frame_exists(env, "HousingDashboardFrame"),
            "HousingDashboardFrame should not exist before click"
        );
        click_button(env, "HousingMicroButton").expect("HousingMicroButton click failed");
        assert!(
            frame_is_shown(env, "HousingDashboardFrame"),
            "HousingDashboardFrame should be shown after clicking HousingMicroButton"
        );
    });
}
}

// Forever's Camelot micro menu has no AchievementMicroButton
// (Blizzard_MicroMenu/Camelot/MicroMenuContainerOverrides.lua:2-19); its
// achievement toggle opens Legacy Challenges, covered by
// `micro_menu_legacy_button_opens_legacy_system_with_supplied_renown`.
// Era and Anniversary have no achievements: no TOC of Blizzard_AchievementUI names vanilla.
#[cfg(not(any(feature = "client-wowforever", vanilla_client_api)))]
#[test]
fn micro_menu_achievement_button_loads_and_opens_panel() {
    with_grouped_micro_menu(|env| {
        assert!(
            !frame_exists(env, "AchievementFrame"),
            "AchievementFrame should not exist before click"
        );
        // Stock 3.3.5 opens the panel only for a character with an achievement (`UIParent.lua:352`).
        env.state().borrow_mut().world.earned_achievements.insert(6);
        // Click may error in post-show setup; we only care that the frame is shown
        let _ = click_button(env, "AchievementMicroButton");
        assert!(
            frame_exists(env, "AchievementFrame"),
            "AchievementFrame should exist after clicking AchievementMicroButton"
        );
        assert!(
            frame_is_shown(env, "AchievementFrame"),
            "AchievementFrame should be shown after clicking AchievementMicroButton"
        );

        // Blizzard_AchievementUI_Mists.toc loads Cata/Blizzard_AchievementUI.xml, which has
        // the named header textures and no Background atlas, as Wrath has.
        let named_regions = cfg!(any(feature = "client-wrath", feature = "client-mists"));
        if !named_regions {
            let background_atlas: String = env
                .eval("return AchievementFrame.Background:GetAtlas() or ''")
                .expect("AchievementFrame background atlas should be readable");
            assert_eq!(
                background_atlas, "UI-Background-Rock-Brown",
                "AchievementFrame background should use its current atlas"
            );
        }
        let categories_bg = texture_path(env, "AchievementFrameCategoriesBG");
        let expected_categories_bg = if cfg!(feature = "client-wrath") {
            r"Interface\AchievementFrame\UI-Achievement-AchievementBackground"
        } else {
            r"Interface\AchievementFrame\UI-Achievement-Parchment"
        };
        assert_eq!(
            categories_bg, expected_categories_bg,
            "Achievement categories texture should match its native runtime skin"
        );

        let header = if named_regions {
            "AchievementFrameHeaderLeft"
        } else {
            "AchievementFrame.Header.Left"
        };
        let header_left = texture_path(env, header);
        assert_eq!(
            header_left, r"Interface\AchievementFrame\UI-Achievement-Header",
            "Achievement header texture should be assigned"
        );
    });
}

#[cfg(feature = "retail-12-1-0")]
#[test]
fn micro_menu_ej_button_loads_and_opens_panel() {
    let code = r#"
        local loaded, finished = C_AddOns.IsAddOnLoaded('Blizzard_EncounterJournal')
        assert(not loaded and not finished, 'journal must remain on demand before click')
        assert(not EncounterJournal, 'startup must not create the full journal')
        local button = assert(EJMicroButton, 'journal micro button must exist')
        local onClick = assert(button:GetScript('OnClick'), 'journal OnClick must exist')
        onClick(button, 'LeftButton', false)
        assert(EncounterJournal and EncounterJournal:IsShown(), 'journal must open on click')
        loaded, finished = C_AddOns.IsAddOnLoaded('Blizzard_EncounterJournal')
        assert(loaded and finished, 'click must complete the on-demand load')
        onClick(button, 'LeftButton', false)
        assert(not EncounterJournal:IsShown(), 'second click must close the journal')
        print('MICRO_MENU_EJ_CLICK_COMPLETE')
    "#;
    let output = bounded_process::output(
        90,
        std::process::Command::new(env!("CARGO_BIN_EXE_wow-sim"))
            .args([
                "--no-addons",
                "--no-saved-vars",
                "--exec-lua",
                code,
                "lua-errors",
            ])
            .current_dir(env!("WOW_UI_SIM_TEST_SOURCE_ROOT")),
    )
    .expect("run journal click through normal startup without injected bootstrap helpers");
    let stdout = String::from_utf8(output.stdout).expect("UTF-8 journal click output");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "{stdout}\n{stderr}");
    let json = stdout
        .strip_prefix("MICRO_MENU_EJ_CLICK_COMPLETE\n")
        .unwrap_or_else(|| panic!("journal click did not complete: {stdout}\n{stderr}"));
    let errors: Vec<serde_json::Value> = serde_json::from_str(json).expect("Lua-error JSON");
    assert!(
        errors.is_empty(),
        "journal click recorded Lua errors: {errors:?}"
    );
}

prefork_full_ui_case! {
fn game_menu_buttons_display_text(env: &WowLuaEnv) {
    // MainMenuMicroButtonMixin:OnClick acts only when IsMouseOver() is true
    // (MainMenuBarMicroButtons.lua:1844-1845), as the sibling click tests seed.
    env.exec("A_Admin.SetMouseOverFrame(MainMenuMicroButton)")
        .expect("mouse-over fixture should select MainMenuMicroButton");
    click_button(&env, "MainMenuMicroButton").expect("MainMenuMicroButton click failed");
    assert!(
        frame_is_shown(&env, "GameMenuFrame"),
        "GameMenuFrame should be shown"
    );

    // Collect text from all active buttons in the game menu's button pool
    env.exec(
        r#"
        __button_texts = {}
        for button in GameMenuFrame.buttonPool:EnumerateActive() do
            table.insert(__button_texts, button:GetText() or "")
        end
        "#,
    )
    .expect("Failed to enumerate game menu buttons");
    let button_texts = common::drain_string_table(&env, "__button_texts");

    assert!(
        !button_texts.is_empty(),
        "GameMenuFrame should have at least one button"
    );

    // Every button must have non-empty text
    for (i, text) in button_texts.iter().enumerate() {
        assert!(
            !text.is_empty(),
            "Game menu button {} has empty text",
            i + 1
        );
    }

    // These buttons should always appear (not conditional on features)
    let expected = [
        "Options",
        "AddOns",
        "Support",
        "Macros",
        "Log Out",
        "Exit Game",
        "Return to Game",
    ];
    for label in &expected {
        assert!(
            button_texts.iter().any(|t| t == label),
            "Expected game menu button '{}' not found. Got: {:?}",
            label,
            button_texts
        );
    }
}
}

#[test]
fn micro_menu_guild_button_loads_and_opens_panel() {
    with_grouped_micro_menu(|env| {
        if cfg!(feature = "client-wrath") {
            // Without a guild the tab does nothing (`FrameXML/FriendsFrame.lua:1435`).
            env.exec(r#"A_Admin.JoinGuild("Test Guild", "Member", 2)"#)
                .expect("supply a guild");
            click_button(env, "SocialsMicroButton").expect("native social panel click");
            env.exec("FriendsFrameTab3:Click()")
                .expect("native guild tab click");
            assert!(frame_is_shown(env, "GuildFrame"));
            return;
        }
        // `useClassicGuildUI` 1 replaces the guild button with the socials button
        // (`Classic/MainMenuBarMicroButtons.lua:348,446`).
        if cfg!(any(feature = "client-era", feature = "client-anniversary")) {
            assert!(!frame_is_shown(env, "GuildMicroButton"));
            assert!(frame_is_shown(env, "SocialsMicroButton"));
            click_button(env, "SocialsMicroButton").expect("socials button click");
            env.exec(
                r#"
                assert(FriendsFrame:IsShown(), "the socials button opens the friends panel")
                assert(FriendsFrameTab3:IsShown(), "the guild tab is available")
                FriendsFrameTab3:Click()
                assert(PanelTemplates_GetSelectedTab(FriendsFrame) == FRIEND_TAB_GUILD)
                assert(GuildFrame:IsVisible(), "the guild tab shows the guild frame")
                assert(not (CommunitiesFrame and CommunitiesFrame:IsShown()))
                "#,
            )
            .unwrap();
            return;
        }
        // Click may error in post-show setup; we only care that the frame exists
        let _ = click_button(env, "GuildMicroButton");
        assert!(
            frame_exists(env, "CommunitiesFrame"),
            "CommunitiesFrame should exist after clicking GuildMicroButton"
        );
    });
}

#[test]
fn main_menu_performance_bar_uses_seeded_network_stats() {
    with_grouped_micro_menu(|env| {
        if cfg!(feature = "client-wrath") {
            env.exec(
                r#"
            MainMenuMicroButton.updateInterval = 0
            local onUpdate = assert(MainMenuMicroButton:GetScript("OnUpdate"))
            onUpdate(MainMenuMicroButton, 0)
            local r, g, b = MainMenuBarPerformanceBar:GetVertexColor()
            assert(r == 0 and g == 1 and b == 0, "native latency bar must stay green")
        "#,
            )
            .unwrap();
            return;
        }
        // Blizzard_MicroMenu/Classic/MainMenuBarMicroButtons.lua:1008-1028.
        if wow_ui_sim::client_profile::ACTIVE.is_classic() {
            env.exec(
                r#"
            MainMenuMicroButton.updateInterval = 0
            MainMenuMicroButton:OnUpdate(0)
            local r, g, b = MainMenuMicroButton.PerformanceIndicator:GetVertexColor()
            assert(r == 0 and g == 1 and b == 0, "low latency must colour the indicator green")
        "#,
            )
            .unwrap();
            return;
        }
        let result: String = env
            .eval(
                r#"
            local loaded, reason = C_AddOns.LoadAddOn("Blizzard_PerformanceBar")
            if not loaded then
                return "load_failed:" .. tostring(reason)
            end
            if not MainMenuBarPerformanceBarFrame_OnEnter then
                return "missing_performance_bar_tooltip"
            end
            if not MainMenuMicroButton or not MainMenuMicroButton.MainMenuBarPerformanceBar then
                return "missing_main_menu_performance_bar"
            end

            MainMenuMicroButton.updateInterval = 0
            MainMenuMicroButton:OnUpdate(0)

            local r, g, b = MainMenuMicroButton.MainMenuBarPerformanceBar:GetVertexColor()
            if math.abs(r - 0) > 0.001 or math.abs(g - 1) > 0.001 or math.abs(b - 0) > 0.001 then
                return string.format("bar_color=%.3f,%.3f,%.3f", r or -1, g or -1, b or -1)
            end

            return "ok"
            "#,
            )
            .unwrap();
        assert_eq!(
            result, "ok",
            "Main menu performance bar should use seeded latency values and stay green for low latency: {result}"
        );
    });
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn load_performance_bar_tooltip(env: &WowLuaEnv) {
    env.exec(
        r#"
        local loaded, reason = C_AddOns.LoadAddOn("Blizzard_PerformanceBar")
        assert(loaded, "load original PerformanceBar.lua: " .. tostring(reason))
        assert(type(MainMenuBarPerformanceBarFrame_OnEnter) == "function",
            "original performance tooltip handler must be loaded")
        A_Admin.SetNetStats(128, 256, 47, 89)
        "#,
    )
    .expect("original PerformanceBar tooltip should load");
}

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wrath")))]
#[test]
fn performance_bar_queries_do_not_follow_the_net_stats() {
    let env = WowLuaEnv::new().expect("lua env should initialize");
    env.exec("A_Admin.SetNetStats(128, 256, 47, 89)")
        .expect("seed network stats");
    let values: (f64, f64, f64) = env
        .eval("return GetAvailableBandwidth(), GetProtocolTypes()")
        .expect("the getters should return values");
    assert_eq!(values, (0.0, 0.0, 0.0));
}

#[cfg(feature = "client-wowforever")]
#[test]
fn performance_bar_tooltip_displays_supplied_metrics() {
    with_grouped_micro_menu(|env| {
        let default_fps: f64 = env.eval("return GetFramerate()").expect("GetFramerate");
        assert_eq!(default_fps, 60.0);
        load_performance_bar_tooltip(env);
        let shown: bool = env
            .eval(
                r#"
            local ok, message = pcall(A_Admin.SetAddOnUsage, "MissingPerformanceAddon", 1, 2)
            assert(not ok and tostring(message):find("MissingPerformanceAddon", 1, true),
                "unknown addon usage input must fail with its addon name")
            A_Admin.SetFramerate(48.5)
            A_Admin.SetAddOnUsage("Blizzard_MicroMenu", 240, 7)
            A_Admin.SetAddOnUsage("Blizzard_UIParent", 80, 2)
            GameTooltip:Hide()
            MainMenuBarPerformanceBarFrame_OnEnter(MainMenuMicroButton.MainMenuBarPerformanceBar)
            local fps = string.format(MAINMENUBAR_FPS_LABEL, 48.5)
            local fpsFound, first, second
            for index = 1, GameTooltip:NumLines() do
                local line = _G["GameTooltipTextLeft" .. index]
                local text = line and line:GetText() or ""
                if text == fps then fpsFound = true end
                if text:find("Blizzard_MicroMenu", 1, true) then first = index end
                if text:find("Blizzard_UIParent", 1, true) then second = index end
            end
            return fpsFound and first and second and first < second
        "#,
            )
            .expect("original PerformanceBar tooltip should display supplied metrics");
        assert!(
            shown,
            "original PerformanceBar tooltip must use both supplied values"
        );
    });
}

#[cfg(all(feature = "client-retail", feature = "retail-12-1-5"))]
const PERFORMANCE_BAR_TOOLTIP_ASSERTIONS: &str = r##"
    local function capture_results(...)
        return select('#', ...), ...
    end
    local function has_tooltip_line(expected)
        for index = 1, GameTooltip:NumLines() do
            local line = _G["GameTooltipTextLeft" .. index]
            if line and line:GetText() == expected then return true end
        end
        return false
    end
    GameTooltip:Hide()
    MainMenuBarPerformanceBarFrame_OnEnter(MainMenuMicroButton.MainMenuBarPerformanceBar)
    local labels = { [0] = UNKNOWN, "TCP", "UDP" }
    local protocol = string.format(MAINMENUBAR_COMMUNICATION_PROTOCOL_LABEL,
        labels[__expected_protocol_home], labels[__expected_protocol_world])
    local bandwidth = string.format(MAINMENUBAR_BANDWIDTH_LABEL, 0)
    assert(has_tooltip_line(protocol), "original tooltip protocol row: " .. protocol)
    assert(has_tooltip_line(bandwidth), "original tooltip bandwidth row must show zero")
    local ok, message = pcall(A_Admin.SetAddOnUsage, "MissingPerformanceAddon", 1, 2)
    assert(not ok and tostring(message):find("MissingPerformanceAddon", 1, true),
        "unknown addon usage input must fail with its addon name")
    A_Admin.SetFramerate(48.5)
    local oldMemory = GetAddOnMemoryUsage("Blizzard_MicroMenu")
    A_Admin.SetAddOnUsage("Blizzard_MicroMenu", 240, 7)
    A_Admin.SetAddOnUsage("Blizzard_UIParent", 80, 2)
    assert(GetAddOnMemoryUsage("Blizzard_MicroMenu") == oldMemory,
        "memory getter must keep the old snapshot until update")
    assert(select("#", UpdateAddOnMemoryUsage()) == 0,
        "UpdateAddOnMemoryUsage must return no values")
    assert(GetAddOnMemoryUsage("Blizzard_MicroMenu") == 240,
        "memory update must publish supplied sample")
    assert(GetAddOnCPUUsage("Blizzard_MicroMenu") == 0,
        "CPU getter must keep the old snapshot until update")
    assert(select("#", UpdateAddOnCPUUsage()) == 0,
        "UpdateAddOnCPUUsage must return no values")
    assert(GetAddOnCPUUsage("Blizzard_MicroMenu") == 7,
        "CPU update must publish supplied sample")
    assert(select("#", ResetCPUUsage()) == 0 and GetAddOnCPUUsage("Blizzard_MicroMenu") == 0,
        "CPU reset must clear the supplied addon sample")
    GameTooltip:Hide()
    MainMenuBarPerformanceBarFrame_OnEnter(MainMenuMicroButton.MainMenuBarPerformanceBar)
    local first, second
    for index = 1, GameTooltip:NumLines() do
        local line = _G["GameTooltipTextLeft" .. index]
        local text = line and line:GetText() or ""
        if text:find("Blizzard_MicroMenu", 1, true) then first = index end
        if text:find("Blizzard_UIParent", 1, true) then second = index end
    end
    assert(has_tooltip_line(string.format(MAINMENUBAR_FPS_LABEL, 48.5)),
        "original PerformanceBar tooltip must display the supplied framerate")
    assert(first and second and first < second,
        "original PerformanceBar tooltip must order addons by supplied memory usage")
    local count, home, world = capture_results(GetProtocolTypes())
    assert(count == 2 and type(home) == "number" and type(world) == "number"
        and home == __expected_protocol_home and world == __expected_protocol_world,
        "GetProtocolTypes must return exactly the supplied numeric pair")
    local bandwidth_count, available = capture_results(GetAvailableBandwidth())
    assert(bandwidth_count == 1 and type(available) == "number" and available == 0,
        "GetAvailableBandwidth must return exactly one numeric zero")
    return "ok"
    "##;

#[cfg(all(feature = "client-retail", feature = "retail-12-1-5"))]
fn assert_performance_bar_tooltip_consumer(env: &WowLuaEnv) {
    let result: String = env
        .eval(PERFORMANCE_BAR_TOOLTIP_ASSERTIONS)
        .expect("original PerformanceBar tooltip should consume supplied native values");
    assert_eq!(result, "ok");
}

#[cfg(all(feature = "client-retail", feature = "retail-12-1-5"))]
fn check_performance_bar_tooltip(env: &WowLuaEnv, input: Option<PerformanceProtocolTypes>) {
    env.state().borrow_mut().performance_bar_protocol_types = input;
    let (home, world) = input.map_or((0, 0), |pair| (pair.home.value(), pair.world.value()));
    env.exec(&format!(
        "__expected_protocol_home = {home}; __expected_protocol_world = {world}"
    ))
    .expect("set expected protocol codes");
    assert_performance_bar_tooltip_consumer(env);
}

#[cfg(all(feature = "client-retail", feature = "retail-12-1-5"))]
#[test]
fn performance_bar_tooltip_uses_supplied_protocols_and_zero_bandwidth() {
    with_grouped_micro_menu(|env| {
        let default_fps: f64 = env.eval("return GetFramerate()").expect("GetFramerate");
        assert_eq!(default_fps, 60.0);
        load_performance_bar_tooltip(env);
        check_performance_bar_tooltip(
            env,
            Some(PerformanceProtocolTypes {
                home: ProtocolCode::One,
                world: ProtocolCode::Two,
            }),
        );
        check_performance_bar_tooltip(
            env,
            Some(PerformanceProtocolTypes {
                home: ProtocolCode::Two,
                world: ProtocolCode::One,
            }),
        );
        check_performance_bar_tooltip(env, None);
    });
}

fn load_micro_menu_fixture_addons(env: &WowLuaEnv) {
    let ui = blizzard_ui_dir();
    for name in BLIZZARD_ADDONS {
        let addon_dir = ui.join(name);
        let toc_path = find_toc_file(&addon_dir)
            .unwrap_or_else(|| panic!("active retail TOC for {name} must resolve"));
        load_addon(&env.loader_env(), &toc_path)
            .unwrap_or_else(|error| panic!("[load {name}] FAILED: {error}"));
    }

    common::load_startup_addon_bootstrap(env, &ui, "Blizzard_PlayerSpells");
    common::panel_fixtures::load_panel_startup_publishers(env, &ui);
    install_professions_book_bootstrap(env, &ui);
    install_encounter_journal_bootstrap(env, &ui);
}

/// The micro buttons of Camelot without the Encounter Journal and Housing buttons, in menu order
/// (Blizzard_MicroMenu/Camelot/MicroMenuContainerOverrides.lua:2-18).
#[cfg(feature = "client-wowforever")]
const FOREVER_MICRO_BUTTONS: &str = r#"
    FOREVER_MICRO_BUTTONS = {
        "CharacterMicroButton", "ProfessionMicroButton", "SpellbookMicroButton",
        "TalentMicroButton", "LegacyMicroButton", "QuestLogMicroButton",
        "GuildMicroButton", "LFDMicroButton", "CollectionsMicroButton",
        "HelpMicroButton", "StoreMicroButton", "MainMenuMicroButton",
    }
"#;

/// Rules 42 and 102 of a live realm: docs/specs/game-rule-values.md.
#[cfg(feature = "client-wowforever")]
#[test]
fn forever_micro_menu_starts_without_the_journal_and_housing_buttons() {
    with_grouped_micro_menu(|env| {
        env.exec(FOREVER_MICRO_BUTTONS).unwrap();
        env.exec(
            r#"
            for _, button in ipairs({ EJMicroButton, HousingMicroButton }) do
                assert(button:GetParent() ~= MicroMenu, button:GetName() .. " in the menu")
                assert(button:GetNumPoints() == 0, button:GetName() .. " has a place")
            end
            assert(MicroMenu.numButtons == #FOREVER_MICRO_BUTTONS, MicroMenu.numButtons)
            for index, name in ipairs(FOREVER_MICRO_BUTTONS) do
                local button = _G[name]
                assert(button:GetParent() == MicroMenu, name .. " is not in the menu")
                assert(button.layoutIndex == index, name .. " at " .. tostring(button.layoutIndex))
            end
            "#,
        )
        .unwrap();
    });
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_micro_buttons_open_their_panels_without_lua_errors() {
    with_grouped_micro_menu(|env| {
        env.exec(FOREVER_MICRO_BUTTONS).unwrap();
        let errors: String = env
            .eval(
                r#"
                local current, errors, clicked = nil, {}, 0
                A_Admin.SetManualClock(100)
                seterrorhandler(function(message)
                    errors[#errors + 1] = current .. ": " .. tostring(message)
                end)
                for _, name in ipairs(FOREVER_MICRO_BUTTONS) do
                    local button = _G[name]
                    if button:IsVisible() and button:IsEnabled() then
                        current, clicked = name, clicked + 1
                        A_Admin.SetMouseOverFrame(button)
                        button:Click("LeftButton")
                        A_Admin.AdvanceTime(0.5)
                        CloseAllWindows()
                        A_Admin.AdvanceTime(0.5)
                    end
                end
                assert(clicked > 5, "clicked buttons: " .. clicked)
                return table.concat(errors, "\n")
                "#,
            )
            .unwrap();
        assert_eq!(errors, "");
    });
}

/// Camelot LegacyMicroButton (MainMenuBarMicroButtons.lua:1064-1073,1094-1102)
/// is disabled until Legacy renown is positive and then calls
/// `ToggleLegacySystemUI` (Blizzard_LegacySystem_Bootstrap.lua:7-21).
#[cfg(feature = "client-wowforever")]
#[test]
fn micro_menu_legacy_button_opens_legacy_system_with_supplied_renown() {
    with_grouped_micro_menu(|env| {
        let locked: (bool, bool) = env
            .eval("return LegacyMicroButton:IsEnabled(), LegacySystemFrame ~= nil")
            .unwrap();
        assert_eq!(
            locked,
            (false, false),
            "no Legacy renown: button disabled, UI not loaded"
        );
        env.exec("A_Admin.SetMajorFactionRenown(Constants.LegacyConsts.LEGACY_REWARD_TRACK_FACTION_ID, 2, 10)")
            .expect("supply Legacy renown");
        assert!(
            env.eval::<bool>("return LegacyMicroButton:IsEnabled()")
                .unwrap(),
            "renown change event should enable LegacyMicroButton"
        );
        click_button(env, "LegacyMicroButton").expect("LegacyMicroButton click failed");
        assert!(
            frame_is_shown(env, "LegacySystemFrame"),
            "LegacySystemFrame should be shown after clicking LegacyMicroButton"
        );
    });
}

#[cfg(all(feature = "client-retail", feature = "casc"))]
#[test]
fn professions_book_parchment_draws_above_inset_marble() {
    with_grouped_micro_menu(|env| {
        click_button(env, "ProfessionMicroButton").expect("open original professions book");
        assert!(frame_is_shown(env, "ProfessionsBookFrame"));
        let mut state = env.state().borrow_mut();
        let widgets = &state.widgets;
        let book = widgets.get_id_by_name("ProfessionsBookFrame").unwrap();
        let inset = widgets.get_id_by_name("ProfessionsBookFrameInset").unwrap();
        assert_eq!(
            widgets.get(book).unwrap().frame_level,
            widgets.get(inset).unwrap().frame_level
        );
        let marble = widgets.get(inset).unwrap().children_keys["Bg"];
        let pages = ["ProfessionsBookPage1", "ProfessionsBookPage2"]
            .map(|name| widgets.get_id_by_name(name).unwrap());
        let buckets = state.get_strata_buckets().unwrap();
        let position = |id| {
            buckets
                .iter()
                .flatten()
                .position(|&entry| entry == id)
                .unwrap()
        };
        for page in pages {
            assert!(
                position(marble) < position(page),
                "marble must draw below parchment page {page}"
            );
        }
    });
}

#[cfg(all(feature = "client-retail", feature = "casc"))]
#[test]
fn professions_book_pages_take_intrinsic_file_dimensions() {
    if !wow_ui_sim::texture::game_client_found() {
        return;
    }
    with_grouped_micro_menu(|env| {
        click_button(env, "ProfessionMicroButton").expect("open original professions book");
        env.exec(
            r#"
        assert(ProfessionsBookFrame:IsShown())
        local left, right = ProfessionsBookPage1, ProfessionsBookPage2
        for _, sample in ipairs({{left, 512}, {right, 32}}) do
            local page, expectedWidth = sample[1], sample[2]
            assert(page:IsVisible(), page:GetName() .. " must be visible")
            local _, _, width, height = page:GetRect()
            assert(width == expectedWidth and height == 512, page:GetName() .. " intrinsic rect")
        end
        assert(math.abs(right:GetLeft() - left:GetRight()) < 0.1, "pages must meet at seam")
    "#,
        )
        .unwrap();
    });
}
