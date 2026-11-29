#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn spellbook_identity_and_classification_follow_catalog_rows() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local book = C_SpellBook
        local bank = Enum.SpellBookSpellBank.Player
        assert(book.IsAutoAttackSpellBookItem(1, bank))
        assert(not book.IsAutoAttackSpellBookItem(2, bank))
        assert(book.GetSpellBookItemSkillLineIndex(1, bank) == 1)
        assert(book.GetSpellBookItemSkillLineIndex(4, bank) == 2)
        assert(not book.IsSpellBookItemPassive(4, bank))
        assert(book.IsSpellBookItemPassive(27, bank))
        assert(not book.IsSpellBookItemOffSpec(4, bank))
        assert(book.IsSpellBookItemOffSpec(45, bank))
        assert(book.GetSpellBookItemSkillLineIndex(1, Enum.SpellBookSpellBank.Pet) == nil)
        assert(not book.IsAutoAttackSpellBookItem(1, Enum.SpellBookSpellBank.Pet))
    "#,
    )
    .unwrap();
}

#[test]
fn original_spellbook_filters_passive_rows() {
    let env = crate::common::panel_fixtures::setup_env();
    crate::common::supply_empty_forever_spellbook_outfits(&env);
    env.exec(
        r#"
        SetCVar('spellBookHidePassives', '0')
        PlayerSpellsUtil.ToggleSpellBookFrame()
        assert(PlayerSpellsFrame.SpellBookFrame:IsShown())
        assert(C_AddOns.IsAddOnLoaded('Blizzard_PlayerSpells'))
        local book = PlayerSpellsFrame.SpellBookFrame
        local filter = book:GetSpellBookItemFilterInstance()
        assert(filter(4, Enum.SpellBookSpellBank.Player))
        assert(filter(27, Enum.SpellBookSpellBank.Player))
        SetCVar('spellBookHidePassives', '1')
        filter = book:GetSpellBookItemFilterInstance()
        assert(filter(4, Enum.SpellBookSpellBank.Player))
        assert(not filter(27, Enum.SpellBookSpellBank.Player))
    "#,
    )
    .unwrap();
}
