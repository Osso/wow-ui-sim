//! The arguments `spellBank` and `includeOverrides` of the known-spell queries.

use crate::common::panel_fixtures::blizzard_ui_dir;
use wow_ui_sim::lua_api::{WowLuaEnv, state::PetSpell};

/// The player knows 116 only and the pet has 2649 only.
fn env_with_player_and_pet_spell() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    {
        let mut sim = env.state().borrow_mut();
        sim.known_spells = [116].into();
        sim.pet.spells = vec![PetSpell {
            spell_id: 2649,
            ..PetSpell::default()
        }];
    }
    env
}

#[test]
fn each_bank_knows_its_own_spells() {
    let env = env_with_player_and_pet_spell();
    env.exec(
        r#"
        local player, pet = Enum.SpellBookSpellBank.Player, Enum.SpellBookSpellBank.Pet
        for _, name in ipairs({'IsSpellKnown', 'IsSpellInSpellBook', 'IsSpellKnownOrInSpellBook'}) do
            local query = C_SpellBook[name]
            -- Wrath has no IsSpellKnownOrInSpellBook.
            if query then
                assert(query(116) == true and query(116, player) == true, name .. ' player spell')
                assert(query(116, pet) == false, name .. ' player spell in the pet bank')
                assert(query(2649, pet) == true, name .. ' pet spell')
                assert(query(2649) == false and query(2649, player) == false,
                    name .. ' pet spell in the player bank')
            end
        end
        "#,
    )
    .expect("bank membership");
    env.state().borrow_mut().pet.spells.clear();
    env.exec(
        r#"
        assert(C_SpellBook.IsSpellKnown(2649, Enum.SpellBookSpellBank.Pet) == false)
        assert(C_SpellBook.IsSpellInSpellBook(2649, Enum.SpellBookSpellBank.Pet) == false)
        "#,
    )
    .expect("no pet spell without a pet");
}

/// The stock `Deprecated_SpellBook.lua` maps `isPet` to the bank; Wrath has the native global.
#[test]
fn the_legacy_global_reads_the_pet_argument() {
    let env = env_with_player_and_pet_spell();
    if !cfg!(feature = "client-wrath") {
        crate::common::load_required_blizzard_addon(
            &env,
            &blizzard_ui_dir(),
            "Blizzard_DeprecatedSpellBook",
        );
    }
    env.exec(
        r#"
        for _, query in ipairs({IsSpellKnown, IsSpellKnownOrOverridesKnown}) do
            assert(query(116) and not query(116, true))
            assert(query(2649, true) and not query(2649, false))
        end
        "#,
    )
    .expect("legacy pet argument");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn an_override_counts_only_with_include_overrides() {
    let env = env_with_player_and_pet_spell();
    env.exec(
        r#"
        local player, pet = Enum.SpellBookSpellBank.Player, Enum.SpellBookSpellBank.Pet
        local inBook = C_SpellBook.IsSpellInSpellBook
        assert(inBook(133) == false)
        A_Admin.SetSpellBookOverrideObservation(116, 133)
        for _, query in ipairs({inBook, C_SpellBook.IsSpellKnownOrInSpellBook}) do
            assert(query(133) == true and query(133, player, true) == true)
            assert(query(133, player, false) == false)
            assert(query(133, pet, true) == false)
            assert(query(116, player, false) == true and query(116, player, true) == true)
        end
        assert(C_SpellBook.IsSpellKnown(133) == false)
        -- The override of a spell that the player does not know.
        A_Admin.SetSpellBookOverrideObservation(686, 172)
        assert(inBook(172) == false)
        "#,
    )
    .expect("override membership");
}
