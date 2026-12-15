//! W11 Kiosk publication and offline inactive returns.
//!
//! Evidence: cleanroom-answer-3 W11 (Retail 70688 / Forever 70707). The namespace
//! is the global `Kiosk`; `C_Kiosk` is absent. A common gate byte controls every
//! gated method: while the kiosk is inactive each gated method returns 0 values.
//! `GetKioskLoginInfo` has no gate. `IsEnabled` and `IsCompetitiveModeEnabled`
//! return the state byte while gated on and 0 values while gated off.
//! Retail-only: `GetCharacterTemplateSetIndex`.
//! Forever-only: `GetCharacterTemplateSetID`, `GetSessionDuration`,
//! `GetSecondsRemaining`, `IsSessionTimed`, `IsSessionActive`,
//! `ShouldDeleteAllCharacters`. `Enum.KioskExperience` values are a native
//! input to the two experience getters; the offline gate returns 0 values
//! regardless of the argument, so probes pass a plain number.
//! Active-branch effects send packets and their return counts are UNKNOWN, so
//! this regression asserts only publication and the offline/inactive contract,
//! plus the existing backed session model while a session is supplied.
//! Profiles other than Retail and Forever keep their existing surface.

#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever",
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

const COMMON_METHODS: &[&str] = &[
    "StartSession",
    "IsExpired",
    "EnableGodMode",
    "IsInLobby",
    "RequestHousingReset",
    "IsHousingResetPending",
    "ShutdownSession",
    "GetKioskLoginInfo",
    "IsCompetitiveModeEnabled",
    "IsEnabled",
];

fn eval_ok(env: &WowLuaEnv, source: &str) -> String {
    env.eval(source).expect("kiosk probe should succeed")
}

#[test]
fn retail_kiosk_surface_is_exact_and_inactive_returns_zero_values() {
    #[cfg(not(feature = "client-retail"))]
    return;
    #[cfg(feature = "client-retail")]
    {
        let env = WowLuaEnv::new().unwrap();
        let result = eval_ok(
            &env,
            r#"
            if type(Kiosk) ~= "table" then return "missing_namespace" end
            if C_Kiosk ~= nil then return "c_kiosk" end
            for _, name in ipairs({
                "StartSession", "IsExpired", "EnableGodMode", "IsInLobby",
                "RequestHousingReset", "IsHousingResetPending",
                "ShutdownSession", "GetKioskLoginInfo",
                "IsCompetitiveModeEnabled", "IsEnabled",
                "GetCharacterTemplateSetIndex",
            }) do
                if type(Kiosk[name]) ~= "function" then return "missing:" .. name end
            end
            for _, name in ipairs({
                "GetCharacterTemplateSetID", "GetSessionDuration",
                "GetSecondsRemaining", "IsSessionTimed", "IsSessionActive",
                "ShouldDeleteAllCharacters",
            }) do
                if Kiosk[name] ~= nil then return "extra:" .. name end
            end
            local gated = {
                Kiosk.StartSession, Kiosk.IsExpired, Kiosk.EnableGodMode,
                Kiosk.IsInLobby, Kiosk.RequestHousingReset,
                Kiosk.IsHousingResetPending, Kiosk.ShutdownSession,
                Kiosk.IsCompetitiveModeEnabled, Kiosk.IsEnabled,
                Kiosk.GetCharacterTemplateSetIndex,
            }
            for i, fn in ipairs(gated) do
                if select("#", fn()) ~= 0 then return "inactive_count:" .. i end
            end
            if select("#", Kiosk.GetKioskLoginInfo()) ~= 0 then
                return "inactive_login_info"
            end
            return "ok"
            "#,
        );
        assert_eq!(result, "ok");
    }
}

#[test]
fn forever_kiosk_surface_is_exact_and_inactive_returns_zero_values() {
    #[cfg(not(feature = "client-wowforever"))]
    return;
    #[cfg(feature = "client-wowforever")]
    {
        let env = WowLuaEnv::new().unwrap();
        let result = eval_ok(
            &env,
            r#"
            if type(Kiosk) ~= "table" then return "missing_namespace" end
            if C_Kiosk ~= nil then return "c_kiosk" end
            for _, name in ipairs({
                "StartSession", "IsExpired", "EnableGodMode", "IsInLobby",
                "RequestHousingReset", "IsHousingResetPending",
                "ShutdownSession", "GetKioskLoginInfo",
                "IsCompetitiveModeEnabled", "IsEnabled",
                "GetCharacterTemplateSetID", "GetSessionDuration",
                "GetSecondsRemaining", "IsSessionTimed", "IsSessionActive",
                "ShouldDeleteAllCharacters",
            }) do
                if type(Kiosk[name]) ~= "function" then return "missing:" .. name end
            end
            if Kiosk.GetCharacterTemplateSetIndex ~= nil then
                return "extra:GetCharacterTemplateSetIndex"
            end
            local gated = {
                Kiosk.IsExpired, Kiosk.EnableGodMode, Kiosk.IsInLobby,
                Kiosk.RequestHousingReset, Kiosk.IsHousingResetPending,
                Kiosk.ShutdownSession, Kiosk.IsCompetitiveModeEnabled,
                Kiosk.IsEnabled, Kiosk.GetSecondsRemaining,
                Kiosk.IsSessionTimed, Kiosk.ShouldDeleteAllCharacters,
            }
            for i, fn in ipairs(gated) do
                if select("#", fn()) ~= 0 then return "inactive_count:" .. i end
            end
            if select("#", Kiosk.GetCharacterTemplateSetID(0)) ~= 0 then
                return "inactive_template_set_id"
            end
            if select("#", Kiosk.GetSessionDuration(0)) ~= 0 then
                return "inactive_session_duration"
            end
            if select("#", Kiosk.StartSession(120)) ~= 0 then
                return "inactive_start_session"
            end
            if select("#", Kiosk.GetKioskLoginInfo()) ~= 0 then
                return "inactive_login_info"
            end
            return "ok"
            "#,
        );
        assert_eq!(result, "ok");
    }
}

#[test]
fn supplied_kiosk_session_keeps_backed_active_queries() {
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    return;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    {
        let env = WowLuaEnv::new().unwrap();
        let result = eval_ok(
            &env,
            r#"
            A_Admin.SetKioskSession({
                enabled = true, competitive = true,
                accountName = "account", password = "secret",
                realmAddress = "realm",
            })
            if not Kiosk.IsEnabled() then return "disabled" end
            if not Kiosk.IsCompetitiveModeEnabled() then return "uncompetitive" end
            local account, password, realm = Kiosk.GetKioskLoginInfo()
            if account ~= "account" or password ~= "secret" or realm ~= "realm" then
                return "login_info"
            end
            A_Admin.SetKioskSession({ enabled = false, competitive = false })
            if select("#", Kiosk.IsEnabled()) ~= 0 then return "still_enabled" end
            if select("#", Kiosk.IsCompetitiveModeEnabled()) ~= 0 then
                return "still_competitive"
            end
            return "ok"
            "#,
        );
        assert_eq!(result, "ok");
    }
}

#[cfg(feature = "client-ptr")]
#[test]
fn ptr_kiosk_surface_is_unchanged() {
    let env = WowLuaEnv::new().unwrap();
    let result = eval_ok(
        &env,
        r#"
        if Kiosk ~= nil and type(Kiosk) == "table" then
            for _, name in ipairs({
                "StartSession", "IsExpired", "EnableGodMode", "IsInLobby",
                "RequestHousingReset", "IsHousingResetPending",
                "ShutdownSession", "GetCharacterTemplateSetIndex",
                "GetCharacterTemplateSetID", "GetSessionDuration",
                "GetSecondsRemaining", "IsSessionTimed",
                "ShouldDeleteAllCharacters",
            }) do
                if Kiosk[name] ~= nil then return "published:" .. name end
            end
        end
        return "ok"
        "#,
    );
    assert_eq!(result, "ok");
}

#[cfg(not(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-ptr"
)))]
#[test]
fn legacy_kiosk_surface_keeps_only_inert_defaults() {
    let env = WowLuaEnv::new().unwrap();
    let result = eval_ok(
        &env,
        r#"
        if type(Kiosk) ~= "table" then return "missing_namespace" end
        for _, name in ipairs({
            "StartSession", "IsExpired", "EnableGodMode", "IsInLobby",
            "RequestHousingReset", "IsHousingResetPending",
            "ShutdownSession", "GetCharacterTemplateSetIndex",
            "GetCharacterTemplateSetID", "GetSessionDuration",
            "GetSecondsRemaining", "IsSessionTimed", "IsSessionActive",
            "ShouldDeleteAllCharacters",
        }) do
            if Kiosk[name] ~= nil then return "published:" .. name end
        end
        if Kiosk.IsEnabled() ~= false then return "enabled" end
        if Kiosk.IsCompetitiveModeEnabled() ~= false then return "competitive" end
        return "ok"
        "#,
    );
    assert_eq!(result, "ok");
    let _ = COMMON_METHODS;
}
