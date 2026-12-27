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

/// The enable call to 0 has no event on any client. PTR and Forever have no defined native result
/// there (clean room answer 328, C3).
#[test]
fn a_disable_too_many_takes_one_enable_to_repair() {
    let env = range_env();
    tick(&env, "enable(7, false)");
    tick(&env, "expectEvents('7:false:false') enable(7, true)");
    tick(&env, "expectEvents() enable(7, true)");
    run(&env, "expectEvents('7:false:false')");
}

/// VERIFIED on Retail, Mists, PTR and Forever: the sweep has no test of the count (answer 328, C1).
#[test]
fn a_slot_with_a_negative_count_sends_its_changes() {
    let env = range_env();
    tick(
        &env,
        "TargetUnit('enemy1') range(853, 'target', true) enable(7, false)",
    );
    tick(
        &env,
        "expectEvents('7:true:true') range(853, 'target', false)",
    );
    tick(&env, "expectEvents('7:false:true')");
    run(&env, "expectEvents()");
}

/// VERIFIED on Retail, Mists and PTR; INFERRED on Forever that the check sends (answer 328, C4).
#[test]
fn an_enable_that_stays_below_zero_checks_at_once_on_ptr_and_forever() {
    let env = range_env();
    tick(&env, "enable(7, false) enable(7, false)");
    let at_enable = if CHECKS_AT_ENABLE {
        "'7:false:false'"
    } else {
        ""
    };
    tick(
        &env,
        &format!("expectEvents('7:false:false') enable(7, true) expectEvents({at_enable})"),
    );
    run(&env, "expectEvents()");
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

/// Resurrection, Redemption and Rebirth have the corpse of a friendly player only (INFERRED: rows of
/// newer data). The rule of the target mask: VERIFIED on Retail, PTR, Forever and Mists (clean room
/// answer 329, B), INFERRED on Era and Anniversary.
#[test]
fn a_resurrection_has_a_range_to_a_dead_friend_only() {
    let env = range_env();
    run(
        &env,
        r#"
        A_Admin.SetPartySize(1)
        TargetUnit('enemy1')
        local spells = { 2006, 7328, 20484 }
        for index, spell in ipairs(spells) do
            A_Admin.SetActionSlot(8 + index, spell)
            range(spell, "party1", index ~= 2)
            range(spell, "target", true)
            expectQuery(8 + index, "party1", nil)
        end
        A_Admin.KillPartyMember(1)
        A_Admin.SetTargetHealth(0, 85000)
        for index in ipairs(spells) do
            expectQuery(8 + index, "party1", index ~= 2)
            expectQuery(8 + index, "target", nil)
        end
        "#,
    );
}

/// The same answer: a heal has no dead unit. Soulstone (20707) has a living friend, and a dead one where
/// the client has the attribute for it: Retail, PTR and Mists, but not Forever, Era and Anniversary.
#[test]
fn a_helpful_spell_needs_an_attribute_for_a_dead_friend() {
    let env = range_env();
    let has_dead_friend = cfg!(any(feature = "retail-12-1-5", feature = "client-mists"));
    let expected = if has_dead_friend { "true" } else { "nil" };
    run(
        &env,
        &format!(
            r#"
            A_Admin.SetPartySize(1)
            A_Admin.SetActionSlot(9, 20707)
            range(19750, "party1", true)
            range(20707, "party1", true)
            expectQuery(8, "party1", true)
            expectQuery(9, "party1", true)
            A_Admin.KillPartyMember(1)
            expectQuery(8, "party1", nil)
            expectQuery(9, "party1", {expected})
            "#
        ),
    );
}

const LAST_SLOT: u32 = if CHECKS_AT_ENABLE { 408 } else { 228 };

/// INFERRED: the client ignores a slot number that it does not have.
#[test]
fn a_slot_outside_the_client_is_ignored() {
    let env = range_env();
    let outside = format!("enable(0, true) enable({LAST_SLOT} + 1, true) expectEvents()");
    tick(&env, &outside);
    tick(&env, &format!("expectEvents() enable({LAST_SLOT}, true)"));
    run(&env, &format!("expectEvents('{LAST_SLOT}:false:false')"));
}

/// INFERRED: the slot is read as in `C_ActionBar.HasAction` (`tests/action_slot_argument.rs`).
#[test]
fn a_fraction_and_a_numeric_string_select_a_slot() {
    let env = range_env();
    tick(&env, "enable(0.5, true) enable(7.9, true)");
    tick(
        &env,
        &format!("expectEvents('1:false:false', '7:false:false') enable({LAST_SLOT} + 0.5, true)"),
    );
    tick(
        &env,
        &format!("expectEvents('{LAST_SLOT}:false:false') enable('7', false) enable('8', true)"),
    );
    // Slot 7 has no entry now, so only the new slot sends.
    tick(
        &env,
        "expectEvents('8:false:false') TargetUnit('enemy1') range(853, 'target', true)",
    );
    run(&env, "expectEvents()");
}

#[test]
fn an_argument_that_is_no_slot_is_a_usage_error() {
    run(
        &range_env(),
        r#"
        for _, slot in ipairs({ -1, "abc", true, {} }) do
            local ok, message = pcall(enable, slot, true)
            assert(not ok and message:find("outside of expected range", 1, true), tostring(message))
        end
        local ok, message = pcall(enable, nil, true)
        assert(not ok and message:find("C_ActionBar.EnableActionRangeCheck(actionID, enable)", 1, true))
        "#,
    );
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

/// VERIFIED on Retail, Mists, PTR and Forever: the range code does not read the setting (answer 328,
/// A2). The nil result for a hostile and for no target: VERIFIED on Retail, INFERRED on the others.
#[test]
fn the_auto_self_cast_setting_has_no_part_in_the_range() {
    run(
        &range_env(),
        r#"
        A_Admin.SetPartySize(1)
        range(19750, "player", true)
        for _, setting in ipairs({ "1", "0" }) do
            C_CVar.SetCVar("autoSelfCast", setting)
            TargetUnit("enemy1")
            expectQuery(8, nil, nil)
            ClearTarget()
            expectQuery(8, nil, nil)
            TargetUnit("party1")
            range(19750, "target", false)
            expectQuery(8, nil, false)
        end
        "#,
    );
}

/// VERIFIED on Retail, Mists, PTR and Forever (answer 328, A1).
#[test]
fn the_self_cast_key_gives_a_helpful_spell_to_the_player() {
    let env = range_env();
    run(
        &env,
        r#"
        A_Admin.SetPartySize(1)
        SetModifiedClick("SELFCAST", "ALT")
        range(19750, "player", true)
        TargetUnit("party1")
        range(19750, "target", false)
        expectQuery(8, nil, false)
        A_Admin.SetAltKeyDown(true)
        expectQuery(8, nil, true)
        TargetUnit("enemy1")
        range(853, "target", false)
        expectQuery(8, nil, true)
        -- A harmful spell keeps the target.
        expectQuery(7, nil, false)
        ClearTarget()
        expectQuery(8, nil, true)
        "#,
    );
}

/// VERIFIED on Retail for this function, on Mists, PTR and Forever for the shared test (answer 328,
/// A4).
#[test]
fn the_self_cast_key_does_not_change_a_named_unit() {
    run(
        &range_env(),
        r#"
        A_Admin.SetPartySize(1)
        SetModifiedClick("SELFCAST", "ALT")
        A_Admin.SetAltKeyDown(true)
        range(19750, "player", true)
        TargetUnit("party1")
        range(19750, "target", false)
        expectQuery(8, "target", false)
        "#,
    );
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
