//! Tooltip lane 320: Pet Journal unlock requirements and the by-ID
//! achievement getter on Retail.
//!
//! The Pet Journal loadout plates are locked until the player earns
//! achievements 7433/6566 and knows spell 119467. The original
//! `PetJournal_UpdatePetLoadOut` (Blizzard_PetCollection.lua:565-573)
//! only stamps `requirement.achievementID`/`spellID` when the matching
//! hyperlink is non-nil; the requirement OnEnter
//! (`PetJournalRequirement_ShowRequirementToolTip`, :750-758) then calls
//! `GameTooltip:SetAchievementByID` / `SetSpellByID`.
//!
//! INFERRED (native): `GetAchievementByID` publishes the same
//! type-12 Achievement payload shape as the achievement hyperlink
//! route (title, blank, status, blank, description) with `id` set;
//! unknown ids keep the existing nil result.

#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn replay(env: &WowLuaEnv, script: &str) {
    env.set_screen_size(1600.0, 1200.0);
    env.exec("A_Admin.SetManualClock(100)").unwrap();
    env.exec(script).unwrap();
}

#[test]
fn pet_journal_locked_slot_two_hover_shows_newbie_achievement() {
    let env = WowLuaEnv::new().unwrap();
    replay(
        &env,
        r#"
        ToggleCollectionsJournal(3)
        A_Admin.AdvanceTime(.5)
        PetJournal:Show()
        A_Admin.AdvanceTime(.3)
        PetJournal_UpdatePetLoadOut()
        A_Admin.AdvanceTime(.3)
        local plate = PetJournal.Loadout.Pet2
        local req = assert(plate.requirement, 'Pet2 requirement frame')
        assert(req:IsShown(), 'Pet2 requirement hidden')
        assert(tostring(req.achievementID) == '7433', 'Pet2 requirement achievementID=' .. tostring(req.achievementID))
        local str = assert(req.str, 'Pet2 requirement text')
        assert(str:GetText() == GetAchievementLink(7433), 'Pet2 requirement link text')
        assert(GetAchievementLink(7433) ~= nil, 'achievement 7433 link missing')
        assert(C_AchievementInfo.IsValidAchievement(7433), 'achievement 7433 invalid')
        local _, name, _, _, month, day, year, desc = GetAchievementInfo(7433)
        assert(name == 'Newbie' and desc == 'Raise a pet to level 3.', '7433 info ' .. tostring(name))
        GameTooltip:Hide()
        req:GetScript('OnEnter')(req)
        assert(GameTooltip:IsShown(), 'Pet2 requirement tooltip hidden')
        assert(GameTooltip:GetLeftLine(1):GetText() == 'Newbie', 'Pet2 tooltip title')
        assert(GameTooltip:NumLines() >= 2, 'Pet2 tooltip lines=' .. GameTooltip:NumLines())
        local data = C_TooltipInfo.GetAchievementByID(7433)
        assert(data.type == Enum.TooltipDataType.Achievement, 'Pet2 tooltip type=' .. tostring(data.type))
        assert(data.id == 7433, 'Pet2 tooltip id=' .. tostring(data.id))
        for i = 1, GameTooltip:NumLines() do
            assert(GameTooltip:GetLeftLine(i):GetText() ~= 'Newbie' or i == 1)
        end
        local foundDesc = false
        for i = 1, GameTooltip:NumLines() do
            if GameTooltip:GetLeftLine(i):GetText() == 'Raise a pet to level 3.' then foundDesc = true end
        end
        assert(foundDesc, 'Pet2 tooltip missing description line')
        "#,
    );
}

#[test]
fn pet_journal_locked_slot_one_hover_shows_battle_pet_training() {
    let env = WowLuaEnv::new().unwrap();
    replay(
        &env,
        r#"
        ToggleCollectionsJournal(3)
        A_Admin.AdvanceTime(.5)
        PetJournal:Show()
        A_Admin.AdvanceTime(.3)
        PetJournal_UpdatePetLoadOut()
        A_Admin.AdvanceTime(.3)
        local plate = PetJournal.Loadout.Pet1
        local req = assert(plate.requirement, 'Pet1 requirement frame')
        assert(req:IsShown(), 'Pet1 requirement hidden')
        assert(tostring(req.spellID) == '119467', 'Pet1 requirement spellID=' .. tostring(req.spellID))
        local link = C_Spell.GetSpellLink(119467)
        assert(link ~= nil, 'spell 119467 link missing')
        assert(link == req.str:GetText(), 'Pet1 requirement link text')
        assert(C_Spell.GetSpellName(119467) == 'Battle Pet Training', 'spell 119467 name')
        GameTooltip:Hide()
        req:GetScript('OnEnter')(req)
        assert(GameTooltip:IsShown(), 'Pet1 requirement tooltip hidden')
        assert(GameTooltip:GetLeftLine(1):GetText() == 'Battle Pet Training', 'Pet1 tooltip title')
        "#,
    );
}

#[test]
fn achievement_by_id_getter_publishes_achievement_payload() {
    let env = WowLuaEnv::new().unwrap();
    replay(
        &env,
        r#"
        local d = C_TooltipInfo.GetAchievementByID(7433)
        assert(d ~= nil, '7433 tooltip nil')
        assert(d.type == Enum.TooltipDataType.Achievement, '7433 type=' .. tostring(d.type))
        assert(d.id == 7433, '7433 id=' .. tostring(d.id))
        assert(d.lines[1].leftText == 'Newbie', '7433 line1=' .. tostring(d.lines[1].leftText))
        assert(d.lines[2].type == Enum.TooltipDataLineType.Blank, '7433 line2 not blank')
        -- Unearned by-ID payload matches the hyperlink route: row 3 is
        -- the in-progress status, the description is last with wrapText.
        assert(d.lines[3].leftText == format(ACHIEVEMENT_TOOLTIP_IN_PROGRESS, UnitName('player')), '7433 in-progress row=' .. tostring(d.lines[3] and d.lines[3].leftText))
        local last = d.lines[#d.lines]
        assert(last and last.leftText == 'Raise a pet to level 3.' and last.wrapText, '7433 description row')
        -- Pure ASCII-digit strings are accepted (Pet Journal stores ids
        -- as digit strings); trim/sign forms keep the strict error.
        local byString = C_TooltipInfo.GetAchievementByID('7433')
        assert(byString ~= nil and byString.id == 7433, 'digit-string id rejected')
        local okPadded = pcall(C_TooltipInfo.GetAchievementByID, ' +7 ')
        assert(not okPadded, 'padded/signed string id must be rejected')
        local okSigned = pcall(C_TooltipInfo.GetAchievementByID, '+7433')
        assert(not okSigned, 'signed string id must be rejected')
        local unknown = C_TooltipInfo.GetAchievementByID(999999)
        assert(unknown == nil, 'unknown achievement must stay nil')
        "#,
    );
}

#[test]
fn locked_loadout_assignment_is_rejected_and_unlocked_assignment_succeeds() {
    let env = WowLuaEnv::new().unwrap();
    replay(
        &env,
        r#"
        -- INFERRED (tooltip-320b): the pinned consumer only shows a
        -- plate setButton for unlocked slots and clears petID when
        -- locked, so SetPetLoadOutInfo into a locked slot is rejected.
        local ids = C_PetJournal.GetOwnedPetIDs()
        assert(ids and ids[1], 'no owned pet fixture')
        local _, _, _, _, locked1 = C_PetJournal.GetPetLoadOutInfo(1)
        assert(locked1 == true, 'slot 1 must start locked')
        C_PetJournal.SetPetLoadOutInfo(1, ids[1])
        local petAfterLock = C_PetJournal.GetPetLoadOutInfo(1)
        assert(petAfterLock == nil, 'locked slot 1 accepted a pet: ' .. tostring(petAfterLock))
        A_Admin.LearnSpell(119467); A_Admin.AdvanceTime(.3)
        local _, _, _, _, lockedAfterLearn = C_PetJournal.GetPetLoadOutInfo(1)
        assert(lockedAfterLearn == false, 'slot 1 must unlock after learning 119467')
        C_PetJournal.SetPetLoadOutInfo(1, ids[1])
        assert(C_PetJournal.GetPetLoadOutInfo(1) == ids[1], 'unlocked slot 1 rejected a pet')
        -- The seeded digit-string identity alias resolves through the
        -- shared spell identifier resolver (tooltip-320 side effect).
        assert(C_Spell.GetSpellIDForSpellIdentifier('119467') == 119467, 'seeded 119467 alias missing')
        "#,
    );
}
