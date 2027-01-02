//! The known set, the name list and the book list of the player are three lists (clean room
//! answers 287, 300 and 303). See `docs/specs/spell-usability.md`.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::cast_completion::tick_casting;

/// `check` compares `IsSpellKnown`, `IsSpellInSpellBook` without overrides and with overrides.
const CHECK: &str = r#"
    local book, player = C_SpellBook, Enum.SpellBookSpellBank.Player
    function check(spell, known, inBook, withOverrides)
        local text = "spell " .. spell
        assert(book.IsSpellKnown(spell) == known, text .. " known")
        assert(book.IsSpellInSpellBook(spell, player, false) == inBook, text .. " in the book")
        assert(book.IsSpellInSpellBook(spell) == withOverrides, text .. " with overrides")
    end
    function castName()
        return (UnitCastingInfo("player"))
    end
    function activeMount(mount)
        return IsMounted() and select(4, C_MountJournal.GetMountInfoByID(mount))
    end
"#;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(CHECK).expect("helpers");
    env
}

fn run(lua: &str) {
    env().exec(lua).expect("known and book spells");
}

/// Swift Palomino, mount 91, is a collected mount of the default character.
#[test]
fn a_collected_mount_is_known_has_a_name_and_is_not_in_the_book() {
    run(r#"
        check(23227, true, false, false)
        assert(C_Spell.DoesSpellExist("Swift Palomino") == true)
        A_Admin.SetMountCollected(91, false)
        check(23227, false, false, false)
        CastSpellByName("Swift Palomino")
        assert(castName() == nil)
    "#);
}

/// Blacksmithing: the Apprentice rank is known, the Journeyman rank 3100 is not.
#[test]
fn a_profession_rank_is_known_by_its_exact_id() {
    run(r#"
        assert(C_SpellBook.IsSpellKnown(2018) == true)
        assert(C_SpellBook.IsSpellKnown(3100) == false)
    "#);
}

/// Rough Sharpening Stone.
#[test]
fn a_learned_recipe_is_known_and_not_in_the_book() {
    run(r#"
        check(2660, false, false, false)
        A_Admin.LearnSpell(2660)
        check(2660, true, false, false)
    "#);
}

/// Sentinel, node 81497 of the Protection tree.
/// A hidden spell: `Attributes_4` value 0x8000 (clean room answer 243). Retail: Parry of the paladin.
#[cfg(modern_retail_api)]
const HIDDEN: (u32, &str) = if cfg!(feature = "client-wowforever") {
    (10906, "Undead Horsemanship")
} else {
    (82242, "Parry")
};

#[cfg(modern_retail_api)]
#[test]
fn a_hidden_spell_is_known_and_no_name_finds_it() {
    let env = env();
    let (id, name) = HIDDEN;
    env.state().borrow_mut().known_spells.insert(id);
    env.exec(&format!(
        r##"
        assert(C_SpellBook.IsSpellKnown({id}))
        assert(C_Spell.GetSpellInfo({id}).name == "{name}")
        assert(C_Spell.GetSpellInfo("{name}") == nil)
        CreateMacro("HiddenSpell", 134400, "#showtooltip {name}\n/cast {name}", false)
        assert(GetMacroSpell("HiddenSpell") == nil)
        "##
    ))
    .expect("a hidden spell has no name");
}

/// The other hidden spell has `Attributes_7` value 0x10000: Judgment, Rank 2 and Lifebloom.
#[cfg(modern_retail_api)]
#[test]
fn a_hidden_spell_is_known_and_has_no_row_in_the_book() {
    let env = env();
    let without_row = if cfg!(feature = "client-wowforever") {
        408246
    } else {
        315867
    };
    for id in [HIDDEN.0, without_row] {
        env.state().borrow_mut().known_spells.insert(id);
        env.exec(&format!(
            r#"
            check({id}, true, false, false)
            assert(not C_SpellBook.FindSpellBookSlotForSpell({id}, true, true, true, true))
            "#
        ))
        .expect("a hidden spell has no row");
    }
}

#[cfg(feature = "retail-12-1-5")]
#[test]
fn a_committed_talent_is_known_has_a_name_and_is_in_the_book() {
    run(r#"
        local SENTINEL = 389539
        A_Admin.ResetTalents()
        A_Admin.SetPlayerPower(100000, 100000, 0)
        local AVENGING_WRATH_NODE = 81483
        A_Admin.SetTalentRank(AVENGING_WRATH_NODE, 1)
        assert(C_Traits.CommitConfig(C_ClassTalents.GetActiveConfigID()))
        A_Admin.SetTalentRank(81497, 1)
        check(SENTINEL, false, false, false)
        assert(C_Spell.GetSpellIDForSpellIdentifier("Sentinel") ~= SENTINEL)
        assert(C_Traits.CommitConfig(C_ClassTalents.GetActiveConfigID()))
        -- It replaces Avenging Wrath, so it is in the book only through its base.
        check(SENTINEL, true, false, true)
        assert(C_Spell.GetSpellIDForSpellIdentifier("Sentinel") == SENTINEL)
        A_Admin.SetSpec(3)
        check(SENTINEL, false, false, false)
        assert(C_Spell.GetSpellIDForSpellIdentifier("Sentinel") ~= SENTINEL)
    "#);
}

/// Demonic Circle, node 100941 of the warlock, teaches the circle and the teleport.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn the_spells_that_a_talent_teaches_are_known_and_in_the_book() {
    run(r#"
        A_Admin.SetPlayerClass(9)
        A_Admin.ResetTalents()
        local function checkBoth(isLearned)
            check(48018, isLearned, isLearned, isLearned)
            check(48020, isLearned, isLearned, isLearned)
        end
        checkBoth(false)
        A_Admin.SetTalentRank(100941, 1)
        assert(C_Traits.CommitConfig(C_ClassTalents.GetActiveConfigID()))
        checkBoth(true)
        A_Admin.ResetTalents()
        checkBoth(false)
    "#);
}

/// Two talents of the Restoration Shaman teach Healing Stream Totem 5394, two of the Brewmaster
/// Fortifying Brew 115203: one talent of the class and one of the specialization, here with its node.
/// The item is in the tab of the class, also with the second talent alone (INFERRED, answer 716).
#[cfg(feature = "retail-12-1-5")]
#[test]
fn a_spell_that_two_talents_teach_has_one_row_in_the_tab_of_the_class() {
    run(r#"
        local function tabs(spell)
            local found = {}
            for index = 1, C_SpellBook.GetNumSpellBookSkillLines() do
                local line = C_SpellBook.GetSpellBookSkillLineInfo(index)
                for slot = line.itemIndexOffset + 1, line.itemIndexOffset + line.numSpellBookItems do
                    local item = C_SpellBook.GetSpellBookItemInfo(slot, Enum.SpellBookSpellBank.Player)
                    if not line.offSpecID and item.actionID == spell then
                        table.insert(found, index)
                    end
                end
            end
            return table.concat(found, " ")
        end
        local CLASS_TAB = "2"
        for _, case in ipairs({ { 7, 3, 5394, 81022 }, { 10, 1, 115203, 101068 } }) do
            local class, spec, spell, node = unpack(case)
            A_Admin.SetPlayerClass(class)
            A_Admin.SetSpec(spec)
            assert(tabs(spell) == CLASS_TAB, spell .. " with both: " .. tabs(spell))
            A_Admin.ResetTalents()
            assert(tabs(spell) == "", spell .. " with none: " .. tabs(spell))
            A_Admin.SetTalentRank(node, 1)
            assert(C_Traits.CommitConfig(C_ClassTalents.GetActiveConfigID()))
            assert(tabs(spell) == CLASS_TAB, spell .. " with one: " .. tabs(spell))
        end
    "#);
}

/// A condition grants Auras of the Resolute (node 81600) to each Paladin. It teaches Devotion Aura, Crusader Aura and
/// Concentration Aura. No talent teaches Retribution Aura.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn a_granted_talent_gives_its_spells_without_a_purchase() {
    run(r#"
        A_Admin.ResetTalents()
        for _, aura in ipairs({ 465, 32223, 317920 }) do
            check(aura, true, true, true)
        end
        check(183435, false, false, false)
        A_Admin.SetPlayerClass(9)
        check(465, false, false, false)
    "#);
}

/// Node 110418 of the Protection tree: three entries with 1, 2 and 1 ranks.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn the_ranks_of_a_node_give_the_spells_of_its_entries_in_order() {
    run(r#"
        local spells = { 1267203, 1267211, 1267215 }
        for rank, count in ipairs({ 1, 2, 2, 3 }) do
            A_Admin.SetTalentRank(110418, rank)
            assert(C_Traits.CommitConfig(C_ClassTalents.GetActiveConfigID()))
            for index, spell in ipairs(spells) do
                local known = C_SpellBook.IsSpellKnown(spell)
                assert(known == (index <= count), ("rank %d, spell %d"):format(rank, spell))
            end
        end
    "#);
}

/// Node 81493 of the Protection tree: a choice of 102461 (spell 393071) and 102460 (spell 380188).
#[cfg(feature = "retail-12-1-5")]
#[test]
fn a_choice_gives_only_the_spell_of_the_selected_entry() {
    run(r#"
        A_Admin.SetTalentRank(81493, 1)
        for entry, spells in pairs({ [102460] = { 380188, 393071 }, [102461] = { 393071, 380188 } }) do
            A_Admin.SetTalentSelection(81493, entry)
            assert(C_Traits.CommitConfig(C_ClassTalents.GetActiveConfigID()))
            assert(C_SpellBook.IsSpellKnown(spells[1]) == true, spells[1])
            assert(C_SpellBook.IsSpellKnown(spells[2]) == false, spells[2])
        end
    "#);
}

/// Fireball overrides Flash of Light, and the player knows both.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[test]
fn a_known_override_is_in_the_book_through_its_base_only() {
    run(r#"
        A_Admin.LearnSpell(19750)
        A_Admin.LearnSpell(133)
        check(133, true, true, true)
        A_Admin.SetSpellOverride(19750, 133)
        check(133, true, false, true)
    "#);
}

/// Frostbolt on an imported bar. A paladin does not know it from his class.
#[test]
fn a_spell_of_an_imported_bar_has_a_name_and_is_not_in_the_book() {
    let env = env();
    env.exec(
        r#"
        CastSpellByName("Frostbolt")
        assert(castName() == nil)
        ServerSnapshotDB = { characters = { Mage = { capturedAt = 1, actionBars = { slots = {
            [1] = { type = "spell", id = 116 },
        } } } } }
        "#,
    )
    .expect("the name of an unknown spell");
    wow_ui_sim::server_snapshot_import::apply_loaded_snapshot(&env).expect("import snapshot");
    env.exec(
        r#"
        A_Admin.SetPlayerPower(100000, 100000, 0)
        A_Admin.SetTarget("Boss", 63, 1, true)
        check(116, true, false, false)
        CastSpellByID(116)
        assert(castName() == nil, "no book item")
        CastSpellByName("Frostbolt")
        assert(castName() == "Frostbolt" and SpellStopCasting())
        A_Admin.SetGCD(0)
        UseAction(1)
        assert(castName() == "Frostbolt")
        "#,
    )
    .expect("imported bar spell");
}

#[test]
fn the_mount_journal_summons_a_mount_that_cast_spell_by_id_refuses() {
    run(r#"
        CastSpellByID(23227)
        assert(castName() == nil and not IsMounted())
        C_MountJournal.SummonByID(91)
        assert(castName() == "Swift Palomino")
    "#);
}

#[test]
fn a_mount_on_the_action_bar_is_summoned() {
    let env = env();
    // Mists puts the spell of the mount on the cursor (clean room answer 315, B).
    let kind = if cfg!(feature = "client-mists") {
        "companion"
    } else {
        "mount"
    };
    env.exec(&format!("expectedKind = '{kind}'"))
        .expect("expected cursor kind");
    env.exec(
        r#"
        A_Admin.SetManualClock(1000)
        C_MountJournal.SetDefaultFilters()
        for index = 1, C_MountJournal.GetNumDisplayedMounts() do
            if C_MountJournal.GetDisplayedMountID(index) == 91 then
                C_MountJournal.Pickup(index)
            end
        end
        assert(GetCursorInfo() == expectedKind)
        PlaceAction(1)
        "#,
    )
    .expect("place the mount");
    mount_with(&env, "UseAction(1)");
    env.exec("assert(activeMount(91)) UseAction(1) assert(not IsMounted() and castName() == nil)")
        .expect("use the slot of the active mount");
}

#[test]
fn a_macro_casts_a_mount_by_its_name() {
    run(r#"
        RunMacro(CreateMacro("Ride", "icon", "/cast Swift Palomino"))
        assert(castName() == "Swift Palomino")
    "#);
}

/// An environment with Swift Palomino as a spell on slot 1. `mountEvents` lists the events of a
/// change of the mount.
fn mount_caster() -> WowLuaEnv {
    let env = env();
    env.exec(
        r#"
        A_Admin.SetManualClock(1000)
        A_Admin.SetActionSlot(1, 23227)
        mountEvents = {}
        local watcher = CreateFrame("Frame")
        watcher:RegisterEvent("PLAYER_MOUNT_DISPLAY_CHANGED")
        watcher:RegisterEvent("COMPANION_UPDATE")
        watcher:SetScript("OnEvent", function(_, event, kind)
            table.insert(mountEvents, event .. ":" .. tostring(kind))
        end)
        "#,
    )
    .expect("prepare the mount");
    env
}

/// Start the cast of Swift Palomino with `cast` and wait for its end.
fn mount_with(env: &WowLuaEnv, cast: &str) {
    env.exec(&format!(
        r#"
        {cast}
        assert(castName() == "Swift Palomino" and not IsMounted())
        A_Admin.AdvanceTime(5)
        "#
    ))
    .expect("cast the mount");
    tick_casting(env);
}

const MOUNT_CASTS: [&str; 2] = [r#"CastSpellByName("Swift Palomino")"#, "UseAction(1)"];

#[test]
fn the_end_of_a_mount_cast_is_that_of_the_mount_journal() {
    for cast in MOUNT_CASTS {
        let env = mount_caster();
        mount_with(&env, "C_MountJournal.SummonByID(91)");
        env.exec(
            r#"
            Dismount()
            journalEvents = table.concat(mountEvents, " ")
            assert(#mountEvents == 4, journalEvents)
            mountEvents = {}
            "#,
        )
        .expect("the events of the journal");
        mount_with(&env, cast);
        env.exec(
            r#"
            assert(activeMount(91))
            Dismount()
            assert(table.concat(mountEvents, " ") == journalEvents, table.concat(mountEvents, " "))
            "#,
        )
        .unwrap_or_else(|error| panic!("{cast}: {error}"));
    }
}

/// Clean room answer 305, item 1: the client makes this test before the cast.
#[test]
fn a_second_cast_of_the_active_mount_dismounts_without_a_cast() {
    for cast in MOUNT_CASTS {
        let env = mount_caster();
        mount_with(&env, cast);
        env.exec(&format!(
            "{cast}; assert(not IsMounted() and not activeMount(91) and castName() == nil)"
        ))
        .unwrap_or_else(|error| panic!("{cast}: {error}"));
    }
}

#[test]
fn an_exclamation_mark_before_the_name_and_a_cast_by_id_do_not_dismount() {
    let env = mount_caster();
    mount_with(&env, MOUNT_CASTS[0]);
    env.exec(
        r#"
        CastSpellByID(23227)
        assert(activeMount(91) and castName() == nil)
        CastSpellByName("!Swift Palomino")
        assert(activeMount(91) and castName() == "Swift Palomino")
        "#,
    )
    .expect("casts without the toggle");
}
