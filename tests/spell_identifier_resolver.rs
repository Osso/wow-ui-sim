//! The one reader of `spellIdentifier` (spec spell-identifier-resolver).
#![cfg(modern_retail_api)]

use crate::common::named_spells::name_spell;
use wow_ui_sim::lua_api::WowLuaEnv;

const FLASH_OF_LIGHT: u32 = 19750;

/// A paladin who knows Flash of Light. Fireball 133 is an unknown spell with a record.
fn paladin() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec("A_Admin.SetPlayerClass(2)").unwrap();
    env.state().borrow_mut().known_spells = [FLASH_OF_LIGHT].into();
    env
}

/// For the paladin specializations of Retail and the current one of Forever.
fn set_paladin_base(env: &WowLuaEnv, spell_id: u32, base_spell_id: u32) {
    let mut sim = env.state().borrow_mut();
    for spec_id in [65, 66, 70, 1486] {
        let relations = &mut sim.base_spell_relationships;
        relations.set(spec_id, spell_id, base_spell_id);
    }
}

#[test]
fn a_name_goes_through_the_override_and_an_id_does_not() {
    paladin()
        .exec(
            r#"
            A_Admin.SetSpellOverrideObservation(19750, 0, true, 0, 133)
            local link = "|cff71d5ff|Hspell:19750:0|h[Flash of Light]|h|r"
            for _, read in ipairs({
                C_Spell.GetSpellIDForSpellIdentifier,
                function(spell) return C_Spell.GetSpellInfo(spell).spellID end,
            }) do
                assert(read("Flash of Light") == 133, "name")
                assert(read(19750) == 19750, "number")
                assert(read("19750") == 19750, "number text")
                assert(read(link) == 19750, "link")
            end
            assert(C_Spell.GetSpellName("Flash of Light") == C_Spell.GetSpellName(133))
            "#,
        )
        .unwrap();
}

/// INFERRED (answer 285 part 4): a real spell that the player does not know has no name entry.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn a_name_of_an_unknown_spell_does_not_exist() {
    paladin()
        .exec(
            r#"
            local exists = C_Spell.DoesSpellExist
            assert(exists(133) and exists("133") and exists("spell:133"))
            assert(not exists("Fireball"), "unknown")
            assert(exists("Flash of Light"), "known")
            A_Admin.LearnSpell(133)
            assert(exists("Fireball"), "learned")
            "#,
        )
        .unwrap();
}

#[test]
fn a_book_search_uses_the_base_spell() {
    let env = paladin();
    set_paladin_base(&env, 133, FLASH_OF_LIGHT);
    env.exec(
        r#"
        local find = C_SpellBook.FindSpellBookSlotForSpell
        local slot, bank = find(19750)
        assert(slot and bank == Enum.SpellBookSpellBank.Player)
        assert(find(133) == slot, "the slot of the base spell")
        assert(select('#', find("Fireball")) == 0, "unknown name")
        assert(find("Flash of Light") == slot, "name")
        "#,
    )
    .unwrap();
}

/// VERIFIED (PTR and Forever, answer 363): with no entry without subtext, an entry that is an
/// override of another spell counts only if its base spell is known.
#[test]
fn an_override_with_an_unknown_base_comes_after_the_other_entries() {
    let env = paladin();
    // The pet of Forever has spells of its own.
    env.state().borrow_mut().pet.spells.clear();
    name_spell(&env, 900_001, "Resolver Fixture");
    name_spell(&env, 900_002, "Second Row");
    {
        let mut sim = env.state().borrow_mut();
        for (spell, subtext) in sim.pet.spells.iter_mut().zip(["Rank 2", "Rank 1"]) {
            spell.name = "Resolver Fixture".into();
            spell.subtext = subtext.into();
        }
    }
    let read = "return C_Spell.GetSpellIDForSpellIdentifier('Resolver Fixture')";
    assert_eq!(env.eval::<i64>(read).unwrap(), 900_001, "higher rank");
    set_paladin_base(&env, 900_001, 133);
    let expected = if cfg!(ptr_forever_api) {
        900_002
    } else {
        900_001
    };
    assert_eq!(env.eval::<i64>(read).unwrap(), expected, "unknown base");
    env.exec("A_Admin.LearnSpell(133)").unwrap();
    assert_eq!(env.eval::<i64>(read).unwrap(), 900_001, "known base");
    set_paladin_base(&env, 900_001, 116);
    set_paladin_base(&env, 900_002, 116);
    assert_eq!(env.eval::<i64>(read).unwrap(), 900_001, "no entry counts");
}
