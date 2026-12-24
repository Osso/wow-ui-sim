//! Integration tests for `src/lua_api/globals/combat_verbs.rs`.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    if cfg!(any(feature = "client-era", feature = "client-anniversary")) {
        env.exec("A_Admin.LearnSpell(19750)").unwrap();
    }
    env
}

/// Classic casts only known spells by name (docs/specs/spell-cast-times.md), so its casts use
/// Flash of Light. Era and Anniversary learn it in `env`.
struct NamedCast {
    argument: &'static str,
    reported: &'static str,
}

const fn named_cast(name: &'static str) -> NamedCast {
    if cfg!(feature = "client-wrath") {
        NamedCast {
            argument: "Flash of Light(Rank 2)",
            reported: "Flash of Light",
        }
    } else if cfg!(any(
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    )) {
        NamedCast {
            argument: "Flash of Light",
            reported: "Flash of Light",
        }
    } else {
        NamedCast {
            argument: name,
            reported: name,
        }
    }
}

/// The cast marker of the player. On Wrath the Auto Attack marker has no spell
/// record, so `UnitCastingInfo` does not report it.
fn cast_marker(env: &WowLuaEnv) -> Option<String> {
    let state = env.state().borrow();
    state.casting.as_ref().map(|cast| cast.spell_name.clone())
}

// ── CastSpellByID ─────────────────────────────────────────────────────────────

#[cfg(feature = "client-wrath")]
#[test]
fn wrath_cast_spell_by_id_populates_the_nine_casting_values() {
    for (spell_id, rank) in [(19750, "Rank 1"), (19939, "Rank 2")] {
        env()
            .exec(&format!(
                r#"
            CastSpellByID({spell_id})
            assert(select('#', UnitCastingInfo("player")) == 9)
            local name, rank, text, _, startTime, endTime = UnitCastingInfo("player")
            assert(name == "Flash of Light" and rank == "{rank}" and text == name)
            assert(math.abs(endTime - startTime - 1500) < 0.01)
            "#
            ))
            .unwrap();
    }
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn cast_spell_by_id_populates_unit_casting_info() {
    let env = env();
    let (name, spell_id): (String, f64) = env
        .eval(
            r#"
            CastSpellByID(12345)
            local name, _, _, _, _, _, _, _, spellId = UnitCastingInfo("player")
            return name, spellId
            "#,
        )
        .unwrap();
    assert_eq!(name, "Spell 12345");
    assert_eq!(spell_id as u32, 12345);
}

#[test]
fn cast_spell_by_id_no_arg_is_silent_noop() {
    let env = env();
    let name: Option<String> = env
        .eval("CastSpellByID(); return (UnitCastingInfo('player'))")
        .unwrap();
    assert!(
        name.is_none(),
        "no-arg CastSpellByID should leave casting nil"
    );
}

// ── CastSpellByName ───────────────────────────────────────────────────────────

#[test]
fn cast_spell_by_name_populates_unit_casting_info() {
    let env = env();
    let cast = named_cast("Fireball");
    let name: String = env
        .eval(&format!(
            r#"
            CastSpellByName("{}")
            return (UnitCastingInfo("player"))
            "#,
            cast.argument
        ))
        .unwrap();
    assert_eq!(name, cast.reported);
}

#[test]
fn cast_spell_by_name_empty_string_is_noop() {
    let env = env();
    let name: Option<String> = env
        .eval(
            r#"
            CastSpellByName("")
            return (UnitCastingInfo("player"))
            "#,
        )
        .unwrap();
    assert!(name.is_none(), "empty name must not start a cast");
}

// ── CastSpell (legacy) ────────────────────────────────────────────────────────

/// Wrath `CastSpell` takes a spellbook slot and a book (FrameXML/SpellBookFrame.lua).
#[cfg(feature = "client-wrath")]
#[test]
fn wrath_cast_spell_casts_the_spellbook_slot() {
    env()
        .exec(
            r#"
            local slot
            for index = 1, 300 do
                local link = GetSpellLink(index, "spell")
                if link and link:find("spell:19750", 1, true) then slot = index end
            end
            CastSpell(assert(slot, "Flash of Light Rank 1 is in the book"), "spell")
            assert(UnitCastingInfo("player") == "Flash of Light")
            assert(select(2, UnitCastingInfo("player")) == "Rank 1")
            "#,
        )
        .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn cast_spell_forwards_to_cast_spell_by_id() {
    let env = env();
    let spell_id: f64 = env
        .eval(
            r#"
            CastSpell(77)
            local _, _, _, _, _, _, _, _, spellId = UnitCastingInfo("player")
            return spellId
            "#,
        )
        .unwrap();
    assert_eq!(spell_id as u32, 77);
}

// ── AttackTarget / StopAttack ─────────────────────────────────────────────────

#[test]
fn attack_target_starts_auto_attack_marker() {
    let env = env();
    env.exec("AttackTarget()").unwrap();
    assert_eq!(cast_marker(&env).as_deref(), Some("Auto Attack"));
    if !cfg!(feature = "client-wrath") {
        let name: String = env.eval("return (UnitCastingInfo('player'))").unwrap();
        assert_eq!(name, "Auto Attack");
    }
}

#[test]
fn stop_attack_clears_auto_attack_only() {
    let env = env();
    let cast = named_cast("Fireball");
    let after_cast: String = env
        .eval(&format!(
            r#"
            CastSpellByName("{}")
            StopAttack()
            return (UnitCastingInfo("player")) or ""
            "#,
            cast.argument
        ))
        .unwrap();
    assert_eq!(
        after_cast, cast.reported,
        "StopAttack must not clear a non-auto-attack cast"
    );
    env.exec("AttackTarget()").unwrap();
    assert_eq!(cast_marker(&env).as_deref(), Some("Auto Attack"));
    let after_stop: String = env
        .eval("StopAttack(); return (UnitCastingInfo('player')) or ''")
        .unwrap();
    assert_eq!(
        after_stop, "",
        "StopAttack must clear the Auto Attack marker"
    );
    assert_eq!(cast_marker(&env), None);
}

// ── SpellTargetUnit ───────────────────────────────────────────────────────────

#[test]
fn spell_target_unit_is_noop_without_pending_cast() {
    let env = env();
    // Must not error, must not populate casting.
    let name: Option<String> = env
        .eval("SpellTargetUnit('target'); return (UnitCastingInfo('player'))")
        .unwrap();
    assert!(name.is_none());
}

#[test]
fn spell_target_unit_preserves_pending_cast() {
    let env = env();
    let cast = named_cast("Polymorph");
    let name: String = env
        .eval(&format!(
            r#"
            CastSpellByName("{}")
            SpellTargetUnit("target")
            return (UnitCastingInfo("player"))
            "#,
            cast.argument
        ))
        .unwrap();
    assert_eq!(name, cast.reported);
}

#[test]
fn spell_is_targeting_defaults_false() {
    let env = env();
    let targeting: bool = env.eval("return SpellIsTargeting()").unwrap();
    assert!(!targeting, "SpellIsTargeting should default false");
}

#[test]
fn spell_item_targeting_helpers_default_false() {
    let env = env();
    let (can_target_item, can_target_item_id): (bool, bool) = env
        .eval("return SpellCanTargetItem(), SpellCanTargetItemID()")
        .unwrap();
    assert!(!can_target_item, "SpellCanTargetItem should default false");
    assert!(
        !can_target_item_id,
        "SpellCanTargetItemID should default false"
    );
}

#[test]
fn spell_stop_casting_clears_active_cast_and_reports_result() {
    let env = env();
    let (stopped, active_cleared, stopped_again): (bool, bool, bool) = env
        .eval(&format!(
            r#"
            CastSpellByName("{}")
            local stopped = SpellStopCasting()
            local activeAfterStop = UnitCastingInfo("player")
            local stoppedAgain = SpellStopCasting()
            return stopped, activeAfterStop == nil, stoppedAgain
            "#,
            named_cast("Fireball").argument
        ))
        .unwrap();

    assert!(stopped, "active cast should be interrupted");
    assert!(
        active_cleared,
        "SpellStopCasting should clear UnitCastingInfo"
    );
    assert!(
        !stopped_again,
        "SpellStopCasting should report false when no cast is active"
    );
}

// ── Monotonic cast ids ────────────────────────────────────────────────────────

#[test]
fn successive_casts_advance_cast_id() {
    let env = env();
    // The numeric identity is castBarID (UnitDocumentation.lua); Wrath has the
    // numeric cast count at slot 8.
    let identity_slot = if cfg!(feature = "client-wrath") {
        8
    } else {
        10
    };
    let (first, second) = if cfg!(feature = "client-wrath") {
        (19750, 19939)
    } else {
        (1, 2)
    };
    let (id1, id2): (f64, f64) = env
        .eval(&format!(
            r#"
            CastSpellByID({first})
            local castId1 = select({identity_slot}, UnitCastingInfo("player"))
            assert(SpellStopCasting())
            CastSpellByID({second})
            local castId2 = select({identity_slot}, UnitCastingInfo("player"))
            return castId1, castId2
            "#,
        ))
        .unwrap();
    assert!(id2 > id1, "cast id must advance between casts");
}

// ── Cast events ───────────────────────────────────────────────────────────────

/// The number of the event value that identifies the cast: the cast count on Wrath, else the
/// cast GUID. SENT has the target name before it.
const CAST_IDENTITY: u32 = if cfg!(feature = "client-wrath") { 4 } else { 2 };

const CAST_EVENT_LOG: &str = r##"
    castEvents = {}
    local names = {"SENT", "START", "STOP", "SUCCEEDED", "FAILED", "FAILED_QUIET", "INTERRUPTED"}
    local watcher = CreateFrame("Frame")
    for _, name in ipairs(names) do watcher:RegisterEvent("UNIT_SPELLCAST_" .. name) end
    watcher:SetScript("OnEvent", function(_, event, ...)
        local row = { count = select("#", ...), ... }
        row.name = event:gsub("UNIT_SPELLCAST_", "")
        castEvents[#castEvents + 1] = row
    end)
    function eventNames()
        local seen = {}
        for index, row in ipairs(castEvents) do seen[index] = row.name end
        return table.concat(seen, ",")
    end
"##;

/// Clean room answer 119: a spell in progress gives FAILED_QUIET. The refusal instead of a queue
/// is the best guess of docs/specs/spell-cast-times.md.
#[test]
fn a_cast_during_a_cast_is_refused_and_the_first_cast_continues() {
    let env = env();
    env.exec(CAST_EVENT_LOG).unwrap();
    env.exec(&format!(
        r#"
        ClearTarget()
        CastSpellByID(19750)
        CastSpellByID(19750)
        CastSpellByID(642)
        assert(eventNames() == "SENT,START,FAILED_QUIET,FAILED_QUIET", eventNames())
        local running = castEvents[2][{CAST_IDENTITY}]
        local second, third = castEvents[3][{CAST_IDENTITY}], castEvents[4][{CAST_IDENTITY}]
        assert(running and second and third)
        assert(second ~= running and third ~= running and second ~= third)
        "#
    ))
    .unwrap();
    assert_eq!(cast_marker(&env).as_deref(), Some("Flash of Light"));
}

#[test]
fn a_cast_without_its_enemy_sends_failed_only() {
    let env = env();
    env.exec(CAST_EVENT_LOG).unwrap();
    env.exec(
        r#"
        ClearTarget()
        CastSpellByID(35395)
        assert(eventNames() == "FAILED" and castEvents[1][1] == "player", eventNames())
        "#,
    )
    .unwrap();
    assert_eq!(cast_marker(&env), None);
}

/// Clean room answer 117, item 1.
#[test]
fn the_sent_event_has_no_target_name_without_a_target() {
    let env = env();
    env.exec(CAST_EVENT_LOG).unwrap();
    let (count, target) = if cfg!(feature = "client-wrath") {
        (5, 4)
    } else {
        (4, 2)
    };
    env.exec(&format!(
        r#"
        ClearTarget()
        CastSpellByID(19750)
        local sent = castEvents[1]
        assert(sent.name == "SENT" and sent.count == {count} and sent[{target}] == nil)
        assert(SpellStopCasting())
        TargetUnit("party1")
        assert(UnitName("target"))
        CastSpellByID(19750)
        sent = castEvents[#castEvents - 1]
        assert(sent.name == "SENT" and sent[{target}] == UnitName("target"), sent[{target}])
        "#
    ))
    .unwrap();
}
