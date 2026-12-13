#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn run_case(before: &str, after: &str) {
    let env: WowLuaEnv = crate::common::forever_game_env();
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec(SETUP).unwrap();
    env.exec(before).unwrap();
    env.exec(after).unwrap();
}

const SETUP: &str = r#"
    A_Admin.SetManualClock(100)
    local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
    if popup then popup:GetButton2():Click() end
    function Tick() A_Admin.AdvanceTime(.6) end
    function skillNames()
        local names = {}
        CurriculumForEach = nil
        for i = 1, C_SkillInfo.GetNumSkillLines() do
            local info = C_SkillInfo.GetSkillLineInfo(i)
            names[#names + 1] = info and info.name or '<nil>'
        end
        return table.concat(names, '|')
    end
    function skillRows()
        local rows = {}
        if SkillsFrame and SkillsFrame.ScrollBox then
            SkillsFrame.ScrollBox:ForEachFrame(function(f)
                if f.Content and f.Content.Name and f.Content.Name:GetText() then
                    rows[#rows + 1] = f.Content.Name:GetText()
                end
            end)
        end
        return rows
    end
    -- Rank text of the original SkillsFrame row for `name`: the row's
    -- SkillsBar stores the text built by InitializeBarForStandardSkill
    -- (SkillsFrame.lua:443-448) and shows it via SetText (520-526).
    function skillRankText(name)
        local found = nil
        if SkillsFrame and SkillsFrame.ScrollBox then
            SkillsFrame.ScrollBox:ForEachFrame(function(f)
                local label = f.Content and f.Content.Name
                if label and label:GetText() == name then
                    local bar = f.Content.SkillsBar
                    found = (bar and (bar.barProgressText or bar:GetText())) or '<no-bar>'
                end
            end)
        end
        return found
    end
    function skillInfoByID(id)
        return C_SkillInfo.GetSkillLineInfoByID(id)
    end
    function titlesRows()
        local rows = {}
        if PaperDollFrame and PaperDollFrame.TitleManagerPane and PaperDollFrame.TitleManagerPane.ScrollBox then
            PaperDollFrame.TitleManagerPane.ScrollBox:ForEachFrame(function(f)
                if f.text and f.text:GetText() then
                    rows[#rows + 1] = f.text:GetText()
                end
            end)
        end
        return rows
    end
    -- Exact known-title names in index order ('<nil>' for unknown entries).
    function titleNames()
        local names = {}
        for i = 1, GetNumTitles() do
            local name = GetTitleName(i)
            names[#names + 1] = name or '<nil>'
        end
        return table.concat(names, '|')
    end
    -- Exact GetKnownTitles names, None entry included (PaperDollFrame.lua:3306).
    function knownTitleNames()
        local titles = GetKnownTitles()
        local names = {}
        for _, t in ipairs(titles) do names[#names + 1] = tostring(t.name) end
        return table.concat(names, '|'), titles
    end
"#;

#[test]
fn supplied_swords_skill_shows_rank_and_detail() {
    run_case(SKILL_BEFORE_SWORDS, SKILL_ROUTE_SWORDS);
}

#[test]
fn supplied_bows_skill_shows_rank_and_detail() {
    run_case(SKILL_BEFORE_BOWS, SKILL_ROUTE_BOWS);
}

const SKILL_BEFORE_SWORDS: &str = r#"
    assert(A_Admin.SetSkillLines ~= nil, 'skill setter must exist on Forever')
    -- Exact initial state: only the two seeded profession rows (164, 186).
    assert(C_SkillInfo.GetNumSkillLines() == 2, 'initial skill lines: ' .. skillNames())
    assert(skillNames() == 'Blacksmithing|Mining', 'initial skills: ' .. skillNames())
    assert(skillInfoByID(43) == nil, 'Swords must be absent before supply')
    assert(skillInfoByID(45) == nil, 'Bows must be absent before supply')
    local blacksmithing = skillInfoByID(164)
    assert(blacksmithing and blacksmithing.rank == 80 and blacksmithing.maxRank == 100,
        'seeded Blacksmithing row')
    local mining = skillInfoByID(186)
    assert(mining and mining.rank == 90 and mining.maxRank == 100, 'seeded Mining row')
"#;

const SKILL_BEFORE_BOWS: &str = r#"
    assert(A_Admin.SetSkillLines ~= nil, 'skill setter must exist on Forever')
    -- Exact initial state: only the two seeded profession rows (164, 186).
    assert(C_SkillInfo.GetNumSkillLines() == 2, 'initial skill lines: ' .. skillNames())
    assert(skillNames() == 'Blacksmithing|Mining', 'initial skills: ' .. skillNames())
    assert(skillInfoByID(43) == nil, 'Swords must be absent before supply')
    assert(skillInfoByID(45) == nil, 'Bows must be absent before supply')
    local blacksmithing = skillInfoByID(164)
    assert(blacksmithing and blacksmithing.rank == 80 and blacksmithing.maxRank == 100,
        'seeded Blacksmithing row')
    local mining = skillInfoByID(186)
    assert(mining and mining.rank == 90 and mining.maxRank == 100, 'seeded Mining row')
"#;

const SKILL_ROUTE_SWORDS: &str = r#"
    A_Admin.SetSkillLines({{skillID=43, name='Swords', rank=125, maxRank=300, modifier=10, description='Sword skill detail.', parentSkillLineID=0}})
    ToggleCharacter('SkillsFrame')
    Tick()
    assert(SkillsFrame:IsShown(), 'SkillsFrame must open via ToggleCharacter')
    assert(C_SkillInfo.GetNumSkillLines() == 3, 'num lines after Swords: ' .. skillNames())
    local info = skillInfoByID(43)
    assert(info ~= nil, 'supplied Swords readable by ID')
    assert(info.name == 'Swords' and info.rank == 125 and info.maxRank == 300 and info.modifier == 10,
        'Swords fields: ' .. tostring(info.rank))
    assert(info.description == 'Sword skill detail.', 'Swords description')
    assert(info.isAbandonable == false, 'row without isAbandonable is non-abandonable')
    -- The C_SkillInfo override does not change the profession catalog reads.
    local profName, _, profRank, profMax = GetProfessionInfo(1)
    assert(profName == 'Blacksmithing' and profRank == 80 and profMax == 100,
        'GetProfessionInfo keeps catalog values: ' .. tostring(profName))
    local trade = C_TradeSkillUI.GetProfessionInfoBySkillLineID(164)
    assert(trade.professionName == 'Blacksmithing' and trade.skillLevel == 80,
        'trade-skill catalog keeps values')
    local rows = skillRows()
    assert(#rows == 3, 'row count: ' .. table.concat(rows, '|'))
    assert(rows[1] == 'Swords' and rows[2] == 'Blacksmithing' and rows[3] == 'Mining',
        'row order: ' .. table.concat(rows, '|'))
    assert(skillRankText('Swords') == '125 |cnPURE_GREEN_COLOR:(+10)|r / 300',
        'Swords rank text: ' .. tostring(skillRankText('Swords')))
    assert(skillRankText('Blacksmithing') == '80 / 100', 'Blacksmithing rank text')
    local detail = SkillsFrame.SkillDetailFrame
    assert(detail, 'skill detail frame exists')
    local title = detail.Title and detail.Title:GetText() or ''
    local desc = detail.Description and detail.Description:GetText() or ''
    assert(title == 'Blacksmithing' or desc:find('skill detail', 1, true),
        'detail must show a supplied skill: title=' .. tostring(title) .. ' desc=' .. tostring(desc))
    -- A second distinct set replaces the first: Swords gone, Bows exact.
    A_Admin.SetSkillLines({{skillID=45, name='Bows', rank=210, maxRank=300, modifier=0, description='Bow skill detail.', parentSkillLineID=0}})
    Tick()
    assert(skillInfoByID(43) == nil, 'Swords must be gone after replacement')
    assert(C_SkillInfo.GetNumSkillLines() == 3, 'num lines after Bows: ' .. skillNames())
    local bows = skillInfoByID(45)
    assert(bows and bows.name == 'Bows' and bows.rank == 210 and bows.maxRank == 300 and bows.modifier == 0,
        'Bows fields')
    assert(bows.isAbandonable == false, 'replacement row without isAbandonable stays non-abandonable')
    assert(skillRankText('Bows') == '210 / 300', 'Bows rank text: ' .. tostring(skillRankText('Bows')))
    assert(skillRankText('Swords') == nil, 'removed Swords row must be gone')
    local rows2 = skillRows()
    assert(#rows2 == 3 and rows2[1] == 'Bows', 'replacement rows: ' .. table.concat(rows2, '|'))
"#;

const SKILL_ROUTE_BOWS: &str = r#"
    A_Admin.SetSkillLines({{skillID=45, name='Bows', rank=210, maxRank=300, modifier=0, description='Bow skill detail.', parentSkillLineID=0}})
    ToggleCharacter('SkillsFrame')
    Tick()
    assert(SkillsFrame:IsShown(), 'SkillsFrame must open via ToggleCharacter')
    assert(C_SkillInfo.GetNumSkillLines() == 3, 'num lines after Bows: ' .. skillNames())
    local info = skillInfoByID(45)
    assert(info ~= nil, 'supplied Bows readable by ID')
    assert(info.name == 'Bows' and info.rank == 210 and info.maxRank == 300 and info.modifier == 0,
        'Bows fields: ' .. tostring(info.rank))
    assert(info.description == 'Bow skill detail.', 'Bows description')
    assert(info.isAbandonable == false, 'row without isAbandonable is non-abandonable')
    -- The C_SkillInfo override does not change the profession catalog reads.
    local profName, _, profRank, profMax = GetProfessionInfo(1)
    assert(profName == 'Blacksmithing' and profRank == 80 and profMax == 100,
        'GetProfessionInfo keeps catalog values: ' .. tostring(profName))
    local trade = C_TradeSkillUI.GetProfessionInfoBySkillLineID(164)
    assert(trade.professionName == 'Blacksmithing' and trade.skillLevel == 80,
        'trade-skill catalog keeps values')
    local rows = skillRows()
    assert(#rows == 3, 'row count: ' .. table.concat(rows, '|'))
    assert(rows[1] == 'Bows' and rows[2] == 'Blacksmithing' and rows[3] == 'Mining',
        'row order: ' .. table.concat(rows, '|'))
    assert(skillRankText('Bows') == '210 / 300',
        'Bows rank text: ' .. tostring(skillRankText('Bows')))
    assert(skillRankText('Mining') == '90 / 100', 'Mining rank text')
    local detail = SkillsFrame.SkillDetailFrame
    assert(detail, 'skill detail frame exists')
    local title = detail.Title and detail.Title:GetText() or ''
    local desc = detail.Description and detail.Description:GetText() or ''
    assert(title == 'Blacksmithing' or desc:find('skill detail', 1, true),
        'detail must show a supplied skill: title=' .. tostring(title) .. ' desc=' .. tostring(desc))
    -- A second distinct set replaces the first: Bows gone, Swords exact.
    A_Admin.SetSkillLines({{skillID=43, name='Swords', rank=98, maxRank=275, modifier=5, description='Sword skill detail.', parentSkillLineID=0}})
    Tick()
    assert(skillInfoByID(45) == nil, 'Bows must be gone after replacement')
    assert(C_SkillInfo.GetNumSkillLines() == 3, 'num lines after Swords: ' .. skillNames())
    local swords = skillInfoByID(43)
    assert(swords and swords.name == 'Swords' and swords.rank == 98 and swords.maxRank == 275 and swords.modifier == 5,
        'Swords replacement fields')
    assert(swords.isAbandonable == false, 'replacement row without isAbandonable stays non-abandonable')
    assert(skillRankText('Swords') == '98 |cnPURE_GREEN_COLOR:(+5)|r / 275',
        'Swords rank text: ' .. tostring(skillRankText('Swords')))
    assert(skillRankText('Bows') == nil, 'removed Bows row must be gone')
    local rows2 = skillRows()
    assert(#rows2 == 3 and rows2[1] == 'Swords', 'replacement rows: ' .. table.concat(rows2, '|'))
"#;

#[test]
fn supplied_skill_rejects_invalid_utf8_text() {
    run_case(SKILL_INVALID_BEFORE, SKILL_INVALID_ROUTE);
}

const SKILL_INVALID_BEFORE: &str = r#"
    assert(A_Admin.SetSkillLines ~= nil, 'skill setter must exist on Forever')
    assert(C_SkillInfo.GetNumSkillLines() == 2, 'initial skill lines: ' .. skillNames())
"#;

const SKILL_INVALID_ROUTE: &str = r#"
    -- Invalid UTF-8 in a required text field is an error, never ''.
    local okName, errName = pcall(A_Admin.SetSkillLines,
        {{skillID=43, name='\255', rank=1, maxRank=2}})
    assert(not okName, 'invalid UTF-8 skill name must error: ' .. tostring(errName))
    local okDesc, errDesc = pcall(A_Admin.SetSkillLines,
        {{skillID=43, name='Swords', rank=1, maxRank=2, description='\255'}})
    assert(not okDesc, 'invalid UTF-8 description must error: ' .. tostring(errDesc))
    assert(C_SkillInfo.GetNumSkillLines() == 2, 'lines after rejected sets: ' .. skillNames())
    assert(skillNames() == 'Blacksmithing|Mining', 'skills unchanged: ' .. skillNames())
    assert(skillInfoByID(43) == nil, 'rejected Swords row must not be stored')
"#;

#[test]
fn supplied_titles_populate_titles_pane() {
    run_case(TITLES_BEFORE_PATIENT, TITLES_ROUTE_PATIENT);
}

#[test]
fn supplied_titles_second_set_replaces_first() {
    run_case(TITLES_BEFORE_NIGHTFALL, TITLES_ROUTE_NIGHTFALL);
}

const TITLES_BEFORE_PATIENT: &str = r#"
    assert(A_Admin.SetPlayerTitles ~= nil, 'titles setter must exist on Forever')
    -- Exact initial state: the five seeded titles, none selected.
    assert(GetNumTitles() == 5, 'initial titles: ' .. titleNames())
    assert(titleNames() == "the Patient|the Explorer|Champion of the Naaru|Hand of A'dal|the Argent Champion",
        'initial title names: ' .. titleNames())
    assert(GetCurrentTitle() == -1, 'initial current title')
    assert(GetTitleName(1) == 'the Patient' and IsTitleKnown(1), 'seeded title 1 known')
"#;

const TITLES_BEFORE_NIGHTFALL: &str = r#"
    assert(A_Admin.SetPlayerTitles ~= nil, 'titles setter must exist on Forever')
    -- Exact initial state: the five seeded titles, none selected.
    assert(GetNumTitles() == 5, 'initial titles: ' .. titleNames())
    assert(titleNames() == "the Patient|the Explorer|Champion of the Naaru|Hand of A'dal|the Argent Champion",
        'initial title names: ' .. titleNames())
    assert(GetCurrentTitle() == -1, 'initial current title')
    assert(GetTitleName(1) == 'the Patient' and IsTitleKnown(1), 'seeded title 1 known')
"#;

const TITLES_ROUTE_PATIENT: &str = r#"
    A_Admin.SetPlayerTitles({'the Patient', 'Jenkins'})
    ToggleCharacter('PaperDollFrame')
    Tick()
    assert(CharacterFrame:IsShown(), 'CharacterFrame must open via ToggleCharacter')
    -- Titles sidebar tab is index 3 in Camelot PAPERDOLL_SIDEBARS.
    local tab = _G['PaperDollSidebarTab3']
    assert(tab ~= nil, 'titles sidebar tab exists')
    assert(tab:IsEnabled(), 'titles tab must enable once a known title exists beyond none')
    tab:Click()
    Tick()
    assert(PaperDollFrame.TitleManagerPane:IsShown(), 'titles pane must show via sidebar')
    assert(GetNumTitles() == 2, 'num titles after supply: ' .. titleNames())
    assert(titleNames() == 'the Patient|Jenkins', 'exact supplied titles: ' .. titleNames())
    assert(GetTitleName(1) == 'the Patient' and IsTitleKnown(1), 'title 1 after supply')
    assert(GetTitleName(2) == 'Jenkins' and IsTitleKnown(2), 'title 2 after supply')
    assert(GetTitleName(3) == nil and not IsTitleKnown(3), 'third title unknown')
    local joined, _ = knownTitleNames()
    assert(joined == '       |Jenkins|the Patient', 'GetKnownTitles after supply: ' .. joined)
    local rows = titlesRows()
    assert(#rows == 3, 'titles pane rows: ' .. table.concat(rows, '|'))
    -- Clicking a supplied title row selects it through the original handler.
    local clicked = false
    PaperDollFrame.TitleManagerPane.ScrollBox:ForEachFrame(function(f)
        if not clicked and f.titleId and f.titleId > 0 then
            f:Click()
            clicked = true
        end
    end)
    Tick()
    assert(clicked, 'a supplied title row is clickable')
    assert(GetCurrentTitle() > 0, 'clicking supplied title selects it: ' .. tostring(GetCurrentTitle()))
    -- A second distinct set replaces the first and resets the selection.
    A_Admin.SetPlayerTitles({'of the Nightfall', 'the Explorer'})
    Tick()
    assert(GetCurrentTitle() == -1, 'selected title resets to -1: ' .. tostring(GetCurrentTitle()))
    assert(GetNumTitles() == 2, 'num titles after replacement: ' .. titleNames())
    assert(titleNames() == 'of the Nightfall|the Explorer', 'exact replacement titles: ' .. titleNames())
    local joined2, _ = knownTitleNames()
    assert(joined2 == '       |of the Nightfall|the Explorer', 'GetKnownTitles after replacement: ' .. joined2)
    assert(not joined2:find('Patient', 1, true) and not joined2:find('Jenkins', 1, true),
        'first-set titles replaced: ' .. joined2)
"#;

const TITLES_ROUTE_NIGHTFALL: &str = r#"
    A_Admin.SetPlayerTitles({'of the Nightfall', 'the Explorer'})
    ToggleCharacter('PaperDollFrame')
    Tick()
    assert(CharacterFrame:IsShown(), 'CharacterFrame must open via ToggleCharacter')
    local tab = _G['PaperDollSidebarTab3']
    assert(tab ~= nil, 'titles sidebar tab exists')
    assert(tab:IsEnabled(), 'titles tab must enable once a known title exists beyond none')
    tab:Click()
    Tick()
    assert(PaperDollFrame.TitleManagerPane:IsShown(), 'titles pane must show via sidebar')
    assert(GetNumTitles() == 2, 'num titles after supply: ' .. titleNames())
    assert(titleNames() == 'of the Nightfall|the Explorer', 'exact supplied titles: ' .. titleNames())
    assert(GetTitleName(1) == 'of the Nightfall' and IsTitleKnown(1), 'title 1 after supply')
    assert(GetTitleName(2) == 'the Explorer' and IsTitleKnown(2), 'title 2 after supply')
    assert(GetTitleName(3) == nil and not IsTitleKnown(3), 'third title unknown')
    local joined, _ = knownTitleNames()
    assert(joined == '       |of the Nightfall|the Explorer', 'GetKnownTitles after supply: ' .. joined)
    local rows = titlesRows()
    assert(#rows == 3, 'titles pane rows: ' .. table.concat(rows, '|'))
    -- Clicking a supplied title row selects it through the original handler.
    local clicked = false
    PaperDollFrame.TitleManagerPane.ScrollBox:ForEachFrame(function(f)
        if not clicked and f.titleId and f.titleId > 0 then
            f:Click()
            clicked = true
        end
    end)
    Tick()
    assert(clicked, 'a supplied title row is clickable')
    assert(GetCurrentTitle() > 0, 'clicking supplied title selects it: ' .. tostring(GetCurrentTitle()))
    -- A second distinct set replaces the first and resets the selection.
    A_Admin.SetPlayerTitles({'the Patient', 'Jenkins'})
    Tick()
    assert(GetCurrentTitle() == -1, 'selected title resets to -1: ' .. tostring(GetCurrentTitle()))
    assert(GetNumTitles() == 2, 'num titles after replacement: ' .. titleNames())
    assert(titleNames() == 'the Patient|Jenkins', 'exact replacement titles: ' .. titleNames())
    local joined2, _ = knownTitleNames()
    assert(joined2 == '       |Jenkins|the Patient', 'GetKnownTitles after replacement: ' .. joined2)
    assert(not joined2:find('Nightfall', 1, true) and not joined2:find('Explorer', 1, true),
        'first-set titles replaced: ' .. joined2)
"#;

#[test]
fn supplied_titles_fires_unit_events_with_player_payload() {
    run_case(TITLES_EVENTS_BEFORE, TITLES_EVENTS_ROUTE);
}

const TITLES_EVENTS_BEFORE: &str = r#"
    assert(A_Admin.SetPlayerTitles ~= nil, 'titles setter must exist on Forever')
    -- A unit-filtered listener (UnitDocumentation.lua:3642-3649 declares a
    -- non-nil unitTarget) plus a plain listener for both events.
    TitlesEventsSeen = {}
    local listener = CreateFrame('Frame')
    listener:RegisterUnitEvent('KNOWN_TITLES_UPDATE', 'player')
    listener:RegisterUnitEvent('UNIT_NAME_UPDATE', 'player')
    listener:SetScript('OnEvent', function(self, event, unit)
        TitlesEventsSeen[#TitlesEventsSeen + 1] = event .. ':' .. tostring(unit)
    end)
    local plain = CreateFrame('Frame')
    plain:RegisterEvent('KNOWN_TITLES_UPDATE')
    plain:RegisterEvent('UNIT_NAME_UPDATE')
    plain:SetScript('OnEvent', function(self, event, unit)
        TitlesEventsSeen[#TitlesEventsSeen + 1] = 'plain:' .. event .. ':' .. tostring(unit)
    end)
"#;

const TITLES_EVENTS_ROUTE: &str = r#"
    TitlesEventsSeen = {}
    A_Admin.SetPlayerTitles({'the Patient', 'Jenkins'})
    local seen = table.concat(TitlesEventsSeen, '|')
    assert(seen:find('KNOWN_TITLES_UPDATE:player', 1, true),
        'unit-filtered KNOWN_TITLES_UPDATE payload: ' .. seen)
    assert(seen:find('UNIT_NAME_UPDATE:player', 1, true),
        'unit-filtered UNIT_NAME_UPDATE payload: ' .. seen)
    assert(seen:find('plain:KNOWN_TITLES_UPDATE:player', 1, true),
        'plain KNOWN_TITLES_UPDATE payload: ' .. seen)
    assert(seen:find('plain:UNIT_NAME_UPDATE:player', 1, true),
        'plain UNIT_NAME_UPDATE payload: ' .. seen)
    assert(not seen:find('KNOWN_TITLES_UPDATE:nil', 1, true),
        'KNOWN_TITLES_UPDATE must carry a unit: ' .. seen)
    -- Empty and invalid-UTF-8 title names are rejected, never stored.
    local okEmpty, errEmpty = pcall(A_Admin.SetPlayerTitles, {''})
    assert(not okEmpty, 'empty title name must error: ' .. tostring(errEmpty))
    local okUtf8, errUtf8 = pcall(A_Admin.SetPlayerTitles, {'\255'})
    assert(not okUtf8, 'invalid UTF-8 title name must error: ' .. tostring(errUtf8))
    assert(GetNumTitles() == 2 and titleNames() == 'the Patient|Jenkins',
        'rejected sets must not replace titles: ' .. titleNames())
"#;
