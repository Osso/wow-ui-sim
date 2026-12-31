#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn load_insecure_addon(env: &WowLuaEnv) {
    let dir = tempfile::tempdir().unwrap();
    let addon = dir.path().join("ProtectedGlobalsProbe");
    std::fs::create_dir(&addon).unwrap();
    let toc = addon.join("ProtectedGlobalsProbe.toc");
    std::fs::write(&toc, "## Title: ProtectedGlobalsProbe\nprobe.lua\n").unwrap();
    std::fs::write(
        addon.join("probe.lua"),
        r#"
        function ProtectedGlobalsTarget() return TargetUnit('player') end
        function ProtectedGlobalsSecurecall() return securecall(TargetUnit, 'player') end
        function ProtectedGlobalsNestedSecurecall() return securecall(ProtectedGlobalsSecureCallback) end
        function ProtectedGlobalsBind(action) return SetBinding('CTRL-F12', action) end
        function ProtectedGlobalsLookBind() return SetMouselookOverrideBinding('F11', 'JUMP') end
        function ProtectedGlobalsPcall() return pcall(TargetUnit, 'player') end
        function ProtectedGlobalsCoroutine() coroutine.wrap(function() TargetUnit('player') end)() end
        function ProtectedGlobalsTimer() C_Timer.After(0, function() TargetUnit('player') end) end
        function ProtectedGlobalsHook()
            hooksecurefunc('ProtectedGlobalsHookTarget', function() TargetUnit('player') end)
        end
    "#,
    )
    .unwrap();
    wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).expect("load tainted addon");
}

#[test]
fn protected_globals_consumer() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape(
        &["Blizzard_Game"],
        &[],
        |env, _| {
            env.exec(
                r#"
                ClearTarget()
                function ProtectedGlobalsSecureCallback() TargetUnit('player') end
                protectedEvents = {}
                local f = CreateFrame('Frame')
                f:RegisterEvent('ADDON_ACTION_FORBIDDEN')
                f:RegisterEvent('ADDON_ACTION_BLOCKED')
                f:SetScript('OnEvent', function(_, event, origin, name)
                    table.insert(protectedEvents, {event, origin, name})
                end)
            "#,
            )
            .unwrap();
            load_insecure_addon(env);
            env.exec(
                r#"
                assert(select('#', ProtectedGlobalsTarget()) == 0)
                assert(not UnitExists('target'), 'insecure TargetUnit changed target')
                assert(protectedEvents[1][1] == 'ADDON_ACTION_FORBIDDEN')
                assert(protectedEvents[1][2] == 'ProtectedGlobalsProbe')
                assert(protectedEvents[1][3] == 'TargetUnit()')
                assert(StaticPopup_Visible('ADDON_ACTION_FORBIDDEN'), 'Blizzard popup missing')
            "#,
            )
            .expect("insecure targeting and popup");
            env.exec(
                r#"
                TargetUnit('player')
                assert(UnitIsUnit('target', 'player'), 'secure targeting failed')
                ClearTarget()
                ProtectedGlobalsSecurecall()
                assert(not UnitExists('target'), 'securecall laundered taint')
                assert(protectedEvents[2][1] == 'ADDON_ACTION_FORBIDDEN')
                assert(protectedEvents[2][2] == 'ProtectedGlobalsProbe')
                assert(protectedEvents[2][3] == 'UNKNOWN()', 'securecall gives no call name')
                ProtectedGlobalsNestedSecurecall()
                assert(not UnitExists('target'), 'securecall callback laundered taint')
                assert(protectedEvents[3][1] == 'ADDON_ACTION_FORBIDDEN')
                assert(protectedEvents[3][2] == 'ProtectedGlobalsProbe')
                assert(protectedEvents[3][3] == 'TargetUnit()')
                ProtectedGlobalsBind('TOGGLEGAMEMENU')
                assert(GetBindingAction('CTRL-F12') == 'TOGGLEGAMEMENU')
            "#,
            )
            .expect("protected and out-of-combat behavior");
            env.state().borrow_mut().player.in_combat = true;
            env.exec(
                r#"
                assert(select('#', ProtectedGlobalsBind('TOGGLEBACKPACK')) == 0)
                assert(GetBindingAction('CTRL-F12') == 'TOGGLEGAMEMENU')
                assert(protectedEvents[4][1] == 'ADDON_ACTION_BLOCKED')
                assert(protectedEvents[4][2] == 'ProtectedGlobalsProbe')
                assert(protectedEvents[4][3] == 'SetBinding()')
                ProtectedGlobalsLookBind()
                assert(protectedEvents[5][1] == 'ADDON_ACTION_BLOCKED')
                assert(protectedEvents[5][3] == 'SetMouselookOverrideBinding()')
                table.remove(protectedEvents)
            "#,
            )
            .expect("in-combat refusal");
            assert!(
                env.state()
                    .borrow()
                    .keybindings
                    .mouselook_overrides
                    .is_empty()
            );
        },
    );
}

#[test]
fn protected_globals_wrapper_routes_keep_addon_taint() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape(
        &["Blizzard_Game"],
        &[],
        |env, _| {
            env.exec(
                r#"
                ClearTarget()
                A_Admin.SetManualClock(0)
                function ProtectedGlobalsHookTarget() end
                forbidden = 0
                local f = CreateFrame('Frame')
                f:RegisterEvent('ADDON_ACTION_FORBIDDEN')
                f:SetScript('OnEvent', function() forbidden = forbidden + 1 end)
            "#,
            )
            .unwrap();
            load_insecure_addon(env);
            env.exec(
                r#"
                ProtectedGlobalsPcall()
                assert(not UnitExists('target'), 'pcall laundered taint')
                assert(forbidden == 1, 'pcall route: ' .. forbidden)
                ProtectedGlobalsCoroutine()
                assert(not UnitExists('target'), 'coroutine.wrap laundered taint')
                assert(forbidden == 2, 'coroutine route: ' .. forbidden)
                ProtectedGlobalsTimer()
                A_Admin.AdvanceTime(0)
                assert(not UnitExists('target'), 'C_Timer callback laundered taint')
                assert(forbidden == 3, 'timer route: ' .. forbidden)
                ProtectedGlobalsHook()
                ProtectedGlobalsHookTarget()
                assert(not UnitExists('target'), 'hooksecurefunc callback laundered taint')
                assert(forbidden == 4, 'hook route: ' .. forbidden)
            "#,
            )
            .expect("wrapper routes stay tainted");
        },
    );
}
