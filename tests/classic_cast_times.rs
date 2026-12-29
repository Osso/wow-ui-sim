//! Cast times of the client tables in the original cast bar, the spell queries
//! and the tooltip. See `docs/specs/spell-cast-times.md`.
#![cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

#[cfg(feature = "client-wrath")]
use crate::common;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::cast_completion::tick_casting;

#[cfg(not(feature = "client-wrath"))]
#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

/// The highest known rank of Flash of Light. Mists has no ranks.
const FLASH_OF_LIGHT: u32 = if cfg!(feature = "client-wrath") {
    27137
} else if cfg!(feature = "client-mists") {
    19750
} else {
    19943
};

/// The original bar and one reader for the values that differ in position.
#[cfg(feature = "client-wrath")]
const CLIENT_HELPERS: &str = r#"
    bar, barText = CastingBarFrame, CastingBarFrameText
    function castTimeOf(spell) return (select(7, GetSpellInfo(spell))) end
    function castSpan()
        local _, _, _, _, first, last = UnitCastingInfo("player")
        return last - first
    end
"#;
#[cfg(not(feature = "client-wrath"))]
const CLIENT_HELPERS: &str = r#"
    bar, barText = PlayerCastingBarFrame, PlayerCastingBarFrame.Text
    function castTimeOf(spell) return (select(4, GetSpellInfo(spell))) end
    function castSpan()
        local _, _, _, first, last = UnitCastingInfo("player")
        return last - first
    end
"#;

const EVENT_LOG: &str = r#"
    events = {}
    local watcher = CreateFrame("Frame")
    for _, event in ipairs({"START", "STOP", "SUCCEEDED", "FAILED_QUIET", "INTERRUPTED"}) do
        watcher:RegisterEvent("UNIT_SPELLCAST_" .. event)
    end
    watcher:SetScript("OnEvent", function(_, event)
        events[#events + 1] = event:gsub("UNIT_SPELLCAST_", "")
    end)
"#;

/// A level 70 human paladin.
#[cfg(feature = "client-wrath")]
fn caster() -> common::LockedEnv {
    let env = common::action_bar_fixture::wrath_env();
    run(
        &env,
        "A_Admin.SetPlayerRace(0) A_Admin.SetPlayerClass(2) A_Admin.SetPlayerLevel(70)",
    );
    prepare(&env);
    env
}

/// A paladin; Era and Anniversary know every rank of Flash of Light.
#[cfg(not(feature = "client-wrath"))]
fn caster() -> WowLuaEnv {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_UIPanels_Game"]);
    prepare(&env);
    env
}

fn prepare(env: &WowLuaEnv) {
    run(env, CLIENT_HELPERS);
    run(env, EVENT_LOG);
    run(env, "A_Admin.SetManualClock(1000)");
}

fn run(env: &WowLuaEnv, lua: &str) {
    env.exec(lua).expect("cast script");
}

fn casting_spell(env: &WowLuaEnv) -> Option<u32> {
    let state = env.state().borrow();
    state.casting.as_ref().map(|cast| cast.spell_id)
}

#[test]
fn a_spell_name_casts_the_highest_known_rank_in_the_original_bar() {
    let env = caster();
    run(&env, r#"CastSpellByName("Flash of Light")"#);
    assert_eq!(casting_spell(&env), Some(FLASH_OF_LIGHT));
    run(
        &env,
        r#"
        assert(bar.casting and bar:IsShown(), "the bar shows the cast")
        assert(barText:GetText() == "Flash of Light")
        assert(math.abs(bar.maxValue - 1.5) < 0.001, bar.maxValue)
        assert(math.abs(castSpan() - 1500) < 0.001, castSpan())
        A_Admin.AdvanceTime(1.4)
    "#,
    );
    tick_casting(&env);
    run(
        &env,
        r#"
        assert(bar.casting and UnitCastingInfo("player"), "1.4 seconds do not end the cast")
        A_Admin.AdvanceTime(0.2)
    "#,
    );
    tick_casting(&env);
    run(
        &env,
        r#"
        assert(not bar.casting and not UnitCastingInfo("player"), "the cast ends")
        assert(table.concat(events, ",") == "START,SUCCEEDED,STOP", table.concat(events, ","))
    "#,
    );
}

/// The stop event names the cast as `UnitCastingInfo` does, so the bar ends
/// before its own time is over.
#[test]
fn the_stop_event_ends_the_cast_of_the_original_bar() {
    let env = caster();
    run(
        &env,
        r#"
        CastSpellByName("Flash of Light")
        assert(bar.casting)
        assert(A_Admin.FailCasting(true))
        assert(not bar.casting, "the bar accepts the stop event")
        assert(events[#events] == "STOP")
    "#,
    );
}

/// Clean room request 106, item 4.
#[test]
fn spell_stop_casting_ends_the_cast_of_the_original_bar() {
    let env = caster();
    run(
        &env,
        r#"
        CastSpellByName("Flash of Light")
        assert(bar.casting)
        assert(SpellStopCasting() == true)
        assert(not UnitCastingInfo("player") and not bar.casting, "the cast ends at once")
        assert(table.concat(events, ",") == "START,FAILED_QUIET,STOP", table.concat(events, ","))
        assert(SpellStopCasting() == false and #events == 3)
    "#,
    );
}

/// The simulator keeps auto attack in the cast slot.
#[test]
fn spell_stop_casting_does_not_end_auto_attack() {
    let env = caster();
    run(
        &env,
        r#"
        AttackTarget()
        assert(SpellStopCasting() == false)
        assert(#events == 0, table.concat(events, ","))
    "#,
    );
    assert_eq!(casting_spell(&env), Some(0));
}

/// Hearthstone was not in the old list of three spells.
#[test]
fn a_ten_second_spell_is_not_instant() {
    let env = caster();
    run(&env, "A_Admin.LearnSpell(8690) CastSpellByID(8690)");
    assert_eq!(casting_spell(&env), Some(8690));
    run(
        &env,
        r#"
        assert(bar.casting and barText:GetText() == "Hearthstone")
        assert(math.abs(bar.maxValue - 10) < 0.001, bar.maxValue)
        assert(castTimeOf(8690) == 10000 and castTimeOf(19750) == 1500)
        assert(castTimeOf(642) == 0, "Divine Shield is instant")
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        GameTooltip:SetSpellByID(8690)
        assert(GameTooltipTextLeft2:GetText() == format(SPELL_CAST_TIME_SEC, 10))
    "#,
    );
}

/// Holy Light (635) grows from 1.5 seconds at level 1 to 2.5 seconds at level 20.
#[cfg(feature = "client-mists")]
#[test]
fn a_cast_time_grows_with_the_level_of_the_player() {
    let env = caster();
    run(&env, "A_Admin.LearnSpell(635)");
    for (level, milliseconds) in [(90, 2500), (10, 1973), (1, 1500)] {
        run(
            &env,
            &format!("A_Admin.SetPlayerLevel({level}) expected = {milliseconds}"),
        );
        run(
            &env,
            r#"
            assert(castTimeOf(635) == expected, castTimeOf(635))
            assert(C_Spell.GetSpellInfo(635).castTime == expected)
            GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
            GameTooltip:SetSpellByID(635)
            local want, found = format(SPELL_CAST_TIME_SEC, expected / 1000), false
            for index = 1, GameTooltip:NumLines() do
                found = found or _G["GameTooltipTextLeft" .. index]:GetText() == want
            end
            assert(found, want)
        "#,
        );
    }
    // A new level gives the spells of the class again, without the spell learned above.
    run(
        &env,
        "A_Admin.SetPlayerLevel(10) A_Admin.LearnSpell(635) CastSpellByID(635)",
    );
    assert_eq!(casting_spell(&env), Some(635));
    run(&env, "assert(castSpan() == 1973, castSpan())");
}

fn cooldown_seconds(env: &WowLuaEnv, spell: u32) -> Option<f64> {
    let sim = env.state().borrow();
    sim.spell_cooldowns.get(&spell).map(|state| state.duration)
}

#[test]
fn the_cooldown_of_hearthstone_starts_when_its_cast_is_complete() {
    let env = caster();
    let seconds = if cfg!(any(feature = "client-wrath", feature = "client-mists")) {
        1800.0
    } else {
        3600.0
    };
    run(&env, "A_Admin.LearnSpell(8690) CastSpellByID(8690)");
    assert_eq!(cooldown_seconds(&env, 8690), None);
    run(&env, "A_Admin.AdvanceTime(11)");
    tick_casting(&env);
    assert_eq!(cooldown_seconds(&env, 8690), Some(seconds));
}

#[cfg(not(feature = "client-mists"))]
#[test]
fn a_spell_name_with_a_rank_casts_that_rank() {
    let env = caster();
    run(&env, r#"CastSpellByName("flash of light(rank 1)")"#);
    assert_eq!(casting_spell(&env), Some(19750));
}

#[test]
fn empty_parentheses_cast_the_spell_of_the_name() {
    let env = caster();
    run(&env, r#"CastSpellByName("Flash of Light()")"#);
    assert_eq!(casting_spell(&env), Some(FLASH_OF_LIGHT));
}

/// Polymorph is a spell of another class.
#[test]
fn a_name_or_rank_that_is_not_known_casts_nothing() {
    let env = caster();
    for name in [
        "Flash of Light(Rank 42)",
        "Flash of Light (Rank 1)",
        "Polymorph",
        "No Such Spell",
    ] {
        run(&env, &format!(r#"CastSpellByName("{name}")"#));
        assert_eq!(casting_spell(&env), None, "{name}");
    }
    run(&env, r#"assert(#events == 0, table.concat(events, ","))"#);
}

/// The original `/castsequence` handler of `CastSequenceManager.lua`. Wrath:
/// `tests/wrath_macro_commands.rs`.
#[cfg(not(feature = "client-wrath"))]
const CAST_SEQUENCE: &str = r##"
    sent, sequence = {}, "Flash of Light,Hammer of Justice"
    local watcher = CreateFrame("Frame")
    watcher:RegisterEvent("UNIT_SPELLCAST_SENT")
    watcher:SetScript("OnEvent", function(_, _, ...) sent[#sent + 1] = {n = select("#", ...), ...} end)
    for index = 1, 20 do
        local key, value = debug.getupvalue(SlashCommandUtil.CheckAddSecureSlashCommand, index)
        if key == "addonTbl" then castSequence = value.SecureCmdList["CASTSEQUENCE"] end
    end
    castSequence(sequence)
    castSequence(sequence)
"##;

#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_original_cast_sequence_advances_after_the_cast() {
    let env = caster();
    run(&env, CAST_SEQUENCE);
    run(
        &env,
        r##"
        assert(#sent == 1, "a pending spell is not cast again")
        assert(QueryCastSequence(sequence) == 1)
        local unit, target, guid, spell = unpack(sent[1])
        assert(sent[1].n == 4 and unit == "player", sent[1].n)
        -- Without a target the heal goes to the player (clean room answer 331, A2, INFERRED).
        assert(target == UnitName("player"), target)
        assert(guid == select(7, UnitCastingInfo("player")), guid)
        assert(spell == C_Spell.GetSpellIDForSpellIdentifier("flash of light"), spell)
        A_Admin.AdvanceTime(2)
        "##,
    );
    tick_casting(&env);
    run(&env, "assert(QueryCastSequence(sequence) == 2)");
}

/// The sequence waits for an end event of its sent cast. INFERRED: a cast that leaves the queue gets
/// FAILED_QUIET.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_original_cast_sequence_goes_on_after_its_waiting_cast_is_replaced() {
    let env = caster();
    run(&env, "A_Admin.LearnSpell(8690)");
    run(
        &env,
        &format!("CastSpellByID({FLASH_OF_LIGHT}) A_Admin.AdvanceTime(1.2)"),
    );
    run(&env, CAST_SEQUENCE);
    run(
        &env,
        r##"
        assert(#sent == 1, "the cast of the sequence waits")
        CastSpellByID(8690)
        assert(#sent == 2 and sent[2][4] == 8690, "another cast takes its place")
        castSequence(sequence)
        assert(#sent == 3 and sent[3][4] == sent[1][4], "the sequence casts its spell again")
        assert(QueryCastSequence(sequence) == 1)
        A_Admin.AdvanceTime(0.35)
        "##,
    );
    tick_casting(&env);
    run(&env, "A_Admin.AdvanceTime(2)");
    tick_casting(&env);
    run(&env, "assert(QueryCastSequence(sequence) == 2)");
}
