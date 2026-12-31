//! Integration tests for GameMenuFrame.
//!
//! Verifies that GameMenuFrame exists, is hidden by default, creates its
//! buttons on Show (via InitButtons from MainMenuFrameMixin), lays them out
//! vertically, and lives in the DIALOG strata.

use crate::common::game_menu_fixture::setup_game_menu_env;
use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};

/// Enumerate native buttons without installing a pool or changing vendor frames.
fn menu_button_chunk(code: &str) -> String {
    let prefix = if cfg!(feature = "client-wrath") {
        r#"
        local menu_options_label = VIDEOOPTIONS_MENU
        local function menu_button_index(_, index) return index end
        local function menu_buttons()
            local buttons = {
                GameMenuButtonOptions, GameMenuButtonSoundOptions,
                GameMenuButtonUIOptions, GameMenuButtonKeybindings,
                GameMenuButtonMacros, GameMenuButtonLogout,
                GameMenuButtonQuit, GameMenuButtonContinue,
            }
            local index = 0
            return function()
                index = index + 1
                return buttons[index]
            end
        end
        "#
    } else {
        r#"
        local menu_options_label = "Options"
        local function menu_button_index(button) return button.layoutIndex end
        local function menu_buttons()
            return GameMenuFrame.buttonPool:EnumerateActive()
        end
        "#
    };
    format!("{prefix}\n{code}")
}

// ── Existence ───────────────────────────────────────────────────────────────

#[test]
fn test_game_menu_frame_exists() {
    test_timeout! {
        let env = setup_game_menu_env();
        let exists: bool = env.eval("return GameMenuFrame ~= nil").unwrap();
        assert!(exists, "GameMenuFrame should exist as a global");

        let obj_type: String = env.eval("return GameMenuFrame:GetObjectType()").unwrap();
        assert_eq!(obj_type, "Frame");

        let is_shown: bool = env.eval("return GameMenuFrame:IsShown()").unwrap();
        assert!(!is_shown, "GameMenuFrame should be hidden by default");
    }
}

// ── Buttons created on Show ──────────────────────────────────────────────────

#[test]
fn test_game_menu_buttons_created_on_show() {
    test_timeout! {
        let env = setup_game_menu_env();

        // Before Show() the pool should be empty.
        let before: i32 = env
            .eval(&menu_button_chunk(r#"
                local n = 0
                for _ in menu_buttons() do
                    n = n + 1
                end
                return n
            "#))
            .unwrap();
        let expected_before = if cfg!(feature = "client-wrath") { 8 } else { 0 };
        assert_eq!(before, expected_before, "native static buttons or modern lazy pool before Show()");

        env.exec("GameMenuFrame:Show()").unwrap();

        // Collect button texts from the active pool entries.
        let texts: String = env
            .eval(&menu_button_chunk(r#"
                local found = {}
                for btn in menu_buttons() do
                    table.insert(found, btn:GetText() or "")
                end
                table.sort(found)
                return table.concat(found, "|")
            "#))
            .unwrap();

        // These localisation keys resolve to English strings in the simulator.
        // Verify the expected set is a subset of what was created.
        let expected: Vec<String> = if cfg!(feature = "client-wrath") {
            let labels: String = env.eval(r#"
                -- Native GameMenu OnShow calls VoiceChat_Toggle, selecting VOICE_SOUND
                -- when the fixture's server and client voice capabilities are disabled.
                assert(not IsVoiceChatEnabled() and not IsVoiceChatAllowedByServer())
                return table.concat({ VIDEOOPTIONS_MENU, VOICE_SOUND, UIOPTIONS_MENU,
                    MACROS, LOGOUT, EXIT_GAME, RETURN_TO_GAME }, "|")
            "#).unwrap();
            labels.split('|').map(str::to_owned).collect()
        } else {
            // Blizzard_GameMenu/Classic/GameMenuFrameOverrides.lua:2-5 returns LOGOUT, not LOG_OUT.
            let log_out = if cfg!(modern_retail_api) { "Log Out" } else { "Logout" };
            ["Options", "AddOns", "Support", "Macros", log_out, "Exit Game", "Return to Game"]
                .into_iter().map(str::to_owned).collect()
        };
        for label in &expected {
            assert!(
                texts.contains(label.as_str()),
                "Expected button '{label}' in pool; got: {texts}"
            );
        }

        // At minimum 8 buttons (the required set above and Edit Mode, Shop may be absent).
        let count: i32 = env
            .eval(&menu_button_chunk(r#"
                local n = 0
                for _ in menu_buttons() do n = n + 1 end
                return n
            "#))
            .unwrap();
        assert!(
            count >= 8,
            "Expected at least 8 active buttons after Show(), got {count}"
        );
    }
}

#[test]
fn test_game_menu_exit_button_requests_simulator_quit() {
    test_timeout! {
        let env = setup_game_menu_env();

        env.exec("GameMenuFrame:Show()").unwrap();

        let result: String = env
            .eval(&menu_button_chunk(r#"
                local quitButton
                for btn in menu_buttons() do
                    if btn:GetText() == EXIT_GAME then
                        quitButton = btn
                        break
                    end
                end
                if not quitButton then
                    return "missing-quit-button"
                end

                local onclick = quitButton:GetScript("OnClick")
                if type(onclick) ~= "function" then
                    return "missing-onclick"
                end

                local ok, err = pcall(onclick, quitButton, "LeftButton", false)
                if not ok then
                    return "onclick-error:" .. tostring(err)
                end

                return A_Admin.IsSimulatorExitRequested() and "quit-requested" or "quit-not-requested"
            "#))
            .unwrap();

        assert_eq!(result, "quit-requested");
    }
}

#[test]
fn test_game_menu_all_enabled_buttons_have_callable_callbacks() {
    test_timeout! {
        let env = setup_game_menu_env();

        env.exec("GameMenuFrame:Show()").unwrap();

        let result: String = env
            .eval(&menu_button_chunk(r#"
                local failures = {}
                for btn in menu_buttons() do
                    -- 12340 IsEnabled returns 1/0 and 0 is truthy in Lua.
                    if btn:IsEnabled() == true or btn:IsEnabled() == 1 then
                        local text = btn:GetText() or "<unnamed>"
                        local onclick = btn:GetScript("OnClick")
                        if type(onclick) ~= "function" then
                            table.insert(failures, text .. ":missing")
                        else
                            local ok, err = pcall(onclick, btn, "LeftButton", false)
                            if not ok then
                                table.insert(failures, text .. ":" .. tostring(err))
                            end
                        end
                    end
                end
                return table.concat(failures, "\n")
            "#))
            .unwrap();

        assert_eq!(result, "");
    }
}

#[test]
fn test_game_menu_macro_button_callback_is_callable() {
    test_timeout! {
        let env = setup_game_menu_env();

        env.exec("GameMenuFrame:Show()").unwrap();

        let result: String = env
            .eval(&menu_button_chunk(r#"
                local macroButton
                for btn in menu_buttons() do
                    if btn:GetText() == MACROS then
                        macroButton = btn
                        break
                    end
                end
                if not macroButton then
                    return "missing-macro-button"
                end

                local onclick = macroButton:GetScript("OnClick")
                if type(onclick) ~= "function" then
                    return "missing-onclick"
                end

                local ok, err = pcall(onclick, macroButton, "LeftButton", false)
                if not ok then
                    return "onclick-error:" .. tostring(err)
                end

                return type(MacroFrame) == "table" and MacroFrame:IsShown() and "macro-shown" or "macro-not-shown"
            "#))
            .unwrap();

        assert_eq!(result, "macro-shown");
    }
}

#[test]
fn test_game_menu_options_button_hitbox_matches_visual_center() {
    test_timeout! {
        let env = setup_game_menu_env();
        env.exec("GameMenuFrame:Show()").unwrap();

        let button_debug_name: String = env
            .eval(&menu_button_chunk(r#"
                for btn in menu_buttons() do
                    if btn:GetText() == menu_options_label then
                        return btn:GetDebugName()
                    end
                end
                return ""
            "#))
            .unwrap();
        let button_id: u64 = if cfg!(feature = "client-wrath") {
            env.state().borrow().widgets.get_id_by_name("GameMenuButtonOptions")
        } else { button_debug_name
            .rsplit_once(':')
            .and_then(|(_, id)| id.parse().ok()) }
            .unwrap_or_else(|| panic!("Options button debug name should end with an internal id, got {button_debug_name:?}"));

        let center = {
            let mut state = env.state().borrow_mut();
            state.ensure_layout_rects();
            let rect = state
                .widgets
                .get(button_id)
                .and_then(|frame| frame.layout_rect)
                .expect("Options game-menu button should have a resolved rect");
            let center = (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
            state.set_mouse_position(Some(center));
            state.hovered_frame = Some(button_id);
            center
        };

        let result: String = env
            .eval(&menu_button_chunk(r#"
                for btn in menu_buttons() do
                    if btn:GetText() == menu_options_label then
                        if not btn:IsMouseOver() then
                            return "not_mouse_over"
                        end
                        if not btn:IsMouseMotionFocus() then
                            return "not_mouse_motion_focus"
                        end
                        return "ok"
                    end
                end
                return "missing_options_button"
            "#))
            .unwrap();

        assert_eq!(
            result, "ok",
            "Options visual center should hit and hover its button at ({}, {}) for widget id {button_id}: {result}",
            center.0, center.1
        );
    }
}

// ── Vertical layout ──────────────────────────────────────────────────────────

#[test]
fn test_game_menu_button_positions_vertical_layout() {
    test_timeout! {
        let env = setup_game_menu_env();
        env.exec("GameMenuFrame:Show()").unwrap();

        // Trigger layout so GetTop()/GetBottom() are populated.
        {
            let mut state = env.state().borrow_mut();
            state.ensure_layout_rects();
        }

        // Collect (layoutIndex, top) for each active button and verify ordering.
        // In a VerticalLayoutFrame, higher layoutIndex means lower on screen
        // (smaller Top value in WoW's coordinate system where Y grows upward).
        let result: String = env
            .eval(&menu_button_chunk(r#"
                local buttons = {}
                for btn in menu_buttons() do
                    table.insert(buttons, {idx = menu_button_index(btn, #buttons + 1), top = btn:GetTop()})
                end
                table.sort(buttons, function(a, b) return a.idx < b.idx end)

                -- Build a verification string: "ok" if each successive button's
                -- top is <= the previous top, "FAIL:i" if not.
                local result = "ok"
                for i = 2, #buttons do
                    local prev = buttons[i-1].top
                    local curr = buttons[i].top
                    if prev ~= nil and curr ~= nil and curr > prev + 1 then
                        result = "FAIL:" .. i .. " prev=" .. tostring(prev) .. " curr=" .. tostring(curr)
                        break
                    end
                end
                return result
            "#))
            .unwrap();
        assert_eq!(result, "ok", "Buttons are not laid out top-to-bottom: {result}");

        // All buttons should be within GameMenuFrame bounds (when layout is available).
        // GetLeft()/GetTop() return nil if the frame has no resolved layout yet;
        // skip the bounds check in that case.
        let bounds_result: String = env
            .eval(&menu_button_chunk(r#"
                local frameLeft   = GameMenuFrame:GetLeft()
                local frameRight  = GameMenuFrame:GetRight()
                local frameTop    = GameMenuFrame:GetTop()
                local frameBottom = GameMenuFrame:GetBottom()

                -- Layout not yet resolved — skip check.
                if not (frameLeft and frameRight and frameTop and frameBottom) then
                    return "skip"
                end

                for btn in menu_buttons() do
                    local l = btn:GetLeft()
                    local r = btn:GetRight()
                    local t = btn:GetTop()
                    local b = btn:GetBottom()
                    -- Button not yet laid out — skip this one.
                    if l and r and t and b then
                        -- Allow 2px tolerance for padding/border.
                        if l < frameLeft - 2 or r > frameRight + 2
                           or t > frameTop + 2 or b < frameBottom - 2 then
                            return "FAIL:btn out of bounds l=" .. l .. " r=" .. r
                                .. " t=" .. t .. " b=" .. b
                                .. " frame=" .. frameLeft .. ".." .. frameRight
                                .. " " .. frameBottom .. ".." .. frameTop
                        end
                    end
                end
                return "ok"
            "#))
            .unwrap();
        assert!(
            bounds_result == "ok" || bounds_result == "skip",
            "One or more buttons lie outside GameMenuFrame bounds: {bounds_result}"
        );
    }
}

// ── Strata ───────────────────────────────────────────────────────────────────

#[test]
fn test_game_menu_frame_strata() {
    test_timeout! {
        let env = setup_game_menu_env();
        let strata: String = env
            .eval("return GameMenuFrame:GetFrameStrata()")
            .unwrap();
        assert_eq!(strata, "DIALOG", "GameMenuFrame should be in DIALOG strata");
    }
}

// ── Hide ─────────────────────────────────────────────────────────────────────

#[test]
fn test_game_menu_hide() {
    test_timeout! {
        let env = setup_game_menu_env();

        env.exec("GameMenuFrame:Show()").unwrap();
        let shown: bool = env.eval("return GameMenuFrame:IsShown()").unwrap();
        assert!(shown, "GameMenuFrame should be shown after Show()");

        env.exec("GameMenuFrame:Hide()").unwrap();
        let hidden: bool = env.eval("return not GameMenuFrame:IsShown()").unwrap();
        assert!(hidden, "GameMenuFrame should be hidden after Hide()");

        // Pool is released on Reset() which is called on next Show(); buttons
        // remain in the pool after a simple Hide() but are still "active".
        // Verify the frame itself reports hidden.
        let is_visible: bool = env.eval("return GameMenuFrame:IsVisible()").unwrap();
        assert!(!is_visible, "GameMenuFrame:IsVisible() should be false after Hide()");
    }
}

post_wrath_ui_fixture! {
#[cfg(any(feature = "client-ptr", feature = "client-retail"))]
#[test]
fn test_game_menu_shop_button_opens_store_and_menu_can_reopen_after_store_closes() {
    test_timeout! {
        let env = setup_game_menu_env();
        if cfg!(any(feature = "client-ptr", feature = "client-retail")) {
            env.set_server_mirrored_cvar("bpayStoreEnable", "1")
                .unwrap();
            env.set_server_mirrored_cvar("shop2Enabled", "1")
                .unwrap();
        }

        let result: String = env
            .eval(&menu_button_chunk(r#"
                GameMenuFrame:Show()

                local shopButton
                for button in menu_buttons() do
                    if button:GetText() == BLIZZARD_STORE then
                        shopButton = button
                        break
                    end
                end
                if not shopButton then
                    return "missing-shop-button"
                end

                local onclick = shopButton:GetScript("OnClick")
                if type(onclick) ~= "function" then
                    return "missing-onclick"
                end

                local ok, err = pcall(onclick, shopButton, "LeftButton", false)
                if not ok then
                    return "onclick-error:" .. tostring(err)
                end

                if C_CatalogShop.IsShop2Enabled() then
                    if not CatalogShopInboundInterface.IsShown() then
                        return "catalog-shop-not-shown"
                    end

                    CatalogShopInboundInterface.SetShown(false, G_GameMenuFrameContextKey)
                    if CatalogShopInboundInterface.IsShown() then
                        return "catalog-shop-still-shown-after-close"
                    end
                else
                    if not StoreFrame:IsShown() then
                        return "store-not-shown action=" .. tostring(StoreFrame:GetAttribute("action"))
                    end

                    StoreFrame_SetShown(false, G_GameMenuFrameContextKey)
                    if StoreFrame:IsShown() then
                        return "store-still-shown-after-close"
                    end

                    if not GameMenuFrame:IsShown() then
                        ToggleGameMenu()
                        if not GameMenuFrame:IsShown() then
                            return "menu-did-not-reopen"
                        end
                        return "menu-reopened-only-after-toggle"
                    end
                end
                return "ok"
                "#))
            .unwrap();

        assert_eq!(result, "ok");
    }
}
}

post_wrath_ui_fixture! {
#[cfg(any(feature = "client-ptr", feature = "client-retail"))]
#[test]
fn store_api_defaults_follow_profile_game_menu_gate() {
    test_timeout! {
        let env = setup_game_menu_env();
        let result: (i64, bool, i64, bool, bool) = env
            .eval(&menu_button_chunk(r#"
                GameMenuFrame:Show()
                local hasShopButton = false
                for button in menu_buttons() do
                    if button:GetText() == BLIZZARD_STORE then
                        hasShopButton = true
                    end
                end
                return select('#', C_StorePublic.IsEnabled()),
                    C_StorePublic.IsEnabled(),
                    select('#', C_CatalogShop.IsShop2Enabled()),
                    C_CatalogShop.IsShop2Enabled(),
                    hasShopButton
            "#))
            .unwrap();

        assert_eq!((result.0, result.1), (1, false), "R38 StorePublic default");
        assert_eq!((result.2, result.3), (1, true), "R38 Shop 2 default");
        // Retail uses OR; PTR uses AND. The false/true defaults are source-backed.
        let default_store_button_visible = ACTIVE == ClientProfile::Retail;
        assert_eq!(result.4, default_store_button_visible);
    }
}
}

post_wrath_ui_fixture! {
#[cfg(feature = "client-ptr")]
#[test]
fn ptr_default_shop_settings_hide_game_menu_store_button() {
    test_timeout! {
        let env = setup_game_menu_env();
        env.set_server_mirrored_cvar("bpayStoreEnable", "0")
            .unwrap();
        env.set_server_mirrored_cvar("shop2Enabled", "1")
            .unwrap();
        let result: (bool, bool, bool) = env
            .eval(&menu_button_chunk(r#"
                GameMenuFrame:Show()
                local hasShopButton = false
                for button in menu_buttons() do
                    if button:GetText() == BLIZZARD_STORE then
                        hasShopButton = true
                    end
                end
                return C_StorePublic.IsEnabled(), C_CatalogShop.IsShop2Enabled(), hasShopButton
            "#))
            .unwrap();
        assert_eq!(result, (false, true, false));
    }
}
}

post_wrath_ui_fixture! {
#[cfg(any(feature = "client-ptr", feature = "client-retail"))]
#[test]
fn store_status_change_obeys_profile_game_menu_gate() {
    test_timeout! {
        let env = setup_game_menu_env();
        env.set_server_mirrored_cvar("bpayStoreEnable", "0")
            .unwrap();
        env.set_server_mirrored_cvar("shop2Enabled", "1")
            .unwrap();
        env.exec("GameMenuFrame:Show()").unwrap();
        let initially_visible: bool = env
            .eval(&menu_button_chunk(r#"
                for button in menu_buttons() do
                    if button:GetText() == BLIZZARD_STORE then return true end
                end
                return false
            "#))
            .unwrap();
        let default_store_button_visible = ACTIVE == ClientProfile::Retail;
        assert_eq!(initially_visible, default_store_button_visible);
        env.exec(r#"
            StoreEventCounts = { status = 0, cvar = 0, payloads = -1 }
            local listener = CreateFrame("Frame")
            listener:RegisterEvent("STORE_STATUS_CHANGED")
            listener:RegisterEvent("CVAR_UPDATE")
            listener:SetScript("OnEvent", function(_, event, ...)
                if event == "STORE_STATUS_CHANGED" then
                    StoreEventCounts.status = StoreEventCounts.status + 1
                    StoreEventCounts.payloads = select('#', ...)
                elseif event == "CVAR_UPDATE" then
                    StoreEventCounts.cvar = StoreEventCounts.cvar + 1
                end
            end)
        "#)
        .unwrap();

        env.set_server_mirrored_cvar("bpayStoreEnable", "1")
            .unwrap();
        let enabled_visible: bool = env
            .eval(&menu_button_chunk(r#"
                for button in menu_buttons() do
                    if button:GetText() == BLIZZARD_STORE then return true end
                end
                return false
            "#))
            .unwrap();
        let after_enable: (i64, i64, i64) = env
            .eval("return StoreEventCounts.status, StoreEventCounts.payloads, StoreEventCounts.cvar")
            .unwrap();
        assert!(enabled_visible);
        assert_eq!(after_enable, (1, 0, 0));

        env.set_server_mirrored_cvar("bpayStoreEnable", "0")
            .unwrap();
        let disabled_visible: bool = env
            .eval(&menu_button_chunk(r#"
                for button in menu_buttons() do
                    if button:GetText() == BLIZZARD_STORE then return true end
                end
                return false
            "#))
            .unwrap();
        assert_eq!(disabled_visible, default_store_button_visible);
        let after_disable: (i64, i64, i64) = env
            .eval("return StoreEventCounts.status, StoreEventCounts.payloads, StoreEventCounts.cvar")
            .unwrap();
        assert_eq!(after_disable, (2, 0, 0));

        env.set_server_mirrored_cvar("shop2Enabled", "0")
            .unwrap();
        let shop2_disabled: (bool, bool) = env
            .eval("return C_StorePublic.IsEnabled(), C_CatalogShop.IsShop2Enabled()")
            .unwrap();
        assert_eq!(shop2_disabled, (false, false));
        env.set_server_mirrored_cvar("shop2Enabled", "1")
            .unwrap();
        let shop2_enabled: (bool, bool) = env
            .eval("return C_StorePublic.IsEnabled(), C_CatalogShop.IsShop2Enabled()")
            .unwrap();
        assert_eq!(shop2_enabled, (false, true));
        let hidden_values: (bool, bool) = env
            .eval(
                "return C_CVar.GetCVar('bpayStoreEnable') ~= '0', \
                 C_CVar.GetCVar('shop2Enabled') ~= '1'",
            )
            .unwrap();
        // VERIFIED refusal; the exact hidden-value return shape is UNKNOWN.
        assert_eq!(hidden_values, (true, true));
        let after_shop2: (i64, i64) = env
            .eval("return StoreEventCounts.status, StoreEventCounts.cvar")
            .unwrap();
        assert_eq!(after_shop2, (2, 0));
    }
}
}

post_wrath_ui_fixture! {
#[cfg(feature = "client-ptr")]
#[test]
fn ptr_store_status_change_rebuilds_menu_shop_button() {
    test_timeout! {
        let env = setup_game_menu_env();
        env.set_server_mirrored_cvar("bpayStoreEnable", "0")
            .unwrap();
        env.set_server_mirrored_cvar("shop2Enabled", "1")
            .unwrap();
        env.exec("GameMenuFrame:Show()").unwrap();
        let visible = |env: &wow_ui_sim::lua_api::WowLuaEnv| -> bool {
            env.eval(&menu_button_chunk(r#"
                for button in menu_buttons() do
                    if button:GetText() == BLIZZARD_STORE then return true end
                end
                return false
            "#)).unwrap()
        };
        assert!(!visible(&env));
        env.set_server_mirrored_cvar("bpayStoreEnable", "1").unwrap();
        assert!(visible(&env));
        env.set_server_mirrored_cvar("bpayStoreEnable", "0").unwrap();
        assert!(!visible(&env));
    }
}
}

post_wrath_ui_fixture! {
#[cfg(any(feature = "client-ptr", feature = "client-retail"))]
#[test]
fn test_legacy_store_toggle_reopens_game_menu_after_store_closes() {
    test_timeout! {
        let env = setup_game_menu_env();
        env.set_server_mirrored_cvar("bpayStoreEnable", "1")
            .unwrap();
        env.set_server_mirrored_cvar("shop2Enabled", "0")
            .unwrap();

        let result: String = env
            .eval(r#"
                GameMenuFrame:Show()
                assert(C_CatalogShop.IsShop2Enabled() == false)
                ToggleStoreUI(G_GameMenuFrameContextKey)
                if not StoreFrame:IsShown() then
                    return "store-not-shown"
                end

                StoreFrame_SetShown(false, G_GameMenuFrameContextKey)
                return StoreFrame:IsShown() and "store-still-shown"
                    or (GameMenuFrame:IsShown() and "menu-reopened" or "menu-stayed-hidden")
            "#)
            .unwrap();

        assert_eq!(result, "menu-reopened");
    }
}
}

#[cfg(feature = "client-ptr")]
#[test]
fn ptr_game_menu_narration_completes_native_show_callbacks() {
    test_timeout! {
        let env = setup_game_menu_env();
        let result: (bool, i32, bool, i32) = env.eval(r#"
            local shownCount = 0
            EventRegistry:RegisterCallback("GameMenuFrame.Shown", function()
                shownCount = shownCount + 1
            end)

            ToggleGameMenu()
            local firstShown = GameMenuFrame:IsShown()
            local firstCount = shownCount
            ToggleGameMenu()
            assert(not GameMenuFrame:IsShown())
            ToggleGameMenu()
            return firstShown, firstCount, GameMenuFrame:IsShown(), shownCount
        "#).unwrap();

        // PTR GameMenuFrameMixin:OnShow narrates before emitting this event.
        // Visibility alone misses a suppressed error inside the real OnShow.
        assert_eq!(result, (true, 1, true, 2));
    }
}

#[cfg(feature = "client-ptr")]
#[test]
fn ptr_store_disabled_without_override_leaves_game_menu_and_stores_unchanged() {
    test_timeout! {
        let env = setup_game_menu_env();
        env.set_server_mirrored_cvar("bpayStoreEnable", "0").unwrap();
        // R75 verifies that the override mirror defaults to false. Drive the
        // real toggle: a missing override query must fail, not silently pass.
        for shop2 in ["0", "1"] {
            env.set_server_mirrored_cvar("shop2Enabled", shop2).unwrap();
            let result: (bool, bool, bool) = env.eval(r#"
                GameMenuFrame:Show()
                assert(not StoreFrame:IsShown())
                assert(not CatalogShopInboundInterface.IsShown())
                ToggleStoreUI(G_GameMenuFrameContextKey)
                return GameMenuFrame:IsShown(), StoreFrame:IsShown(),
                    CatalogShopInboundInterface.IsShown()
            "#).unwrap();
            assert_eq!(result, (true, false, false));
        }
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const ACTIVE_GAMEPAD_GAME_MENU_CASE: &str = r#"
    SetCVar('GamePadCursorAutoEnable', '1')
    A_Admin.SetUsingGamepad(true)
    assert(IsUsingGamepad() and CanAutoSetGamePadCursorControl(true), 'active gamepad can enable cursor')
    local enabledDuringOpen = false
    hooksecurefunc('SetGamePadCursorControl', function(enabled)
        if enabled and IsGamePadCursorControlEnabled() then enabledDuringOpen = true end
    end)
    GameMenuFrame_Show()
    assert(GameMenuFrame:IsShown(), 'menu must open')
    assert(enabledDuringOpen, 'opening with a gamepad must enable the cursor before navigation takes over')
    A_Admin.SetUsingGamepad(true)
    assert(IsUsingGamepad() and CanAutoSetGamePadCursorControl(false), 'active gamepad can disable cursor')
    SetGamePadCursorControl(true)
    assert(IsGamePadCursorControlEnabled(), 'start close with an active cursor')
    HideUIPanel(GameMenuFrame)
    assert(not GameMenuFrame:IsShown() and not IsGamePadCursorControlEnabled(), 'closing must clear the cursor')
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const INACTIVE_GAMEPAD_GAME_MENU_CASE: &str = r#"
    A_Admin.SetUsingGamepad(false)
    GameMenuFrame_Show()
    return A_Admin.GetGamePadCursorControlEnabled(), GameMenuFrame:IsShown()
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn gamepad_cursor_control_tracks_game_menu_lifecycle() {
    test_timeout! {
        let env = setup_game_menu_env();
        let inactive: (bool, bool) = env.eval(INACTIVE_GAMEPAD_GAME_MENU_CASE).unwrap();
        assert_eq!(inactive, (false, true));
        env.exec("HideUIPanel(GameMenuFrame); assert(not GameMenuFrame:IsShown())").unwrap();

        // The Forever style changes only with a new start of the UI.
        #[cfg(feature = "client-wowforever")]
        let env = crate::common::game_menu_fixture::setup_game_menu_env_with(
            crate::common::start_in_gamepad_style,
        );
        env.exec("SetCVar('GamePadOverlapMouseMs', '60000')").unwrap();
        env.exec(ACTIVE_GAMEPAD_GAME_MENU_CASE).unwrap();
    }
}

#[cfg(feature = "client-ptr")]
#[test]
fn ptr_store_override_toggle_requires_a_matching_native_catalog_session() {
    test_timeout! {
        let env = setup_game_menu_env();
        env.set_server_mirrored_cvar("bpayStoreEnable", "0").unwrap();
        env.set_server_mirrored_cvar("shop2Enabled", "1").unwrap();
        env.set_server_mirrored_cvar("rewardsShopOverrideEnabled", "1").unwrap();
        env.state().borrow_mut().catalog_shop_interaction.session = b"session-A".to_vec();
        env.state().borrow_mut().catalog_shop_interaction.mode = 2;
        let wrong_mode: (bool, bool) = env.eval(r#"
            GameMenuFrame:Show()
            CatalogShopFrame.shoppingSessionUUIDStr = 'session-A'
            ToggleStoreUI(G_GameMenuFrameContextKey)
            return GameMenuFrame:IsShown(), CatalogShopInboundInterface.IsShown()
        "#).unwrap();
        assert_eq!(wrong_mode, (true, false));

        env.state().borrow_mut().catalog_shop_interaction.mode = 3;
        let wrong_sessions: (bool, bool, bool, bool) = env.eval(r#"
            CatalogShopFrame.shoppingSessionUUIDStr = nil
            ToggleStoreUI(G_GameMenuFrameContextKey)
            local nilShown = CatalogShopInboundInterface.IsShown()
            CatalogShopFrame.shoppingSessionUUIDStr = ''
            ToggleStoreUI(G_GameMenuFrameContextKey)
            local emptyShown = CatalogShopInboundInterface.IsShown()
            CatalogShopFrame.shoppingSessionUUIDStr = 'session-B'
            ToggleStoreUI(G_GameMenuFrameContextKey)
            return nilShown, emptyShown, CatalogShopInboundInterface.IsShown(),
                GameMenuFrame:IsShown()
        "#).unwrap();
        assert_eq!(wrong_sessions, (false, false, false, true));

        // Even a valid session cannot bypass the earlier override-off gate.
        env.set_server_mirrored_cvar("rewardsShopOverrideEnabled", "0").unwrap();
        let override_off: bool = env.eval(r#"
            CatalogShopFrame.shoppingSessionUUIDStr = 'session-A'
            ToggleStoreUI(G_GameMenuFrameContextKey)
            return CatalogShopInboundInterface.IsShown()
        "#).unwrap();
        assert!(!override_off);
        env.set_server_mirrored_cvar("rewardsShopOverrideEnabled", "1").unwrap();
        let valid: bool = env.eval(r#"
            ToggleStoreUI(G_GameMenuFrameContextKey)
            return CatalogShopInboundInterface.IsShown()
        "#).unwrap();
        assert!(valid);
        env.exec("CatalogShopInboundInterface.SetShown(false, G_GameMenuFrameContextKey)").unwrap();
        assert!(!env.eval::<bool>("return CatalogShopInboundInterface.IsShown()").unwrap());
    }
}
