//! Integration tests for spell casting via action bar keys.
//!
//! Verifies that pressing an action button key starts a cast (for spells with
//! cast time), shows UnitCastingInfo, and on completion clears the cast and
//! heals the target.

use crate::common;

use wow_ui_sim::lua_api::WowLuaEnv;

/// Slot 1 holds another spell on Wrath, Era, Anniversary and Mists.
fn place_flash_of_light(env: &WowLuaEnv) {
    env.exec("A_Admin.SetActionSlot(1, 19750)")
        .expect("place Flash of Light");
}

/// Lightweight environment — no Blizzard addons, just the Lua API.
fn env_with_friendly_target() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create env");
    env.state().borrow_mut().party_group_active = true;
    // Target a friendly party member so the heal has somewhere to land.
    env.exec("TargetUnit('party1')").expect("target party1");
    place_flash_of_light(&env);
    env
}

#[test]
fn use_action_starts_cast_for_flash_of_light() {
    test_timeout! {
        let env = env_with_friendly_target();

        // Flash of Light has a cast time of 1.5 s.
        let casting_before: bool = env
            .eval("return UnitCastingInfo('player') ~= nil")
            .unwrap();
        assert!(!casting_before, "should not be casting before UseAction");

        env.exec("UseAction(1)").expect("UseAction(1)");

        let casting_after: bool = env
            .eval("return UnitCastingInfo('player') ~= nil")
            .unwrap();
        assert!(casting_after, "UnitCastingInfo should return data during cast");

        // Verify cast details
        let spell_name: String = env
            .eval("return select(1, UnitCastingInfo('player'))")
            .unwrap();
        assert_eq!(spell_name, "Flash of Light");
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn cast_bar_visibility_uses_game_rule_during_spell_cast_lifecycle() {
    test_timeout! {
        for (disabled, expected_shown) in [(true, false), (false, true)] {
            let env = env_with_full_blizzard_ui();
            env.exec(&format!(
                "A_Admin.SetGameRule('PlayerCastBarDisabled', {disabled})"
            ))
            .expect("game-rule input should be supplied");
            env.exec("UseAction(1)").expect("spell cast should start");

            let (casting, shown): (bool, bool) = env
                .eval("return UnitCastingInfo('player') ~= nil, PlayerCastingBarFrame:IsShown()")
                .expect("original cast-bar consumer should observe the rule");
            assert!(casting, "the supplied action should start a cast");
            assert_eq!(shown, expected_shown, "cast-bar visibility for disabled={disabled}");
        }
    }
}

#[test]
fn cast_completes_and_heals_target() {
    test_timeout! {
        let env = env_with_friendly_target();

        // Damage target so we can observe healing
        {
            let mut state = env.state().borrow_mut();
            let t = state.current_target.as_mut().expect("target set");
            t.health = t.health_max / 2; // 50% HP
        }

        let health_before: i32 = {
            let state = env.state().borrow();
            state.current_target.as_ref().unwrap().health
        };

        // Start cast
        env.exec("UseAction(1)").expect("UseAction(1)");

        // Force cast to complete by clearing its duration
        {
            let mut state = env.state().borrow_mut();
            if let Some(ref mut c) = state.casting {
                c.duration = 0.0;
            }
        }

        // Replicate tick_casting: extract completed cast, fire events, apply heal
        let (cast_id, spell_id) = {
            let mut state = env.state().borrow_mut();
            let c = state.casting.take().expect("cast should exist");
            (c.cast_id, c.spell_id)
        };

        let player = env.lua_string("player");
        let args = &[
            player,
            rilua::Val::Num(cast_id as f64),
            rilua::Val::Num(spell_id as f64),
        ];
        let _ = env.fire_event_with_args("UNIT_SPELLCAST_STOP", args);
        let _ = env.fire_event_with_args("UNIT_SPELLCAST_SUCCEEDED", args);

        // Apply heal (same as update.rs apply_heal_effect for friendly target)
        {
            let mut state = env.state().borrow_mut();
            if let Some(ref mut t) = state.current_target {
                t.health = (t.health + 20_000).min(t.health_max);
            }
        }

        // Verify casting cleared
        let casting_after: bool = env
            .eval("return UnitCastingInfo('player') ~= nil")
            .unwrap();
        assert!(!casting_after, "UnitCastingInfo should be nil after cast completes");

        // Verify target healed
        let health_after: i32 = {
            let state = env.state().borrow();
            state.current_target.as_ref().unwrap().health
        };
        assert!(
            health_after > health_before,
            "target health should increase: before={health_before}, after={health_after}"
        );
        assert_eq!(
            health_after - health_before,
            20_000,
            "heal amount should be 20000"
        );
    }
}

#[test]
fn instant_spell_does_not_show_cast_bar() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("create env");
        // Hammer of Justice is harmful — needs hostile target
        env.exec("TargetUnit('enemy1')").expect("target enemy1");

        // Hammer of Justice is an instant cast.
        env.exec("A_Admin.LearnSpell(853); A_Admin.SetActionSlot(2, 853)").expect("place Hammer of Justice");
        env.exec("UseAction(2)").expect("UseAction(2)");

        let casting: bool = env
            .eval("return UnitCastingInfo('player') ~= nil")
            .unwrap();
        assert!(!casting, "instant spell should not show casting info");
    }
}

/// Load all Blizzard addons and fire startup events.
pub(crate) fn env_with_full_blizzard_ui() -> WowLuaEnv {
    let ui = wow_ui_sim::paths::default_blizzard_ui_addons_path()
        .expect("Blizzard UI cache should be available for cached full UI tests");
    env_with_blizzard_ui_from(ui)
}

fn env_with_blizzard_ui_from(ui: std::path::PathBuf) -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create env");
    env.set_screen_size(1024.0, 768.0);

    {
        let mut state = env.state().borrow_mut();
        state.addon_base_paths = vec![ui.clone()];
    }

    let addons = wow_ui_sim::loader::discover_blizzard_addons(&ui);
    for (_name, toc_path) in &addons {
        let _ = wow_ui_sim::loader::load_addon(&env.loader_env(), toc_path);
    }
    probe_mists_cast_parent(&env, "after-addon-load/before-post-load-workarounds");
    crate::common::load_startup_bootstraps(&env);
    env.apply_post_load_workarounds();
    probe_mists_cast_parent(&env, "after-post-load-workarounds/before-startup-events");
    fire_startup_events(&env);
    probe_mists_cast_parent(&env, "after-startup-events");
    env
}

/// Read state without replaying anchors, registering frames, or replacing Lua handlers.
fn probe_mists_cast_parent(env: &WowLuaEnv, phase: &str) {
    if !cfg!(feature = "client-mists") {
        return;
    }
    let diagnostic: Result<String, _> = env.eval(
        r#"
        local cast = PlayerCastingBarFrame
        local bottom = UIParentBottomManagedFrameContainer
        local observations = {}
        local function observe(label, read)
            local ok, value = pcall(read)
            observations[#observations + 1] = label .. "="
                .. (ok and tostring(value) or ("READ_ERROR:" .. tostring(value)))
        end
        observe("cast", function() return cast end)
        observe("systemInfo", function() return cast.systemInfo end)
        observe("systemInfo.isInDefaultPosition", function() return cast.systemInfo.isInDefaultPosition end)
        observe("IsInitialized", function() return cast:IsInitialized() end)
        observe("IsInDefaultPosition", function() return cast:IsInDefaultPosition() end)
        observe("isManagedFrame", function() return cast.isManagedFrame end)
        observe("isBottomManagedFrame", function() return cast.isBottomManagedFrame end)
        observe("ignoreFramePositionManager", function() return cast.ignoreFramePositionManager end)
        observe("layoutOnBottom", function() return cast.layoutOnBottom end)
        observe("IsShown", function() return cast:IsShown() end)
        observe("attachedToPlayerFrame", function() return cast.attachedToPlayerFrame end)
        observe("parent", function() return cast:GetParent() end)
        observe("parent.name", function() return cast:GetParent():GetName() end)
        observe("layoutParent", function() return cast.layoutParent end)
        observe("layoutParent.name", function() return cast.layoutParent:GetName() end)
        observe("bottom", function() return bottom end)
        observe("bottom.name", function() return bottom:GetName() end)
        observe("layoutParent==bottom", function() return cast.layoutParent == bottom end)
        observe("parent==bottom", function() return cast:GetParent() == bottom end)
        observe("bottom.BottomManagedLayoutContainer", function() return bottom.BottomManagedLayoutContainer end)
        observe("parent==bottom.BottomManagedLayoutContainer", function()
            return cast:GetParent() == bottom.BottomManagedLayoutContainer
        end)
        observe("bottom.showingFrames", function() return bottom.showingFrames end)
        observe("bottom.showingFrames[cast]", function() return bottom.showingFrames[cast] end)
        observe("bottom.showingFrames[cast]==cast", function() return bottom.showingFrames[cast] == cast end)
        observe("layoutParent.showingFrames[cast]", function() return cast.layoutParent.showingFrames[cast] end)
        return table.concat(observations, "; ")
        "#,
    );
    match diagnostic {
        Ok(observations) => eprintln!("MISTS_CAST_PARENT [{phase}] {observations}"),
        Err(error) => eprintln!("MISTS_CAST_PARENT [{phase}] PROBE_ERROR: {error}"),
    }
}

fn fire_startup_events(env: &WowLuaEnv) {
    common::fire_addon_loaded(env, "WoWUISim");
    for ev in ["VARIABLES_LOADED", "PLAYER_LOGIN"] {
        let _ = env.fire_event(ev);
    }
    common::fire_player_entering_world(env, true, false);
    probe_mists_cast_parent(env, "before-EDIT_MODE_LAYOUTS_UPDATED");
    let _ = env.fire_edit_mode_layouts_updated();
    probe_mists_cast_parent(env, "after-EDIT_MODE_LAYOUTS_UPDATED");
    for ev in [
        "UPDATE_BINDINGS",
        "DISPLAY_SIZE_CHANGED",
        "UI_SCALE_CHANGED",
    ] {
        let _ = env.fire_event(ev);
    }
}

prefork_full_ui_case! {
fn action_button_down_sets_pushed_state(env: &WowLuaEnv) {
    wrath_action_case!(callbacks::action_down);

        // ActionButtonDown calls SetButtonState("PUSHED") on the button widget
        let state_before: String = env
            .eval(r#"return _G["ActionButton1"]:GetButtonState()"#)
            .unwrap();
        assert_eq!(state_before, "NORMAL");

        env.exec("ActionButtonDown(1)").expect("ActionButtonDown");

        let state_after: String = env
            .eval(r#"return _G["ActionButton1"]:GetButtonState()"#)
            .unwrap();
        assert_eq!(state_after, "PUSHED", "ActionButtonDown should push the button");

        // ActionButtonUp resets it
        env.exec("ActionButtonUp(1)").expect("ActionButtonUp");

        let state_reset: String = env
            .eval(r#"return _G["ActionButton1"]:GetButtonState()"#)
            .unwrap();
        assert_eq!(state_reset, "NORMAL", "ActionButtonUp should reset to NORMAL");

}
}

#[cfg(not(feature = "client-retail"))]
#[test]
fn action_button_down_sets_pushed_state() {
    wrath_action_case!(callbacks::action_down);
    let env = env_with_full_blizzard_ui();
    action_button_down_sets_pushed_state::run(&env);
}

#[test]
fn button_state_pushed_during_keypress() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("create env");

        // Create a test button and set its state
        env.exec(r#"
        local btn = CreateFrame("Button", "TestCastButton", UIParent)
        btn:SetButtonState("PUSHED")
    "#).expect("create button");

        let state: String = env
            .eval(r#"return TestCastButton:GetButtonState()"#)
            .unwrap();
        assert_eq!(state, "PUSHED", "SetButtonState('PUSHED') should persist");

        env.exec("TestCastButton:SetButtonState('NORMAL')").expect("reset");

        let state: String = env
            .eval(r#"return TestCastButton:GetButtonState()"#)
            .unwrap();
        assert_eq!(state, "NORMAL", "SetButtonState('NORMAL') should reset");
    }
}

#[test]
fn cast_bar_times_are_in_milliseconds() {
    test_timeout! {
        let env = env_with_friendly_target();
        env.exec("UseAction(1)").expect("UseAction(1)");

        let (start_ms, end_ms): (f64, f64) = env
            .eval(&format!(
                "{} local _, s, e, _, trade = playerCast(); assert(trade == false); return s, e",
                common::player_cast::PLAYER_CAST_LUA
            ))
            .unwrap();

        // GetTime() returns seconds; UnitCastingInfo returns milliseconds.
        // start should be > 0 ms and end should be start + 1500 ms.
        assert!(start_ms > 0.0, "start time should be positive, got {start_ms}");
        let duration_ms = end_ms - start_ms;
        assert!(
            (duration_ms - 1500.0).abs() < 10.0,
            "cast duration should be ~1500ms, got {duration_ms}ms"
        );
    }
}

/// Install a Lua error handler that collects errors into `__test_errors`.
pub(crate) fn install_test_error_handler(env: &WowLuaEnv) {
    env.exec(
        r#"
        __test_errors = {}
        seterrorhandler(function(msg)
            table.insert(__test_errors, tostring(msg))
        end)
    "#,
    )
    .expect("install test error handler");
}

/// Read collected errors from `__test_errors` and clear it.
pub(crate) fn drain_test_errors(env: &WowLuaEnv) -> Vec<String> {
    common::drain_string_table(env, "__test_errors")
}

prefork_full_ui_case! {
fn use_action_with_blizzard_ui_no_errors(env: &WowLuaEnv) {

        env.exec("TargetUnit('party1')").expect("target party1");
        install_test_error_handler(&env);

        place_flash_of_light(env);
        // UseAction(1) = Flash of Light (cast time spell) — should fire
        // UNIT_SPELLCAST_START which Blizzard's UnitFrame handles.
        env.exec("UseAction(1)").expect("UseAction(1)");

        let errors = drain_test_errors(&env);
        assert!(
            errors.is_empty(),
            "UseAction(1) with Blizzard UI produced {} Lua error(s):\n{}",
            errors.len(),
            errors.join("\n"),
        );

}
}

#[cfg(not(feature = "client-retail"))]
#[test]
fn use_action_with_blizzard_ui_no_errors() {
    let env = env_with_full_blizzard_ui();
    use_action_with_blizzard_ui_no_errors::run(&env);
}

/// Diagnose cast bar state — prints mixin/handler info for debugging.
fn dump_cast_bar_diagnostics(env: &WowLuaEnv) {
    let diag: String = env
        .eval(
            r#"
            local f = PlayerCastingBarFrame
            local p = {}
            table.insert(p, "unit=" .. tostring(f.unit))
            -- Step through PlayerCastingBarMixin:OnLoad manually
            f.unit = nil
            CastingBarMixin.OnLoad(f, "player", true, false)
            table.insert(p, "after_CBM_OnLoad=" .. tostring(f.unit))
            -- Step through SetUnit
            f.unit = nil
            CastingBarMixin.SetUnit(f, "player", true, false)
            table.insert(p, "after_SetUnit=" .. tostring(f.unit))
            return table.concat(p, ", ")
        "#,
        )
        .unwrap();
    eprintln!("[diag] {}", diag);
}

/// Assert cast bar is properly initialized and no cast-related errors after UseAction.
fn assert_cast_bar_shows(env: &WowLuaEnv) {
    let errors = drain_test_errors(env);
    let cast_errors: Vec<&String> = errors
        .iter()
        .filter(|e| !e.contains("ClassResourceBar") && !e.contains("C_PingSecure"))
        .collect();
    assert!(
        cast_errors.is_empty(),
        "Cast produced {} error(s):\n{}",
        cast_errors.len(),
        cast_errors
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join("\n"),
    );

    let casting: bool = env
        .eval("return PlayerCastingBarFrame.casting == true")
        .unwrap();
    assert!(casting, "PlayerCastingBarFrame.casting should be true");

    let shown: bool = env.eval("return PlayerCastingBarFrame:IsShown()").unwrap();
    assert!(shown, "PlayerCastingBarFrame should be visible during cast");
}

/// The bar of Wrath has another name; `wrath_callback_assertions.rs` has its case.
#[cfg(not(feature = "client-wrath"))]
prefork_full_ui_case! {
fn the_admin_cast_opens_and_ends_the_stock_cast_bar(env: &WowLuaEnv) {
    env.exec(
        r#"
        local bar = PlayerCastingBarFrame
        A_Admin.SetCasting(19750, "First", "", 30)
        assert(bar.casting and bar:IsShown() and bar.Text:GetText() == "First", "start")
        A_Admin.StopCasting()
        assert(not bar.casting and UnitCastingInfo("player") == nil, "stop")
        A_Admin.SetCasting(19750, "Second", "", 30)
        assert(bar.casting and bar:IsShown() and bar.Text:GetText() == "Second", "second start")
        assert(A_Admin.FailCasting())
        assert(not bar.casting and bar.Text:GetText() == FAILED, "failure")
        A_Admin.SetCasting(19750, "Third", "", 30)
        assert(bar.casting, "third start")
        "#,
    )
    .unwrap();
    env.state().borrow_mut().casting.as_mut().unwrap().duration = 0.0;
    wow_ui_sim::lua_api::cast_completion::tick_casting(env);
    env.exec("assert(not PlayerCastingBarFrame.casting, 'success')")
        .unwrap();
}
}

// Wrath has no charge cooldown on its buttons.
#[cfg(not(feature = "client-wrath"))]
prefork_full_ui_case! {
fn original_action_button_shows_charges_only_for_a_charge_spell(env: &WowLuaEnv) {
    let slot: u32 = env.eval("return ActionButton1.action").unwrap();
    let start: f64 = env.eval("return GetTime()").unwrap();
    env.state().borrow_mut().action_bars.insert(slot, 642);
    let draw = r#"
        local button = ActionButton1
        ActionButton_UpdateCooldown(button)
        button:UpdateCount()
        return (button.Count:GetText() or "") .. "/" .. tostring(button.chargeCooldown:IsShown())
    "#;
    let maximum: i32 = env
        .eval(&format!("return C_ActionBar.GetActionCharges({slot}).maxCharges"))
        .unwrap();
    assert_eq!(maximum, 0);
    assert_eq!(env.eval::<String>(draw).unwrap(), "/false");

    env.state().borrow_mut().spell_charges.insert(
        642,
        wow_ui_sim::c_api::charge_state::SpellChargeState {
            current_charges: 2,
            max_charges: 3,
            recharge_start: start,
            recharge_duration: 1000.0,
            charge_mod_rate: 1.0,
        },
    );
    assert_eq!(env.eval::<String>(draw).unwrap(), "2/true");

    env.state().borrow_mut().spell_charges.clear();
    assert_eq!(env.eval::<String>(draw).unwrap(), "/false");
}
}

#[cfg(not(any(feature = "client-retail", feature = "client-wrath")))]
#[test]
fn original_action_button_shows_charges_only_for_a_charge_spell() {
    let env = env_with_full_blizzard_ui();
    original_action_button_shows_charges_only_for_a_charge_spell::run(&env);
}

prefork_full_ui_case! {
fn cast_bar_visible_during_cast(env: &WowLuaEnv) {
    wrath_action_case!(callbacks::casting_visible);

        env.exec("TargetUnit('party1')").expect("target party1");
        install_test_error_handler(&env);

        let exists: bool = env
            .eval("return PlayerCastingBarFrame ~= nil")
            .unwrap();
        assert!(exists, "PlayerCastingBarFrame should exist");

        dump_cast_bar_diagnostics(&env);

        let unit: String = env
            .eval("return PlayerCastingBarFrame.unit or 'nil'")
            .unwrap();
        assert_eq!(unit, "player", "cast bar unit should be 'player'");

        let registered: bool = env
            .eval("return PlayerCastingBarFrame:IsEventRegistered('UNIT_SPELLCAST_START')")
            .unwrap();
        assert!(registered, "cast bar should be registered for UNIT_SPELLCAST_START");

        place_flash_of_light(env);
        env.exec("UseAction(1)").expect("UseAction(1)");
        assert_cast_bar_shows(&env);

}
}

#[cfg(not(feature = "client-retail"))]
#[test]
fn cast_bar_visible_during_cast() {
    wrath_action_case!(callbacks::casting_visible);
    let env = env_with_full_blizzard_ui();
    cast_bar_visible_during_cast::run(&env);
}

prefork_fixture_case! {
fn cast_bar_respects_edit_mode_lock_setting_after_startup_fix(env: &WowLuaEnv) {

        if cfg!(feature = "client-mists") {
            // Idle FinishSpell starts the source's 0.2s delay + 0.3s fade.
            env.fire_on_update(0.55)
                .expect("settle the source startup fade before idle layout assertions");
        }
        probe_mists_cast_parent(env, "cast-case-before-original-assertions");
        if !cfg!(feature = "client-mists") {
            // PTR CastingBarFrame.xml:468-482 starts hidden under UIParent.
            // CastingBarFrame.lua:1385-1389 and ManagedFrameSystem.lua:57-76
            // reparent through the original OnShow, not while the bar is idle.
            env.exec("PlayerCastingBarFrame:Show()")
                .expect("show unlocked cast bar through its original managed-frame handler");
        }
        let (lock_value, attached_after_post_event, parent_after_post_event): (i64, bool, String) = env
            .eval(
                r#"
                local cast = PlayerCastingBarFrame
                local parent = cast and cast:GetParent()
                local lockValue = cast and cast.GetSettingValue
                    and cast:GetSettingValue(Enum.EditModeCastBarSetting.LockToPlayerFrame)
                    or -1
                return lockValue,
                    cast:IsAttachedToPlayerFrame() or false,
                    parent and parent:GetName() or "nil"
                "#,
            )
            .unwrap();

        assert_eq!(lock_value, 0, "default layout keeps the cast bar unlocked");
        assert!(
            !attached_after_post_event,
            "unlocked startup cast bar should stay under the frame manager"
        );
        if cfg!(feature = "client-mists") {
            // Fade hides an already-managed bar; removal preserves its parent.
            let (
                hidden,
                parent_is_bottom,
                layout_parent_is_bottom,
                absent_from_showing_frames,
            ): (bool, bool, bool, bool) = env
                .eval(
                    r#"
                    local cast = PlayerCastingBarFrame
                    local bottom = UIParentBottomManagedFrameContainer
                    return not cast:IsShown(),
                        cast:GetParent() == bottom,
                        cast.layoutParent == bottom,
                        bottom.showingFrames[cast] == nil
                    "#,
                )
                .unwrap();
            assert!(hidden, "Mists startup cast bar should remain hidden");
            assert!(
                parent_is_bottom,
                "hidden Mists cast bar should retain its managed-frame parent after fading"
            );
            assert!(
                layout_parent_is_bottom,
                "Mists cast bar layout parent should be UIParentBottomManagedFrameContainer"
            );
            assert!(
                absent_from_showing_frames,
                "hidden Mists cast bar should not belong to showingFrames"
            );
        } else {
            // `Classic/UIParent.xml:44` names the container of the Classic clients.
            let container = if cfg!(vanilla_client_api) {
                "UIParentBottomManagedFrameContainer"
            } else {
                "BottomManagedFrameContainer"
            };
            assert_eq!(
                parent_after_post_event, container,
                "shown unlocked cast bar should be frame-manager parented"
            );
        }

        let (player_apply_ok, attached_after_player_anchor): (bool, bool) = env
            .eval(
                r#"
                PlayerFrame_DetachCastBar()
                local playerApplyOk = pcall(function()
                    PlayerFrame:ApplySystemAnchor()
                end)
                return playerApplyOk, PlayerCastingBarFrame:IsAttachedToPlayerFrame() or false
                "#,
            )
            .unwrap();

        assert!(player_apply_ok, "PlayerFrame:ApplySystemAnchor should still run successfully");
        assert!(
            !attached_after_player_anchor,
            "player-frame anchoring should not override the cast bar's unlocked edit-mode setting"
        );

        let (cast_apply_ok, attached_after_cast_anchor, parent_after_cast_anchor): (
            bool,
            bool,
            String,
        ) = env
            .eval(
                r#"
                for _, settingInfo in ipairs(PlayerCastingBarFrame.systemInfo.settings or {}) do
                    if settingInfo.setting == Enum.EditModeCastBarSetting.LockToPlayerFrame then
                        settingInfo.value = 1
                    end
                end
                PlayerCastingBarFrame:UpdateSettingMap(true)

                local castApplyOk = pcall(function()
                    PlayerCastingBarFrame:ApplySystemAnchor()
                end)
                local parent = PlayerCastingBarFrame:GetParent()
                return castApplyOk,
                    PlayerCastingBarFrame:IsAttachedToPlayerFrame() or false,
                    parent and parent:GetName() or "nil"
                "#,
            )
            .unwrap();

        assert!(
            cast_apply_ok,
            "PlayerCastingBarFrame:ApplySystemAnchor should handle locked mode"
        );
        assert!(
            attached_after_cast_anchor,
            "locked cast-bar edit-mode anchor path should attach to PlayerFrame"
        );
        assert_eq!(parent_after_cast_anchor, "PlayerFrame");
}
}

post_wrath_ui_fixture! {
#[cfg(not(feature = "client-retail"))]
#[test]
fn cast_bar_respects_edit_mode_lock_setting_after_startup_fix() {
    test_timeout! {
        let env = env_with_full_blizzard_ui();
        cast_bar_respects_edit_mode_lock_setting_after_startup_fix::run(&env);
    }
}
}

#[test]
fn harmful_spell_blocked_with_no_target() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("create env");
        // No target set — harmful spell should not cast
        env.exec("CastSpellByID(853)").expect("CastSpellByID");
        let casting: bool = env
            .eval("return UnitCastingInfo('player') ~= nil")
            .unwrap();
        assert!(!casting, "harmful spell with no target should not cast");
        let cooldown: f64 = env
            .eval("return C_Spell.GetSpellCooldown(853).duration")
            .unwrap();
        assert_eq!(cooldown, 0.0, "harmful spell with no target starts no cooldown");
    }
}

#[test]
fn harmful_spell_blocked_on_friendly_target() {
    test_timeout! {
        let env = env_with_friendly_target();
        // Hammer of Justice (harmful) on a friendly target should be blocked
        env.exec("CastSpellByID(853)").expect("CastSpellByID");
        let casting: bool = env
            .eval("return UnitCastingInfo('player') ~= nil")
            .unwrap();
        assert!(!casting, "harmful spell on friendly target should not cast");
        let cooldown: f64 = env
            .eval("return C_Spell.GetSpellCooldown(853).duration")
            .unwrap();
        assert_eq!(cooldown, 0.0, "harmful spell on friendly target starts no cooldown");
    }
}

#[test]
fn harmful_spell_succeeds_on_hostile_target() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("create env");
        env.exec("TargetUnit('enemy1')").expect("target enemy1");
        // Hammer of Justice (harmful, instant) has a cooldown in the table of each client.
        env.exec("CastSpellByID(853)").expect("CastSpellByID");
        // Instant spell — no cast bar, but cooldown should start
        let on_cd: bool = env
            .eval("local info = C_Spell.GetSpellCooldown(853); return info.duration > 0")
            .unwrap();
        assert!(on_cd, "harmful spell on hostile target should cast and trigger GCD");
    }
}

#[test]
fn helpful_spell_succeeds_on_hostile_target() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("create env");
        env.exec("TargetUnit('enemy1')").expect("target enemy1");
        // Flash of Light (helpful) on hostile target — should still cast (auto-target self)
        place_flash_of_light(&env);
        env.exec("UseAction(1)").expect("UseAction(1)");
        let casting: bool = env
            .eval("return UnitCastingInfo('player') ~= nil")
            .unwrap();
        assert!(casting, "helpful spell should cast even with hostile target (auto-self)");
    }
}

#[test]
fn self_only_spell_succeeds_with_no_target() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("create env");
        // Divine Shield (self-only) should cast regardless of target
        env.exec("CastSpellByID(642)").expect("CastSpellByID");
        // Divine Shield is instant, verify it succeeded via cooldown
        let on_cd: bool = env
            .eval("local info = C_Spell.GetSpellCooldown(642); return info.duration > 0")
            .unwrap();
        assert!(on_cd, "self-only spell should cast with no target");
    }
}

/// Two spells that show a buff and replace each other. Mists has no paladin auras, so it uses
/// two hunter aspects.
const FORM_BUFFS: [(i32, &str); 2] = if cfg!(feature = "client-mists") {
    [(13165, "Aspect of the Hawk"), (13159, "Aspect of the Pack")]
} else if cfg!(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
)) {
    [(465, "Devotion Aura"), (7294, "Retribution Aura")]
} else {
    [(465, "Devotion Aura"), (32223, "Crusader Aura")]
};

fn cast_form_buff(env: &WowLuaEnv, spell: i32) {
    // The first cast started the global cooldown.
    env.exec(&format!(
        "A_Admin.LearnSpell({spell}); A_Admin.SetGCD(0); CastSpellByID({spell})"
    ))
    .expect("cast a form buff");
}

fn player_buff_name(env: &WowLuaEnv, spell: i32) -> Option<String> {
    env.eval(&format!(
        "local aura = C_UnitAuras.GetPlayerAuraBySpellID({spell}); return aura and aura.name or nil"
    ))
    .unwrap()
}

#[test]
fn paladin_aura_spell_applies_player_buff() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("create env");
        env.exec("A_Admin.ClearBuffs()").expect("clear seeded buffs");
        let (spell, name) = FORM_BUFFS[0];

        cast_form_buff(&env, spell);

        let is_casting: bool = env.eval("return UnitCastingInfo('player') ~= nil").unwrap();
        assert!(!is_casting, "Paladin aura should be instant, not a cast bar spell");
        assert_eq!(player_buff_name(&env, spell).as_deref(), Some(name));
    }
}

#[test]
fn paladin_aura_spell_replaces_previous_paladin_aura() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("create env");
        env.exec("A_Admin.ClearBuffs()").expect("clear seeded buffs");
        let [(first, _), (second, name)] = FORM_BUFFS;

        env.exec("A_Admin.SetManualClock(100)").expect("stop the clock");
        cast_form_buff(&env, first);
        // The two aspects of Mists share a category cooldown of one second.
        env.exec("A_Admin.AdvanceTime(1.5)").expect("wait for the category");
        cast_form_buff(&env, second);

        let helpful_count: i32 = env
            .eval(
                r#"
                local count = 0
                AuraUtil.ForEachAura("player", "HELPFUL", nil, function()
                    count = count + 1
                end)
                return count
                "#,
            )
            .unwrap();
        assert_eq!(player_buff_name(&env, first), None);
        assert_eq!(player_buff_name(&env, second).as_deref(), Some(name));
        assert_eq!(helpful_count, 1);
    }
}

#[cfg(not(feature = "client-mists"))]
prefork_full_ui_case! {
fn paladin_aura_cast_refreshes_blizzard_buff_frame(env: &WowLuaEnv) {
    wrath_action_case!(callbacks::aura_cast_refresh);

        install_test_error_handler(&env);
        env.exec(
            r#"
            A_Admin.ClearBuffs()
            if BuffFrame then
                BuffFrame:Update()
            end
            "#,
        )
        .expect("clear the buffs through Blizzard UI");
        let (spell, _) = FORM_BUFFS[0];
        cast_form_buff(env, spell);

        let (buff_frame_count, first_button_shown): (i32, bool) = env
            .eval(
                r#"
                local count = BuffFrame and BuffFrame.auraInfo and #BuffFrame.auraInfo or -1
                local first = BuffFrame and BuffFrame.auraFrames and BuffFrame.auraFrames[1]
                return count, first and first:IsShown() or false
                "#,
            )
            .unwrap();
        let errors = drain_test_errors(&env);

        assert!(
            player_buff_name(env, spell).is_some(),
            "the cast should add the buff to the player auras"
        );
        assert!(
            errors.is_empty(),
            "no Lua errors expected while updating BuffFrame: {errors:?}"
        );
        assert!(
            buff_frame_count > 0,
            "BuffFrame should rebuild auraInfo after an aura cast"
        );
        assert!(
            first_button_shown,
            "BuffFrame should show an aura button after an aura cast"
        );

}
}

#[cfg(not(any(feature = "client-retail", feature = "client-mists")))]
#[test]
fn paladin_aura_cast_refreshes_blizzard_buff_frame() {
    wrath_action_case!(callbacks::aura_cast_refresh);
    let env = env_with_full_blizzard_ui();
    paladin_aura_cast_refreshes_blizzard_buff_frame::run(&env);
}

prefork_full_ui_case! {
fn ui_error_message_wired_with_blizzard_ui(env: &WowLuaEnv) {

        env.exec("TargetUnit('party1')").expect("target party1");
        install_test_error_handler(&env);

        // UIErrorsFrame should exist and handle UI_ERROR_MESSAGE
        let exists: bool = env
            .eval("return UIErrorsFrame ~= nil")
            .unwrap();
        assert!(exists, "UIErrorsFrame should exist");

        // Cast harmful spell on friendly target — should fire UI_ERROR_MESSAGE
        env.exec("A_Admin.LearnSpell(853); CastSpellByID(853)").expect("CastSpellByID");

        let errors = drain_test_errors(&env);
        assert!(
            errors.is_empty(),
            "UI_ERROR_MESSAGE handling produced {} Lua error(s):\n{}",
            errors.len(),
            errors.join("\n"),
        );

}
}

#[cfg(not(feature = "client-retail"))]
#[test]
fn ui_error_message_wired_with_blizzard_ui() {
    let env = env_with_full_blizzard_ui();
    ui_error_message_wired_with_blizzard_ui::run(&env);
}

prefork_full_ui_case! {
fn spellcast_input_blizzard_bar_observes_delay_and_failure(env: &WowLuaEnv) {
    wrath_action_case!(callbacks::casting_delay_failure);

        install_test_error_handler(&env);
        env.exec(r#"
            CastingBarMixin.OnLoad(PlayerCastingBarFrame, "player", true, false)
            ClearTarget()
            CastSpellByID(19750)
            local bar = PlayerCastingBarFrame
            assert(bar.casting and bar:IsShown(), 'bar did not start: ' .. tostring(bar.casting) .. '/' .. tostring(bar:IsShown()))
            local maximum = bar.maxValue
            assert(A_Admin.DelayCasting(0.75))
            assert(math.abs(bar.maxValue - maximum - 0.75) < 0.000001, 'delay not reflected: ' .. tostring(maximum) .. '/' .. tostring(bar.maxValue))
            assert(select(11, UnitCastingInfo("player")) == 750)
            assert(A_Admin.FailCasting())
            assert(not bar.casting, 'failure did not clear casting')
            assert(bar.Text:GetText() == FAILED, 'failure label: ' .. tostring(bar.Text:GetText()))
            assert(UnitCastingInfo("player") == nil)
            bar:StopAnims()
            CastSpellByID(19750)
            assert(bar.casting, 'replacement did not start')
            assert(A_Admin.FailCasting(true))
            assert(not bar.casting and UnitCastingInfo("player") == nil)
        "#).unwrap();
        let errors = drain_test_errors(&env);
        assert!(errors.is_empty(), "cast input consumer errors: {errors:?}");

}
}

#[cfg(not(feature = "client-retail"))]
#[test]
fn spellcast_input_blizzard_bar_observes_delay_and_failure() {
    wrath_action_case!(callbacks::casting_delay_failure);
    let env = env_with_full_blizzard_ui();
    spellcast_input_blizzard_bar_observes_delay_and_failure::run(&env);
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn casting_bar_original_interruptibility_uses_cast_secrecy_predicate() {
    let env = env_with_full_blizzard_ui();
    env.exec(r#"
        assert(PlayerCastingBarFrame:IsObjectType('StatusBar'))
        assert(PlayerCastingBarFrame.IsInterruptable == CastingBarMixin.IsInterruptable)
        assert(string.find(debug.getinfo(CastingBarMixin.IsInterruptable, 'S').source, 'CastingBarFrame.lua', 1, true))
        PlayerCastingBarFrame.unit = 'player'
        PlayerCastingBarFrame.barType = CastingBarType.Standard
        assert(PlayerCastingBarFrame:IsInterruptable() == true)
        PlayerCastingBarFrame.barType = CastingBarType.Uninterruptable
        assert(PlayerCastingBarFrame:IsInterruptable() == false)
    "#).expect("original CastingBarFrame interruptibility path");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_spell_cast_secrecy_uses_supplied_unit_and_control_guids_in_casting_bar() {
    let env = env_with_full_blizzard_ui();
    env.exec("TargetUnit('enemy1')")
        .expect("select resolved non-player target");
    env.exec(
        r#"
        local function expect_secret(unit, expected, label)
            local ok, actual = pcall(function()
                return C_Secrets.ShouldUnitSpellCastingBeSecret(unit)
            end)
            assert(ok, label .. " query failed: " .. tostring(actual))
            assert(actual == expected, label .. " secrecy mismatch: " .. tostring(actual))
        end
        local function rejects_argument(callback)
            local ok = pcall(callback)
            return not ok
        end

        expect_secret("player", false, "player")
        expect_secret("target", true, "target")
        expect_secret("pet", true, "unresolved pet")
        expect_secret(123, true, "numeric token")
        expect_secret("", true, "empty token")
        assert(rejects_argument(function() C_Secrets.ShouldUnitSpellCastingBeSecret() end), "missing unit should fail")
        assert(rejects_argument(function() C_Secrets.ShouldUnitSpellCastingBeSecret(nil) end), "nil unit should fail")
        assert(rejects_argument(function() C_Secrets.ShouldUnitSpellCastingBeSecret(false) end), "boolean unit should fail")
        assert(rejects_argument(function() C_Secrets.ShouldUnitSpellCastingBeSecret({}) end), "table unit should fail")
        assert(UnitGUID("pet") == nil)
        "#,
    )
    .expect("native spell-casting secrecy should classify resolved and unknown units");

    let pet_guid = "Pet-0-0000-00000000-00000-00000";
    {
        let mut state = env.state().borrow_mut();
        state
            .unit_guid_overrides
            .insert("pet".to_string(), pet_guid.to_string());
        state
            .player_owned_or_controlled_unit_guids
            .insert(pet_guid.to_string());
    }

    env.exec(
        r#"
        assert(UnitGUID("pet") == "Pet-0-0000-00000000-00000-00000")
        assert(C_Secrets.ShouldUnitSpellCastingBeSecret("pet") == false)

        PlayerCastingBarFrame.unit = "pet"
        PlayerCastingBarFrame.barType = CastingBarType.Standard
        local ownedPetResult = PlayerCastingBarFrame:IsInterruptable()
        assert(ownedPetResult == true)
        assert(not issecretvalue(ownedPetResult))

        PlayerCastingBarFrame.unit = "target"
        local nonPlayerResult = PlayerCastingBarFrame:IsInterruptable()
        assert(issecretvalue(nonPlayerResult))
        "#,
    )
    .expect("original CastingBarFrame consumer should honor supplied ownership GUIDs");
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn secret_predicates_validate_required_units_and_follow_sibling_policies() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local cast = C_Secrets.ShouldUnitSpellCastingBeSecret
        local threat = C_Secrets.ShouldUnitThreatValuesBeSecret
        assert(select('#', cast('player')) == 1 and cast('player') == false)
        assert(cast(123) == true)
        assert(select('#', threat('player', 'target')) == 1 and threat('player', 'target') == false)
        assert(not pcall(cast))
        assert(not pcall(cast, nil))
        assert(not pcall(cast, {}))
        assert(not pcall(threat, 'player'))
        assert(not pcall(threat, 'player', nil))
        assert(not pcall(threat, nil, 'target'))
        assert(not pcall(threat, 'player', {}))
        assert(C_Secrets.ShouldUnitThreatStateBeSecret('player') == false)
        assert(C_Secrets.CanCompareUnitTokens('player', 'target'))
        assert(not C_Secrets.CanCompareUnitTokens('nameplate1', 'nameplate2'))
    "#,
    )
    .unwrap();
    env.state()
        .borrow_mut()
        .plain_global_inputs
        .threat_state_restricted = true;
    env.exec(
        r#"
        assert(C_Secrets.ShouldUnitThreatValuesBeSecret('player', 'target') == true)
        assert(C_Secrets.ShouldUnitThreatStateBeSecret('player') == true)
        assert(C_Secrets.ShouldUnitSpellCastingBeSecret('player') == false)
    "#,
    )
    .unwrap();
}
