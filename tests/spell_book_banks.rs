//! The arguments `spellBank` and `includeOverrides` of the known-spell queries.

use crate::common::panel_fixtures::blizzard_ui_dir;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{PetActionSlot, PetSpell, PetState};

/// A spell of the player's book. Retail and PTR have a fixed paladin book; the book of the other
/// clients comes from the known spells.
const BOOK_SPELL: u32 = if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
    19750
} else {
    116
};

/// The player has `BOOK_SPELL` and the pet has 2649 only.
fn env_with_player_and_pet_spell() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    {
        let mut sim = env.state().borrow_mut();
        sim.known_spells = [BOOK_SPELL].into();
        sim.pet.icon = Some("Interface/Icons/Ability_Hunter_Pet_Wolf".into());
        sim.pet.spells = vec![PetSpell {
            spell_id: 2649,
            ..PetSpell::default()
        }];
    }
    env.exec(&format!("BOOK_SPELL = {BOOK_SPELL}"))
        .expect("book spell");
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
                assert(query(BOOK_SPELL) == true and query(BOOK_SPELL, player) == true, name .. ' player spell')
                assert(query(BOOK_SPELL, pet) == false, name .. ' player spell in the pet bank')
                assert(query(2649, pet) == true, name .. ' pet spell')
                assert(query(2649) == false and query(2649, player) == false,
                    name .. ' pet spell in the player bank')
            end
        end
        "#,
    )
    .expect("bank membership");
    *env.state().borrow_mut().pet = PetState::default();
    env.exec(
        r#"
        assert(C_SpellBook.IsSpellKnown(2649, Enum.SpellBookSpellBank.Pet) == false)
        assert(C_SpellBook.IsSpellInSpellBook(2649, Enum.SpellBookSpellBank.Pet) == false)
        "#,
    )
    .expect("no pet spell without a pet");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn a_hidden_pet_spell_is_not_in_the_pet_list() {
    let env = env_with_player_and_pet_spell();
    let hidden = if cfg!(feature = "client-retail") {
        91776
    } else {
        427742
    };
    env.exec(&format!("HIDDEN = {hidden}")).unwrap();
    env.exec(
        r#"
        A_Admin.SetPetSpells(string.format(
            '[{"spellId":%d,"name":"Hidden","icon":1},{"spellId":17253,"name":"Bite","icon":2}]', HIDDEN))
        local pet = Enum.SpellBookSpellBank.Pet
        assert(C_SpellBook.HasPetSpells() == 1, "one row")
        assert(C_SpellBook.IsSpellKnown(17253, pet) and not C_SpellBook.IsSpellKnown(HIDDEN, pet), "known")
        assert(not C_SpellBook.IsSpellInSpellBook(HIDDEN, pet), "in the book")
        "#,
    )
    .expect("pet list");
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
            assert(query(BOOK_SPELL) and not query(BOOK_SPELL, true))
            assert(query(2649, true) and not query(2649, false))
        end
        "#,
    )
    .expect("legacy pet argument");
}

/// Two links: 172 overrides 133, and 133 overrides the spell of the book.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn an_override_is_in_the_book_through_its_base_spells() {
    let env = env_with_player_and_pet_spell();
    env.exec(
        r#"
        local player, pet = Enum.SpellBookSpellBank.Player, Enum.SpellBookSpellBank.Pet
        local inBook, either = C_SpellBook.IsSpellInSpellBook, C_SpellBook.IsSpellKnownOrInSpellBook
        assert(inBook(133) == false)
        A_Admin.SetSpellOverride(BOOK_SPELL, 133)
        A_Admin.SetSpellOverride(133, 172)
        for _, query in ipairs({inBook, either}) do
            for _, override in ipairs({133, 172}) do
                assert(query(override) == true and query(override, player, true) == true)
                assert(query(override, player, false) == false)
                assert(query(override, pet, true) == false)
            end
            assert(query(BOOK_SPELL, player, false) == true and query(BOOK_SPELL) == true)
        end
        assert(C_SpellBook.IsSpellKnown(133) == false)
        -- The pet bank goes to the base spells too.
        A_Admin.SetSpellOverride(2649, 642)
        assert(inBook(642, pet) == true and inBook(642, pet, false) == false)
        assert(C_SpellBook.IsSpellKnown(642, pet) == false)
        -- A base spell does not get into the book through its override.
        A_Admin.SetSpellOverride(686, BOOK_SPELL)
        assert(inBook(686) == false and either(686) == false)
        "#,
    )
    .expect("override membership");
}

/// A Protection paladin: 53563 (Beacon of Light) is in an off-spec line.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn an_off_spec_item_is_not_in_the_book() {
    let env = env_with_player_and_pet_spell();
    env.exec(
        r#"
        for _, name in ipairs({'IsSpellKnown', 'IsSpellInSpellBook', 'IsSpellKnownOrInSpellBook'}) do
            assert(C_SpellBook[name](53563) == false, name)
        end
        assert(C_SpellBook.IsSpellInSpellBook(2641) == false)
        "#,
    )
    .expect("unknown off-spec spell");
    env.state().borrow_mut().known_spells = [53563, 2641, 883].into();
    env.exec(
        r#"
        assert(C_SpellBook.IsSpellKnown(53563) == true)
        assert(C_SpellBook.IsSpellInSpellBook(53563) == false)
        assert(C_SpellBook.IsSpellKnownOrInSpellBook(53563) == true)
        -- Dismiss Pet needs no item.
        assert(C_SpellBook.IsSpellInSpellBook(2641) == true)
        -- Learned, and no line lists it.
        assert(C_SpellBook.IsSpellInSpellBook(883) == true)
        "#,
    )
    .expect("known off-spec spell");
}

/// The base must be in the book: the known off-spec spell 53563 is not enough.
#[cfg(feature = "client-retail")]
#[test]
fn a_known_base_spell_without_an_item_does_not_count() {
    let env = env_with_player_and_pet_spell();
    env.state().borrow_mut().known_spells = [53563].into();
    env.exec(
        r#"
        A_Admin.SetSpellOverride(53563, 133)
        assert(C_SpellBook.IsSpellKnownOrInSpellBook(53563) == true)
        assert(C_SpellBook.IsSpellInSpellBook(133) == false)
        assert(C_SpellBook.IsSpellKnownOrInSpellBook(133) == false)
        "#,
    )
    .expect("the known test is for the given spell only");
}

/// The level 10 Fire mage of `classic_spellbook_sources`: 133 comes at level 12, and 116 is in the
/// Frost line. 81 (Dodge) of a warrior is known and hidden.
#[cfg(feature = "client-mists")]
#[test]
fn hidden_future_and_off_spec_spells_are_not_in_the_book() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(
        r#"
        local function check(id, known, inBook)
            assert(C_SpellBook.IsSpellKnown(id) == known, id .. ' known')
            assert(C_SpellBook.IsSpellInSpellBook(id) == inBook, id .. ' in the book')
            assert(C_SpellBook.IsSpellKnownOrInSpellBook(id) == (known or inBook), id .. ' either')
            local slot = FindSpellBookSlotBySpellID(id)
            assert((slot ~= nil) == inBook, id .. ' slot')
            if slot then
                assert(select(2, GetSpellBookItemInfo(slot, 'spell')) == id, id .. ' slot item')
            end
        end
        A_Admin.SetPlayerClass(8)
        A_Admin.SetSpec(2)
        A_Admin.SetPlayerLevel(10)
        check(2136, true, true)
        check(133, false, false)
        check(116, false, false)
        A_Admin.SetPlayerClass(1)
        check(81, true, false)
        "#,
    )
    .expect("book items");
}

#[test]
fn a_spell_on_the_pet_bar_only_is_in_the_pet_book() {
    let env = env_with_player_and_pet_spell();
    env.state().borrow_mut().pet_actions[0] = PetActionSlot {
        has_action: true,
        spell_id: Some(17253),
        ..PetActionSlot::default()
    };
    env.exec(
        r#"
        local pet = Enum.SpellBookSpellBank.Pet
        assert(C_SpellBook.IsSpellInSpellBook(17253, pet) == true)
        assert(C_SpellBook.IsSpellKnown(17253, pet) == false)
        assert(C_SpellBook.IsSpellInSpellBook(17253) == false)
        "#,
    )
    .expect("pet bar membership");
    *env.state().borrow_mut().pet = PetState::default();
    env.exec("assert(C_SpellBook.IsSpellInSpellBook(17253, Enum.SpellBookSpellBank.Pet) == false)")
        .expect("no pet, no pet bar");
}

#[test]
fn a_bad_bank_or_a_missing_spell_is_an_error() {
    let env = env_with_player_and_pet_spell();
    env.exec(
        r#"
        for _, name in ipairs({'IsSpellKnown', 'IsSpellInSpellBook', 'IsSpellKnownOrInSpellBook'}) do
            local query = C_SpellBook[name]
            if query then
                for _, bank in ipairs({2, -1, true, false, 'pet'}) do
                    local ok, message = pcall(query, BOOK_SPELL, bank)
                    local text = name .. ' ' .. tostring(bank) .. ': ' .. tostring(message)
                    assert(not ok, text)
                    assert(message:find("bad argument #2 to 'C_SpellBook." .. name .. "'", 1, true), text)
                    assert(message:find('C_SpellBook.' .. name .. '(spellID [, spellBank', 1, true), text)
                end
                assert(query(BOOK_SPELL, nil) == true, name)
                assert(not pcall(query) and not pcall(query, nil, 0), name)
            end
        end
        "#,
    )
    .expect("argument errors");
}

/// One step for each call, the same step as `includeOverrides`.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn find_base_spell_goes_one_step_up_from_an_override() {
    let env = env_with_player_and_pet_spell();
    env.exec(
        r#"
        local base = C_SpellBook.FindBaseSpellByID
        assert(base(133) == 133)
        A_Admin.SetSpellOverride(BOOK_SPELL, 133)
        A_Admin.SetSpellOverride(133, 172)
        assert(base(172) == 133 and base(133) == BOOK_SPELL)
        assert(base(BOOK_SPELL) == BOOK_SPELL)
        "#,
    )
    .expect("base spell");
}

/// `FindSpellBookSlotBySpellID` goes to the base spell first, then searches the book.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn the_slot_of_an_override_is_the_slot_of_its_base_spell() {
    let env = env_with_player_and_pet_spell();
    env.exec(
        r#"
        local slot = FindSpellBookSlotBySpellID(BOOK_SPELL)
        assert(type(slot) == 'number')
        assert(FindSpellBookSlotBySpellID(133) == nil)
        A_Admin.SetSpellOverride(BOOK_SPELL, 133)
        assert(FindSpellBookSlotBySpellID(133) == slot)
        assert(FindSpellBookSlotBySpellID(BOOK_SPELL) == slot)
        "#,
    )
    .expect("slot of the base spell");
}
