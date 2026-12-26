use crate::common::player_cast::{DAMAGE_SPELL, HEAL_SPELL, cast_to_the_end};
use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn second_unit_filter_receives_modeled_player_and_target_health_events() {
    let env = WowLuaEnv::new().expect("create unit-event environment");
    env.exec(
        r#"
        A_Admin.SetManualClock(1000)
        A_Admin.SetPlayerHealth(50000, 200000)
        A_Admin.SetTarget("Boss", 63, 1, true)
        A_Admin.SetTargetHealth(50000, 200000)
        bothCalls, playerCalls, targetCalls = {}, {}, {}
        local function register(calls, unit1, unit2)
            local frame = CreateFrame("Frame")
            frame:RegisterUnitEvent("UNIT_HEALTH", unit1, unit2)
            frame:SetScript("OnEvent", function(_, event, unit)
                assert(event == "UNIT_HEALTH")
                calls[#calls + 1] = unit
            end)
            return frame
        end
        both = register(bothCalls, "player", "target")
        register(playerCalls, "player")
        register(targetCalls, "target")
        "#,
    )
    .expect("register the units");
    cast_to_the_end(&env, HEAL_SPELL, None); // It heals the player with an enemy target.
    env.exec(
        r#"
        assert(UnitHealth("player") == 70000, "modeled heal must change player health")
        assert(table.concat(bothCalls, ",") == "player", "first unit must receive player heal")
        assert(table.concat(playerCalls, ",") == "player")
        assert(#targetCalls == 0, "target-only filter must suppress player heal")
        "#,
    )
    .expect("the heal of the player");
    cast_to_the_end(&env, DAMAGE_SPELL.0, None);
    let target_health: i32 = env.eval(r#"return UnitHealth("target")"#).unwrap();
    assert_eq!(target_health, 50_000 - DAMAGE_SPELL.1);
    env.exec(
        r#"
        assert(table.concat(targetCalls, ",") == "target", "single-unit control receives damage")
        assert(table.concat(playerCalls, ",") == "player", "player-only filter suppresses target damage")
        assert(table.concat(bothCalls, ",") == "player,target", "second unit must receive target damage")
        local registered, firstUnit = both:IsEventRegistered("UNIT_HEALTH")
        assert(registered and firstUnit == "player", "existing first-unit query remains unchanged")
        "#,
    )
    .expect("both registered units receive modeled health events");
}

#[test]
fn reregistering_and_unregistering_clear_the_second_unit_filter() {
    let env = WowLuaEnv::new().expect("create unit-event lifecycle environment");
    env.exec(
        r#"
        local calls = {}
        local frame = CreateFrame("Frame")
        frame:SetScript("OnEvent", function(_, _, unit)
            calls[#calls + 1] = unit
        end)
        frame:RegisterUnitEvent("UNIT_HEALTH", "player", "target")
        A_Admin.FireEvent("UNIT_HEALTH", "focus")
        assert(#calls == 0, "two-unit filter must not become an unfiltered registration")
        frame:RegisterUnitEvent("UNIT_HEALTH", "player")
        A_Admin.FireEvent("UNIT_HEALTH", "target")
        A_Admin.FireEvent("UNIT_HEALTH", "player")
        assert(table.concat(calls, ",") == "player", "single-unit registration replaces both-unit filter")

        frame:RegisterUnitEvent("UNIT_HEALTH", "player", "target")
        frame:UnregisterEvent("UNIT_HEALTH")
        A_Admin.FireEvent("UNIT_HEALTH", "player")
        A_Admin.FireEvent("UNIT_HEALTH", "target")
        assert(table.concat(calls, ",") == "player", "unregister removes both units")
        assert(not frame:IsEventRegistered("UNIT_HEALTH"))

        frame:RegisterUnitEvent("UNIT_HEALTH", "player", "target")
        frame:UnregisterAllEvents()
        A_Admin.FireEvent("UNIT_HEALTH", "player")
        A_Admin.FireEvent("UNIT_HEALTH", "target")
        assert(table.concat(calls, ",") == "player", "unregister-all removes both units")
        "#,
    )
    .expect("unit-event filter lifecycle preserves single-unit and unregister behavior");
}

/// Registers `UNIT_HEALTH` for `units`, fires it for `fired`, and returns the
/// payload units that reach the handler.
fn received_units(env: &WowLuaEnv, units: &str, fired: &[&str]) -> String {
    let fired = fired.join("','");
    env.eval(&format!(
        r#"
        local calls = {{}}
        local frame = CreateFrame("Frame")
        frame:SetScript("OnEvent", function(_, _, unit) calls[#calls + 1] = unit end)
        frame:RegisterUnitEvent("UNIT_HEALTH", {units})
        for _, unit in ipairs({{'{fired}'}}) do A_Admin.FireEvent("UNIT_HEALTH", unit) end
        frame:UnregisterAllEvents()
        return table.concat(calls, ",")
        "#
    ))
    .expect("unit-event filter should register and dispatch")
}

#[test]
fn unit_filter_ignores_case_and_delivers_the_client_token() {
    let env = WowLuaEnv::new().expect("create unit-event environment");
    let fired = ["target", "player", "targettarget", "focustarget"];
    assert_eq!(received_units(&env, "'Player'", &fired), "player");
    assert_eq!(
        received_units(&env, "'TargetTarget', 'FOCUSTARGET'", &fired),
        "targettarget,focustarget"
    );
}

#[test]
fn unit_filter_reads_four_units_and_skips_unknown_units() {
    let env = WowLuaEnv::new().expect("create unit-event environment");
    let five = "'party1', 'party2', 'party3', 'party4', 'player'";
    assert_eq!(
        received_units(&env, five, &["player", "party1", "party4"]),
        "party1,party4"
    );
    assert_eq!(
        received_units(&env, "'bogus', 'player'", &["target", "player"]),
        "player"
    );
}

#[test]
fn unit_filter_with_only_unknown_units_is_no_filter() {
    let env = WowLuaEnv::new().expect("create unit-event environment");
    let unknown = "'party1target', 'targetpet', 'playertarget'";
    assert_eq!(
        received_units(&env, unknown, &["player", "target"]),
        "player,target"
    );
}
