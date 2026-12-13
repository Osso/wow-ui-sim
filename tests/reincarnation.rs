//! `C_Reincarnation` native contract (Retail + Forever model).
//! VERIFIED (R88ef): four-field start/getter in (guid, name, className,
//! level) order. INFERRED: inactive getter publishes four nils; second
//! start keeps the first; Stop publishes whether it cleared state.
#![cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-ptr"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[test]
fn reincarnation_defaults_to_inactive_with_no_character() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            if C_Reincarnation.IsReincarnating() ~= false then return "active" end
            if select('#', C_Reincarnation.GetReincarnatingCharacter()) ~= 4 then return "arity" end
            local guid, name, className, level = C_Reincarnation.GetReincarnatingCharacter()
            if guid ~= nil or name ~= nil or className ~= nil or level ~= nil then return "fields" end
            if C_Reincarnation.StopReincarnation() ~= false then return "stop" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[test]
fn reincarnation_start_sets_character_fields_in_order() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            C_Reincarnation.StartReincarnation("guid-38", "Ari", "Paladin", 38)
            local guid, name, className, level = C_Reincarnation.GetReincarnatingCharacter()
            if guid ~= "guid-38" or name ~= "Ari" or className ~= "Paladin" or level ~= 38 then
                return "fields"
            end
            if C_Reincarnation.IsReincarnating() ~= true then return "active" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[test]
fn reincarnation_second_start_keeps_first_character() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            C_Reincarnation.StartReincarnation("guid-first", "First", "Mage", 11)
            C_Reincarnation.StartReincarnation("guid-second", "Second", "Rogue", 22)
            local guid, name, className, level = C_Reincarnation.GetReincarnatingCharacter()
            if guid ~= "guid-first" or name ~= "First" or className ~= "Mage" or level ~= 11 then
                return "replaced"
            end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[test]
fn reincarnation_stop_clears_active_state() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            C_Reincarnation.StartReincarnation("guid-stop", "Stop", "Priest", 44)
            if C_Reincarnation.StopReincarnation() ~= true then return "stop-active" end
            if C_Reincarnation.IsReincarnating() ~= false then return "still-active" end
            local guid = C_Reincarnation.GetReincarnatingCharacter()
            if guid ~= nil then return "not-cleared" end
            if C_Reincarnation.StopReincarnation() ~= false then return "stop-inactive" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}
