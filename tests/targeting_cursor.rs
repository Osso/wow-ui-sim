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
        expect("CHANGED false", "SENT " .. FRIEND, "START")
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
        expect("CHANGED false", "SENT " .. FRIEND, "SUCCEEDED")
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
        expect("CHANGED false", "SENT " .. FRIEND, "START")
        "#);
}

/// INFERRED: the check of the click.
#[test]
fn spell_can_target_unit_has_the_target_check_of_the_waiting_cast() {
    run(r#"
        A_Admin.SetTarget("Boss", 63, 1, true)
        assert(SpellCanTargetUnit("party1") == false, "no cast waits")
        CastSpellByID(19750)
        assert(SpellCanTargetUnit("party1") == true and SpellCanTargetUnit("player") == true)
        assert(SpellCanTargetUnit("target") == false and SpellCanTargetUnit("party4") == false)
        assert(SpellIsTargeting(), "a question does not end the cursor")
        "#);
}

/// INFERRED: the next cast cancels the one that waits.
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
        expect("CHANGED false", "SENT " .. FRIEND, "SUCCEEDED")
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
        expect("CHANGED false", "CHANGED false", "SENT " .. FRIEND, "START")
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
