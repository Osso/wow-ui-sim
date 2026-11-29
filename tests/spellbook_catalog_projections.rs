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
fn spellbook_text_and_targets_follow_actual_spells() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        local book, bank = C_SpellBook, Enum.SpellBookSpellBank.Player
        assert(book.GetSpellBookItemLink(1, bank):find('spell:6603', 1, true))
        assert(book.GetSpellBookItemLink(2, bank):find('spell:8690', 1, true))
        assert(book.GetSpellBookItemDescription(1, bank) == C_Spell.GetSpellDescription(6603))
        assert(book.GetSpellBookItemDescription(2, bank) == C_Spell.GetSpellDescription(8690))
        assert(book.IsSpellBookItemHelpful(2, bank))
        assert(not book.IsSpellBookItemHelpful(1, bank))
        assert(not book.IsSpellBookItemHarmful(2, bank))
        assert(book.IsSpellBookItemHarmful(7, bank))
        assert(book.GetSpellBookItemTradeSkillLink(64, bank) == nil)
        local blacksmith = '|cffffd000|Htrade:Player-1:2018:1:1|h[Blacksmithing]|h|r'
        local smelt = '|cffffd000|Htrade:Player-1:2657:1:1|h[Smelt Copper]|h|r'
        A_Admin.SetSpellTradeSkillLink(2018, blacksmith)
        A_Admin.SetSpellTradeSkillLink(2657, smelt)
        assert(book.GetSpellBookItemTradeSkillLink(64, bank) == blacksmith)
        local smeltSlot = book.FindSpellBookSlotForSpell(2657)
        assert(book.GetSpellBookItemTradeSkillLink(smeltSlot, bank) == smelt)
        A_Admin.SetSpellTradeSkillLink(2018, nil)
        assert(book.GetSpellBookItemTradeSkillLink(64, bank) == nil)
        assert(book.GetSpellBookItemTradeSkillLink(smeltSlot, bank) == smelt)
    "#).unwrap();
}

#[test]
fn original_spellbook_filters_passive_rows() {
    let env = crate::common::panel_fixtures::setup_env();
    crate::common::supply_empty_forever_spellbook_outfits(&env);
    env.exec(ORIGINAL_SPELLBOOK_FILTERS_PASSIVE_ROWS_LUA)
    .unwrap();
}

const ORIGINAL_SPELLBOOK_FILTERS_PASSIVE_ROWS_LUA: &str = r#"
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
        local edit = ChatFrame1EditBox
        ChatFrameUtil.ActivateChat(edit)
        A_Admin.SetShiftKeyDown(true)
        assert(IsModifiedClick('CHATLINK'))
        local count = 0
        for _, item in book.PagedSpellsFrame:EnumerateFrames() do
            if item:IsVisible() and item.HasValidData and item:HasValidData()
                and item.Button and not item.isOffSpec then
                local id = item.spellBookItemInfo.spellID
                if id and C_Spell.GetSpellName(id) then
                    edit:SetText('')
                    item.Button:Click('LeftButton')
                    assert(edit:GetText():find('spell:'..id, 1, true), edit:GetText())
                    count = count + 1
                    if count == 2 then break end
                end
            end
        end
        A_Admin.SetShiftKeyDown(false)
        assert(count == 2)
    "#;
