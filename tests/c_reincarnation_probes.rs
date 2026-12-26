//! `C_Reincarnation` lifecycle probes restored with the base test
//! shapes on every profile that had the API at base 7a83d78d65.
//! INFERRED policy (docs/specs/reincarnation.md): scalar four-field
//! start/getter on all profiles; second start replaces; Forever Start
//! returns zero values (VERIFIED, keepmodels86 answer:7) and Stop
//! exists returning zero values (VERIFIED, answer:6); other profiles
//! return booleans from Start/Stop (base Lua lifecycle). Retail
//! inactive name/class/level and rule-10 gate VERIFIED (answer:4-5);
//! inactive GUID nil INFERRED (answer:5).
//! The Retail client has no `C_Reincarnation`.
#![cfg(not(feature = "client-retail"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[cfg(not(any(
    feature = "client-wowforever",
    feature = "client-retail",
    feature = "client-ptr"
)))]
#[test]
fn reincarnation_defaults_start_and_stop_character_state() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            if C_Reincarnation.IsReincarnating() ~= false then return "initial-active" end
            if C_Reincarnation.GetReincarnatingCharacter() ~= nil then return "initial-character" end
            if C_Reincarnation.StartReincarnation("guid-1", "Ari", "Paladin", 61) ~= true then return "start" end
            if C_Reincarnation.IsReincarnating() ~= true then return "active" end
            local guid, name, className, level = C_Reincarnation.GetReincarnatingCharacter()
            if guid ~= "guid-1" or name ~= "Ari" or className ~= "Paladin" or level ~= 61 then return "character" end
            if C_Reincarnation.StartReincarnation("guid-2", "Bee", "Priest", 70) ~= false then return "double-start" end
            local guid2 = C_Reincarnation.GetReincarnatingCharacter()
            if guid2 ~= "guid-2" then return "replaced" end
            if C_Reincarnation.StopReincarnation() ~= true then return "stop" end
            if C_Reincarnation.IsReincarnating() ~= false then return "inactive" end
            if C_Reincarnation.GetReincarnatingCharacter() ~= nil then return "cleared" end
            if C_Reincarnation.StopReincarnation() ~= false then return "double-stop" end
            return "ok"
            "#,
        )
        .expect("reincarnation model should be callable");

    assert_eq!(result, "ok");
}

#[cfg(not(modern_retail_api))]
#[test]
fn reincarnation_start_reports_first_true_second_false() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            if C_Reincarnation.StartReincarnation("guid-1", "Ari", "Paladin", 61) ~= true then return "first" end
            if C_Reincarnation.StartReincarnation("guid-2", "Bee", "Priest", 70) ~= false then return "second" end
            return "ok"
            "#,
        )
        .expect("reincarnation model should be callable");

    assert_eq!(result, "ok");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn reincarnation_defaults_and_start_character_state() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            if C_Reincarnation.IsReincarnating() ~= false then return "initial-active" end
            if C_Reincarnation.GetReincarnatingCharacter() ~= nil then return "initial-character" end
            if select('#', C_Reincarnation.StartReincarnation("guid-1", "Ari", "Paladin", 61)) ~= 0 then return "start-arity" end
            if C_Reincarnation.IsReincarnating() ~= true then return "active" end
            local guid, name, className, level = C_Reincarnation.GetReincarnatingCharacter()
            if guid ~= "guid-1" or name ~= "Ari" or className ~= "Paladin" or level ~= 61 then return "character" end
            C_Reincarnation.StartReincarnation("guid-2", "Bee", "Priest", 70)
            local guid2 = C_Reincarnation.GetReincarnatingCharacter()
            if guid2 ~= "guid-2" then return "replaced" end
            return "ok"
            "#,
        )
        .expect("reincarnation model should be callable");

    assert_eq!(result, "ok");
}

/// PTR variant: IsReincarnating gates on game rule 10 (VERIFIED,
/// keepmodels86 answer:4); inactive tuple nil/""/""/0 (answer:5).
#[cfg(feature = "client-ptr")]
#[test]
fn reincarnation_ptr_gates_on_rule_10() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local guid, name, className, level = C_Reincarnation.GetReincarnatingCharacter()
            if guid ~= nil or name ~= "" or className ~= "" or level ~= 0 then return "inactive" end
            if C_Reincarnation.StartReincarnation("guid-1", "Ari", "Paladin", 61) ~= true then return "start" end
            if C_Reincarnation.IsReincarnating() ~= false then return "gate" end
            A_Admin.SetGameRuleByID(10, 1)
            if C_Reincarnation.IsReincarnating() ~= true then return "active" end
            return "ok"
            "#,
        )
        .expect("reincarnation model should be callable");
    assert_eq!(result, "ok");
}
