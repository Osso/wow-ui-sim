//! `C_ActionBar.EnableActionRangeCheck` and `ACTION_RANGE_CHECK_UPDATE`. See
//! `docs/specs/action-range-check.md`. Wrath has neither: its button asks `IsActionInRange` itself
//! (`FrameXML/ActionButton.lua:467`).
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

/// PTR and Forever check at the enable call; the other clients check at the next tick only.
const CHECKS_AT_ENABLE: bool = cfg!(ptr_forever_api);

/// Slot 7 holds Hammer of Justice (853), slot 8 Flash of Light (19750).
const HELPERS: &str = r#"
    A_Admin.SetActionSlot(7, 853)
    A_Admin.SetActionSlot(8, 19750)
    enable = C_ActionBar.EnableActionRangeCheck
    range = A_Admin.SetSpellInRange
    local received = {}
    local watcher = CreateFrame("Frame")
    watcher:RegisterEvent("ACTION_RANGE_CHECK_UPDATE")
    watcher:SetScript("OnEvent", function(_, _, ...)
        assert(select('#', ...) == 3, "three values")
        local slot, inRange, checksRange = ...
        received[#received + 1] = slot .. ":" .. tostring(inRange) .. ":" .. tostring(checksRange)
    end)
    -- The events since the last call, each as "slot:isInRange:checksRange".
    function expectEvents(...)
        local actual, expected = table.concat(received, " "), table.concat({...}, " ")
        assert(actual == expected, "expected '" .. expected .. "', got '" .. actual .. "'")
        received = {}
    end
    function expectQuery(slot, unit, expected)
        local actual = C_ActionBar.IsActionInRange(slot, unit)
        assert(actual == expected, slot .. " " .. tostring(unit) .. ": " .. tostring(actual))
    end
"#;

fn range_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create env");
    run(&env, HELPERS);
    env
}

fn run(env: &WowLuaEnv, lua: &str) {
    env.exec(lua).expect("range script");
}

/// Run `lua`, then one world update.
fn tick(env: &WowLuaEnv, lua: &str) {
    run(env, lua);
    env.fire_on_update(0.01).expect("world update");
}

/// Slot 7 is enabled, and its first event with a near target is read.
fn near_env() -> WowLuaEnv {
    let env = range_env();
    tick(
        &env,
        "TargetUnit('enemy1') range(853, 'target', true) enable(7, true)",
    );
    run(&env, "expectEvents('7:true:true')");
    env
}

#[test]
fn the_first_check_sends_an_event_without_a_target() {
    let env = range_env();
    tick(&env, "enable(7, true)");
    tick(&env, "expectEvents('7:false:false')");
    run(&env, "expectEvents()");
}

#[test]
fn the_client_decides_whether_the_enable_call_checks() {
    let env = range_env();
    let at_enable = if CHECKS_AT_ENABLE {
        "'7:false:false'"
    } else {
        ""
    };
    run(&env, &format!("enable(7, true) expectEvents({at_enable})"));
    let at_tick = if CHECKS_AT_ENABLE {
        ""
    } else {
        "'7:false:false'"
    };
    tick(&env, "");
    run(&env, &format!("expectEvents({at_tick})"));
    // A repeated enable: at once on PTR and Forever, no event on the other clients.
    tick(&env, "enable(7, true)");
    run(&env, &format!("expectEvents({at_enable})"));
}

#[test]
fn a_later_check_sends_only_a_change_and_a_lost_check_keeps_the_old_range() {
    let env = near_env();
    tick(&env, "");
    tick(&env, "expectEvents() range(853, 'target', false)");
    tick(
        &env,
        "expectEvents('7:false:true') range(853, 'target', true)",
    );
    tick(&env, "expectEvents('7:true:true') ClearTarget()");
    tick(&env, "expectEvents('7:true:false')");
    tick(&env, "expectEvents() TargetUnit('enemy1')");
    run(&env, "expectEvents('7:true:true')");
}

#[test]
fn the_check_runs_until_the_last_disable() {
    let env = near_env();
    tick(&env, "enable(7, true)");
    run(
        &env,
        if CHECKS_AT_ENABLE {
            "expectEvents('7:true:true')"
        } else {
            "expectEvents()"
        },
    );
    tick(&env, "enable(7, false) range(853, 'target', false)");
    tick(
        &env,
        "expectEvents('7:false:true') enable(7, false) range(853, 'target', true)",
    );
    tick(&env, "expectEvents() enable(7, true)");
    run(&env, "expectEvents('7:true:true')");
}

#[test]
fn a_disable_too_many_takes_one_enable_to_repair() {
    let env = range_env();
    tick(&env, "enable(7, false)");
    tick(&env, "expectEvents() enable(7, true)");
    tick(&env, "expectEvents() enable(7, true)");
    run(&env, "expectEvents('7:false:false')");
}

#[test]
fn an_enable_stays_when_the_content_of_the_slot_changes() {
    let env = near_env();
    tick(&env, "A_Admin.ClearActionSlot(7)");
    tick(
        &env,
        "expectEvents('7:true:false') range(133, 'target', false)",
    );
    tick(&env, "expectEvents() A_Admin.SetActionSlot(7, 133)");
    run(&env, "expectEvents('7:false:true')");
}

#[test]
fn a_unit_that_the_spell_cannot_have_has_no_check() {
    let env = near_env();
    tick(
        &env,
        r#"
        range(853, "player", true)
        expectQuery(7, "target", true)
        expectQuery(7, "player", nil)
        A_Admin.SetTargetHealth(0, 85000)
        "#,
    );
    run(
        &env,
        "expectEvents('7:true:false') expectQuery(7, nil, nil)",
    );
}

/// INFERRED: the client ignores a slot number that it does not have.
#[test]
fn a_slot_outside_the_client_is_ignored() {
    let env = range_env();
    let last = if CHECKS_AT_ENABLE { 408 } else { 228 };
    tick(
        &env,
        &format!("enable(0, true) enable({last} + 1, true) enable(-1, true) expectEvents()"),
    );
    tick(&env, &format!("expectEvents() enable({last}, true)"));
    run(&env, &format!("expectEvents('{last}:false:false')"));
}

/// The sweep goes slot by slot, so slot 8 has no check after the handler of slot 7 disables it.
#[test]
fn a_handler_can_disable_a_later_slot_of_the_sweep() {
    let env = near_env();
    tick(&env, "enable(8, true)");
    tick(
        &env,
        r#"
        expectEvents('8:false:false')
        local handler = CreateFrame("Frame")
        handler:RegisterEvent("ACTION_RANGE_CHECK_UPDATE")
        handler:SetScript("OnEvent", function(_, _, slot)
            if slot == 7 then enable(8, false) end
        end)
        range(19750, "player", true)
        TargetUnit("player")
        "#,
    );
    run(&env, "expectEvents('7:true:false')");
}

/// Brown Horse (458) is a spell on the player only.
#[test]
fn a_spell_on_the_player_only_has_no_check_but_a_first_event() {
    let env = range_env();
    tick(
        &env,
        r#"
        A_Admin.SetActionSlot(9, 458)
        TargetUnit("enemy1")
        range(458, "target", true)
        range(458, "player", true)
        enable(9, true)
        "#,
    );
    run(
        &env,
        "expectEvents('9:false:false') expectQuery(9, nil, nil) expectQuery(9, 'player', nil)",
    );
}

/// Linen Bandage (1251) casts First Aid (746) with a range of 15 yards on every client.
#[test]
fn an_item_uses_the_range_of_its_use_spell() {
    let env = range_env();
    tick(
        &env,
        r#"
        C_Item.PickupItem(1251)
        PlaceAction(9)
        ClearCursor()
        assert(GetActionInfo(9) == "item")
        TargetUnit("player")
        range(746, "target", false)
        enable(9, true)
        "#,
    );
    run(
        &env,
        "expectEvents('9:false:true') expectQuery(9, nil, false)",
    );
}

#[test]
fn a_macro_uses_its_spell_and_its_unit() {
    let env = range_env();
    tick(
        &env,
        r#"
        C_CVar.SetCVar("autoSelfCast", "0")
        A_Admin.SetMacroActionSlot(9, CreateMacro("Heal", 134400, "/cast [@player] Flash of Light"))
        local spell = C_Spell.GetSpellIDForSpellIdentifier("Flash of Light")
        range(spell, "player", true)
        TargetUnit("enemy1")
        enable(9, true)
        "#,
    );
    run(
        &env,
        "expectEvents('9:true:true') expectQuery(9, nil, true)",
    );
}

#[test]
fn a_helpful_spell_goes_to_the_player_with_the_key_or_the_setting() {
    let env = range_env();
    run(
        &env,
        r#"
        SetModifiedClick("SELFCAST", "ALT")
        range(19750, "player", true)
        TargetUnit("enemy1")
        C_CVar.SetCVar("autoSelfCast", "1")
        expectQuery(8, nil, true)
        C_CVar.SetCVar("autoSelfCast", "0")
        expectQuery(8, nil, nil)
        "#,
    );
    env.state().borrow_mut().modifier_keys.alt = true;
    run(&env, "expectQuery(8, nil, true) expectQuery(7, nil, nil)");
}

/// The clients with a supplied spell replacement.
#[cfg(modern_retail_api)]
#[test]
fn a_replaced_spell_uses_the_range_of_its_replacement() {
    let env = near_env();
    tick(
        &env,
        r#"
        range(133, "target", false)
        A_Admin.SetSpellOverrideObservation(853, 0, true, 0, 133)
        "#,
    );
    run(&env, "expectEvents('7:false:true')");
}
