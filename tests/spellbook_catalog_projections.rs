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

#[test]
fn spellbook_supplemental_queries_follow_spell_and_player_facts() {
    let env = crate::common::panel_fixtures::setup_env();
    crate::common::supply_empty_forever_spellbook_outfits(&env);
    let player_guid: String = env.eval("return UnitGUID('player')").unwrap();
    supply_spellbook_facts(&env, player_guid);
    env.exec(SUPPLEMENTAL_SPELLBOOK_LUA).unwrap();
    env.state().borrow_mut().player.power = 0;
    env.exec("local usable, low = C_SpellBook.IsSpellBookItemUsable(7, Enum.SpellBookSpellBank.Player); assert(not usable and low)").unwrap();
}

fn supply_spellbook_facts(env: &WowLuaEnv, player_guid: String) {
    use wow_ui_sim::c_api::c_action_bar_queries::ActionSpellRange;
    use wow_ui_sim::c_api::c_spec::PvpTalentInfoRecord;
    let mut sim = env.state().borrow_mut();
    sim.pvp_talents.info_by_id.insert(1, PvpTalentInfoRecord {spell_id:853, ..Default::default()});
    sim.action_spell_ranges.insert(853, ActionSpellRange {has_range_requirements:true, in_range_by_guid: [(player_guid.clone(),true)].into()});
    sim.action_spell_ranges.insert(275779, ActionSpellRange {has_range_requirements:true, in_range_by_guid: [(player_guid,false)].into()});
    sim.ranged_auto_attack_spell_id = 35395; // supplied scenario identifier, not a native classification
    sim.player.power = 10_000;
    sim.player.power_max = 10_000;
    sim.player.power_type = 0;
}

const SUPPLEMENTAL_SPELLBOOK_LUA: &str = r#"
    local b, bank = C_SpellBook, Enum.SpellBookSpellBank.Player
    assert(not b.ContainsAnyDisenchantSpell())
    A_Admin.LearnSpell(13262)
    assert(b.ContainsAnyDisenchantSpell())
    A_Admin.UnlearnSpell(13262)
    assert(not b.ContainsAnyDisenchantSpell())
    A_Admin.SetSpellLearnLevel(35395, 10)
    A_Admin.SetSpellLearnLevel(853, 12)
    assert(b.GetCurrentLevelSpells(10)[1] == 35395 and #b.GetCurrentLevelSpells(10) == 1)
    assert(b.GetCurrentLevelSpells(12)[1] == 853 and #b.GetCurrentLevelSpells(12) == 1)
    local first, second = GetProfessions()
    assert(b.GetSkillLineIndexByID(164) == first and b.GetSkillLineIndexByID(186) == second)
    assert(b.GetSkillLineIndexByID(999999) == nil)
    A_Admin.SetSpellBookClassTalent(35395, true)
    assert(b.IsClassTalentSpellBookItem(4, bank) and not b.IsClassTalentSpellBookItem(5, bank))
    assert(b.IsPvPTalentSpellBookItem(7, bank) and not b.IsPvPTalentSpellBookItem(4, bank))
    assert(b.IsRangedAutoAttackSpellBookItem(4, bank) and not b.IsRangedAutoAttackSpellBookItem(1, bank))
    assert(b.SpellBookItemHasRange(7, bank) and not b.SpellBookItemHasRange(2, bank))
    assert(b.IsSpellBookItemInRange(7, bank, 'player') == true)
    assert(b.IsSpellBookItemInRange(8, bank, 'player') == false)
    assert(b.IsSpellBookItemInRange(8, bank, 'missing') == nil)
    local usable, low = b.IsSpellBookItemUsable(7, bank)
    assert(usable and not low)
    assert(not b.IsSpellBookItemUsable(27, bank))
"#;
