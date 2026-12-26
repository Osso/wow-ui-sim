//! `C_SpellBook.FindSpellBookSlotForSpell` and its caller, the original `SpellBookFrame:GoToSpell`.
#![cfg(feature = "retail-12-1-5")]

use crate::common::panel_fixtures::started_panel_env;
use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn the_slot_of_a_spell_comes_with_its_bank() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local slot, bank = C_SpellBook.FindSpellBookSlotForSpell(6603)
        assert(bank == Enum.SpellBookSpellBank.Player, tostring(bank))
        assert(select(2, C_SpellBook.GetSpellBookItemType(slot, bank)) == 6603)
        assert(select('#', C_SpellBook.FindSpellBookSlotForSpell(133)) == 0, 'a mage spell')
    "#,
    )
    .unwrap();
}

/// The first spells of the General line and of the class line are on different tabs.
#[test]
fn go_to_spell_opens_the_tab_and_the_row_of_the_spell() {
    let env = started_panel_env();
    env.exec(
        r#"
        PlayerSpellsUtil.ToggleSpellBookFrame()
        local book = PlayerSpellsFrame.SpellBookFrame
        assert(book:IsVisible())
        local tabs = {}
        for line = 1, 2 do
            local slot = C_SpellBook.GetSpellBookSkillLineInfo(line).itemIndexOffset + 1
            local _, spell = C_SpellBook.GetSpellBookItemType(slot, Enum.SpellBookSpellBank.Player)
            local row = book:GoToSpell(spell, true)
            assert(row and row:IsVisible(), 'no row for spell '..spell)
            assert(row.spellBookItemInfo.spellID == spell)
            tabs[line] = book:GetTab()
        end
        assert(tabs[1] ~= tabs[2], 'the tab did not change')
    "#,
    )
    .unwrap();
}
