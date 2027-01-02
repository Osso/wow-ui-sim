//! Integration tests for `src/lua_api/globals/combat_verbs.rs`.

use crate::common::player_cast::{HEAL_SPELL, cast_to_the_end};
use wow_ui_sim::client_profile::ACTIVE;
use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    if cfg!(any(feature = "client-era", feature = "client-anniversary")) {
        env.exec("A_Admin.LearnSpell(19750)").unwrap();
    }
    env
}

/// A cast by name needs a known spell (docs/specs/spell-cast-times.md). Era and Anniversary
/// learn Flash of Light in `env`.
struct NamedCast {
    argument: &'static str,
    reported: &'static str,
}

const fn named_cast() -> NamedCast {
    if cfg!(feature = "client-wrath") {
        NamedCast {
            argument: "Flash of Light(Rank 2)",
            reported: "Flash of Light",
        }
    } else {
        NamedCast {
            argument: "Flash of Light",
            reported: "Flash of Light",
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

/// The use spell of a potion.
#[cfg(feature = "client-wrath")]
#[test]
fn a_wrath_cast_event_names_the_spell_of_an_item() {
    env()
        .exec(
            r#"
            local name, rank
            local frame = CreateFrame("Frame")
            frame:RegisterEvent("UNIT_SPELLCAST_SUCCEEDED")
            frame:SetScript("OnEvent", function(_, _, unit, ...) name, rank = ... end)
            CastSpellByID(439)
            assert(name == "Healing Potion" and rank == "", tostring(name))
            "#,
        )
        .expect("cast of a potion spell");
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn cast_spell_by_id_populates_unit_casting_info() {
    let env = env();
    let (name, spell_id): (String, f64) = env
        .eval(
            r#"
            CastSpellByID(19750)
            local name, _, _, _, _, _, _, _, spellId = UnitCastingInfo("player")
            return name, spellId
            "#,
        )
        .unwrap();
    assert_eq!(name, "Flash of Light");
    assert_eq!(spell_id as u32, 19750);
}

/// No client has the spells 42 and 99999999 and the name. Only Retail and PTR have Ebon Might
/// (395296).
#[test]
fn a_spell_that_does_not_exist_casts_nothing() {
    let has_ebon_might = cfg!(any(feature = "client-retail", feature = "client-ptr"));
    let env = env();
    env.exec(&format!("HAS_EBON_MIGHT = {has_ebon_might}"))
        .unwrap();
    env.exec(
        r#"
            local events = {}
            local frame = CreateFrame("Frame")
            for _, name in ipairs({ "SENT", "START", "SUCCEEDED", "FAILED", "FAILED_QUIET" }) do
                frame:RegisterEvent("UNIT_SPELLCAST_" .. name)
            end
            frame:SetScript("OnEvent", function(_, event) table.insert(events, event) end)
            A_Admin.SetActionSlot(1, 99999999)
            UseAction(1)
            CastSpellByID(42)
            if not HAS_EBON_MIGHT then
                A_Admin.LearnSpell(395296)
                CastSpellByID(395296)
            end
            CastSpellByName("No Such Spell")
            assert(UnitCastingInfo("player") == nil)
            assert(#events == 0, table.concat(events, " "))
            "#,
    )
    .expect("casts without a spell");
}

/// A spell that `CastSpellByID` casts, with the cast time of the client's `SpellCastTimes`.
struct ClientSpell {
    id: u32,
    name: &'static str,
    millis: u32,
}

const MOUNT: ClientSpell = ClientSpell {
    id: 23227,
    name: "Swift Palomino",
    millis: if cfg!(any(
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    )) {
        3000
    } else {
        1500
    },
};

/// The use spell of item 118 (Minor Healing Potion).
const USABLE_ITEM: ClientSpell = ClientSpell {
    id: 439,
    name: "Healing Potion",
    millis: 0,
};

/// The time on Era and Anniversary changes with the level (`data/cast_times/era-level.tsv`):
/// 3 seconds at the start level.
const RECIPE: ClientSpell = ClientSpell {
    id: 2660,
    name: "Rough Sharpening Stone",
    millis: if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        2000
    } else if cfg!(feature = "client-wowforever") {
        5125
    } else if cfg!(any(feature = "client-mists", feature = "client-wrath")) {
        1500
    } else {
        3000
    },
};

/// The spell of toy 13379.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists"
))]
const TOY: ClientSpell = ClientSpell {
    id: if cfg!(feature = "client-mists") {
        18400
    } else {
        182346
    },
    name: "Piccolo of the Flaming Fire",
    millis: 0,
};

/// The names of the cast events of `CastSpellByID` after the spell is learned.
fn cast_events_of_learned_spell(env: &WowLuaEnv, spell: &ClientSpell) -> String {
    env.eval(&format!(
        r#"
            local events = {{}}
            local frame = CreateFrame("Frame")
            for _, name in ipairs({{ "SENT", "START", "SUCCEEDED", "FAILED", "FAILED_QUIET" }}) do
                frame:RegisterEvent("UNIT_SPELLCAST_" .. name)
            end
            frame:SetScript("OnEvent", function(_, event)
                table.insert(events, (event:gsub("UNIT_SPELLCAST_", "")))
            end)
            A_Admin.LearnSpell({id})
            CastSpellByID({id})
            return table.concat(events, " ")
            "#,
        id = spell.id
    ))
    .expect("CastSpellByID")
}

fn assert_casts(spell: &ClientSpell) {
    let env = env();
    let events = cast_events_of_learned_spell(&env, spell);
    if spell.millis == 0 {
        assert_eq!(events, "SENT SUCCEEDED", "{}", spell.name);
        return;
    }
    assert_eq!(events, "SENT START", "{}", spell.name);
    let state = env.state().borrow();
    let cast = state.casting.as_ref().expect("a running cast");
    assert_eq!(cast.spell_name, spell.name);
    assert_eq!((cast.duration * 1000.0).round() as u32, spell.millis);
}

#[test]
fn the_spells_of_a_mount_an_item_and_a_recipe_are_cast() {
    assert_casts(&USABLE_ITEM);
    if ACTIVE.separates_known_and_book_spells() {
        return;
    }
    for spell in [MOUNT, RECIPE] {
        assert_casts(&spell);
    }
}

/// A learned mount and a learned recipe have no book item: no event and no error (clean room
/// answers 300 and 303).
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists",
    feature = "client-wowforever"
))]
#[test]
fn a_learned_mount_and_a_learned_recipe_are_refused_by_id() {
    for spell in [MOUNT, RECIPE] {
        let env = env();
        assert_eq!(
            cast_events_of_learned_spell(&env, &spell),
            "",
            "{}",
            spell.name
        );
        assert_eq!(cast_marker(&env), None, "{}", spell.name);
    }
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists"
))]
#[test]
fn the_spell_of_a_toy_is_cast() {
    assert_casts(&TOY);
}

/// The clients with a mount journal, whose default state has this mount collected.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists",
    feature = "client-wowforever"
))]
#[test]
fn the_name_of_a_collected_mount_is_cast() {
    let env = env();
    env.exec(r#"CastSpellByName("Swift Palomino")"#)
        .expect("CastSpellByName");
    assert_eq!(cast_marker(&env).as_deref(), Some(MOUNT.name));
}

/// The recipe Smelt Copper has a record on each client; the miner of the default state knows it.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists",
    feature = "client-wowforever"
))]
#[test]
fn the_name_of_a_known_recipe_is_not_found() {
    env()
        .exec(
            r#"
            assert(C_SpellBook.IsSpellKnown(2657) and C_Spell.GetSpellInfo(2657))
            CastSpellByName("Smelt Copper")
            assert(UnitCastingInfo("player") == nil)
            RunMacro(CreateMacro("Smelt", "icon", "/cast Smelt Copper"))
            assert(UnitCastingInfo("player") == nil)
            "#,
        )
        .expect("cast of a recipe name");
}

/// `/cast` asks `DoesSpellExist` before the cast (`SlashCommands.lua:363`). INFERRED: the list of
/// known names has the spell of a collected mount (clean-room answer 248).
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn a_query_by_name_finds_a_collected_mount() {
    env()
        .exec(
            r#"
            assert(C_Spell.DoesSpellExist("Swift Palomino"))
            assert(C_Spell.GetSpellInfo("Swift Palomino").spellID == 23227)
            "#,
        )
        .expect("mount by name");
}

/// Fireball is in the spell table of each client, but a paladin does not know it (VERIFIED for
/// the Retail and Forever code, INFERRED for the other clients: clean-room answer 298).
#[test]
fn a_name_that_the_player_does_not_know_casts_nothing() {
    env()
        .exec(
            r#"
            assert(C_Spell.GetSpellInfo(133).name == "Fireball" and C_Spell.DoesSpellExist(133))
            assert(C_Spell.GetSpellInfo("Fireball") == nil and not C_Spell.DoesSpellExist("Fireball"))
            CastSpellByName("Fireball")
            assert(UnitCastingInfo("player") == nil)
            "#,
        )
        .expect("cast of an unknown name");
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
    let cast = named_cast();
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
            CastSpell(19750)
            local _, _, _, _, _, _, _, _, spellId = UnitCastingInfo("player")
            return spellId
            "#,
        )
        .unwrap();
    assert_eq!(spell_id as u32, 19750);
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
    let cast = named_cast();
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
    let cast = named_cast();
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
            named_cast().argument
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
    } else if cfg!(classic_client_api) {
        (19750, 635)
    } else {
        (19750, 19750)
    };
    let (id1, id2): (f64, f64) = env
        .eval(&format!(
            r#"
            A_Admin.LearnSpell({first})
            A_Admin.LearnSpell({second})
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

const IS_WRATH: bool = cfg!(feature = "client-wrath");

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

/// Clean room answers 119 and 335, 1a: the same spell ends without an event. INFERRED: the server
/// refuses another one with FAILED_QUIET. Wrath refuses both (UNKNOWN there).
#[test]
fn a_cast_during_a_cast_is_refused_and_the_first_cast_continues() {
    let env = env();
    env.exec(CAST_EVENT_LOG).unwrap();
    let (after_same, after_other) = if IS_WRATH {
        (
            "SENT,START,FAILED_QUIET",
            "SENT,START,FAILED_QUIET,FAILED_QUIET",
        )
    } else {
        ("SENT,START", "SENT,START,FAILED_QUIET")
    };
    env.exec(&format!(
        r#"
        ClearTarget()
        CastSpellByID(19750)
        CastSpellByID(19750)
        assert(eventNames() == "{after_same}", eventNames())
        A_Admin.SetGCD(0)
        CastSpellByID(642)
        assert(eventNames() == "{after_other}", eventNames())
        local seen = {{}}
        for index = 2, #castEvents do
            local identity = castEvents[index][{CAST_IDENTITY}]
            assert(identity and not seen[identity], "each attempt has its own ID")
            seen[identity] = true
        end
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
        A_Admin.LearnSpell(853)
        CastSpellByID(853)
        assert(eventNames() == "FAILED" and castEvents[1][1] == "player", eventNames())
        "#,
    )
    .unwrap();
    assert_eq!(cast_marker(&env), None);
}

/// Clean room answers 117, item 1, and 331, A: a spell that goes to the player has his name (INFERRED;
/// his GUID in the request is VERIFIED), a spell without a unit in its mask has no name, also with a
/// target. UNKNOWN on Wrath: the simulator gives no name without a target.
#[test]
fn the_sent_event_has_no_target_name_without_a_target() {
    let env = env();
    env.state().borrow_mut().party_group_active = true;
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
        local receiver = not {IS_WRATH} and UnitName("player") or nil
        assert(sent.name == "SENT" and sent.count == {count} and sent[{target}] == receiver)
        assert(SpellStopCasting())
        TargetUnit("party1")
        assert(UnitName("target"))
        CastSpellByID(19750)
        sent = castEvents[#castEvents - 1]
        assert(sent.name == "SENT" and sent[{target}] == UnitName("target"), sent[{target}])
        assert(SpellStopCasting())
        CastSpellByID(642)
        sent = castEvents[#castEvents - 1]
        assert(sent.name == "SENT" and sent.count == {count}, eventNames())
        assert(sent[{target}] == nil, sent[{target}])
        "#
    ))
    .unwrap();
}

// ── Refusals and the unit argument ────────────────────────────────────────────

/// SENT has the target name after the unit; Wrath has the name and the rank before it.
const SENT_TARGET: u32 = if cfg!(feature = "client-wrath") { 4 } else { 2 };

fn env_with_enemy() -> WowLuaEnv {
    let env = env();
    env.exec(CAST_EVENT_LOG).unwrap();
    env.exec(r#"A_Admin.SetManualClock(1000); A_Admin.SetTarget("Boss", 63, 1, true)"#)
        .unwrap();
    env
}

#[test]
fn a_cast_during_the_global_cooldown_is_refused() {
    let env = env_with_enemy();
    // Moonfire has the global cooldown and no other cooldown on every client.
    env.exec(
        r#"
        A_Admin.LearnSpell(8921)
        CastSpellByID(8921)
        CastSpellByID(8921)
        assert(eventNames() == "SENT,SUCCEEDED,FAILED", eventNames())
        A_Admin.AdvanceTime(2)
        CastSpellByID(8921)
        assert(eventNames() == "SENT,SUCCEEDED,FAILED,SENT,SUCCEEDED", eventNames())
        "#,
    )
    .unwrap();
}

#[test]
fn a_cast_during_the_cooldown_of_its_spell_is_refused() {
    let env = env_with_enemy();
    env.exec(
        r#"
        A_Admin.SetSpellCooldown(642, 30)
        CastSpellByID(642)
        assert(eventNames() == "FAILED", eventNames())
        A_Admin.AdvanceTime(31)
        CastSpellByID(642)
        assert(eventNames() == "FAILED,SENT,SUCCEEDED", eventNames())
        "#,
    )
    .unwrap();
}

/// Divine Shield has no cast time and no target unit.
#[test]
fn an_instant_spell_on_the_player_starts_the_global_cooldown_and_waits_for_it() {
    let env = env_with_enemy();
    env.exec(
        r#"
        A_Admin.LearnSpell(8921)
        CastSpellByID(642)
        CastSpellByID(8921)
        assert(eventNames() == "SENT,SUCCEEDED,FAILED", eventNames())
        A_Admin.AdvanceTime(301)
        CastSpellByID(8921)
        CastSpellByID(642)
        assert(eventNames() == "SENT,SUCCEEDED,FAILED,SENT,SUCCEEDED,FAILED", eventNames())
        "#,
    )
    .unwrap();
}

/// Shield of the Righteous. The ID is another spell on Wrath.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists"
))]
#[test]
fn a_spell_without_the_global_cooldown_neither_starts_it_nor_waits() {
    let env = env_with_enemy();
    env.exec(
        r#"
        A_Admin.LearnSpell(8921)
        A_Admin.LearnSpell(53600)
        CastSpellByID(53600)
        CastSpellByID(8921)
        -- More than SpellQueueWindow is left: the cast is refused, not queued.
        A_Admin.AdvanceTime(0.5)
        CastSpellByID(8921)
        assert(eventNames() == "SENT,SUCCEEDED,SENT,SUCCEEDED,FAILED", eventNames())
        A_Admin.AdvanceTime(2)
        CastSpellByID(8921)
        CastSpellByID(53600)
        assert(eventNames():sub(-29) == "SENT,SUCCEEDED,SENT,SUCCEEDED", eventNames())
        "#,
    )
    .unwrap();
}

/// Earth Shock and Flame Shock.
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn a_cast_puts_the_spells_of_its_category_on_cooldown() {
    let env = env_with_enemy();
    env.exec(
        r#"
        A_Admin.LearnSpell(8042)
        A_Admin.LearnSpell(8050)
        CastSpellByID(8042)
        A_Admin.AdvanceTime(2)
        CastSpellByID(8050)
        assert(eventNames() == "SENT,SUCCEEDED,FAILED", eventNames())
        A_Admin.AdvanceTime(5)
        CastSpellByID(8050)
        assert(castEvents[4].name == "SENT", eventNames())
        "#,
    )
    .unwrap();
}

/// A healing spell of the client, and its cost with 10000 base mana.
const HEAL_COST: (u32, i32) = if cfg!(feature = "client-wrath") {
    (19750, 700)
} else if cfg!(feature = "client-mists") {
    (19750, 3780)
} else if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
    (82326, 700)
} else {
    (19750, 35)
};

#[test]
fn a_cast_without_enough_mana_is_refused() {
    let (spell, cost) = HEAL_COST;
    let env = env_with_enemy();
    env.exec(&format!(
        r#"
        A_Admin.LearnSpell({spell})
        -- From a slot: 82326 is a Holy spell, which the Protection paladin does not cast by ID.
        A_Admin.SetActionSlot(1, {spell})
        A_Admin.SetPlayerPower({cost} - 1, 10000, 0)
        A_Admin.SetBaseMana(10000)
        UseAction(1)
        assert(eventNames() == "FAILED", eventNames())
        A_Admin.SetPlayerPower({cost}, 10000, 0)
        UseAction(1)
        assert(castEvents[2].name == "SENT", eventNames())
        "#
    ))
    .unwrap();
}

/// Slam. The tables hold ten units for each point of rage.
#[test]
fn a_cast_without_enough_rage_is_refused() {
    let rage = if cfg!(feature = "client-mists") {
        25
    } else if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        20
    } else {
        15
    };
    let env = env_with_enemy();
    env.exec(&format!(
        r#"
        A_Admin.LearnSpell(1464)
        A_Admin.SetPlayerPower({rage} - 1, 100, 1)
        CastSpellByID(1464)
        assert(eventNames() == "FAILED", eventNames())
        A_Admin.SetPlayerPower({rage}, 100, 1)
        CastSpellByID(1464)
        assert(castEvents[2].name == "SENT", eventNames())
        "#
    ))
    .unwrap();
}

#[cfg(feature = "action-spell-range")]
#[test]
fn a_cast_on_a_target_out_of_range_is_refused() {
    let env = env_with_enemy();
    let guid: String = env.eval(r#"return UnitGUID("target")"#).unwrap();
    let supply = |in_range: bool| {
        env.state()
            .borrow_mut()
            .action_spell_ranges
            .entry(853)
            .or_insert_with(|| wow_ui_sim::c_api::action_spell_range::ActionSpellRange {
                has_range_requirements: true,
                in_range_by_guid: Default::default(),
            })
            .in_range_by_guid
            .insert(guid.clone(), in_range);
    };
    supply(false);
    env.exec("A_Admin.LearnSpell(853)").unwrap();
    env.exec(r#"CastSpellByID(853); assert(eventNames() == "FAILED", eventNames())"#)
        .unwrap();
    supply(true);
    env.exec(
        r#"CastSpellByID(853); assert(eventNames() == "FAILED,SENT,SUCCEEDED", eventNames())"#,
    )
    .unwrap();
}

/// The current target and a named unit have one rule.
#[test]
fn a_harmful_cast_on_a_dead_target_is_refused() {
    env_with_enemy()
        .exec(
            r#"
            A_Admin.LearnSpell(853)
            A_Admin.SetTargetHealth(0, 100)
            CastSpellByID(853)
            assert(eventNames() == "FAILED", eventNames())
            CastSpellByID(853, "target")
            assert(eventNames() == "FAILED,FAILED", eventNames())
            "#,
        )
        .unwrap();
}

#[test]
fn the_unit_argument_selects_the_recipient_of_the_cast() {
    let env = env_with_enemy();
    env.state().borrow_mut().party_group_active = true;
    env.exec(&format!(
        r#"
        CastSpellByID(19750, "party1")
        assert(castEvents[1].name == "SENT" and castEvents[1][{SENT_TARGET}] == UnitName("party1"))
        assert(SpellStopCasting())
        CastSpellByName("Flash of Light", "party1")
        local sent = castEvents[#castEvents - 1]
        assert(sent.name == "SENT" and sent[{SENT_TARGET}] == UnitName("party1"), eventNames())
        assert(SpellStopCasting())

        TargetUnit("party1")
        partyHealth = UnitHealth("party1")
        A_Admin.SetPlayerHealth(50000, 200000)
        A_Admin.SetGCD(0)
        "#
    ))
    .unwrap();
    cast_to_the_end(&env, HEAL_SPELL, Some("player"));
    env.exec(r#"assert(UnitHealth("player") == 70000 and UnitHealth("party1") == partyHealth)"#)
        .unwrap();
}

/// VERIFIED on Retail, INFERRED on the other clients (clean room answer 328, B4): the key wins over a
/// friendly target.
#[test]
fn the_self_cast_key_gives_a_helpful_cast_to_the_player() {
    let env = env_with_enemy();
    env.state().borrow_mut().party_group_active = true;
    env.exec(
        r#"
        SetModifiedClick("SELFCAST", "ALT")
        TargetUnit("party1")
        partyHealth = UnitHealth("party1")
        A_Admin.SetPlayerHealth(50000, 200000)
        A_Admin.SetAltKeyDown(true)
        "#,
    )
    .unwrap();
    cast_to_the_end(&env, HEAL_SPELL, None);
    env.exec(&format!(
        r#"
        assert(castEvents[1].name == "SENT" and castEvents[1][{SENT_TARGET}] == UnitName("player"))
        assert(UnitHealth("player") == 70000 and UnitHealth("party1") == partyHealth)
        "#
    ))
    .unwrap();
}

#[test]
fn a_cast_on_the_pet_goes_on_only_if_the_pet_exists() {
    let env = env_with_enemy();
    env.state().borrow_mut().pet.icon = None;
    env.exec(
        r#"
        assert(not UnitExists("pet") and not UnitExists("mouseover"))
        CastSpellByID(19750, "pet")
        CastSpellByID(19750, "mouseover")
        assert(eventNames() == "FAILED,FAILED", eventNames())
        "#,
    )
    .unwrap();
    env.state().borrow_mut().pet.icon = Some("Interface/Icons/Ability_Hunter_Pet_Wolf".into());
    env.exec(r#"assert(UnitExists("pet")); targetHealth = UnitHealth("target")"#)
        .unwrap();
    cast_to_the_end(&env, HEAL_SPELL, Some("pet"));
    env.exec(&format!(
        r#"
        local sent = castEvents[3]
        assert(sent.name == "SENT" and sent[{SENT_TARGET}] == UnitName("pet"), eventNames())
        assert(eventNames():find("SUCCEEDED", 1, true) and UnitHealth("target") == targetHealth)
        "#
    ))
    .unwrap();
}

#[test]
fn a_cast_on_the_target_of_the_target_uses_its_guid() {
    let env = env_with_enemy();
    let player: String = env.eval(r#"return UnitGUID("player")"#).unwrap();
    env.state()
        .borrow_mut()
        .unit_target_guids
        .insert("target".into(), player);
    env.exec(
        r#"
        assert(UnitExists("targettarget"))
        A_Admin.SetPlayerHealth(50000, 200000)
        "#,
    )
    .unwrap();
    cast_to_the_end(&env, HEAL_SPELL, Some("targettarget"));
    env.exec(
        r#"
        assert(eventNames():find("SUCCEEDED", 1, true) and not eventNames():find("FAILED", 1, true))
        assert(UnitHealth("player") == 70000, eventNames())
        "#,
    )
    .unwrap();
}

/// Fireball, which a paladin does not know (clean room answer 287).
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists",
    feature = "client-wowforever"
))]
mod unknown_spells {
    use super::*;

    fn env_with_fireball_slot() -> WowLuaEnv {
        let env = env_with_enemy();
        env.exec(
            r#"
            A_Admin.SetPlayerPower(100000, 100000, 0)
            A_Admin.SetActionSlot(1, 133)
            uiErrors = 0
            local watcher = CreateFrame("Frame")
            watcher:RegisterEvent("UI_ERROR_MESSAGE")
            watcher:SetScript("OnEvent", function() uiErrors = uiErrors + 1 end)
            "#,
        )
        .unwrap();
        env
    }

    #[test]
    fn an_unknown_spell_does_nothing_by_id_and_from_a_slot() {
        env_with_fireball_slot()
            .exec(
                r##"
                assert(C_Spell.GetSpellInfo(133).name == "Fireball")
                assert(select("#", CastSpellByID(133)) == 0)
                assert(select("#", UseAction(1)) == 0)
                assert(eventNames() == "" and uiErrors == 0, eventNames())
                assert(UnitCastingInfo("player") == nil)
                "##,
            )
            .unwrap();
    }

    #[test]
    fn a_learned_spell_is_cast_by_id_and_from_a_slot() {
        env_with_fireball_slot()
            .exec(
                r#"
                A_Admin.LearnSpell(133)
                for _, cast in ipairs({
                    function() CastSpellByID(133) end,
                    function() UseAction(1) end,
                }) do
                    castEvents = {}
                    cast()
                    assert(eventNames() == "SENT,START", eventNames())
                    assert(SpellStopCasting())
                    A_Admin.SetGCD(0)
                end
                "#,
            )
            .unwrap();
    }

    /// The gated paths, each with a new environment, because the first cast starts a cooldown.
    #[cfg(feature = "retail-12-1-5")]
    fn assert_both_paths(setup: &str, spell: u32, events: &str) {
        for path in [&format!("CastSpellByID({spell})"), "UseAction(1)"] {
            assert_path(path, setup, spell, events);
        }
    }

    #[cfg(feature = "retail-12-1-5")]
    fn assert_path(path: &str, setup: &str, spell: u32, events: &str) {
        let env = env_with_fireball_slot();
        env.exec(setup).unwrap();
        env.exec(&format!(
            r#"
                A_Admin.SetActionSlot(1, {spell})
                castEvents = {{}}
                {path}
                assert(eventNames() == "{events}", eventNames())
                "#
        ))
        .unwrap_or_else(|error| panic!("{path} after {setup}: {error}"));
    }

    /// Templar's Verdict is a Retribution spell and 275779 the Judgment of Protection.
    #[cfg(feature = "retail-12-1-5")]
    #[test]
    fn a_paladin_casts_the_spells_of_the_active_specialization_only() {
        for (spec, verdict, judgment) in [
            (3, "SENT,SUCCEEDED", ""),
            (2, "", "SENT,SUCCEEDED"),
            (1, "", ""),
        ] {
            let setup = format!("A_Admin.SetSpec({spec})");
            assert_both_paths(&setup, 85256, verdict);
            assert_both_paths(&setup, 275779, judgment);
        }
    }

    /// Node 81497 of the Protection tree gives Sentinel, which no line of the book has. A rank
    /// gives its spell from the commit, and only in the specialization of the node.
    #[cfg(feature = "retail-12-1-5")]
    #[test]
    fn a_paladin_casts_the_spell_of_a_committed_talent() {
        const SENTINEL: u32 = 389539;
        // Its base, Avenging Wrath, is a talent too.
        let staged = "A_Admin.LearnSpell(31884); A_Admin.SetTalentRank(81497, 1)";
        let committed =
            format!("{staged}; assert(C_Traits.CommitConfig(C_ClassTalents.GetActiveConfigID()))");
        assert_both_paths("", SENTINEL, "");
        assert_both_paths(staged, SENTINEL, "");
        assert_path("UseAction(1)", &committed, SENTINEL, "SENT,SUCCEEDED");
        // The book has only the item of its base (clean room answer 300).
        assert_path(
            &format!("CastSpellByID({SENTINEL})"),
            &committed,
            SENTINEL,
            "",
        );
        assert_both_paths(&format!("{committed}; A_Admin.SetSpec(3)"), SENTINEL, "");
    }

    /// Only Retail has the replacement input. The base spell is Flash of Light.
    #[cfg(feature = "retail-12-1-5")]
    #[test]
    fn the_replacement_of_a_known_spell_is_cast() {
        env_with_fireball_slot()
            .exec(
                r#"
                A_Admin.SetSpellOverride(19750, 133)
                CastSpellByID(133)
                assert(eventNames() == "", "an override has no book item: " .. eventNames())
                UseAction(1)
                assert(eventNames() == "SENT,START", eventNames())
                "#,
            )
            .unwrap();
    }
}

#[test]
fn use_action_casts_on_its_unit_argument() {
    let env = env_with_enemy();
    env.state().borrow_mut().party_group_active = true;
    env.state().borrow_mut().action_bars.insert(1, 19750);
    env.exec(&format!(
        r#"
        UseAction(1, "party1")
        assert(castEvents[1].name == "SENT" and castEvents[1][{SENT_TARGET}] == UnitName("party1"))
        assert(SpellStopCasting())
        UseAction(1, "party9")
        assert(castEvents[#castEvents].name == "FAILED", eventNames())
        "#
    ))
    .unwrap();
}

#[test]
fn a_unit_argument_without_a_unit_is_a_bad_target() {
    let env = env_with_enemy();
    env.exec(
        r#"
        A_Admin.LearnSpell(853)
        CastSpellByID(853, "party9")
        assert(eventNames() == "FAILED", eventNames())
        CastSpellByID(853, "player")
        assert(eventNames() == "FAILED,FAILED", "the player is not an enemy")
        CastSpellByID(642, "party9")
        assert(eventNames() == "FAILED,FAILED,SENT,SUCCEEDED", eventNames())
        "#,
    )
    .unwrap();
}
