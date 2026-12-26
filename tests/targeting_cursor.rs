#![cfg(not(feature = "client-wrath"))]
//! The targeting cursor of a cast. See `docs/specs/spell-targeting-cursor.md`.

use crate::common::game_menu_fixture::setup_game_menu_env;
use wow_ui_sim::lua_api::WowLuaEnv;

/// Flash of Light 19750 has a friend in its mask, Hammer of Justice 853 an enemy, Resurrection 2006
/// the corpse of a friend, Holy Shock 20473 any unit.
const SETUP: &str = r#"
    A_Admin.SetManualClock(1000)
    A_Admin.SetPlayerPower(100000, 100000, 0)
    A_Admin.SetPartySize(1)
    for _, spell in ipairs({19750, 853, 2006, 20473}) do A_Admin.LearnSpell(spell) end
    C_CVar.SetCVar("autoSelfCast", "0")
    ClearTarget()
    local seen = {}
    local watcher = CreateFrame("Frame")
    for _, event in ipairs({
        "UNIT_SPELLCAST_SENT", "UNIT_SPELLCAST_START", "UNIT_SPELLCAST_SUCCEEDED",
        "UNIT_SPELLCAST_FAILED", "UNIT_SPELLCAST_FAILED_QUIET", "UNIT_SPELLCAST_RETICLE_TARGET",
        "UNIT_SPELLCAST_RETICLE_CLEAR", "CURRENT_SPELL_CAST_CHANGED", "UI_ERROR_MESSAGE",
    }) do
        watcher:RegisterEvent(event)
    end
    watcher:SetScript("OnEvent", function(_, event, first, second)
        local name = event:gsub("UNIT_SPELLCAST_", "")
        if event == "CURRENT_SPELL_CAST_CHANGED" then
            name = "CHANGED " .. tostring(first)
        elseif event == "UI_ERROR_MESSAGE" then
            name = "ERROR " .. second
        elseif event == "UNIT_SPELLCAST_SENT" then
            name = "SENT " .. tostring(second)
        end
        seen[#seen + 1] = name
    end)
    -- The events since the last call are exactly these.
    function expect(...)
        local expected, actual = table.concat({...}, ","), table.concat(seen, ",")
        seen = {}
        assert(actual == expected, actual .. " is not " .. expected)
    end
    FRIEND = UnitName("party1")
"#;

fn run_in(env: &WowLuaEnv, script: &str) {
    env.exec(SETUP)
        .expect("set up the player and the event log");
    env.exec(script)
        .unwrap_or_else(|error| panic!("{script}: {error}"));
}

fn run(script: &str) {
    run_in(&WowLuaEnv::new().expect("create env"), script);
}

#[test]
fn a_spell_without_its_friend_waits_and_goes_to_the_clicked_unit() {
    run(r#"
        assert(SpellIsTargeting() == false)
        CastSpellByID(19750)
        expect("CHANGED false")
        assert(SpellIsTargeting() == true and UnitCastingInfo("player") == nil)
        SpellTargetUnit("party1")
        expect("SENT " .. FRIEND, "CHANGED false", "START")
        assert(SpellIsTargeting() == false and UnitCastingInfo("player") == "Flash of Light")
        "#);
}

/// A hostile target does not change this: the masks have no enemy bit.
#[test]
fn a_hostile_target_does_not_stop_the_cursor() {
    run(r#"
        TargetUnit("enemy1")
        for _, spell in ipairs({19750, 2006}) do
            CastSpellByID(spell)
            expect("CHANGED false")
            assert(SpellIsTargeting() and SpellStopTargeting())
            expect("RETICLE_CLEAR", "FAILED_QUIET", "CHANGED true")
        end
        "#);
}

/// Holy Shock is for any unit, so it waits only without a target.
#[test]
fn a_spell_for_any_unit_waits_without_a_target() {
    run(r#"
        CastSpellByID(20473)
        expect("CHANGED false")
        SpellTargetUnit("party1")
        expect("SENT " .. FRIEND, "CHANGED false", "SUCCEEDED")
        "#);
}

#[test]
fn a_cancel_sends_no_error_and_no_sent() {
    run(r#"
        assert(SpellStopTargeting() == false)
        expect()
        CastSpellByID(19750)
        expect("CHANGED false")
        assert(SpellStopTargeting() == true)
        expect("RETICLE_CLEAR", "FAILED_QUIET", "CHANGED true")
        assert(SpellIsTargeting() == false and SpellStopTargeting() == false)
        SpellTargetUnit("party1")
        expect()
        "#);
}

#[test]
fn a_spell_that_needs_an_enemy_fails_with_the_error_of_its_target() {
    run(r#"
        CastSpellByID(853)
        expect("ERROR " .. ERR_GENERIC_NO_TARGET, "FAILED", "CHANGED false")
        TargetUnit("party1")
        CastSpellByID(853)
        expect("ERROR " .. SPELL_FAILED_BAD_TARGETS, "FAILED", "CHANGED false")
        assert(SpellIsTargeting() == false)
        "#);
}

/// Clean room answer 331, C2: the living friend is refused without an error, and the cursor starts.
#[test]
fn a_resurrection_on_a_living_friend_waits_for_a_dead_one() {
    run(r#"
        TargetUnit("party1")
        CastSpellByID(2006)
        expect("CHANGED false")
        assert(SpellIsTargeting())
        A_Admin.KillPartyMember(1)
        SpellTargetUnit("party1")
        expect("SENT " .. FRIEND, "CHANGED false", "START")
        "#);
}

/// VERIFIED on Mists (clean room answer 333, B8): the kind of the unit, not its range.
#[test]
fn spell_can_target_unit_has_the_target_check_of_the_waiting_cast() {
    run(r#"
        A_Admin.SetTarget("Boss", 63, 1, true)
        assert(SpellCanTargetUnit("party1") == false, "no cast waits")
        CastSpellByID(19750)
        assert(SpellCanTargetUnit("party1") == true and SpellCanTargetUnit("player") == true)
        assert(SpellCanTargetUnit("target") == false and SpellCanTargetUnit("party4") == false)
        A_Admin.SetSpellInRange(19750, "party1", false)
        assert(SpellCanTargetUnit("party1") == true, "the range does not count")
        assert(SpellIsTargeting(), "a question does not end the cursor")
        "#);
}

/// VERIFIED on Mists (clean room answer 333, B2): the old cast ends before the events of the new one.
#[test]
fn the_next_cast_ends_the_cursor_of_the_first() {
    run(r#"
        CastSpellByID(19750)
        expect("CHANGED false")
        CastSpellByID(19750, "party1")
        expect("RETICLE_CLEAR", "FAILED_QUIET", "CHANGED true", "SENT " .. FRIEND, "START")
        assert(SpellIsTargeting() == false)
        "#);
}

/// Clean room answer 333, B2 and B3: the cooldown is read after the end of the old cursor, and only a
/// new cast of the same spell keeps it.
#[test]
fn a_refused_cast_ends_the_cursor_of_another_spell_only() {
    run(r#"
        CastSpellByID(19750)
        expect("CHANGED false")
        A_Admin.SetGCD(1.5)
        CastSpellByID(19750)
        expect()
        assert(SpellIsTargeting())
        CastSpellByID(2006)
        expect("RETICLE_CLEAR", "FAILED_QUIET", "CHANGED true", "FAILED", "CHANGED false")
        assert(SpellIsTargeting() == false)
        "#);
}

/// Clean room answer 333, B3: the click does not read the cooldown again.
#[test]
fn a_click_does_not_repeat_the_cooldown_check() {
    run(r#"
        CastSpellByID(19750)
        A_Admin.SetGCD(1.5)
        SpellTargetUnit("party1")
        expect("CHANGED false", "SENT " .. FRIEND, "CHANGED false", "START")
        "#);
}

/// Clean room answer 333, B1.
#[test]
fn a_unit_of_the_wrong_kind_keeps_the_cursor() {
    run(r#"
        A_Admin.SetTarget("Boss", 63, 1, true)
        CastSpellByID(19750)
        expect("CHANGED false")
        SpellTargetUnit("target")
        expect()
        assert(SpellIsTargeting())
        "#);
}

/// Clean room answer 333, B1: a unit out of range and a token without a unit.
#[test]
fn a_unit_out_of_range_ends_the_cast() {
    run(r#"
        A_Admin.SetSpellInRange(19750, "party1", false)
        for _, unit in ipairs({"party1", "party4"}) do
            CastSpellByID(19750)
            expect("CHANGED false")
            SpellTargetUnit(unit)
            expect("ERROR " .. SPELL_FAILED_OUT_OF_RANGE, "FAILED", "CHANGED false")
            assert(SpellIsTargeting() == false, unit)
        end
        "#);
}

/// Clean room answer 333, B4: no cursor, and neither the setting nor the target gives another unit.
#[test]
fn a_named_token_without_a_unit_fails() {
    run(r#"
        C_CVar.SetCVar("autoSelfCast", "1")
        local function fails(spell, unit)
            CastSpellByID(spell, unit)
            expect("ERROR " .. ERR_GENERIC_NO_TARGET, "FAILED", "CHANGED false")
            assert(SpellIsTargeting() == false, spell .. unit)
        end
        for _, spell in ipairs({19750, 853, 20473}) do
            fails(spell, "target")
            fails(spell, "party4")
        end
        for _, unit in ipairs({"FOCUS", "pet", "vehicle", "cursor", "nameplate9", "partypet4", "raidpet9",
            "arena3", "party4target"}) do
            fails(19750, unit)
        end
        TargetUnit("party1")
        fails(19750, "party4")
        TargetUnit("enemy1")
        fails(853, "party4")
        "#);
}

/// INFERRED: a running cast and the global cooldown do not stop Auto Shot 75, and it ends the cursor.
#[cfg(feature = "client-wowforever")]
#[test]
fn a_repeated_shot_starts_during_a_cast_and_the_global_cooldown() {
    run(r#"
        A_Admin.LearnSpell(75)
        TargetUnit("enemy1")
        CastSpellByID(19750)
        expect("CHANGED false")
        A_Admin.SetGCD(1.5)
        CastSpellByID(75)
        expect("RETICLE_CLEAR", "FAILED_QUIET", "CHANGED true")
        assert(C_Spell.IsAutoRepeatSpell(75) and not SpellIsTargeting())
        assert(C_Spell.CancelAutoRepeatSpell())
        CastSpellByID(19750, "party1")
        expect("FAILED", "CHANGED false")
        A_Admin.SetGCD(0)
        CastSpellByID(19750, "party1")
        expect("SENT " .. FRIEND, "START")
        CastSpellByID(75)
        expect()
        assert(C_Spell.IsAutoRepeatSpell(75) and UnitCastingInfo("player") == "Flash of Light")
        "#);
}

/// Clean room answer 333, B4. INFERRED: a text that is no token casts nothing.
#[test]
fn the_token_none_and_an_unknown_text_do_not_use_the_target() {
    run(r#"
        CastSpellByID(853, "none")
        expect("ERROR " .. ERR_GENERIC_NO_TARGET, "FAILED", "CHANGED false")
        TargetUnit("enemy1")
        CastSpellByID(853, "none")
        expect("ERROR " .. SPELL_FAILED_BAD_TARGETS, "FAILED", "CHANGED false")
        TargetUnit("party1")
        CastSpellByID(19750, "somebody")
        expect()
        CastSpellByID(19750, "none")
        expect("CHANGED false")
        assert(SpellIsTargeting())
        "#);
}

/// Clean room answer 333, B6.
#[test]
fn the_reticle_event_has_no_cast_guid_and_the_other_events_keep_one() {
    run(r#"
        local guids = {}
        local watcher = CreateFrame("Frame")
        for _, event in ipairs({"SENT", "START", "RETICLE_CLEAR", "FAILED_QUIET"}) do
            watcher:RegisterEvent("UNIT_SPELLCAST_" .. event)
        end
        watcher:SetScript("OnEvent", function(_, event, _, ...)
            local name = event:gsub("UNIT_SPELLCAST_", "")
            local guid, spell = select(name == "SENT" and 2 or 1, ...)
            assert(spell == 19750, name)
            guids[name] = guid or "nil"
        end)
        CastSpellByID(19750)
        SpellStopTargeting()
        assert(guids.RETICLE_CLEAR == "nil" and guids.FAILED_QUIET ~= "nil")
        CastSpellByID(19750)
        SpellTargetUnit("party1")
        assert(guids.SENT ~= "nil" and guids.SENT == guids.START)
        assert(guids.SENT ~= guids.FAILED_QUIET, "another cast")
        "#);
}

/// Clean room answer 333, B5.
#[test]
fn a_spell_is_current_while_it_waits_for_its_unit() {
    let env = WowLuaEnv::new().expect("create env");
    run_in(
        &env,
        r#"
        A_Admin.SetActionSlot(1, 19750)
        STATE_UPDATES = 0
        local watcher = CreateFrame("Frame")
        watcher:RegisterEvent("ACTIONBAR_UPDATE_STATE")
        watcher:SetScript("OnEvent", function() STATE_UPDATES = STATE_UPDATES + 1 end)
        function expectCurrent(expected)
            assert(C_Spell.IsCurrentSpell(19750) == expected)
            assert(C_ActionBar.IsCurrentAction(1) == expected)
            assert(C_Spell.IsCurrentSpell(2006) == false)
        end
        expectCurrent(false)
        CastSpellByID(19750)
        expectCurrent(true)
        SpellStopTargeting()
        expectCurrent(false)
        CastSpellByID(19750)
        assert(STATE_UPDATES == 0, "the update waits for the flush")
        "#,
    );
    env.process_timers().expect("flush the events");
    env.exec("assert(STATE_UPDATES == 1, STATE_UPDATES) expectCurrent(true)")
        .expect("one update for three changes");
}

/// INFERRED: the change drops the waiting cast as it drops the running one. The wowless data have this
/// global for Mists, Era and Anniversary only.
#[cfg(classic_client_api)]
#[test]
fn a_change_of_the_specialization_ends_the_cursor() {
    run(r#"
        CastSpellByID(19750)
        expect("CHANGED false")
        assert(SetSpecialization(2) == true)
        expect("RETICLE_CLEAR", "FAILED_QUIET", "CHANGED true")
        SpellTargetUnit("party1")
        expect()
        "#);
}

/// The scroll 1180 casts Stamina 8099 on a friend. Its stack loses one at the end of the cast, not at
/// the start of the cursor.
#[test]
fn an_item_waits_for_its_unit_and_is_spent_after_the_click() {
    run(r#"
        A_Admin.SetPlayerLevel(60)
        A_Admin.ClearBags()
        A_Admin.AddBagItem(0, 1, 1180, 5)
        local function stack() return C_Container.GetContainerItemInfo(0, 1).stackCount end
        C_Container.UseContainerItem(0, 1)
        expect("CHANGED false")
        assert(SpellIsTargeting() and stack() == 5)
        SpellTargetUnit("party1")
        expect("SENT " .. FRIEND, "CHANGED false", "SUCCEEDED")
        assert(stack() == 4, stack())
        "#);
}

/// The vendor files make these calls: `SECURE_ACTIONS.target`, the bindings of the left button, and
/// the Escape handler.
#[test]
fn the_stock_unit_button_world_click_and_escape_end_the_cursor() {
    let env = setup_game_menu_env();
    run_in(
        &env,
        r#"
        local button = CreateFrame("Button", nil, UIParent, "SecureUnitButtonTemplate")
        button:SetSize(50, 50)
        button:SetPoint("CENTER")
        button:SetAttribute("unit", "party1")
        button:SetAttribute("type1", "target")

        CastSpellByID(19750)
        button:Click("LeftButton")
        expect("CHANGED false", "SENT " .. FRIEND, "CHANGED false", "START")
        assert(not UnitExists("target"), "the click goes to the spell, not to the target")
        assert(SpellStopCasting())
        A_Admin.SetGCD(0)

        A_Admin.SetMouseOverFrame(button)
        CastSpellByID(19750)
        CameraOrSelectOrMoveStart()
        assert(SpellIsTargeting())
        CameraOrSelectOrMoveStop()
        assert(not SpellIsTargeting() and UnitCastingInfo("player") == "Flash of Light")
        assert(SpellStopCasting())
        A_Admin.SetGCD(0)

        CastSpellByID(19750)
        assert(SpellIsTargeting())
        ToggleGameMenu()
        assert(not SpellIsTargeting() and not GameMenuFrame:IsShown())
        ToggleGameMenu()
        assert(GameMenuFrame:IsShown(), "the next Escape opens the menu")
        "#,
    );
}
