//! `C_Reincarnation` lifecycle on every profile that had the API at
//! base 7a83d78d65 (all seven): the base Lua workaround on non-Forever
//! profiles and base Forever Rust. The restored model keeps the scalar
//! four-field shape consumers unpack. INFERRED policy (see
//! docs/specs/reincarnation.md): a second start replaces the active
//! character; Forever Start returns zero values and has no Stop member;
//! every other profile's Start returns a boolean and Stop reports
//! whether it cleared state.
use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[cfg(any(
    feature = "client-ptr",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wrath"
))]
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
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn reincarnation_defaults_to_inactive_with_no_character() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            if C_Reincarnation.IsReincarnating() ~= false then return "active" end
            if select('#', C_Reincarnation.GetReincarnatingCharacter()) ~= 4 then return "arity" end
            local guid, name, className, level = C_Reincarnation.GetReincarnatingCharacter()
            if guid ~= nil or name ~= "" or className ~= "" or level ~= 0 then return "fields" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn reincarnation_defaults_to_inactive_with_no_character() {
    let env = env();
    let (active, character_is_nil): (bool, bool) = env
        .eval(
            r#"
            return C_Reincarnation.IsReincarnating(),
                   C_Reincarnation.GetReincarnatingCharacter() == nil
            "#,
        )
        .unwrap();

    assert!(!active, "reincarnation should start inactive");
    assert!(character_is_nil, "no reincarnating character should be set");
}

#[cfg(not(any(
    feature = "client-wowforever",
    feature = "client-retail",
    feature = "client-ptr"
)))]
#[test]
fn reincarnation_start_sets_character_fields_in_order() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local started = C_Reincarnation.StartReincarnation("guid-38", "Ari", "Paladin", 38)
            if started ~= true then return "started" end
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

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn reincarnation_start_sets_character_fields_in_order() {
    // Retail gates IsReincarnating on game rule 10 (VERIFIED,
    // keepmodels86 answer:4; predicate `is_retail_profile`).
    let env = env();
    let result: String = env
        .eval(
            r#"
            local started = C_Reincarnation.StartReincarnation("guid-38", "Ari", "Paladin", 38)
            if started ~= true then return "started" end
            local guid, name, className, level = C_Reincarnation.GetReincarnatingCharacter()
            if guid ~= "guid-38" or name ~= "Ari" or className ~= "Paladin" or level ~= 38 then
                return "fields"
            end
            if C_Reincarnation.IsReincarnating() ~= false then return "gate-off" end
            A_Admin.SetGameRuleByID(10, 1)
            if C_Reincarnation.IsReincarnating() ~= true then return "gate-on" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn reincarnation_start_sets_character_fields_in_order() {
    let env = env();
    let (arity, active, has_guid, has_name): (u32, bool, bool, bool) = env
        .eval(
            r#"
            local arity = select('#', C_Reincarnation.StartReincarnation("guid-38", "Ari", "Paladin", 38))
            local guid, name, className, level = C_Reincarnation.GetReincarnatingCharacter()
            return arity,
                   C_Reincarnation.IsReincarnating(),
                   guid == "guid-38" and name == "Ari" and className == "Paladin" and level == 38,
                   select('#', C_Reincarnation.GetReincarnatingCharacter()) == 4
            "#,
        )
        .unwrap();

    assert_eq!(arity, 0, "Forever StartReincarnation returns zero values");
    assert!(active, "state should become active after start");
    assert!(has_guid, "guid/name/class/level should round-trip in order");
    assert!(has_name, "getter should publish four values");
}

#[test]
fn reincarnation_second_start_replaces_active_character() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            C_Reincarnation.StartReincarnation("guid-first", "First", "Mage", 11)
            C_Reincarnation.StartReincarnation("guid-second", "Second", "Rogue", 22)
            local guid, name, className, level = C_Reincarnation.GetReincarnatingCharacter()
            if guid ~= "guid-second" or name ~= "Second" or className ~= "Rogue" or level ~= 22 then
                return "replaced"
            end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[cfg(not(feature = "client-wowforever"))]
#[test]
fn reincarnation_stop_clears_active_state() {
    let env = env();
    let (stop_when_active, active_after_stop, character_cleared, stop_when_inactive): (
        bool,
        bool,
        bool,
        bool,
    ) = env
        .eval(
            r#"
            C_Reincarnation.StartReincarnation("guid-stop", "Stop", "Priest", 44)
            local stopWhenActive = C_Reincarnation.StopReincarnation()
            local activeAfterStop = C_Reincarnation.IsReincarnating()
            local characterCleared = C_Reincarnation.GetReincarnatingCharacter() == nil
            local stopWhenInactive = C_Reincarnation.StopReincarnation()
            return stopWhenActive, activeAfterStop, characterCleared, stopWhenInactive
            "#,
        )
        .unwrap();

    assert!(
        stop_when_active,
        "StopReincarnation should report true when active"
    );
    assert!(!active_after_stop, "stop should clear active state");
    assert!(
        character_cleared,
        "stop should clear reincarnating character"
    );
    assert!(
        !stop_when_inactive,
        "stopping while already inactive should report false"
    );
}

#[cfg(not(feature = "client-wowforever"))]
#[test]
fn reincarnation_stop_after_second_start_reports_cleared() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            C_Reincarnation.StartReincarnation("guid-first", "First", "Mage", 11)
            local second = C_Reincarnation.StartReincarnation("guid-second", "Second", "Rogue", 22)
            if second ~= false then return "second-result" end
            if C_Reincarnation.StopReincarnation() ~= true then return "stop" end
            if C_Reincarnation.IsReincarnating() ~= false then return "inactive" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[test]
fn reincarnation_rejects_invalid_start_inputs() {
    let env = env();
    let blocked: bool = env
        .eval(
            r#"
            local ok = pcall(C_Reincarnation.StartReincarnation, "bad")
            return not ok and not C_Reincarnation.IsReincarnating()
            "#,
        )
        .unwrap();
    assert!(blocked, "invalid start input should not change state");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn reincarnation_forever_stop_member_returns_zero_values() {
    // VERIFIED (keepmodels86 answer:6): Stop is registered on both
    // builds; Forever successful Stop returns 0 values.
    let env = env();
    let (present, arity, inactive): (bool, u32, bool) = env
        .eval(
            r#"
            C_Reincarnation.StartReincarnation("guid-38", "Ari", "Paladin", 38)
            local present = rawget(C_Reincarnation, "StopReincarnation") ~= nil
            local arity = select('#', C_Reincarnation.StopReincarnation())
            return present, arity, not C_Reincarnation.IsReincarnating()
            "#,
        )
        .unwrap();
    assert!(present, "StopReincarnation must register on Forever");
    assert_eq!(arity, 0, "Forever Stop returns zero values");
    assert!(inactive, "Stop clears the active character");
}
