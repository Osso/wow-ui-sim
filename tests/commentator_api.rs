use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

fn result_of(code: &str) -> Result<String, String> {
    let env = env();
    env.state().borrow_mut().party_group_active = true;
    env.exec(code).map_err(|error| error.to_string())?;
    Ok("ok".to_string())
}

fn lockdown_result_of(code: &str) -> Result<String, String> {
    let env = env();
    env.state().borrow_mut().party_group_active = true;
    env.state().borrow_mut().spectating = true;
    env.state().borrow_mut().outgoing_addon_chat_restricted = true;
    env.exec(code).map_err(|error| error.to_string())?;
    Ok("ok".to_string())
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
#[test]
fn commentator_send_addon_message_returns_success() {
    let result = result_of(
        r#"
        assert(type(C_Commentator.SendAddonMessage) == "function")
        assert(C_Commentator.SendAddonMessage("CDSyncTR", "1,2,3", "PARTY") == 0)
        assert(C_Commentator.SendAddonMessage("CDSyncTR", "1,2,3") == 0)
        "#,
    );
    assert_eq!(result, Ok("ok".to_string()));
}

#[cfg(not(any(feature = "retail-12-0-0", feature = "client-wowforever")))]
#[test]
fn commentator_send_addon_message_absent_on_classic() {
    // VERIFIED: Classic declarations omit SendAddonMessage and no
    // runtime-selected loader reaches MessageQueue.lua there.
    let published: bool = env()
        .eval("return rawget(C_Commentator, \"SendAddonMessage\") ~= nil")
        .unwrap();
    assert!(!published);
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
#[test]
fn commentator_send_addon_message_rejects_by_body_semantics() {
    let result = result_of(
        r#"
        assert(not pcall(C_Commentator.SendAddonMessage, nil, "data"))
        assert(not pcall(C_Commentator.SendAddonMessage, "ACE", nil))
        assert(not pcall(C_Commentator.SendAddonMessage))
        assert(not pcall(C_Commentator.SendAddonMessage, true, "data"))
        assert(not pcall(C_Commentator.SendAddonMessage, "ACE", {}))
        assert(not pcall(C_Commentator.SendAddonMessage, function() end, "data"))
        assert(C_Commentator.SendAddonMessage("", "data", "PARTY") == 1)
        assert(C_Commentator.SendAddonMessage(string.rep("p", 16), "data") == 1)
        assert(C_Commentator.SendAddonMessage("ACE", "") == 2)
        assert(C_Commentator.SendAddonMessage(123, 456) == 0)
        assert(C_Commentator.SendAddonMessage(-2e14, "m", "PARTY") == 0)
        assert(C_Commentator.SendAddonMessage("-2e+14", "m", "PARTY") == 0)
        "#,
    );
    assert_eq!(result, Ok("ok".to_string()));
}

#[cfg(all(
    feature = "retail-12-0-5",
    any(feature = "profile-retail", feature = "client-ptr")
))]
#[test]
fn commentator_send_addon_message_logged_publishes_at_interface_gate() {
    let result = result_of(
        r#"
        assert(type(C_Commentator.SendAddonMessageLogged) == "function")
        assert(C_Commentator.SendAddonMessageLogged("CDSyncTR", "1,2,3", "PARTY") == 0)
        assert(not pcall(C_Commentator.SendAddonMessageLogged, nil, "data"))
        "#,
    );
    assert_eq!(result, Ok("ok".to_string()));
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn commentator_send_addon_message_lockdown_gate_returns_11() {
    let result = lockdown_result_of(
        r#"
        assert(C_Commentator.SendAddonMessage("ACE", "data", "PARTY") == 11)
        assert(C_Commentator.SendAddonMessage("", "data", "PARTY") == 11)
        assert(not pcall(C_Commentator.SendAddonMessage, nil, "data"))
        "#,
    );
    assert_eq!(result, Ok("ok".to_string()));
}

#[cfg(any(feature = "client-wowforever", feature = "client-mists"))]
#[test]
fn commentator_send_addon_message_logged_stays_unpublished_below_gate() {
    let env = env();
    let published: bool = env
        .eval("return rawget(C_Commentator, \"SendAddonMessageLogged\") ~= nil")
        .unwrap();
    assert!(!published);
}
