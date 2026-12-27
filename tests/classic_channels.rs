//! Channels of the client tables in the original cast bar (clean room request 106).
//! See `docs/specs/spell-cast-times.md`.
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

const HELPERS: &str = r##"
    isWrath = CastingBarFrame and not PlayerCastingBarFrame
    bar = isWrath and CastingBarFrame or PlayerCastingBarFrame
    barText = isWrath and CastingBarFrameText or bar.Text
    events = {}
    local watcher = CreateFrame("Frame")
    for _, event in ipairs({"START", "STOP", "SUCCEEDED", "FAILED_QUIET", "INTERRUPTED",
        "CHANNEL_START", "CHANNEL_UPDATE", "CHANNEL_STOP"}) do
        watcher:RegisterEvent("UNIT_SPELLCAST_" .. event)
    end
    watcher:SetScript("OnEvent", function(_, event, ...)
        events[#events + 1] = {name = event:gsub("UNIT_SPELLCAST_", ""), n = select("#", ...), ...}
    end)
    function eventNames()
        local names = {}
        for i, event in ipairs(events) do names[i] = event.name end
        return table.concat(names, ",")
    end
    -- Seconds from the start and end of UnitChannelInfo, which Wrath gives one place later.
    function channelSeconds()
        local first, last = select(isWrath and 5 or 4, UnitChannelInfo("player"))
        return (last - first) / 1000
    end
    -- Wrath: unit, name, rank, cast count 0. Others: unit, GUID nil, spell, bar ID;
    -- STOP has interruptedBy nil before the bar ID.
    function checkChannelEvent(event, spell)
        assert(event[1] == "player")
        if isWrath then
            assert(event.n == 4 and event[2] == GetSpellInfo(spell) and event[4] == 0)
            return
        end
        local isStop = event.name == "CHANNEL_STOP"
        assert(event.n == (isStop and 5 or 4), event.n)
        assert(event[2] == nil and event[3] == spell)
        assert(type(event[event.n]) == "number")
        assert(not isStop or event[4] == nil)
    end
    A_Admin.SetManualClock(1000)
"##;

#[cfg(feature = "client-wrath")]
fn caster() -> common::LockedEnv {
    let env = common::action_bar_fixture::wrath_env();
    run(&env, HELPERS);
    env
}

#[cfg(not(feature = "client-wrath"))]
fn caster() -> WowLuaEnv {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_UIPanels_Game"]);
    run(
        &env,
        "for _, id in ipairs({605, 8690, 12051}) do A_Admin.LearnSpell(id) end",
    );
    run(&env, HELPERS);
    env
}

fn run(env: &WowLuaEnv, lua: &str) {
    env.exec(lua).expect("channel script");
}

/// Advance the clock and run the two tick boundaries of the application.
fn advance(env: &WowLuaEnv, seconds: f64) {
    run(env, &format!("A_Admin.AdvanceTime({seconds})"));
    tick_casting(env);
    env.fire_on_update(0.0).expect("update");
}

const EVOCATION_SECONDS: f64 = if cfg!(feature = "client-mists") {
    6.0
} else {
    8.0
};

#[test]
fn a_channel_fills_the_original_bar_until_its_end() {
    let env = caster();
    run(
        &env,
        &format!(
            r#"
            CastSpellByID(12051)
            assert(eventNames() == "SUCCEEDED,CHANNEL_START", eventNames())
            checkChannelEvent(events[2], 12051)
            assert(UnitChannelInfo("player") == "Evocation" and not UnitCastingInfo("player"))
            assert(math.abs(channelSeconds() - {EVOCATION_SECONDS}) < 0.001, channelSeconds())
            assert(bar.channeling and not bar.casting and bar:IsShown())
            assert(barText:GetText() == CHANNELING, barText:GetText())
            "#
        ),
    );
    advance(&env, EVOCATION_SECONDS - 0.5);
    run(&env, r#"assert(bar.channeling and #events == 2)"#);
    advance(&env, 1.0);
    run(
        &env,
        r#"
        assert(eventNames() == "SUCCEEDED,CHANNEL_START,CHANNEL_STOP", eventNames())
        checkChannelEvent(events[3], 12051)
        assert(not UnitChannelInfo("player") and not bar.channeling)
        "#,
    );
}

#[test]
fn the_channel_query_ends_with_the_clock_before_the_stop_event() {
    let env = caster();
    run(
        &env,
        r#"
        CastSpellByID(12051)
        assert(UnitChannelInfo("player"))
        "#,
    );
    env.state()
        .borrow_mut()
        .channeling
        .as_mut()
        .unwrap()
        .duration = 0.0;
    run(
        &env,
        r##"assert(select("#", UnitChannelInfo("player")) == 0 and #events == 2)"##,
    );
}

/// The native client waits for the server; the simulator ends the channel at once.
#[test]
fn spell_stop_casting_ends_a_channel() {
    let env = caster();
    run(
        &env,
        r#"
        CastSpellByID(12051)
        assert(SpellStopCasting() == true)
        assert(eventNames() == "SUCCEEDED,CHANNEL_START,CHANNEL_STOP", eventNames())
        checkChannelEvent(events[3], 12051)
        assert(not UnitChannelInfo("player") and not bar.channeling)
        assert(SpellStopCasting() == false and #events == 3)
        "#,
    );
}

#[test]
fn a_new_cast_ends_the_channel_first() {
    let env = caster();
    run(
        &env,
        r#"
        CastSpellByID(12051)
        A_Admin.SetGCD(0) -- Evocation started the global cooldown.
        CastSpellByID(8690)
        assert(eventNames() == "SUCCEEDED,CHANNEL_START,CHANNEL_STOP,START", eventNames())
        assert(bar.casting and not bar.channeling and not UnitChannelInfo("player"))
        "#,
    );
}

/// The simulator keeps auto attack in the cast slot. INFERRED: a channel does not end it.
#[test]
fn a_channel_during_auto_attack_sends_no_cancel_and_keeps_the_attack() {
    let env = caster();
    run(
        &env,
        r#"
        AttackTarget()
        CastSpellByID(12051)
        assert(eventNames() == "SUCCEEDED,CHANNEL_START", eventNames())
        assert(UnitChannelInfo("player") == "Evocation" and bar.channeling)
        assert(SpellStopCasting() == true)
        assert(eventNames() == "SUCCEEDED,CHANNEL_START,CHANNEL_STOP", eventNames())
        "#,
    );
    let attack = env
        .state()
        .borrow()
        .casting
        .as_ref()
        .map(|cast| cast.spell_id);
    assert_eq!(attack, Some(0));
}

/// Mind Control has a cast time and a channel. The channel has no GUID of the cast.
#[test]
fn a_cast_with_a_channel_continues_in_the_original_bar() {
    let env = caster();
    run(
        &env,
        r#"
        A_Admin.SetTarget("Defias Thug", 10, 1, true)
        CastSpellByID(605)
        assert(bar.casting and not UnitChannelInfo("player"))
        "#,
    );
    advance(&env, 3.5);
    run(
        &env,
        r#"
        assert(eventNames() == "START,SUCCEEDED,STOP,CHANNEL_START", eventNames())
        local position = isWrath and 4 or 2
        local cast = events[1][position]
        assert(cast and events[2][position] == cast and events[3][position] == cast)
        checkChannelEvent(events[4], 605)
        assert(bar.channeling and not UnitCastingInfo("player"))
        assert(UnitChannelInfo("player") == GetSpellInfo(605))
        "#,
    );
}
