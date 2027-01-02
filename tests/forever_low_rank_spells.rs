//! `C_SpellBook.IsSpellBookItemLowRank` of Forever and the stock "Show All Spell Ranks" filter.
#![cfg(feature = "client-wowforever")]

use crate::common::forever_game_env;
use wow_ui_sim::lua_api::WowLuaEnv;

/// A level 40 mage with Fireball ranks 1 to 7.
const MAGE: &str = r#"
    A_Admin.SetPlayerClass(8)
    A_Admin.SetPlayerLevel(40)
    FIREBALL = {133, 143, 145, 3140, 8400, 8401, 8402}
    function IsLow(spell)
        local slot, bank = C_SpellBook.FindSpellBookSlotForSpell(spell)
        return C_SpellBook.IsSpellBookItemLowRank(assert(slot, 'not in the book: '..spell), bank)
    end
"#;

fn run(env: &WowLuaEnv, script: &str) {
    env.exec(&format!("{MAGE}\n{script}")).unwrap();
}

fn run_without_ui(script: &str) {
    run(&WowLuaEnv::new().unwrap(), script);
}

#[test]
fn the_slot_of_a_spell_comes_with_its_bank() {
    run_without_ui(
        r#"
        local slot, bank = C_SpellBook.FindSpellBookSlotForSpell(8402)
        assert(bank == Enum.SpellBookSpellBank.Player, tostring(bank))
        assert(select(2, C_SpellBook.GetSpellBookItemType(slot, bank)) == 8402)
        assert(select('#', C_SpellBook.FindSpellBookSlotForSpell(10148)) == 0, 'not known')
    "#,
    );
}

#[test]
fn only_the_highest_known_rank_is_not_low() {
    run_without_ui(
        r#"
        for _, spell in ipairs(FIREBALL) do
            assert(IsLow(spell) == (spell ~= 8402), spell)
        end
        assert(IsLow(6603) == false, 'a spell with one rank')
        for _, spell in ipairs({143, 3140, 8400, 8401, 8402}) do A_Admin.UnlearnSpell(spell) end
        assert(IsLow(133) == true and IsLow(145) == false, 'ranks 1 and 3')
        A_Admin.LearnSpell(3140)
        assert(IsLow(145) == true and IsLow(3140) == false, 'a new highest rank')
    "#,
    );
}

/// Ranks 11 and 12 have level 60. The first one is kept, and the other one has a higher ID.
#[test]
fn of_two_ranks_with_the_highest_level_the_higher_id_is_not_low() {
    run_without_ui(
        r#"
        A_Admin.SetPlayerLevel(60)
        assert(IsLow(10150) == true)
        assert(IsLow(10151) == false)
        assert(IsLow(25306) == false)
    "#,
    );
}

#[test]
fn a_slot_without_a_spell_is_not_low() {
    run_without_ui(
        r#"
        for _, slot in ipairs({0, -1, 100000}) do
            for bank = 0, 1 do
                assert(C_SpellBook.IsSpellBookItemLowRank(slot, bank) == false, slot)
            end
        end
        assert(C_SpellBook.IsSpellBookItemLowRank(1, 1) == false, 'no pet')
    "#,
    );
}

/// The pet bank reads the low ranks of the player book.
#[test]
fn a_pet_spell_is_low_only_as_a_low_rank_of_the_player() {
    run_without_ui(
        r#"
        A_Admin.SetPet({ icon = 'icon', name = 'Imp', level = 40, healthMax = 100 })
        A_Admin.SetPetSpells([=[[
            {"spellId": 3110, "name": "Firebolt", "icon": 135809},
            {"spellId": 7799, "name": "Firebolt", "icon": 135809},
            {"spellId": 133, "name": "Fireball", "icon": 135812},
            {"spellId": 8402, "name": "Fireball", "icon": 135812}
        ]]=])
        for slot, low in ipairs({false, false, true, false}) do
            assert(C_SpellBook.IsSpellBookItemLowRank(slot, 1) == low, slot)
        end
    "#,
    );
}

#[test]
fn wrong_arguments_give_the_usage_error() {
    run_without_ui(
        r#"
        local usage = 'isLowRank = C_SpellBook.IsSpellBookItemLowRank(spellBookItem)'
        local function refused(...)
            local ok, message = pcall(C_SpellBook.IsSpellBookItemLowRank, ...)
            assert(not ok, 'accepted')
            assert(message:find(usage, 1, true), message)
        end
        refused()
        refused(1)
        refused({}, 0)
        refused(1, 'pet')
        refused(1, 2)
        refused(1, -1)
    "#,
    );
}

#[test]
fn secret_arguments_need_an_untainted_caller() {
    run_without_ui(
        r#"
        local is_low = C_SpellBook.IsSpellBookItemLowRank
        local slot, bank = C_SpellBook.FindSpellBookSlotForSpell(133)
        local secret_slot, secret_bank = secretwrap(slot), secretwrap(bank)
        assert(is_low(secret_slot, bank) == true)
        assert(is_low(slot, secret_bank) == true)
        local function addon_slot() return is_low(secret_slot, bank) end
        local function addon_bank() return is_low(slot, secret_bank) end
        debug.setobjecttaint(addon_slot, 'RankFixture')
        debug.setobjecttaint(addon_bank, 'RankFixture')
        assert(not pcall(addon_slot))
        assert(not pcall(addon_bank))
    "#,
    );
}

/// Opens the original book on the row of `HIGHEST`. `ShownFireballs` reads the known ones on all
/// pages of the tab.
const OPEN_BOOK: &str = r#"
    SetCVar('ShowAllSpellRanks', '0')
    PlayerSpellsUtil.ToggleSpellBookFrame()
    Book = PlayerSpellsFrame.SpellBookFrame
    assert(Book:IsVisible())
    function ShownFireballs()
        local ids, index = {}, 1
        local element = Book.PagedSpellsFrame:GetElementDataByIndex(index)
        while element do
            if element.slotIndex then
                local kind, id = C_SpellBook.GetSpellBookItemType(element.slotIndex, element.spellBank)
                if kind == Enum.SpellBookItemType.Spell and tContains(FIREBALL, id) then ids[#ids + 1] = id end
            end
            index = index + 1
            element = Book.PagedSpellsFrame:GetElementDataByIndex(index)
        end
        table.sort(ids)
        return table.concat(ids, ' ')
    end
    -- The work of the original "Show All Spell Ranks" checkbox.
    function ShowAllRanks(value)
        SetCVar('ShowAllSpellRanks', value)
        Book:UpdateDisplayedSpells(true, false)
    end
    assert(Book:GoToSpell(HIGHEST, true), 'no row of the highest rank')
"#;

fn run_in_original_book(setup: &str, script: &str) {
    run(
        &forever_game_env(),
        &format!("{setup}\n{OPEN_BOOK}\n{script}"),
    );
}

#[test]
fn the_original_book_shows_the_highest_rank_or_all_ranks() {
    run_in_original_book(
        "HIGHEST = 8402",
        r#"
        assert(ShownFireballs() == '8402', ShownFireballs())
        ShowAllRanks('1')
        assert(ShownFireballs() == table.concat(FIREBALL, ' '), ShownFireballs())
        ShowAllRanks('0')
        assert(ShownFireballs() == '8402', ShownFireballs())
    "#,
    );
}

#[test]
fn the_original_book_with_ranks_1_and_3() {
    run_in_original_book(
        r#"
        HIGHEST = 145
        for _, spell in ipairs({143, 3140, 8400, 8401, 8402}) do A_Admin.UnlearnSpell(spell) end
        "#,
        r#"
        assert(ShownFireballs() == '145', ShownFireballs())
        ShowAllRanks('1')
        assert(ShownFireballs() == '133 145', ShownFireballs())
    "#,
    );
}
