#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

const PREMADE_SEARCH: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.ClearPremadeListings()
    local first = A_Admin.AddPremadeListing('First dungeon', 'Two open seats', 1195, 2, 5)
    local second = A_Admin.AddPremadeListing('Second dungeon', 'Three open seats', 1188, 2, 5)
    PVEFrame_ShowFrame('GroupFinderFrame', 'LFGListPVEStub')
    local categories = LFGListFrame.CategorySelection
    for _, button in ipairs(categories.CategoryButtons) do
        if button:IsVisible() and button.categoryID == 2 then button:Click(); break end
    end
    categories.FindGroupButton:Click()
    A_Admin.AdvanceTime(.6)
    local panel = LFGListFrame.SearchPanel
    local function selectListing(id)
        local row = assert(panel.ScrollBox:FindFrameByPredicate(function(_, data)
            return data.resultID == id
        end), 'listing not materialized: '..id)
        row:Click()
        assert(panel.selectedResult == id and panel.SignUpButton:IsEnabled())
    end
"#;

prefork_full_ui_case! {
fn premade_application_keeps_same_activity_draft_and_clears_on_change(env: &WowLuaEnv) {
    env.exec(&format!(
        "{PREMADE_SEARCH}
        Drafts = {{ first = first, second = second, panel = panel, select = selectListing }}"
    ))
    .unwrap();
    let cases = [
        ("first", "", Some("First draft")),
        ("first", "First draft", None),
        ("second", "", Some("Second draft")),
    ];
    for (listing, expected, typed) in cases {
        env.exec(&format!(r#"
            local id = Drafts.{listing}
            Drafts.select(id)
            Drafts.panel.SignUpButton:Click()
            local dialog = LFGListApplicationDialog
            assert(dialog:IsVisible() and dialog.resultID == id, 'application did not open for '..id)
            local note = dialog.Description.EditBox:GetText()
            assert(note == '{expected}', 'wrong application draft for '..id)
        "#)).unwrap();
        if let Some(text) = typed {
            let note = "LFGListApplicationDialog.Description.EditBox";
            crate::common::type_into_editbox(env, note, text);
        }
        env.exec("LFGListApplicationDialog.CancelButton:Click()").unwrap();
    }
}
}

prefork_full_ui_case! {
fn premade_selection_recomputes_leaver_badge(env: &WowLuaEnv) {
    let before = env.state().borrow().lua_errors.len();
    env.exec(&format!("{PREMADE_SEARCH}{}", r#"
        selectListing(first)
        assert(not panel.LeaverBadge:IsShown())
        A_Admin.SetMythicPlusLeaver(true)
        selectListing(second)
        assert(panel.LeaverBadge:IsShown())
        A_Admin.SetMythicPlusLeaver(false)
        selectListing(first)
        assert(not panel.LeaverBadge:IsShown())
    "#)).unwrap();
    let sim = env.state().borrow();
    assert!(sim.lua_errors[before..].is_empty(), "{:?}", &sim.lua_errors[before..]);
}
}

prefork_full_ui_case! {
fn dungeon_finder_accept_and_decline_complete_active_role_checks(env: &WowLuaEnv) {
    for (accept, members) in [(true, 5), (false, 3)] {
        env.exec(&format!("local accept, members = {accept}, {members}\n{ROLE_CHECK}"))
            .unwrap();
        assert_eq!(env.state().borrow().lfg_role_check_response, Some(accept));
    }
}
}

const ROLE_CHECK: &str = r#"
            A_Admin.SetLFGRoleCheck(LE_LFG_CATEGORY_LFD, 1, 5, members, false)
            A_Admin.FireEvent('LFG_ROLE_CHECK_SHOW')
            local active, _, actualMembers = GetLFGRoleUpdate()
            assert(active and actualMembers == members)
            assert(LFDRoleCheckPopup:IsVisible())
            local button = accept and LFDRoleCheckPopupAcceptButton or LFDRoleCheckPopupDeclineButton
            assert(button:IsEnabled())
            button:Click()
            assert(not LFDRoleCheckPopup:IsShown(), 'role-check dialog still open')
            assert(not GetLFGRoleUpdate(), 'role check still active')
"#;

const QUEST_SESSION: &str = r#"
    A_Admin.SetPlayerLevel(90)
    A_Admin.SetPartySize(2)
    A_Admin.SetPartyMember(2, 'Higher Party Member', 5, 81)
    SetCVar('questLogOpen',1)
    ToggleWorldMap()
    WorldMapFrame:SetMapID(2248)
    local controls = QuestMapFrame.QuestSessionManagement
    local dialog = QuestSessionManager.CheckStartDialog
    for _, level in ipairs({46, 70}) do
        A_Admin.SetPartyMember(1, 'Lower Party Member', 5, level)
        A_Admin.SetQuestSession('eligible')
        A_Admin.FireEvent('GROUP_ROSTER_UPDATE')
        controls.ExecuteSessionCommand:Click()
        assert(dialog:IsVisible())
        assert(dialog.Body.Text:GetText() == QUEST_SESSION_CHECK_START_SESSION_BODY:format(level),
            'wrong displayed party cap: '..dialog.Body.Text:GetText())
        dialog.ButtonContainer.Confirm:Click()
        assert(not dialog:IsShown(), 'start confirmation was not submitted')
        assert(C_QuestSession.GetPendingCommand() == Enum.QuestSessionCommand.Start)
        assert(not C_QuestSession.Exists() and not C_QuestSession.HasJoined())
    end
    local command = Enum.QuestSessionCommand
    for _, guard in ipairs({{'eligible', command.None, false},
                            {'eligible', command.Stop, true}, {'none', command.None, true}}) do
        A_Admin.SetQuestSession('eligible')
        A_Admin.FireEvent('GROUP_ROSTER_UPDATE')
        controls.ExecuteSessionCommand:Click()
        assert(dialog:IsVisible())
        A_Admin.SetQuestSession(unpack(guard))
        dialog.ButtonContainer.Confirm:Click()
        assert(C_QuestSession.GetPendingCommand() == guard[2], 'start bypassed a request guard')
    end
"#;

prefork_full_ui_case! {
fn party_sync_confirmation_displays_lowest_member_level_and_submits_start(env: &WowLuaEnv) {
    env.exec(QUEST_SESSION).unwrap();
}
}

prefork_full_ui_case! {
fn pet_journal_search_replaces_visible_matching_rows(env: &WowLuaEnv) {
    env.exec(r#"
        A_Admin.SetManualClock(100)
        ToggleCollectionsJournal(2)
        local journal = PetJournal
        local owned = journal.PetCount.Count:GetText()
        assert(tonumber(owned) > 0)
        for _, entry in ipairs({{'aNiCaL sQu', 39}, {'HaTcHl', 87}, {'zzz no pet zzz', false}}) do
            journal.searchBox:SetText(entry[1])
            A_Admin.AdvanceTime(.4)
            local provider = journal.ScrollBox:GetDataProvider()
            assert(provider:GetSize() == (entry[2] and 1 or 0), 'wrong Pet Journal row count')
            if entry[2] then assert(provider:Find(1).speciesID == entry[2]) end
            assert(journal.PetCount.Count:GetText() == owned)
        end
        journal.searchBox:SetText('')
        A_Admin.AdvanceTime(.4)
        assert(journal.ScrollBox:GetDataProvider():GetSize() > 1)
    "#).unwrap();
}
}

prefork_full_ui_case! {
fn heirloom_search_rebuilds_the_original_journal_layout(env: &WowLuaEnv) {
    env.exec(r#"
        A_Admin.SetManualClock(100)
        ToggleCollectionsJournal(4)
        local journal = HeirloomsJournal
        for _, entry in ipairs({{'hELm of vAl', 122245}, {'eAsTpLaTe of vaL', 122381}}) do
            journal.SearchBox:SetText(entry[1])
            A_Admin.AdvanceTime(.4)
            assert(journal.numPossibleHeirlooms == 1, 'wrong heirloom layout count')
            assert(journal.itemIDsInCurrentLayout[entry[2]], 'matching heirloom omitted from layout')
        end
        journal.SearchBox:SetText('zzz no heirloom zzz')
        A_Admin.AdvanceTime(.4)
        assert(journal.numPossibleHeirlooms == 0)
        journal.SearchBox:SetText('')
        A_Admin.AdvanceTime(.4)
        assert(journal.numPossibleHeirlooms > 1)
    "#).unwrap();
}
}

prefork_full_ui_case! {
fn battle_net_invite_toast_exits_and_can_show_a_second_invitation(env: &WowLuaEnv) {
    env.exec(r#"
        A_Admin.SetManualClock(100)
        A_Admin.SetPlayerBattleNetInfo('Audit#1234',42,nil,nil,nil,nil,nil,true,true)
        A_Admin.FireEvent('BN_CONNECTED')
        for index, name in ipairs({'First Invite', 'Second Invite'}) do
            A_Admin.SetBattleNetFriendInvite(index, 90 + index, name, name..'#1234', 1, 1760000091)
            A_Admin.AdvanceTime(.35)
            assert(BNToastFrame:IsVisible(), 'invitation did not show')
            for _ = 1, 8 do A_Admin.AdvanceTime(1) end
            assert(not BNToastFrame:IsVisible(), 'invitation remained on HUD')
        end
    "#).unwrap();
}
}

prefork_full_ui_case! {
fn pet_journal_ability_hover_shows_metadata_for_two_ability_icons(env: &WowLuaEnv) {
    env.exec(r#"
        A_Admin.SetManualClock(100)
        ToggleCollectionsJournal(2)
        A_Admin.AdvanceTime(.3)
        local row = assert(PetJournal.ScrollBox:FindFrameByPredicate(function(frame, data)
            return frame:IsVisible() and data.speciesID == 39
        end))
        row:Click()
        local first, second = PetJournalPetCardSpell1, PetJournalPetCardSpell2
        assert(first.abilityID == 384 and second.abilityID ~= first.abilityID)
        local names = {'Metal Fist', 'Overtune'}
        local phrases = {'dealing 83 Mechanical damage', 'dealing 41 Mechanical damage'}
        for index, icon in ipairs({first, second}) do
            assert(icon:IsVisible())
            icon:GetScript('OnEnter')(icon)
            local tooltip = PetJournalPrimaryAbilityTooltip
            assert(tooltip:IsVisible(), 'no tooltip for '..icon.abilityID)
            assert(tooltip.Name:GetText() == names[index])
            local text = tooltip.Description:GetText()
            assert(text:find('100%', 1, true) and text:find(phrases[index], 1, true), text)
            assert(not text:find('DATA ERROR', 1, true), text)
            if index == 2 then assert(text:find('speed by 100% for 2', 1, true), text) end
            icon:GetScript('OnLeave')(icon)
        end
    "#).unwrap();
}
}

prefork_full_ui_case! {
fn floating_pet_ability_uses_the_link_power(env: &WowLuaEnv) {
    env.exec(r#"
        for _, sample in ipairs({{0, '20'}, {40, '60'}}) do
            FloatingPetBattleAbility_Show(384, 100, sample[1], 0)
            local tip = FloatingPetBattleAbilityTooltip
            local text = tip.Description:GetText()
            assert(tip:IsVisible() and tip.Name:GetText() == 'Metal Fist')
            assert(text:find('dealing '..sample[2]..' Mechanical damage', 1, true), text)
        end
    "#).unwrap();
}
}

prefork_full_ui_case! {
fn original_pet_ability_parser_distinguishes_signed_zero_and_missing_values(env: &WowLuaEnv) {
    env.exec(r#"
        local query = C_PetBattles.GetAbilityEffectInfo
        local parse = SharedPetAbilityTooltip_ParseText
        local info = SharedPetBattleAbilityTooltip_GetInfoTable()
        for _, row in ipairs({{384, 1, 1, 'points', 20}, {389, 1, 1, 'points', 10},
                             {384, 1, 1, 'isperiodic', 0}, {82, 1, 1, 'duration', -1}}) do
            local ability, turn, effect, label, value = unpack(row)
            assert(query(ability, turn, effect, label) == value)
            local text = ('[%s(%d,%d,%d)]'):format(label, turn, effect, ability)
            assert(parse(info, text) == tostring(value), text)
        end
        for _, indices in ipairs({{0, 1}, {-1, 1}, {1, 0}, {1, -1}}) do
            local turn, effect = unpack(indices)
            assert(select('#', query(384, turn, effect, 'points')) == 0)
            local text = ('[points(%d,%d,384)]'):format(turn, effect)
            assert(parse(info, text):find('DATA ERROR', 1, true), text)
        end
        assert(query(384, 1, 1, 'duration') == nil)
        assert(parse(info, '[duration(1,1,384)]'):find('DATA ERROR', 1, true))
        assert(parse(info, '[abilityStateMod(25,544)]') == '100')
        assert(parse(info, '[abilityStateMod(25,384)]') == '0')
    "#).unwrap();
}
}

const OPEN_INSPECT_TALENTS: &str = r#"
    A_Admin.SetPartySize(2)
    A_Admin.SetPartyMember(1, 'Pellar', 2, 80)
    A_Admin.SetPartyMember(2, 'Vela', 5, 80)
    local function open(unit, spec, reply)
        InspectUnit(unit)
        A_Admin.FireEvent('INSPECT_READY', UnitGUID(unit))
        local link = InspectPaperDollItemsFrame.InspectTalents
        assert(not link:IsEnabled(), 'previous talent reply must clear')
        A_Admin.SetValidInspectTalentData(unit, spec, reply)
        A_Admin.FireEvent('INSPECT_READY', UnitGUID(unit))
        assert(link:IsEnabled(), 'the reply must enable the Inspect Talents button')
        link:Click()
        assert(PlayerSpellsFrame:IsVisible() and PlayerSpellsFrame:GetInspectUnit() == unit, unit)
        return PlayerSpellsFrame.TalentsFrame
    end
    local paladin = open('party1', 65, '{"93010":{"entryID":102623,"rank":1}}')
    assert(paladin:GetTalentTreeID() == 790, 'missing inspected Paladin tree')
    local button = assert(paladin:GetTalentButtonByNodeID(93010), 'missing Paladin node')
    assert(button:IsVisible() and button:GetNodeInfo().currentRank == 1, 'remote Paladin purchase')
    local localConfig = C_ClassTalents.GetActiveConfigID()
    assert(C_Traits.GetNodeInfo(localConfig, 93010).currentRank == 0, 'local purchase must not change')
    HideUIPanel(PlayerSpellsFrame)
    local priest = open('party2', 256, '{}')
    assert(priest:GetTalentTreeID() == 720, 'missing inspected Priest tree')
    button = assert(priest:GetTalentButtonByNodeID(109862), 'missing Priest node')
    assert(button:IsVisible() and button:GetNodeInfo().currentRank == 0, 'unsupplied Priest purchase')
    assert(not priest:GetTalentButtonByNodeID(93010), 'previous tree must not remain')
"#;

prefork_full_ui_case! {
fn original_inspect_talents_renders_distinct_remote_loadouts(env: &WowLuaEnv) {
    let error_start = env.state().borrow().lua_error_records.len();
    env.exec(OPEN_INSPECT_TALENTS).unwrap();
    let sim = env.state().borrow();
    assert!(sim.lua_error_records.len() == error_start, "{:?}", sim.lua_errors);
}
}
