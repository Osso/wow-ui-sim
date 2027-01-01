use crate::common;
use crate::common::blizzard_ui_dir;

use wow_ui_sim::loader::{discover_blizzard_addons_for_screen, load_addon};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::startup::settle_headless_startup;

fn load_settled_game_ui() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.set_screen_mode(ScreenKind::Game);
    env.state().borrow_mut().addon_base_paths = vec![blizzard_ui_dir()];

    common::load_profile_framexml(&env);
    let addons = discover_blizzard_addons_for_screen(&blizzard_ui_dir(), ScreenKind::Game);
    for (name, toc_path) in &addons {
        load_addon(&env.loader_env(), toc_path)
            .unwrap_or_else(|err| panic!("Failed to load Blizzard addon {name}: {err}"));
    }

    crate::common::load_startup_bootstraps(&env);
    env.apply_post_load_workarounds();
    settle_headless_startup(&env);
    env
}

/// The functions that the stock UI must run once in each frame.
const ONCE_PER_FRAME: &[&str] = if cfg!(modern_retail_api) {
    &["FCF_OnUpdate"]
} else if cfg!(feature = "client-wrath") {
    &[
        "FCF_OnUpdate",
        "ButtonPulse_OnUpdate",
        "UnitPopup_OnUpdate",
        "RequestBattlefieldPositions",
        "AnimatedShine_OnUpdate",
        "AutoCastShine_OnUpdate",
        "LFRBrowseFrame_OnUpdateAlways",
        "BNToastFrame_OnUpdate",
    ]
} else if cfg!(feature = "client-mists") {
    &[
        "FCF_OnUpdate",
        "ButtonPulse_OnUpdate",
        "AnimatedShine_OnUpdate",
    ]
} else {
    &[
        "FCF_OnUpdate",
        "ButtonPulse_OnUpdate",
        "AnimatedShine_OnUpdate",
        "BattlefieldFrame_OnUpdate",
    ]
};

#[test]
fn stock_update_functions_run_once_per_frame() {
    test_timeout! {
        let env = load_settled_game_ui();
        env.exec("UpdateCounts = {}").unwrap();
        for name in ONCE_PER_FRAME {
            env.exec(&format!(
                r#"
                UpdateCounts.{name} = 0
                hooksecurefunc("{name}", function() UpdateCounts.{name} = UpdateCounts.{name} + 1 end)
                "#
            ))
            .unwrap();
        }

        env.fire_on_update(0.016).unwrap();

        for name in ONCE_PER_FRAME {
            let count: i32 = env.eval(&format!("return UpdateCounts.{name}")).unwrap();
            assert_eq!(count, 1, "{name}");
        }
        let has_script: bool = env.eval("return UIParent:GetScript('OnUpdate') ~= nil").unwrap();
        assert_eq!(has_script, !cfg!(modern_retail_api));
    }
}

/// The stock startup code, `UIParent.lua` on the Classic clients, starts the callbacks that wait
/// for the saved variables.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn startup_runs_the_variables_loaded_callbacks() {
    test_timeout! {
        let env = load_settled_game_ui();
        let ran: bool = env
            .eval(
                r#"
                local ran = false
                EventUtil.ContinueOnVariablesLoaded(function() ran = true end)
                return ran
                "#,
            )
            .unwrap();
        assert!(ran);
    }
}

/// Each aura has one button. A second `Setup` of a member frame makes a second pool of buttons.
#[cfg(classic_client_api)]
#[test]
fn a_party_member_shows_each_aura_once() {
    test_timeout! {
        let env = load_settled_game_ui();
        let (members, auras, doubled): (i32, i32, String) = env
            .eval(
                r#"
                local members, auras, doubled = 0, 0, {}
                for member in PartyFrame.PartyMemberFramePool:EnumerateActive() do
                    if member:IsVisible() then members = members + 1 end
                    local seen = {}
                    for _, button in ipairs({ member.AuraFrameContainer:GetChildren() }) do
                        if button:IsShown() and button.auraInstanceID then
                            auras = auras + 1
                            if seen[button.auraInstanceID] then
                                table.insert(doubled, member.unitToken .. ":" .. button.auraInstanceID)
                            end
                            seen[button.auraInstanceID] = true
                        end
                    end
                end
                return members, auras, table.concat(doubled, " ")
                "#,
            )
            .unwrap();
        assert_eq!(members, 4, "the start makes a party of four others");
        assert!(auras > 0, "a member has an aura");
        assert_eq!(doubled, "");
    }
}

#[test]
fn button_pulse_onupdate_still_updates_active_buttons() {
    test_timeout! {
        let env = load_settled_game_ui();

        env.exec(
            r#"
            local button = CreateFrame("Button", "ButtonPulseProbe", UIParent)
            button:Show()
            SetButtonPulse(button, 1.0, -0.2)
            "#,
        )
        .unwrap();

        env.fire_on_update(0.016).unwrap();

        let (highlight_locked, pulse_on, pulse_time_left): (bool, i32, f64) = env
            .eval(
                r#"
                return ButtonPulseProbe:IsHighlightLocked(), ButtonPulseProbe.pulseOn, ButtonPulseProbe.pulseTimeLeft
                "#,
            )
            .unwrap();

        assert!(highlight_locked, "active pulsing button should lock highlight");
        assert_eq!(pulse_on, 1, "active pulsing button should flip pulseOn");
        assert!(
            (0.0..1.0).contains(&pulse_time_left),
            "active pulsing button should consume elapsed time"
        );

        env.exec("ButtonPulse_StopPulse(ButtonPulseProbe)").unwrap();
    }
}

fn assert_legacy_animated_shine(env: &WowLuaEnv) {
    env.exec(
        r#"
        local owner = CreateFrame("Frame", "AnimatedShineProbe", UIParent)
        owner:SetSize(100, 100)
        local shine = CreateFrame("Frame", "AnimatedShineProbeShine", owner, "AnimatedShineTemplate")
        shine:SetSize(100, 100)
        AnimatedShine_Start(owner)
        "#,
    )
    .unwrap();
    env.fire_on_update(0.016).unwrap();
    let timer: f64 = env.eval("return AnimatedShineProbe.timer").unwrap();
    assert!(
        (timer - 0.016).abs() < f64::EPSILON,
        "active shine should consume elapsed time"
    );
    env.exec(
        r#"
        local point, relative, relativePoint, x, y = AnimatedShineProbeShine1:GetPoint()
        assert(point == "CENTER" and relative == AnimatedShineProbeShine)
        assert(relativePoint == "TOPLEFT" and x > 0 and y == 0)
        AnimatedShine_Stop(AnimatedShineProbe)
        assert(not AnimatedShineProbeShine1:IsShown())
        "#,
    )
    .unwrap();
}

#[test]
fn animated_shine_onupdate_still_updates_active_shines() {
    test_timeout! {
        let env = load_settled_game_ui();

        if wow_ui_sim::client_profile::ACTIVE == wow_ui_sim::client_profile::ClientProfile::Wrath {
            assert_legacy_animated_shine(&env);
            return;
        }

        env.exec(
            r#"
            local shine = CreateFrame("Frame", "AnimatedShineProbe", UIParent)
            shine:SetSize(100, 100)
            shine:Show()
            Mixin(shine, AnimatedShineMixin)

            for index = 1, 4 do
                local texture = shine:CreateTexture(nil, "ARTWORK")
                texture:SetSize(10, 10)
                shine["Shine" .. index] = texture
            end

            shine:Start()
            "#,
        )
        .unwrap();

        env.fire_on_update(0.016).unwrap();

        let (timer, point, relative_point, x, y): (f64, String, String, f64, f64) = env
            .eval(
                r#"
                local point, _, relativePoint, x, y = AnimatedShineProbe.Shine1:GetPoint()
                return AnimatedShineProbe.timer, point, relativePoint, x, y
                "#,
            )
            .unwrap();

        assert!((timer - 0.016).abs() < f64::EPSILON, "active shine should consume elapsed time");
        assert_eq!(point, "CENTER", "active shine should update its anchor point");
        assert_eq!(relative_point, "TOPLEFT", "active shine should follow the first animation path");
        assert!(x > 0.0, "active shine should move along its first animation path");
        assert_eq!(y, 0.0, "first animation path should not offset vertically");

        env.exec("AnimatedShineProbe:Stop()").unwrap();
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn selected_floating_chat_onupdate_preserves_original_consumer() {
    test_timeout! {
        let env = load_settled_game_ui();
        env.exec(r#"
            local callback = assert(EventRegistry.onUpdateCallbacksByOwner[FloatingChatFrameMixin])
            local savedFrames, savedMoving = CHAT_FRAMES, MOVING_CHATFRAME
            CHAT_FRAMES = {}
            callback(FloatingChatFrameMixin, 0.125)
            local frame, tab = ChatFrame1, ChatFrame1Tab
            local savedDocked = frame.isDocked
            frame:Show()
            CHAT_FRAMES, MOVING_CHATFRAME = { "ChatFrame1" }, frame
            for _, docked in ipairs({ false, true }) do
                frame.isDocked, frame.hasBeenFaded, frame.mouseOutTime = docked, false, 12
                tab:SetAlpha(0)
                callback(FloatingChatFrameMixin, 0.125)
                for tick = 1, 10 do UIFrameFade_OnUpdate(frame, 0.05) end
                assert(frame.mouseOutTime == 0, "moving chat must reset fade timer")
                assert(tab:GetAlpha() > 0, "original chat callback must fade in its tab")
            end
            frame.isDocked = savedDocked
            CHAT_FRAMES, MOVING_CHATFRAME = savedFrames, savedMoving
        "#).expect("selected original FloatingChatFrame OnUpdate consumer must run");
    }
}
