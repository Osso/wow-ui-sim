#![cfg(not(feature = "client-wrath"))]
//! The targeting cursor of a cast. See `docs/specs/spell-targeting-cursor.md`.

use crate::common::game_menu_fixture::setup_game_menu_env;
use crate::common::panel_fixtures::started_panel_env;
use wow_ui_sim::lua_api::{WowLuaEnv, cast_completion::tick_casting};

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
    watcher:SetScript("OnEvent", function(_, event, first, second, third, fourth)
        local name = event:gsub("UNIT_SPELLCAST_", "")
        if event == "CURRENT_SPELL_CAST_CHANGED" then
            name = "CHANGED " .. tostring(first)
        elseif event == "UI_ERROR_MESSAGE" then
            name = "ERROR " .. second
        elseif event == "UNIT_SPELLCAST_SENT" then
            name = "SENT " .. tostring(second)
        elseif event == "CURSOR_CHANGED" then
            name = "CURSOR " .. strjoin(" ", tostring(first), tostring(second), tostring(third), tostring(fourth))
        end
        seen[#seen + 1] = name
    end)
    function log_cursor() watcher:RegisterEvent("CURSOR_CHANGED") end
    function take()
        local events = table.concat(seen, ",")
        seen = {}
        return events
    end
    -- The events since the last call are exactly these.
    function expect(...)
        local expected, actual = table.concat({...}, ","), take()
        assert(actual == expected, actual .. " is not " .. expected)
    end
    FRIEND = UnitName("party1")
"#;

/// On Retail and PTR the paladin casts Holy Shock only as Holy
/// (`combat_verbs::unknown_spells::a_paladin_casts_the_spells_of_the_active_specialization_only`).
const HOLY: &str = if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
    "A_Admin.SetSpec(1)"
} else {
    ""
};

fn run_as_holy(script: &str) {
    let env = WowLuaEnv::new().expect("create env");
    env.exec(HOLY).expect("select Holy");
    run_in(&env, script);
}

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

/// Clean room 539: the held cursor stays empty, only the picture changes. The place of the event is that of
/// answer 333, B7.
#[test]
fn the_cursor_event_comes_with_the_start_and_the_end_of_the_wait() {
    run(r#"
        log_cursor()
        local picture = "CURSOR true 0 0 0"
        CastSpellByID(19750)
        expect(picture, "CHANGED false")
        SpellStopTargeting()
        expect("RETICLE_CLEAR", "FAILED_QUIET", picture, "CHANGED true")
        CastSpellByID(19750)
        SpellTargetUnit("party4")
        expect(picture, "CHANGED false", "ERROR " .. SPELL_FAILED_OUT_OF_RANGE, "FAILED", picture, "CHANGED false")
        CastSpellByID(19750)
        SpellTargetUnit("party1")
        expect(picture, "CHANGED false", picture, "SENT " .. FRIEND, "CHANGED false", "START")
        "#);
}

#[test]
fn the_pickup_of_a_bag_item_ends_the_wait() {
    run(r#"
        local slot = 1
        while not C_Container.GetContainerItemID(0, slot) do
            slot = slot + 1
            assert(slot <= C_Container.GetContainerNumSlots(0), "an item in the backpack")
        end
        CastSpellByID(19750)
        assert(SpellIsTargeting())
        C_Container.PickupContainerItem(0, slot)
        assert(not SpellIsTargeting() and GetCursorInfo() == "item")
        expect("CHANGED false", "RETICLE_CLEAR", "FAILED_QUIET", "CHANGED true")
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
    run_as_holy(
        r#"
        CastSpellByID(20473)
        expect("CHANGED false")
        SpellTargetUnit("party1")
        expect("SENT " .. FRIEND, "CHANGED false", "SUCCEEDED")
        "#,
    );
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

/// Clean room answer 710. Casts outside a macro have no limit.
#[test]
fn one_macro_run_sends_one_spell_with_a_global_cooldown() {
    run(r#"
        TargetUnit("party1")
        local function events_of(cast, ...)
            SpellStopCasting()
            A_Admin.SetGCD(0)
            take()
            cast(...)
            return take()
        end
        local function macro(...)
            local lines = {}
            for index, spell in ipairs({...}) do
                lines[index] = "/cast " .. C_Spell.GetSpellName(spell)
            end
            local id = CreateMacro("Casts", 134400, table.concat(lines, "\n"))
            RunMacro(id)
            DeleteMacro(id)
        end
        local function plain(...)
            for _, spell in ipairs({...}) do CastSpellByID(spell) end
        end
        local one = events_of(macro, 19750)
        assert(one:find("START"), one)
        local two = events_of(macro, 19750, 853)
        assert(two == one, two)
        local refused_first = events_of(macro, 853, 19750)
        assert(refused_first:find("FAILED") and refused_first:find("START"), refused_first)
        local without_macro = events_of(plain, 19750, 853)
        assert(without_macro:find("FAILED"), without_macro)
        "#);
}

/// Clean room answers 333, B3, and 335, 2: the click does not read the cooldown again and sends the
/// cast. INFERRED: the server starts it after the cooldown.
#[test]
fn a_click_does_not_repeat_the_cooldown_check() {
    let env = WowLuaEnv::new().expect("create env");
    run_in(
        &env,
        r#"
        CastSpellByID(19750)
        A_Admin.SetGCD(1.5)
        SpellTargetUnit("party1")
        expect("CHANGED false", "SENT " .. FRIEND, "CHANGED false")
        "#,
    );
    tick_casting(&env);
    env.exec("expect() A_Admin.AdvanceTime(1.6)")
        .expect("the cast waits for the cooldown");
    tick_casting(&env);
    env.exec(r#"expect("START")"#)
        .expect("the cast starts without a second SENT");
}

/// Clean room answer 335, 2: the rest of the cooldown is inside the queue window.
#[test]
fn the_cursor_starts_shortly_before_the_end_of_the_cooldown() {
    let env = WowLuaEnv::new().expect("create env");
    run_in(
        &env,
        r#"
        A_Admin.SetGCD(0.3)
        CastSpellByID(19750)
        expect("CHANGED false")
        SpellTargetUnit("party1")
        expect("SENT " .. FRIEND, "CHANGED false")
        A_Admin.AdvanceTime(0.35)
        "#,
    );
    tick_casting(&env);
    env.exec(r#"expect("START")"#)
        .expect("the cast starts after the cooldown");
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
    run_as_holy(
        r#"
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
        "#,
    );
}

/// Counts `START_AUTOREPEAT_SPELL` and `STOP_AUTOREPEAT_SPELL`.
const REPEAT_LOG: &str = r#"
    local repeats = {}
    local repeatWatcher = CreateFrame("Frame")
    repeatWatcher:RegisterEvent("START_AUTOREPEAT_SPELL")
    repeatWatcher:RegisterEvent("STOP_AUTOREPEAT_SPELL")
    repeatWatcher:SetScript("OnEvent", function(_, event)
        repeats[#repeats + 1] = event:gsub("_AUTOREPEAT_SPELL", "")
    end)
    local function expectRepeats(expected)
        local actual = table.concat(repeats, ",")
        repeats = {}
        assert(actual == expected, actual .. " is not " .. expected)
    end
    A_Admin.LearnSpell(75)
    -- Worn Shortbow and a wand.
    A_Admin.EquipItem(16, 2504)
    A_Admin.EquipItem(18, 5208)
    TargetUnit("enemy1")
    ENEMY = UnitName("target")
"#;

fn run_repeat(script: &str) {
    run(&format!("{REPEAT_LOG}{script}"));
}

/// Clean room answer 335, 1a to 1c: Auto Shot 75 has no global cooldown, the client sends it also during
/// a cast, and it ends the cursor. INFERRED: the server starts it at once.
#[test]
fn a_repeated_shot_starts_during_a_cast_and_the_global_cooldown() {
    run_repeat(
        r#"
        CastSpellByID(19750)
        expect("CHANGED false")
        A_Admin.SetGCD(1.5)
        CastSpellByID(75)
        expect("RETICLE_CLEAR", "FAILED_QUIET", "CHANGED true", "SENT " .. ENEMY)
        expectRepeats("START")
        assert(C_Spell.IsAutoRepeatSpell(75) and not SpellIsTargeting())
        CastSpellByName("Auto Shot")
        expect()
        expectRepeats("STOP")
        A_Admin.SetGCD(0)
        CastSpellByID(19750, "party1")
        expect("SENT " .. FRIEND, "START")
        CastSpellByID(75)
        expect("SENT " .. ENEMY)
        expectRepeats("START")
        assert(C_Spell.IsAutoRepeatSpell(75) and UnitCastingInfo("player") == "Flash of Light")
        "#,
    );
}

/// `stop` stops Auto Shot 75 also during a cooldown: no cast, no error, and the cursor stays.
fn assert_use_stops_the_repeated_shot(stop: &str) {
    run_repeat(&format!(
        r#"
        A_Admin.SetActionSlot(1, 75)
        CastSpellByID(75)
        expect("SENT " .. ENEMY)
        expectRepeats("START")
        CastSpellByID(19750)
        expect("CHANGED false")
        A_Admin.SetGCD(1.5)
        {stop}
        expect()
        expectRepeats("STOP")
        assert(SpellIsTargeting() and not C_Spell.IsAutoRepeatSpell(75))
        "#
    ));
}

/// Clean room answer 335, 1d.
#[test]
fn the_second_use_of_a_repeated_shot_stops_it() {
    assert_use_stops_the_repeated_shot(r#"CastSpellByName("Auto Shot")"#);
    assert_use_stops_the_repeated_shot("UseAction(1)");
}

/// The third argument is that of answer 305. PTR and Forever document `CancelAutoRepeatSpell`.
#[cfg(modern_retail_api)]
#[test]
fn a_toggle_by_id_and_the_cancel_function_stop_a_repeated_shot() {
    assert_use_stops_the_repeated_shot("CastSpellByID(75, nil, true)");
    assert_use_stops_the_repeated_shot("assert(C_Spell.CancelAutoRepeatSpell())");
}

/// Clean room answer 335, 1d.
#[test]
fn an_exclamation_mark_sends_an_active_repeated_shot_again() {
    run_repeat(
        r#"
        CastSpellByName("!Auto Shot")
        CastSpellByName("!Auto Shot")
        expect("SENT " .. ENEMY, "SENT " .. ENEMY)
        expectRepeats("START")
        assert(C_Spell.IsAutoRepeatSpell(75))
        "#,
    );
}

/// Clean room answer 335, 1d. The target is out of range.
#[test]
fn a_local_failure_of_the_active_repeated_shot_stops_it() {
    run_repeat(
        r#"
        CastSpellByID(75)
        expect("SENT " .. ENEMY)
        A_Admin.SetSpellInRange(75, "target", false)
        CastSpellByID(75)
        expect("FAILED", "CHANGED false")
        expectRepeats("START,STOP")
        assert(not C_Spell.IsAutoRepeatSpell(75))
        "#,
    );
}

/// What a second cast does during the global cooldown of the first one: the events, the repeat events
/// and whether the repeat goes on. Shoot 5019 has a global cooldown on Retail, PTR and Mists only.
/// The quiet end is VERIFIED on Mists (clean room answer 335); the refusal is INFERRED.
#[cfg(feature = "client-mists")]
const SECOND_SHOOT: &str = r#"expect(); expectRepeats(""); local goesOn = true"#;
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
const SECOND_SHOOT: &str =
    r#"expect("FAILED", "CHANGED false"); expectRepeats("STOP"); local goesOn = false"#;
#[cfg(any(
    feature = "client-wowforever",
    feature = "client-era",
    feature = "client-anniversary"
))]
const SECOND_SHOOT: &str = r#"expect("SENT " .. ENEMY); expectRepeats(""); local goesOn = true"#;

/// The flag comes from the spell table of the client, so a wand has the rules of Auto Shot.
#[test]
fn shoot_repeats_and_a_second_cast_follows_its_global_cooldown() {
    run_repeat(&format!(
        r#"
        A_Admin.LearnSpell(5019)
        CastSpellByID(5019)
        expect("SENT " .. ENEMY)
        expectRepeats("START")
        assert(C_Spell.IsAutoRepeatSpell(5019) and not C_Spell.IsAutoRepeatSpell(75))
        CastSpellByName("!Shoot")
        {SECOND_SHOOT}
        assert(C_Spell.IsAutoRepeatSpell(5019) == goesOn)
        "#
    ));
}

/// Clean room answer 335, 1d.
#[test]
fn another_repeated_spell_starts_without_a_stop() {
    run_repeat(
        r#"
        A_Admin.LearnSpell(5019)
        CastSpellByID(75)
        CastSpellByID(5019)
        expect("SENT " .. ENEMY, "SENT " .. ENEMY)
        expectRepeats("START,START")
        assert(C_Spell.IsAutoRepeatSpell(5019) and not C_Spell.IsAutoRepeatSpell(75))
        "#,
    );
}

/// The repeat starts only with its weapon.
#[test]
fn a_repeated_spell_needs_its_weapon() {
    run_repeat(
        r#"
        A_Admin.LearnSpell(5019)
        A_Admin.UnequipItem(18)
        CastSpellByID(5019)
        expect("ERROR " .. SPELL_FAILED_EQUIPPED_ITEM_CLASS:format("Wands"), "FAILED", "CHANGED false")
        expectRepeats("")
        assert(not C_Spell.IsAutoRepeatSpell(5019))
        CastSpellByID(75)
        expect("SENT " .. ENEMY)
        expectRepeats("START")
        "#,
    );
}

/// Another spell ends Shoot. Auto Shot goes on.
#[test]
fn another_spell_stops_shoot_but_not_auto_shot() {
    run_repeat(
        r#"
        A_Admin.LearnSpell(5019)
        for _, case in ipairs({{5019, "START,STOP"}, {75, "START"}}) do
            A_Admin.SetGCD(0)
            CastSpellByID(case[1])
            A_Admin.SetGCD(0)
            CastSpellByID(853)
            expectRepeats(case[2])
            assert(C_Spell.IsAutoRepeatSpell(case[1]) == (case[1] == 75), case[1])
            A_Admin.AdvanceTime(120)
        end
        "#,
    );
}

/// A mage with a wand. The stock buttons show the repeat of a spell slot and of a macro slot, and the
/// stock `/cast` and a second use of the slot stop it. INFERRED: the macro slot.
#[cfg(feature = "client-wowforever")]
#[test]
fn stock_buttons_show_shoot_until_a_second_use_stops_it() {
    let env = crate::common::forever_game_env();
    env.exec(
        r#"
        A_Admin.SetPlayerClass(8)
        A_Admin.EquipItem(18, 5208)
        A_Admin.LearnSpell(5019)
        A_Admin.LearnSpell(133)
        A_Admin.SetTarget("Practice target", 20, 1, true)
        A_Admin.SetActionSlot(1, 5019)
        local macro = CreateMacro("Wand", "icon", "/cast Shoot")
        PickupMacro(macro)
        PlaceAction(2)
        ClearCursor()
        A_Admin.SetActionSlot(3, 133)

        local function shows(button, expected)
            button:OnUpdate(0.01)
            local name = button:GetName()
            assert(button:GetChecked() == expected, name .. " check mark")
            assert((button:IsFlashing() == 1) == expected, name .. " flash state")
            assert(button.Flash:IsShown() == expected, name .. " flash texture")
        end
        for _, use in ipairs({function() UseAction(1) end, function() RunMacro(macro) end}) do
            for _, expected in ipairs({true, false}) do
                use()
                assert(C_Spell.IsAutoRepeatSpell(5019) == expected)
                shows(ActionButton1, expected)
                shows(ActionButton2, expected)
                shows(ActionButton3, false)
            end
        end
        "#,
    )
    .unwrap();
}

/// Clean room answer 335: the client does not refuse the cast, so the cursor starts. INFERRED: the
/// server refuses the cast after the click, because the running cast ends after the queue window.
#[test]
fn the_cursor_starts_during_a_cast() {
    run(r#"
        CastSpellByID(19750, "party1")
        expect("SENT " .. FRIEND, "START")
        A_Admin.SetGCD(0)
        CastSpellByID(2006)
        expect("CHANGED false")
        assert(SpellIsTargeting() and UnitCastingInfo("player") == "Flash of Light")
        A_Admin.KillPartyMember(1)
        SpellTargetUnit("party1")
        expect("SENT " .. FRIEND, "CHANGED false", "FAILED_QUIET")
        assert(not SpellIsTargeting() and UnitCastingInfo("player") == "Flash of Light")
        "#);
}

/// Clean room answer 335: the client sends the cast at the press. INFERRED: SENT comes then, and the
/// server keeps a cast shortly before the end of the running one.
#[test]
fn a_cast_shortly_before_the_end_of_a_cast_waits() {
    let env = WowLuaEnv::new().expect("create env");
    run_in(
        &env,
        r#"
        CastSpellByID(19750, "party1")
        expect("SENT " .. FRIEND, "START")
        A_Admin.AdvanceTime(1.2)
        CastSpellByID(19750, "party1")
        expect("SENT " .. FRIEND)
        A_Admin.AdvanceTime(0.35)
        "#,
    );
    tick_casting(&env);
    env.exec(r#"expect("SUCCEEDED", "START")"#)
        .expect("the second cast starts after the first one");
}

/// The first cast runs for 1.2 seconds, and the second one of the current target waits for its end.
fn env_with_waiting_cast() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create env");
    run_in(
        &env,
        r#"
        TargetUnit("party1")
        CastSpellByID(19750)
        expect("SENT " .. FRIEND, "START")
        A_Admin.AdvanceTime(1.2)
        CastSpellByID(19750)
        expect("SENT " .. FRIEND)
        "#,
    );
    env
}

/// Clean room answer 335: the waiting cast was sent before the cursor of the next spell started, so its
/// start does not end the cursor.
#[test]
fn the_start_of_a_waiting_cast_keeps_the_cursor_of_a_later_spell() {
    let env = env_with_waiting_cast();
    env.exec(
        r#"
        CastSpellByID(2006)
        expect("CHANGED false")
        A_Admin.AdvanceTime(0.35)
        "#,
    )
    .expect("the cursor of the next spell starts");
    tick_casting(&env);
    env.exec(r#"expect("SUCCEEDED", "START") assert(SpellIsTargeting())"#)
        .expect("the cursor stays");
}

/// INFERRED: a sent cast keeps its unit while it waits.
#[test]
fn a_waiting_cast_goes_to_the_unit_of_the_press() {
    let env = env_with_waiting_cast();
    env.exec("ClearTarget() A_Admin.AdvanceTime(0.35)").unwrap();
    tick_casting(&env);
    env.exec(r#"expect("SUCCEEDED", "START")"#).unwrap();
    let sim = env.state().borrow();
    let target = sim.casting.as_ref().and_then(|cast| cast.target.as_ref());
    assert!(target.is_some(), "the cast has the unit of the press");
}

/// INFERRED: the server refuses a sent cast if its unit is out of range at the start.
#[test]
fn a_waiting_cast_is_refused_if_its_unit_goes_out_of_range() {
    let env = env_with_waiting_cast();
    env.exec(
        r#"
        A_Admin.SetSpellInRange(19750, "party1", false)
        A_Admin.AdvanceTime(0.35)
        "#,
    )
    .unwrap();
    tick_casting(&env);
    env.exec(r#"expect("SUCCEEDED", "FAILED", "CHANGED false")"#)
        .expect("the server refuses the waiting cast");
}

/// INFERRED: the server refuses a sent cast if combat stops it at the start.
#[test]
fn a_waiting_cast_is_refused_if_combat_starts() {
    let env = WowLuaEnv::new().expect("create env");
    run_in(
        &env,
        r#"
        CastSpellByID(19750, "player")
        expect("SENT " .. UnitName("player"), "START")
        A_Admin.KillPartyMember(1)
        A_Admin.AdvanceTime(1.2)
        CastSpellByID(2006, "party1")
        expect("SENT " .. FRIEND)
        A_Admin.SetInCombat(true)
        A_Admin.AdvanceTime(0.35)
        "#,
    );
    tick_casting(&env);
    env.exec(r#"expect("SUCCEEDED", "FAILED", "CHANGED false")"#)
        .expect("the server refuses the waiting resurrection");
}

/// INFERRED: a sent cast that leaves the queue ends with FAILED_QUIET.
#[test]
fn a_waiting_cast_that_is_cancelled_or_replaced_ends_quietly() {
    let env = env_with_waiting_cast();
    env.exec(
        r#"
        CastSpellByID(19750)
        expect("SENT " .. FRIEND, "FAILED_QUIET")
        SpellCancelQueuedSpell()
        expect("FAILED_QUIET")
        A_Admin.AdvanceTime(0.35)
        "#,
    )
    .expect("one cast waits");
    tick_casting(&env);
    env.exec(r#"expect("SUCCEEDED")"#).expect("no cast waits");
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

/// The sharpening stone 2862 casts 2828, an enchantment for a blade: the sword 25 fits, the mace 36 does not.
const STONE: &str = r#"
    A_Admin.SetPlayerLevel(60)
    A_Admin.ClearBags()
    A_Admin.AddBagItem(0, 1, 2862, 5)
    A_Admin.AddBagItem(0, 2, 25, 1)
    A_Admin.AddBagItem(0, 3, 36, 1)
    -- The cast for the item started. It needs three seconds, so the next use ends it here.
    function took_item()
        assert(not SpellIsTargeting() and UnitCastingInfo("player"), "the item took the stone")
        assert(SpellStopCasting())
        A_Admin.SetGCD(0)
    end
    function use_stone()
        C_Container.UseContainerItem(0, 1)
        assert(SpellIsTargeting() and SpellCanTargetItem() and not SpellCanTargetItemID())
        expect("CHANGED false")
    end
"#;

#[test]
fn a_stone_waits_for_a_blade_in_the_bag() {
    run(&format!(
        r#"{STONE}
        assert(not SpellCanTargetItem())
        use_stone()
        assert(not SpellCanTargetUnit("player"))
        C_Container.UseContainerItem(0, 3)
        assert(SpellIsTargeting(), "a mace keeps the cursor")
        C_Container.UseContainerItem(0, 2)
        assert(not SpellCanTargetItem())
        took_item()
        assert(C_Container.GetContainerItemID(0, 2) == 25, "the sword is not put on")
        "#
    ));
}

#[test]
fn a_waiting_stone_takes_the_item_of_spell_target_item() {
    run(&format!(
        r#"{STONE}
        for _, sword in ipairs({{25, "25", "item:25", "Worn Shorts"}}) do
            C_Container.UseContainerItem(0, 1)
            SpellTargetItem("no such item")
            SpellTargetItem(19019)
            assert(SpellIsTargeting(), "an item that the player lacks keeps the cursor")
            SpellTargetItem(sword)
            took_item()
        end
        C_Container.UseContainerItem(0, 1)
        local ok, message = pcall(SpellTargetItem)
        assert(not ok and message:find("Usage: SpellTargetItem(itemID", 1, true), message)
        "#
    ));
}

#[test]
fn a_click_on_a_worn_sword_sharpens_it() {
    run(&format!(
        r#"{STONE}
        A_Admin.EquipItem(16, 25)
        for _, click in ipairs({{PickupInventoryItem, UseInventoryItem}}) do
            C_Container.UseContainerItem(0, 1)
            click(16)
            took_item()
            assert(not GetCursorInfo() and GetInventoryItemID("player", 16) == 25)
        end
        "#
    ));
}

/// Clean room answer 657, 2: the spell for a unit ends with the events of a cancel, and the item is put on.
#[test]
fn the_use_of_an_item_ends_a_spell_that_waits_for_a_unit() {
    run(r#"
        A_Admin.SetPlayerLevel(60)
        A_Admin.ClearBags()
        -- This shirt binds when it is picked up, so no client asks before it is put on.
        A_Admin.AddBagItem(0, 1, 859, 1)
        CastSpellByID(19750)
        expect("CHANGED false")
        C_Container.UseContainerItem(0, 1)
        expect("RETICLE_CLEAR", "FAILED_QUIET", "CHANGED true")
        assert(not SpellIsTargeting() and GetInventoryItemID("player", 4) == 859)
        CastSpellByID(19750)
        expect("CHANGED false")
        UseInventoryItem(4)
        expect("RETICLE_CLEAR", "FAILED_QUIET", "CHANGED true")
        "#);
}

/// A click on the item of the trade partner sharpens it, without a trade of the item.
#[test]
fn the_partner_s_sword_takes_the_waiting_stone() {
    run(&format!(
        r#"{STONE}
        InitiateTrade("Jaina")
        A_Admin.SetTradeTargetItem(6, 25)
        A_Admin.SetTradeTargetItem(7, 25)
        use_stone()
        ClickTargetTradeButton(6)
        assert(SpellIsTargeting(), "a traded item keeps the cursor")
        ClickTargetTradeButton(7)
        took_item()
        "#
    ));
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
fn bag_items_that_the_waiting_stone_does_not_fit_are_dimmed() {
    let env = setup_game_menu_env();
    run_in(
        &env,
        &format!(
            r#"{STONE}
            local function result(slot)
                local location = ItemLocation:CreateFromBagAndSlot(0, slot)
                return ItemButtonUtil.GetItemContextMatchResultForItem(location)
            end
            use_stone()
            assert(C_Spell.TargetSpellIsEnchanting())
            assert(result(2) == ItemButtonUtil.ItemContextMatchResult.Match)
            assert(result(3) == ItemButtonUtil.ItemContextMatchResult.Mismatch)
            SpellStopTargeting()
            assert(not C_Spell.TargetSpellIsEnchanting())
            "#
        ),
    );
}

/// `SecureTemplates.lua:772` gives the item of the button to the spell that the same click starts.
#[test]
fn the_stock_item_action_gives_the_item_to_the_waiting_stone() {
    let env = started_panel_env();
    run_in(
        &env,
        &format!(
            r#"{STONE}
            local button = CreateFrame("Button", nil, UIParent, "SecureActionButtonTemplate")
            button:RegisterForClicks("AnyUp")
            button:SetAttribute("useOnKeyDown", false)
            button:SetAttribute("type", "item")
            button:SetAttribute("item", "Rough Sharpening Stone")
            button:SetAttribute("target-item", "Worn Shortsword")
            button:Click("LeftButton")
            took_item()
            button:SetAttribute("target-bag", 0)
            button:SetAttribute("target-slot", 2)
            button:Click("LeftButton")
            took_item()
            "#
        ),
    );
}

/// Blizzard of the client: 10 is the one of Forever. A place on the ground is its only target.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
const GROUND: &str = if cfg!(feature = "client-wowforever") {
    "GROUND = 10"
} else {
    "GROUND = 190356"
};

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn run_ground(script: &str) {
    let env = WowLuaEnv::new().expect("create env");
    env.exec("A_Admin.SetPlayerClass(8)")
        .expect("make the player a mage");
    env.exec(GROUND).expect("name the spell");
    run_in(&env, &format!("A_Admin.LearnSpell(GROUND) {script}"));
}

/// Clean room answers 333, B7, and 718, A.
#[test]
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn a_ground_spell_waits_for_a_click_on_the_world() {
    run_ground(
        r#"
        A_Admin.SetTarget("Enemy", 60, 1, true)
        take()
        local reticle
        local watcher = CreateFrame("Frame")
        watcher:RegisterEvent("UNIT_SPELLCAST_RETICLE_TARGET")
        watcher:SetScript("OnEvent", function(_, _, ...) reticle = {n = select('#', ...), ...} end)
        CastSpellByID(GROUND)
        expect("CHANGED false", "RETICLE_TARGET")
        assert(reticle.n == 3 and reticle[1] == "player" and reticle[2] == nil and reticle[3] == GROUND)
        assert(SpellIsTargeting() and UnitChannelInfo("player") == nil)
        CameraOrSelectOrMoveStart()
        assert(SpellIsTargeting())
        CameraOrSelectOrMoveStop()
        assert(not SpellIsTargeting())
        assert(take():find("^SENT .*,CHANGED false"))
        "#,
    );
}

#[test]
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn a_ground_spell_is_cancelled_and_its_cursor_unit_casts_at_once() {
    run_ground(
        r#"
        CastSpellByID(GROUND)
        take()
        assert(SpellStopTargeting())
        expect("RETICLE_CLEAR", "FAILED_QUIET", "CHANGED true")
        for _, unit in ipairs({"cursor", "player"}) do
            CastSpellByID(GROUND, unit)
            assert(not SpellIsTargeting(), unit)
            assert(take():find("^SENT "), unit)
            SpellStopCasting()
            A_Admin.SetGCD(0)
            take()
        end
        "#,
    );
}
