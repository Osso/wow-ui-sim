//! PTR has the class tables of Retail.
#![cfg(modern_retail_api)]

use wow_ui_sim::lua_api::WowLuaEnv;

/// Book slots and spells of the profile. Forever has the class table book of the
/// human paladin: slot 2 is the passive Block, slot 9 the first Holy spell
/// (Blessing of Light, a low rank). Sense Undead 5502 has one rank. The table has no
/// Hearthstone and no off specialization.
const BOOK_FACTS: &str = if cfg!(feature = "client-wowforever") {
    "local book = C_SpellBook
    local function find(id) return assert(book.FindSpellBookSlotForSpell(id)) end
    local ACTIVE, PASSIVE, OTHER_LINE, OTHER_LINE_OFF_SPEC = find(5502), 2, find(20271), false
    local HELPFUL, HELPFUL_ID, HARMFUL, SMITH = 9, 19977, find(10314), find(2018)
    local SPELL, JUDGE = 26573, 20271
    local SPELL_SLOT, STUN_SLOT, JUDGE_SLOT, PLAIN = find(SPELL), find(853), find(JUDGE), 2
    "
} else {
    // Beacon of Light is of the Holy line.
    "local function find(id)
        return assert(C_SpellBook.FindSpellBookSlotForSpell(id, true, true, true, true), id)
    end
    local ACTIVE, PASSIVE, OTHER_LINE, OTHER_LINE_OFF_SPEC = find(642), find(183997), find(53563), true
    local HELPFUL, HELPFUL_ID, HARMFUL, SMITH = 2, 8690, find(853), find(2018)
    local SPELL, JUDGE = 35395, 275779
    local SPELL_SLOT, STUN_SLOT, JUDGE_SLOT, PLAIN = find(SPELL), find(853), find(JUDGE), find(642)
    "
};

fn with_facts(script: &str) -> String {
    [BOOK_FACTS, script].concat()
}

#[test]
fn spellbook_identity_and_classification_follow_catalog_rows() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(&with_facts(
        r#"
        local book = C_SpellBook
        local bank = Enum.SpellBookSpellBank.Player
        assert(book.IsAutoAttackSpellBookItem(1, bank))
        assert(not book.IsAutoAttackSpellBookItem(2, bank))
        assert(book.GetSpellBookItemSkillLineIndex(1, bank) == 1)
        assert(book.GetSpellBookItemSkillLineIndex(ACTIVE, bank) == 2)
        assert(not book.IsSpellBookItemPassive(ACTIVE, bank))
        assert(book.IsSpellBookItemPassive(PASSIVE, bank))
        assert(not book.IsSpellBookItemOffSpec(ACTIVE, bank))
        assert(book.IsSpellBookItemOffSpec(OTHER_LINE, bank) == OTHER_LINE_OFF_SPEC)
        assert(book.GetSpellBookItemSkillLineIndex(1, Enum.SpellBookSpellBank.Pet) == nil)
        assert(not book.IsAutoAttackSpellBookItem(1, Enum.SpellBookSpellBank.Pet))
    "#,
    ))
    .unwrap();
}

#[test]
fn spellbook_text_and_targets_follow_actual_spells() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(&with_facts(r#"
        local book, bank = C_SpellBook, Enum.SpellBookSpellBank.Player
        assert(book.GetSpellBookItemLink(1, bank):find('spell:6603', 1, true))
        assert(book.GetSpellBookItemLink(HELPFUL, bank):find('spell:'..HELPFUL_ID, 1, true))
        -- Forever has no description of Auto Attack.
        assert(book.GetSpellBookItemDescription(1, bank) == (C_Spell.GetSpellDescription(6603) or ''))
        assert(book.GetSpellBookItemDescription(HELPFUL, bank) == C_Spell.GetSpellDescription(HELPFUL_ID))
        assert(book.IsSpellBookItemHelpful(HELPFUL, bank))
        assert(not book.IsSpellBookItemHelpful(1, bank))
        assert(not book.IsSpellBookItemHarmful(HELPFUL, bank))
        assert(book.IsSpellBookItemHarmful(HARMFUL, bank))
        assert(book.GetSpellBookItemTradeSkillLink(SMITH, bank) == nil)
        local blacksmith = '|cffffd000|Htrade:Player-1:2018:1:1|h[Blacksmithing]|h|r'
        local smelt = '|cffffd000|Htrade:Player-1:2657:1:1|h[Smelt Copper]|h|r'
        A_Admin.SetSpellTradeSkillLink(2018, blacksmith)
        A_Admin.SetSpellTradeSkillLink(2657, smelt)
        assert(book.GetSpellBookItemTradeSkillLink(SMITH, bank) == blacksmith)
        local smeltSlot = book.FindSpellBookSlotForSpell(2657)
        assert(book.GetSpellBookItemTradeSkillLink(smeltSlot, bank) == smelt)
        A_Admin.SetSpellTradeSkillLink(2018, nil)
        assert(book.GetSpellBookItemTradeSkillLink(SMITH, bank) == nil)
        assert(book.GetSpellBookItemTradeSkillLink(smeltSlot, bank) == smelt)
    "#)).unwrap();
}

#[test]
fn original_spellbook_filters_passive_rows() {
    let env = crate::common::panel_fixtures::setup_env();
    crate::common::supply_empty_forever_spellbook_outfits(&env);
    env.exec(&with_facts(ORIGINAL_SPELLBOOK_FILTERS_PASSIVE_ROWS_LUA))
        .unwrap();
}

const ORIGINAL_SPELLBOOK_FILTERS_PASSIVE_ROWS_LUA: &str = r#"
        SetCVar('spellBookHidePassives', '0')
        PlayerSpellsUtil.ToggleSpellBookFrame()
        assert(PlayerSpellsFrame.SpellBookFrame:IsShown())
        assert(C_AddOns.IsAddOnLoaded('Blizzard_PlayerSpells'))
        local book = PlayerSpellsFrame.SpellBookFrame
        local filter = book:GetSpellBookItemFilterInstance()
        assert(filter(ACTIVE, Enum.SpellBookSpellBank.Player))
        assert(filter(PASSIVE, Enum.SpellBookSpellBank.Player))
        SetCVar('spellBookHidePassives', '1')
        filter = book:GetSpellBookItemFilterInstance()
        assert(filter(ACTIVE, Enum.SpellBookSpellBank.Player))
        assert(not filter(PASSIVE, Enum.SpellBookSpellBank.Player))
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
    env.exec("A_Admin.ResetTalents(); TargetUnit('enemy1')")
        .unwrap();
    let target_guid: String = env.eval("return UnitGUID('target')").unwrap();
    supply_spellbook_facts(&env, target_guid);
    env.exec(&with_facts(SUPPLEMENTAL_SPELLBOOK_LUA)).unwrap();
    env.state().borrow_mut().player.power = 0;
    env.exec(&with_facts("local usable, low = C_SpellBook.IsSpellBookItemUsable(STUN_SLOT, Enum.SpellBookSpellBank.Player); assert(not usable and low)")).unwrap();
}

/// VERIFIED on Retail and Forever (clean room answer 328, D): after the item gives its spell, the
/// function is that of `C_Spell.IsSpellInRange`. The setting has no part in it, the key has.
#[test]
fn the_range_of_a_book_item_is_the_range_of_its_spell() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local bank = Enum.SpellBookSpellBank.Player
        A_Admin.LearnSpell(19750)
        local slot = assert(C_SpellBook.FindSpellBookSlotForSpell(19750))
        local function expect(value, unit)
            local spell = C_Spell.IsSpellInRange(19750, unit)
            local item = C_SpellBook.IsSpellBookItemInRange(slot, bank, unit)
            assert(spell == value and item == value, tostring(spell) .. " " .. tostring(item))
        end
        A_Admin.SetPartySize(1)
        SetModifiedClick("SELFCAST", "ALT")
        C_CVar.SetCVar("autoSelfCast", "1")
        A_Admin.SetSpellInRange(19750, "player", true)
        TargetUnit("enemy1")
        expect(nil)
        TargetUnit("party1")
        A_Admin.SetSpellInRange(19750, "target", false)
        expect(false)
        A_Admin.SetAltKeyDown(true)
        expect(true)
        expect(false, "target")
        assert(C_SpellBook.IsSpellBookItemInRange(1000, bank, "target") == nil, "no item")
    "#,
    )
    .unwrap();
}

/// VERIFIED on Retail (answer 328, D2; INFERRED: the name of the flag, and PTR). The Forever book has no other
/// specialization.
#[cfg(not(feature = "client-wowforever"))]
#[test]
fn a_book_item_of_another_specialization_has_no_range() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local bank, checked = Enum.SpellBookSpellBank.Player, 0
        A_Admin.SetTarget("Range target", 80, 1, true)
        for slot = 1, 200 do
            local info = C_SpellBook.GetSpellBookItemInfo(slot, bank)
            if info and info.isOffSpec and not info.isPassive then
                A_Admin.LearnSpell(info.spellID)
                for _, unit in ipairs({ "player", "target" }) do
                    if C_Spell.IsSpellInRange(info.spellID, unit) ~= nil then
                        checked = checked + 1
                        assert(C_SpellBook.IsSpellBookItemInRange(slot, bank, unit) == nil, info.name)
                    end
                end
            end
        end
        assert(checked > 0, "no spell to check")
    "#,
    )
    .unwrap();
}

/// VERIFIED (clean room answer 329, A): the ID of a pet spell is its spell ID, and a command has no spell.
#[test]
fn the_range_of_a_pet_book_item_is_the_range_of_its_spell() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local pet = Enum.SpellBookSpellBank.Pet
        A_Admin.SetPet({ icon = 'icon', name = 'Wolf', level = 10, healthMax = 100 })
        A_Admin.SetPetSpells([=[[{"spellId": 17253, "name": "Bite", "icon": 132278}]]=])
        TargetUnit("enemy1")
        local function expect(slot, unit, value)
            local result = C_SpellBook.IsSpellBookItemInRange(slot, pet, unit)
            assert(result == value, slot .. " " .. tostring(unit) .. ": " .. tostring(result))
        end
        A_Admin.SetSpellInRange(17253, "target", true)
        expect(1, "target", true)
        A_Admin.SetSpellInRange(17253, "target", false)
        expect(1, nil, false)
        expect(1, "player", nil)
        expect(2, "target", nil)
        expect(0, "target", nil)
    "#,
    )
    .unwrap();
}

fn supply_spellbook_facts(env: &WowLuaEnv, target_guid: String) {
    use wow_ui_sim::c_api::c_action_bar_queries::ActionSpellRange;
    use wow_ui_sim::c_api::c_spec::PvpTalentInfoRecord;
    let (spell, judge): (u32, u32) = env.eval(&with_facts("return SPELL, JUDGE")).unwrap();
    let mut sim = env.state().borrow_mut();
    sim.pvp_talents.info_by_id.insert(
        1,
        PvpTalentInfoRecord {
            spell_id: 853,
            ..Default::default()
        },
    );
    for (id, in_range) in [(853, true), (judge, false)] {
        let range = ActionSpellRange {
            has_range_requirements: true,
            in_range_by_guid: [(target_guid.clone(), in_range)].into(),
        };
        sim.action_spell_ranges.insert(id, range);
    }
    sim.ranged_auto_attack_spell_id = spell; // supplied scenario identifier, not a native classification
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
    A_Admin.SetSpellLearnLevel(SPELL, 9)
    A_Admin.SetSpellLearnLevel(853, 12)
    local function checkLevel(level, here, elsewhere)
        local spells = b.GetCurrentLevelSpells(level)
        assert(tContains(spells, here) and not tContains(spells, elsewhere), level)
    end
    checkLevel(9, SPELL, 853)
    checkLevel(12, 853, SPELL)
    local first, second = GetProfessions()
    assert(b.GetSkillLineIndexByID(164) == first and b.GetSkillLineIndexByID(186) == second)
    assert(b.GetSkillLineIndexByID(999999) == nil)
    A_Admin.SetSpellBookClassTalent(SPELL, true)
    assert(b.IsClassTalentSpellBookItem(SPELL_SLOT, bank) and not b.IsClassTalentSpellBookItem(PLAIN, bank))
    assert(b.IsPvPTalentSpellBookItem(STUN_SLOT, bank) and not b.IsPvPTalentSpellBookItem(SPELL_SLOT, bank))
    assert(b.IsRangedAutoAttackSpellBookItem(SPELL_SLOT, bank) and not b.IsRangedAutoAttackSpellBookItem(1, bank))
    assert(b.SpellBookItemHasRange(STUN_SLOT, bank) and not b.SpellBookItemHasRange(2, bank))
    assert(b.IsSpellBookItemInRange(STUN_SLOT, bank, 'target') == true)
    assert(b.IsSpellBookItemInRange(STUN_SLOT, bank, 'player') == nil)
    assert(b.IsSpellBookItemInRange(JUDGE_SLOT, bank, 'target') == false)
    assert(b.IsSpellBookItemInRange(JUDGE_SLOT, bank, 'missing') == nil)
    local usable, low = b.IsSpellBookItemUsable(STUN_SLOT, bank)
    assert(usable and not low)
    assert(not b.IsSpellBookItemUsable(PASSIVE, bank))
"#;

#[cfg(not(feature = "client-wowforever"))]
#[test]
fn a_class_knows_the_spells_of_its_skill_line() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local function check(classID, known, unknown)
            A_Admin.SetPlayerClass(classID)
            A_Admin.ResetTalents()
            for _, spellID in ipairs(known) do
                assert(C_SpellBook.IsSpellKnown(spellID), classID..' lacks '..spellID)
            end
            for _, spellID in ipairs(unknown) do
                assert(not C_SpellBook.IsSpellKnown(spellID), classID..' has '..spellID)
            end
        end
        A_Admin.SetPlayerLevel(90)
        -- Shadow Mend is hidden; Power Infusion and Aimed Shot are talents.
        check(5, {585, 2061, 17, 589, 2006}, {186440, 10060, 8936})
        check(11, {8936, 5487, 768, 8921, 5176, 783}, {20719, 2061})
        check(3, {56641, 185358, 883, 187650}, {19434, 1752})
        check(4, {1752, 196819, 1784}, {56641})
        A_Admin.SetPlayerLevel(2)
        check(5, {585, 589}, {2061, 17})
    "#,
    )
    .unwrap();
}

#[cfg(not(feature = "client-wowforever"))]
#[test]
fn a_shaman_knows_the_haste_spell_of_his_side() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetPlayerLevel(90)
        A_Admin.SetPlayerClass(7)
        local draenei, orc = 9, 1
        for race, spells in pairs({[draenei] = {32182, 2825}, [orc] = {2825, 32182}}) do
            A_Admin.SetPlayerRace(race)
            assert(C_SpellBook.IsSpellKnown(spells[1]), race)
            assert(not C_SpellBook.IsSpellKnown(spells[2]), race)
            assert(C_SpellBook.FindSpellBookSlotForSpell(spells[1], false, true, true, true))
            assert(not C_SpellBook.FindSpellBookSlotForSpell(spells[2], false, true, true, true))
        end
    "#,
    )
    .unwrap();
}

#[cfg(not(feature = "client-wowforever"))]
#[test]
fn a_mage_knows_polymorph_and_the_teleport_of_his_race() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local stormwind, orgrimmar, polymorph, human, orc = 3561, 3567, 118, 0, 1
        A_Admin.SetPlayerLevel(90)
        A_Admin.SetPlayerClass(8)
        A_Admin.SetPlayerRace(human)
        assert(C_SpellBook.IsSpellKnown(polymorph) and C_SpellBook.IsSpellKnown(stormwind))
        assert(not C_SpellBook.IsSpellKnown(orgrimmar))
        A_Admin.SetPlayerRace(orc)
        assert(C_SpellBook.IsSpellKnown(orgrimmar) and not C_SpellBook.IsSpellKnown(stormwind))
        A_Admin.SetPlayerLevel(2)
        assert(not C_SpellBook.IsSpellKnown(orgrimmar))
    "#,
    )
    .unwrap();
}

/// Protection has the class talent Divine Toll (node 110006), the talents Ardent Defender (81481) and
/// Sentinel (81497), which replaces Avenging Wrath (81483), and one whose spell the client hides (81495).
#[cfg(not(feature = "client-wowforever"))]
#[test]
fn a_chosen_talent_has_a_book_item_until_it_is_removed() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local find, HIDDEN = C_SpellBook.FindSpellBookSlotForSpell, 406101
        local function commit(rank, ...)
            for _, node in ipairs({...}) do A_Admin.SetTalentRank(node, rank) end
            assert(C_Traits.CommitConfig(C_ClassTalents.GetActiveConfigID()))
        end
        local function group(spell)
            local slot, bank = find(spell)
            if not slot then return nil end
            assert(C_SpellBook.GetSpellBookItemInfo(slot, bank).actionID == spell)
            local index = C_SpellBook.GetSpellBookItemSkillLineIndex(slot, bank)
            return C_SpellBook.GetSpellBookSkillLineInfo(index).name
        end
        local function total()
            local last = C_SpellBook.GetSpellBookSkillLineInfo(C_SpellBook.GetNumSpellBookSkillLines())
            return last.itemIndexOffset + last.numSpellBookItems
        end
        A_Admin.ResetTalents()
        local before = total()
        A_Admin.SetTalentRank(110006, 1)
        assert(not group(375576), "staged only")
        commit(1, 110006, 81481, 81483, 81495)
        assert(group(375576) == "Paladin" and group(31850) == "Protection" and group(31884) == "Protection")
        assert(C_SpellBook.IsSpellKnown(HIDDEN) and not group(HIDDEN), "hidden")
        assert(total() == before + 3, total() - before)
        commit(1, 81497)
        local item = C_SpellBook.GetSpellBookItemInfo(find(31884))
        assert(item.spellID == 389539 and item.name == "Sentinel", "the item of the base shows the override")
        assert(total() == before + 3, "the override has no item of its own")
        commit(0, 110006, 81481, 81483, 81495, 81497)
        assert(not group(375576) and not group(31850) and not group(31884) and total() == before)
    "#,
    )
    .unwrap();
}

/// Polymorph has its level only in `SpellLevels.SpellLevel`.
#[cfg(not(feature = "client-wowforever"))]
#[test]
fn a_spell_is_learned_at_the_higher_of_its_two_levels() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetPlayerClass(8)
        A_Admin.SetPlayerLevel(9)
        assert(C_Spell.GetSpellLevelLearned(118) == 10 and not C_SpellBook.IsSpellKnown(118))
        A_Admin.SetPlayerLevel(10)
        assert(C_SpellBook.IsSpellKnown(118))
    "#,
    )
    .unwrap();
}
