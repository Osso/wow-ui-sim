//! Saved Edit Mode layouts after a restart, through the original manager and whole Game startup.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use std::path::Path;
use wow_ui_sim::edit_mode_store::EditModeStorage;
use wow_ui_sim::loader::{
    StartupAddonLoadKind, discover_blizzard_startup_addons_for_screen, load_startup_addon,
};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::saved_variables::SavedVariablesManager;
use wow_ui_sim::screen::ScreenKind;

fn load_and_dispatch_startup_addon(
    env: &WowLuaEnv,
    name: &str,
    toc: &Path,
    kind: StartupAddonLoadKind,
) -> Vec<String> {
    let result = load_startup_addon(&env.loader_env(), toc, kind, None)
        .unwrap_or_else(|error| panic!("whole Game startup load {name}: {error}"));
    for warning in &result.warnings {
        eprintln!("startup {name}: {warning}");
    }
    if kind == StartupAddonLoadKind::Full {
        env.fire_event_with_args("ADDON_LOADED", &[env.lua_string(name)])
            .unwrap_or_else(|error| panic!("startup ADDON_LOADED {name}: {error}"));
    }
    if name == "Blizzard_EnvironmentCleanup" {
        env.restore_post_cleanup_globals();
    }
    result.warnings
}

pub(crate) fn load_whole_game_ui(env: &WowLuaEnv) -> Vec<String> {
    let ui = wow_ui_sim::client_profile::blizzard_ui_addons_dir();
    env.set_screen_mode(ScreenKind::Game);
    env.state().borrow_mut().addon_base_paths = vec![ui.clone()];
    wow_ui_sim::xml::register_intrinsic_templates();
    let mut warnings = Vec::new();
    if let Some(toc) = wow_ui_sim::client_profile::blizzard_ui_framexml_toc() {
        warnings.extend(load_and_dispatch_startup_addon(
            env,
            "FrameXML",
            &toc,
            StartupAddonLoadKind::Full,
        ));
    }
    for addon in discover_blizzard_startup_addons_for_screen(&ui, ScreenKind::Game) {
        warnings.extend(load_and_dispatch_startup_addon(
            env,
            &addon.name,
            &addon.toc_path,
            addon.kind,
        ));
    }
    env.sync_string_metatable_to_global_string();
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events(env);
    wow_ui_sim::startup::process_pending_timers(env);
    wow_ui_sim::startup::fire_one_on_update_tick(env);
    warnings
}

/// A game session that reads and writes the simulator copies in `root`.
fn start_saving_session(root: &Path) -> (WowLuaEnv, Option<SavedVariablesManager>) {
    let env = WowLuaEnv::new().expect("fresh environment");
    env.state().borrow_mut().player.active_spec_index = 1;
    let mut manager = SavedVariablesManager::with_storage_dir(root.join("local-sv"));
    manager.set_edit_mode_storage(EditModeStorage::ReadWrite);
    env.loader_env()
        .with_state(|state| manager.load_edit_mode_cache(state))
        .expect("load the Edit Mode copies");
    load_whole_game_ui(&env);
    (env, Some(manager))
}

const OPEN_NEW_LAYOUT_LUA: &str = r#"
    ShowUIPanel(EditModeManagerFrame)
    local layout = EditModePresetLayoutManager:GetCopyOfPresetLayouts()[Constants.EditModeLayoutConsts.EditModeDefaultLayout + 1]
    local function change(system, index, values, point, x, y)
        for _, info in ipairs(layout.systems) do
            if info.system == system and info.systemIndex == index then
                for _, row in ipairs(info.settings) do row.value = values[row.setting] or row.value end
                if point then
                    info.isInDefaultPosition = false
                    info.anchorInfo = { point = point, relativeTo = "UIParent", relativePoint = point,
                        offsetX = x, offsetY = y }
                end
            end
        end
    end
"#;
const SAVE_NEW_LAYOUT_LUA: &str = r#"
    EditModeManagerFrame:MakeNewLayout(layout, Enum.EditModeLayoutType.Account, "Changed", false)
"#;

/// Read `before` in a first session, save a layout there with the original manager, close the
/// session and start again.
fn save_layout_and_restart<T>(
    changes: &str,
    before: impl FnOnce(&WowLuaEnv) -> T,
) -> (T, WowLuaEnv) {
    let root = tempfile::tempdir().expect("isolated storage");
    let (mut env, mut manager) = start_saving_session(root.path());
    let before = before(&env);
    env.exec(&format!(
        "{OPEN_NEW_LAYOUT_LUA}{changes}{SAVE_NEW_LAYOUT_LUA}"
    ))
    .expect("save the layout with the original manager");
    env.finalize_session(&mut manager)
        .expect("close the session");
    drop(env);

    let (env, _manager) = start_saving_session(root.path());
    wow_ui_sim::startup::run_extra_update_ticks(&env, 3);
    env.exec("assert(EditModeManagerFrame:GetActiveLayoutInfo().layoutName == 'Changed')")
        .expect("the saved layout is active");
    (before, env)
}

/// Anchor and size of a frame that has one anchor.
fn place_and_size(env: &WowLuaEnv, frame: &str) -> String {
    env.eval(&format!(
        r#"
        local frame = {frame}
        local point, relative, relativePoint, x, y = frame:GetPoint(1)
        return ("%d %s %s %s %g %g %gx%g"):format(frame:GetNumPoints(), point, relative:GetName(),
            relativePoint, x, y, frame:GetWidth(), frame:GetHeight())
        "#
    ))
    .expect("read place and size")
}

/// Main bar in the default preset. Retail and PTR center the row of 562 on
/// MAIN_ACTION_BAR_OFFSET_X; the others take the place itself: Camelot constants on Forever,
/// Classic/EditModePresetLayouts.lua on Mists, Era and Anniversary.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
const DEFAULT_MAIN_BAR: &str = "1 BOTTOMLEFT UIParent BOTTOM -281 45 562x45";
#[cfg(feature = "client-wowforever")]
const DEFAULT_MAIN_BAR: &str = "1 BOTTOMRIGHT MicroMenuContainer BOTTOMLEFT -4.5 -4 562x45";
#[cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
const DEFAULT_MAIN_BAR: &str = "1 BOTTOMLEFT MainMenuBarArtFrame BOTTOMLEFT 8 4 498x36";

fn default_places(env: &WowLuaEnv) -> Vec<String> {
    wow_ui_sim::startup::run_extra_update_ticks(env, 3);
    ["MainActionBar", "StanceBar", "ChatFrame1"]
        .map(|frame| place_and_size(env, frame))
        .to_vec()
}

/// Only the party frames change, so the other systems stay in their default position.
#[test]
fn default_places_survive_a_restart_with_a_saved_layout() {
    test_timeout! {
        let (before, env) = save_layout_and_restart(r#"
            change(Enum.EditModeSystem.UnitFrame, Enum.EditModeUnitFrameSystemIndices.Party, {
                [Enum.EditModeUnitFrameSetting.UseRaidStylePartyFrames] = 1,
            })
        "#, default_places);
        assert_eq!(default_places(&env), before);
        assert_eq!(before[0], DEFAULT_MAIN_BAR);
    }
}

/// Vendor `GetDefaultAnchor` reads the Classic preset (Classic/EditModePresetLayouts.lua).
#[cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn default_anchors_come_from_the_classic_preset() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("fresh environment");
        load_whole_game_ui(&env);
        env.exec(r#"
            local anchor = EditModeManagerFrame:GetDefaultAnchor(PlayerFrame)
            assert(anchor.point == "TOPLEFT" and anchor.offsetX == -1 and anchor.offsetY == 0)
        "#).expect("the default place of PlayerFrame in the Classic preset");
    }
}

/// Mainline/EditModeManagerOverrides.lua:58-64 on Retail, PTR and Forever.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
const ACTION_BAR_LIMITS_LUA: &str = r#"
    assert(MinimapCluster:IsInDefaultPosition())
    assert(EditModeManagerFrame:GetRightActionBarTopLimit() == MinimapCluster:GetBottom() - 10)
    assert(EditModeManagerFrame:GetRightActionBarBottomLimit() == MicroButtonAndBagsBar:GetTop() + 24)
"#;
/// Classic/EditModeManagerOverrides.lua:71-77 on Mists, Era and Anniversary.
#[cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
const ACTION_BAR_LIMITS_LUA: &str = r#"
    assert(EditModeManagerFrame:GetRightActionBarTopLimit() == UIParent:GetTop())
    assert(EditModeManagerFrame:GetRightActionBarBottomLimit() == UIParent:GetBottom())
"#;

#[test]
fn right_action_bars_use_the_vendor_limits() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("fresh environment");
        load_whole_game_ui(&env);
        env.exec(ACTION_BAR_LIMITS_LUA).expect("the limits of the client");
    }
}

/// EditModeSystemMixin:SetPointOverride moves the frame and keeps one anchor.
#[test]
fn a_system_frame_moves_through_its_vendor_set_point() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("fresh environment");
        load_whole_game_ui(&env);
        env.exec(r#"
            assert(PlayerFrame.SetPoint == PlayerFrame.SetPointOverride, "the vendor function is replaced")
            for side, edge in pairs({ LEFT = "GetLeft", RIGHT = "GetRight" }) do
                PlayerFrame:ClearAllPoints()
                PlayerFrame:SetPoint(side, UIParent, side, 0, 0)
                assert(PlayerFrame:GetNumPoints() == 1, "one anchor")
                assert(math.abs(PlayerFrame[edge](PlayerFrame) - UIParent[edge](UIParent)) < 0.01, side)
            end
        "#).expect("the place that the vendor function sets");
    }
}

/// PlayerFrame.lua sets the unit of the bar; ApplySystemAnchor leaves it.
#[test]
fn the_player_health_bar_keeps_its_unit_after_startup() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("fresh environment");
        load_whole_game_ui(&env);
        env.exec(r#"
            local bar = PlayerFrame_GetHealthBar()
            assert(bar.unit == "player", "unit " .. tostring(bar.unit))
            local _, most = bar:GetMinMaxValues()
            assert(most == UnitHealthMax("player") and bar:GetValue() == UnitHealth("player"))
        "#).expect("the live health of the player");
    }
}

const EDIT_AND_SAVE_LUA: &str = r#"
    local manager = EditModeManagerFrame
    local function selections()
        local shown = 0
        for _, frame in ipairs(manager.registeredSystemFrames) do
            if frame.Selection and frame.Selection:IsShown() then shown = shown + 1 end
        end
        return shown
    end
    assert(manager.EnterEditMode == EditModeManagerFrameMixin.EnterEditMode, "enter is replaced")
    assert(manager.ExitEditMode == EditModeManagerFrameMixin.ExitEditMode, "exit is replaced")
    ShowUIPanel(manager)
    assert(manager:IsEditModeActive() and selections() > 0, "Edit Mode is open")
    local layout = EditModePresetLayoutManager:GetCopyOfPresetLayouts()[Constants.EditModeLayoutConsts.EditModeDefaultLayout + 1]
    manager:MakeNewLayout(layout, Enum.EditModeLayoutType.Account, "Changed", false)
    manager:OnSystemSettingChange(MainActionBar, Enum.EditModeActionBarSetting.NumRows, 2)
    assert(MainActionBar.numRows == 2 and manager:HasActiveChanges(), "the change is live")
    manager.SaveChangesButton:Click()
    assert(not manager:HasActiveChanges(), "the change is saved")
    HideUIPanel(manager)
    assert(not manager:IsEditModeActive() and selections() == 0, "Edit Mode is closed")
    assert(MainActionBar.numRows == 2, "the change stays after the exit")
"#;

/// Enter, change, save and exit with the vendor functions of the manager.
#[test]
fn an_edit_mode_session_saves_its_change_for_the_next_start() {
    test_timeout! {
        let root = tempfile::tempdir().expect("isolated storage");
        let (mut env, mut manager) = start_saving_session(root.path());
        env.exec(EDIT_AND_SAVE_LUA).expect("one Edit Mode session");
        env.finalize_session(&mut manager).expect("close the session");
        drop(env);

        let (env, _manager) = start_saving_session(root.path());
        env.exec(r#"
            assert(EditModeManagerFrame:GetActiveLayoutInfo().layoutName == "Changed")
            assert(MainActionBar.numRows == 2, "rows " .. tostring(MainActionBar.numRows))
        "#).expect("the saved change is live after the restart");
    }
}

/// A saved place says nothing about visibility: StatusTrackingManager decides it.
#[test]
fn a_moved_status_tracking_bar_stays_shown_after_a_restart() {
    test_timeout! {
        let is_shown = |env: &WowLuaEnv| -> bool {
            // With the XP bar hidden at the level cap, the watched faction fills the container.
            crate::common::supply_watched_reputation(env);
            env.eval("return MainStatusTrackingBarContainer:IsShown()").expect("read visibility")
        };
        let (before, env) = save_layout_and_restart(r#"
            change(Enum.EditModeSystem.StatusTrackingBar,
                Enum.EditModeStatusTrackingBarSystemIndices.StatusTrackingBar1, {}, "CENTER", 0, 200)
        "#, is_shown);
        assert!(before && is_shown(&env), "the bar is shown before and after the restart");
        let place = place_and_size(&env, "MainStatusTrackingBarContainer");
        assert!(place.starts_with("1 CENTER UIParent CENTER 0 200 "), "{place}");
    }
}

/// Native login order (Mists and Retail): the form list follows world entry, and only a
/// character with forms gets it.
#[test]
fn the_login_sends_a_form_list_after_world_entry() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("fresh environment");
        env.exec(r#"
            LoginOrder = {}
            local recorder = CreateFrame("Frame")
            recorder:RegisterEvent("PLAYER_ENTERING_WORLD")
            recorder:RegisterEvent("UPDATE_SHAPESHIFT_FORMS")
            recorder:SetScript("OnEvent", function(_, event) table.insert(LoginOrder, event) end)
        "#).expect("record the login events");
        load_whole_game_ui(&env);
        env.exec(r#"
            local expected = "PLAYER_ENTERING_WORLD"
            if GetNumShapeshiftForms() > 0 then expected = expected .. " UPDATE_SHAPESHIFT_FORMS" end
            local order = table.concat(LoginOrder, " ")
            assert(order == expected, order)
        "#).expect("the login order");
    }
}

/// INFERRED native result when the layouts are there before world entry and the character
/// is in no form: `numForms` is still nil, `StanceBarOverrides.lua:14` stops the vendor
/// update before the icon padding, and no later login event runs it again. Three buttons
/// of 30 and two gaps of 2.
#[cfg(feature = "client-mists")]
#[test]
fn the_stance_bar_keeps_its_first_padding_in_the_login_order() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("fresh environment");
        load_whole_game_ui(&env);
        env.fire_event("UPDATE_SHAPESHIFT_FORMS").expect("the forms arrive after world entry");
        env.exec(r#"
            assert(StanceBar.numForms == 3 and StanceBar.buttonPadding == 2)
            assert(StanceBar:GetWidth() == 94, "width " .. StanceBar:GetWidth())
        "#).expect("the vendor result of the login order");
    }
}

/// Changed sizes with the values of the Modern preset.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
mod modern_preset {
    use super::*;

    fn restart_with_saved_layout(changes: &str) -> WowLuaEnv {
        save_layout_and_restart(changes, |_| ()).1
    }

    #[test]
    fn saved_chat_place_and_size_survive_a_restart() {
        test_timeout! {
            let env = restart_with_saved_layout(r#"
            local chat = Enum.EditModeChatFrameSetting
            change(Enum.EditModeSystem.ChatFrame, nil, {
                [chat.WidthHundreds] = 5, [chat.WidthTensAndOnes] = 12,
                [chat.HeightHundreds] = 2, [chat.HeightTensAndOnes] = 34,
            }, "BOTTOMLEFT", 300, 400)
        "#);
            assert_eq!(place_and_size(&env, "ChatFrame1"), "1 BOTTOMLEFT UIParent BOTTOMLEFT 300 400 512x234");
        }
    }

    /// Two rows of six 45x45 buttons with padding 2 are 280x92; 150% gives 420x138.
    #[test]
    fn saved_action_bar_rows_and_icon_size_survive_a_restart() {
        test_timeout! {
            let env = restart_with_saved_layout(r#"
            local bar = Enum.EditModeActionBarSetting
            change(Enum.EditModeSystem.ActionBar, Enum.EditModeActionBarSystemIndices.MainBar,
                { [bar.NumRows] = 2, [bar.IconSize] = 10 }, "CENTER", 100, 50)
        "#);
            assert_eq!(place_and_size(&env, "MainActionBar"), "1 CENTER UIParent CENTER 100 50 420x138");
            env.exec(r#"
            local first, last = MainActionBarButtonContainer1, MainActionBarButtonContainer12
            assert(MainActionBar:GetScale() == 1 and first:GetScale() == 1.5)
            assert(math.abs(first:GetLeft() * 1.5 - MainActionBar:GetLeft()) < 0.1, "first button")
            assert(math.abs(last:GetRight() * 1.5 - MainActionBar:GetRight()) < 0.1, "last button")
            assert(math.abs(last:GetTop() * 1.5 - MainActionBar:GetTop()) < 0.1, "second row")
        "#).expect("the buttons fill the bar");
        }
    }

    /// Five members of 120x56 below the title of 14, and PartyFrame with 2 more on each side.
    #[test]
    fn saved_raid_style_party_size_survives_a_restart() {
        test_timeout! {
            let env = restart_with_saved_layout(r#"
            local unit = Enum.EditModeUnitFrameSetting
            change(Enum.EditModeSystem.UnitFrame, Enum.EditModeUnitFrameSystemIndices.Party, {
                [unit.UseRaidStylePartyFrames] = 1, [unit.FrameWidth] = 48, [unit.FrameHeight] = 20,
            })
        "#);
            let read_size = |frame: &str| -> String {
                env.eval(&format!("return ('%gx%g'):format({frame}:GetSize())")).expect("read size")
            };
            assert_eq!(read_size("CompactPartyFrameMember1"), "120x56");
            assert_eq!(read_size("CompactPartyFrame"), "120x294");
            assert_eq!(read_size("PartyFrame"), "124x296");
            assert_eq!(place_and_size(&env, "MainActionBar"), DEFAULT_MAIN_BAR);
            #[cfg(feature = "client-wowforever")]
            env.exec("assert(StanceBar:IsShown() and select(4, StanceBar:GetPoint(1)) == BOTTOM_ACTION_BAR_DEFAULT_OFFSET_X)")
                .expect("the stance bar has the indent of the preset");
            env.exec("A_Admin.SetPartySize(2) A_Admin.FireEvent('GROUP_ROSTER_UPDATE')")
                .expect("two members leave");
            wow_ui_sim::startup::run_extra_update_ticks(&env, 1);
            assert_eq!(read_size("CompactPartyFrame"), "120x182");
        }
    }
}
