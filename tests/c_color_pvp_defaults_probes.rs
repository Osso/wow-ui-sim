use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

// The 3.3.5 client has no C_PvP, no brawl and no solo shuffle.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn pvp_no_state_defaults_do_not_override_state_backed_pvp_methods() {
    let env = env();
    // VERIFIED (clean-room Q3): without crowd control the native function returns
    // zero values on every client.
    let cc_check =
        r##"if select("#", C_PvP.GetArenaCrowdControlInfo("player")) ~= 0 then return "cc" end"##;
    // Only the classic clients have the locklist.
    let locklist_check = if cfg!(not(modern_retail_api)) {
        r#"if C_PvP.GetLocklistMap(1) ~= 0 then return "locklist" end
            C_PvP.SetLocklistMap(566)
            if C_PvP.GetLocklistMap(1) ~= 566 then return "state-backed" end"#
    } else {
        ""
    };
    let result: String = env
        .eval(&format!(
            r#"
            if C_PvP.IsInBrawl() ~= false then return "brawl" end
            if C_PvP.IsSoloShuffle() ~= false then return "solo-shuffle" end
            {cc_check}
            {locklist_check}
            return "ok"
            "#
        ))
        .expect("PvP defaults and state-backed methods should be callable");

    assert_eq!(result, "ok");
}
