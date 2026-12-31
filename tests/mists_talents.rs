//! The learned talents of Mists through the original talent window (docs/specs/mists-talents.md).
#![cfg(feature = "client-mists")]

use crate::common;
use common::panel_fixtures::{clear_recorded_lua_errors, recorded_lua_errors, setup_env};

const OPEN_TALENTS: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.SetPlayerLevel(90)
    ToggleTalentFrame()
    PlayerTalentTab_OnClick(PlayerTalentFrameTab2)

    function Talent(tier, column)
        return PlayerTalentFrameTalents['tier' .. tier]['talent' .. column]
    end
    function Learn(tier, column)
        Talent(tier, column):Click('LeftButton')
        PlayerTalentFrameTalents.learnButton:Click('LeftButton')
        A_Admin.AdvanceTime(.1)
    end
    function Accept(which)
        assert(StaticPopup_FindVisible(which), which):GetButton1():Click('LeftButton')
        A_Admin.AdvanceTime(.1)
    end
    function CheckRow(tier, column)
        local _, learned = GetTalentTierInfo(tier, 1, false, 'player')
        assert(learned == column, 'row ' .. tier .. ' has ' .. learned)
        for other = 1, 3 do
            assert(Talent(tier, other).knownSelection:IsShown() == (other == column), 'mark ' .. other)
        end
    end
    CheckRow(1, 0)
"#;

fn run(script: &'static str) {
    common::with_timeout(120, move || {
        let env = setup_env();
        clear_recorded_lua_errors(&env);
        env.exec(OPEN_TALENTS).unwrap();
        env.exec(script).unwrap();
        assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
    });
}

#[test]
fn the_window_learns_switches_and_unlearns_a_talent() {
    run(r#"
        A_Admin.AddBagItem(0, 16, 79249, 2)
        assert(GetNumUnspentTalents() == 6)
        Learn(1, 1)
        CheckRow(1, 1)
        assert(GetNumUnspentTalents() == 5)
        assert(not PlayerTalentFrameTalents.learnButton:IsEnabled())

        Talent(1, 2):Click('LeftButton')
        Accept('CONFIRM_UNLEARN_AND_SWITCH_TALENT')
        CheckRow(1, 0)
        PlayerTalentFrameTalents.learnButton:Click('LeftButton')
        A_Admin.AdvanceTime(.1)
        CheckRow(1, 2)

        Talent(1, 2):Click('RightButton')
        Accept('CONFIRM_REMOVE_TALENT')
        CheckRow(1, 0)
        assert(GetNumUnspentTalents() == 6)
        assert(C_Item.GetItemCount(79249) == 0)
    "#);
}

#[test]
fn the_default_bags_have_the_reagent_of_the_default_level() {
    run(r#"
        A_Admin.SetPlayerLevel(70)
        local name, count = GetTalentClearInfo()
        assert(name == 'Vanishing Powder' and count == 20, name .. ' ' .. count)
        Learn(1, 1)
        Talent(1, 1):Click('RightButton')
        Accept('CONFIRM_REMOVE_TALENT')
        CheckRow(1, 0)
        assert(C_Item.GetItemCount(64670) == 19)
    "#);
}

/// The popup disables its button, and the function changes nothing.
#[test]
fn a_talent_stays_without_the_reagent() {
    run(r#"
        assert(C_Item.GetItemCount(79249) == 0)
        Learn(1, 1)
        Talent(1, 1):Click('RightButton')
        assert(not StaticPopup_FindVisible('CONFIRM_REMOVE_TALENT'):GetButton1():IsEnabled())
        assert(RemoveTalent(Talent(1, 1):GetID()) == false)
        CheckRow(1, 1)
    "#);
}

/// The reagent and its clear spell for each range of levels.
#[test]
fn the_clear_reagent_follows_the_level() {
    run(r#"
        A_Admin.AddBagItem(0, 16, 63388, 3)
        for level, expected in pairs({
            [80] = 'Vanishing Powder 0 89964 1',
            [81] = 'Dust of Disappearance 3 90647 1',
            [85] = 'Dust of Disappearance 3 90647 1',
            [86] = 'Tome of the Clear Mind 0 111621 1',
        }) do
            A_Admin.SetPlayerLevel(level)
            for _, query in ipairs({GetTalentClearInfo, GetGlyphClearInfo}) do
                local name, count, _, spell, cost = query()
                local found = strjoin(' ', name, count, spell, cost)
                assert(found == expected, level .. ': ' .. found)
            end
        end
    "#);
}

/// Spell 32727 is Arena Preparation.
#[test]
fn arena_preparation_clears_a_talent_without_a_reagent() {
    run(r#"
        assert(C_Item.GetItemCount(79249) == 0)
        A_Admin.AddBuff(32727, 'Arena Preparation', 132221, 0, 0)
        assert(select(5, GetTalentClearInfo()) == 0 and select(5, GetGlyphClearInfo()) == 1)
        Learn(1, 1)
        Talent(1, 1):Click('RightButton')
        Accept('CONFIRM_REMOVE_TALENT')
        CheckRow(1, 0)
    "#);
}

/// Fist of Justice (105593) replaces Hammer of Justice (853).
#[test]
fn a_talent_spell_replaces_its_spell_in_the_book_and_on_the_bar() {
    run(r#"
        function InBook(spell)
            local index = 1
            while true do
                local kind, id = GetSpellBookItemInfo(index, 'spell')
                if not kind then return false end
                if kind == 'SPELL' and id == spell then return true end
                index = index + 1
            end
        end
        function Check(known, unknown)
            assert(C_SpellBook.IsSpellKnown(known) and InBook(known), 'known ' .. known)
            assert(not C_SpellBook.IsSpellKnown(unknown) and not InBook(unknown), 'unknown ' .. unknown)
            assert(select(2, GetActionInfo(60)) == known, tostring(select(2, GetActionInfo(60))))
        end
        A_Admin.AddBagItem(0, 16, 79249, 1)
        C_Spell.PickupSpell(853)
        PlaceAction(60)
        ClearCursor()
        Check(853, 105593)
        Learn(2, 1)
        Check(105593, 853)
        A_Admin.SetPlayerLevel(89)
        Check(105593, 853)
        Talent(2, 1):Click('RightButton')
        Accept('CONFIRM_REMOVE_TALENT')
        Check(853, 105593)
    "#);
}

#[test]
fn each_class_has_its_talents_and_its_levels() {
    run(r#"
        Learn(1, 1)
        local Query = C_SpecializationInfo.GetTalentInfo
        for class = 1, 11 do
            A_Admin.SetPlayerClass(class)
            for tier = 1, 6 do
                for column = 1, 3 do
                    local info = Query({tier = tier, column = column})
                    assert(info and info.name ~= '' and info.icon ~= 0, class .. ' ' .. tier .. ' ' .. column)
                end
            end
        end
        assert(not C_SpellBook.IsSpellKnown(85499), 'the talent of the Paladin is gone')
        A_Admin.SetPlayerClass(6)
        assert(Query({tier = 1, column = 1}).name == 'Roiling Blood')
        A_Admin.SetPlayerLevel(57)
        assert(GetNumUnspentTalents() == 2)
        assert(select(3, GetTalentTierInfo(1, 1)) == 56)
        assert(LearnTalents(17565) == false, 'a talent of another class')
    "#);
}

#[test]
fn the_trainer_dialog_unlearns_all_talents_for_its_price() {
    run(r#"
        Learn(1, 1)
        Learn(2, 3)
        A_Admin.SetMoney(20000)
        ConfirmTalentWipe()
        assert(GetMoney() == 20000 and GetNumUnspentTalents() == 4, 'no offer')

        A_Admin.SetTalentMasterInRange(true)
        A_Admin.FireEvent('CONFIRM_TALENT_WIPE', 5000, 1)
        A_Admin.AdvanceTime(.1)
        Accept('CONFIRM_TALENT_WIPE')
        assert(GetMoney() == 15000 and GetNumUnspentTalents() == 6)
        CheckRow(1, 0)
        CheckRow(2, 0)
    "#);
}

#[test]
fn a_row_opens_at_its_level() {
    run(r#"
        A_Admin.SetPlayerLevel(44)
        assert(GetNumUnspentTalents() == 2)
        local open, learned, level = GetTalentTierInfo(3)
        assert(open == false and learned == 0 and level == 45)
        assert(LearnTalents(Talent(3, 1):GetID()) == false)
        assert(LearnTalents(Talent(2, 1):GetID()) == true)
        assert(LearnTalents(Talent(2, 2):GetID()) == false, 'the row has a talent')
        assert(GetNumUnspentTalents() == 1)
    "#);
}

#[test]
fn a_query_finds_a_talent_by_position_and_by_index() {
    run(r#"
        local query = C_SpecializationInfo.GetTalentInfo
        local info = query({tier = 2, column = 3})
        assert(info.talentID == Talent(2, 3):GetID() and query({talentIndex = 6}).talentID == info.talentID)
        assert(info.selected == false and info.known == false and info.available == true)
        Learn(2, 3)
        info = query({tier = 2, column = 3})
        assert(info.selected and info.known and info.available)
        assert(query({tier = 2, column = 1}).available == false)
        assert(query({tier = 2, column = 3, isInspect = true}).selected == false)
        assert(query({tier = 7, column = 1}) == nil)
        assert(GetTalentLink(info.talentID):find('Htalent:' .. info.talentID, 1, true))
        local ok, message = pcall(LearnTalent, info.talentID)
        assert(not ok and message:find('Script_LearnTalent: API unsupported', 1, true), message)
    "#);
}
