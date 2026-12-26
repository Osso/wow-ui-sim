//! The known set, the name list and the book list of the player are three lists (clean room
//! answers 287, 300 and 303). See `docs/specs/spell-usability.md`.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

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
#[cfg(feature = "retail-12-1-5")]
#[test]
fn a_committed_talent_is_known_has_a_name_and_is_in_the_book() {
    run(r#"
        local SENTINEL = 389539
        A_Admin.SetPlayerPower(100000, 100000, 0)
        A_Admin.SetTalentRank(81497, 1)
        check(SENTINEL, false, false, false)
        assert(C_Spell.GetSpellIDForSpellIdentifier("Sentinel") ~= SENTINEL)
        assert(C_Traits.CommitConfig(C_ClassTalents.GetActiveConfigID()))
        -- Not without overrides: this talent replaces another spell, a known gap.
        assert(C_SpellBook.IsSpellKnown(SENTINEL) and C_SpellBook.IsSpellInSpellBook(SENTINEL))
        assert(C_Spell.GetSpellIDForSpellIdentifier("Sentinel") == SENTINEL)
        A_Admin.SetSpec(3)
        check(SENTINEL, false, false, false)
        assert(C_Spell.GetSpellIDForSpellIdentifier("Sentinel") ~= SENTINEL)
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
        A_Admin.SetSpellBookOverrideObservation(19750, 133)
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
        assert(activeMount(91))
    "#);
}

#[test]
fn a_mount_on_the_action_bar_is_summoned() {
    run(r#"
        for index = 1, C_MountJournal.GetNumDisplayedMounts() do
            if C_MountJournal.GetDisplayedMountID(index) == 91 then
                C_MountJournal.Pickup(index)
            end
        end
        assert(GetCursorInfo() == "mount")
        PlaceAction(1)
        UseAction(1)
        assert(activeMount(91))
    "#);
}

#[test]
fn a_macro_casts_a_mount_by_its_name() {
    run(r#"
        RunMacro(CreateMacro("Ride", "icon", "/cast Swift Palomino"))
        assert(castName() == "Swift Palomino")
    "#);
}
