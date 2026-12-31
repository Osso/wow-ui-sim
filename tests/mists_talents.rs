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
