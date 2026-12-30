use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn restricted_actions_defaults_are_permissive() {
    let env = env();
    let result: (bool, i32) = env
        .eval(
            r#"
            local frame = CreateFrame('Frame')
            return C_RestrictedActions.CheckAllowProtectedFunctions(frame),
                C_RestrictedActions.GetAddOnRestrictionState(Enum.AddOnRestrictionType.Combat)
            "#,
        )
        .expect("restricted action defaults should be callable on a frame");

    assert_eq!(result, (true, 0));
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn restricted_actions_silent_check_does_not_report_blocked_action() {
    let env = env();
    let result: (bool, bool, bool, i32, i32) = env
        .eval(
            r#"
            local events = 0
            local listener = CreateFrame('Frame')
            listener:RegisterEvent('ADDON_ACTION_BLOCKED')
            listener:SetScript('OnEvent', function() events = events + 1 end)
            local frame = CreateFrame('Frame', 'ProtectedPermissionProbe')
            A_Admin.SetFrameProtected('ProtectedPermissionProbe', true)
            A_Admin.SetInCombat(true)
            local check = C_RestrictedActions.CheckAllowProtectedFunctions
            local secure = check(frame)
            forceinsecure()
            local silent = check(frame, true)
            local afterSilent = events
            local reported = check(frame)
            return secure, silent, reported, afterSilent, events
            "#,
        )
        .expect("permission checks should return and optionally report blocked actions");
    assert_eq!(result, (true, false, false, 0, 1));
}
