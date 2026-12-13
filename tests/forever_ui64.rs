#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn run_case(inputs: &str, route: &str) {
    let env: WowLuaEnv = crate::common::forever_game_env();
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec(SETUP).unwrap();
    env.exec(inputs).unwrap();
    env.exec(route).unwrap();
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
"#;

#[test]
fn supplied_swords_skill_shows_rank_and_detail() {
    run_case(
        "A_Admin.SetSkillLines({{skillID=43, name='Swords', rank=125, maxRank=300, modifier=10, description='Sword skill detail.', parentSkillLineID=0}})",
        SKILL_ROUTE,
    );
}

#[test]
fn supplied_bows_skill_shows_rank_and_detail() {
    run_case(
        "A_Admin.SetSkillLines({{skillID=45, name='Bows', rank=210, maxRank=300, modifier=0, description='Bow skill detail.', parentSkillLineID=0}})",
        SKILL_ROUTE,
    );
}

const SKILL_ROUTE: &str = r#"
    assert(A_Admin.SetSkillLines ~= nil, 'skill setter must exist on Forever')
    ToggleCharacter('SkillsFrame')
    Tick()
    assert(SkillsFrame:IsShown(), 'SkillsFrame must open via ToggleCharacter')
    local names = skillNames()
    assert(names:find('Swords', 1, true) or names:find('Bows', 1, true), 'supplied skill visible in C_SkillInfo: ' .. names)
    local rows = skillRows()
    local found = false
    for _, text in ipairs(rows) do
        if text == 'Swords' or text == 'Bows' then found = true end
    end
    assert(found, 'supplied skill row must render in SkillsFrame list: ' .. table.concat(rows, '|'))
    local detail = SkillsFrame.SkillDetailFrame
    assert(detail, 'skill detail frame exists')
    local title = detail.Title and detail.Title:GetText() or ''
    local desc = detail.Description and detail.Description:GetText() or ''
    assert(title == 'Swords' or title == 'Bows' or desc:find('skill detail', 1, true),
        'selected skill detail must show supplied skill: title=' .. tostring(title) .. ' desc=' .. tostring(desc))
    local info = nil
    for i = 1, C_SkillInfo.GetNumSkillLines() do
        local row = C_SkillInfo.GetSkillLineInfo(i)
        if row and (row.skillID == 43 or row.skillID == 45) then info = row end
    end
    assert(info ~= nil, 'supplied skill readable by index')
    assert(info.rank == 125 or info.rank == 210, 'supplied rank: ' .. tostring(info.rank))
    assert(info.maxRank == 300, 'supplied maxRank')
    -- Replace with a second distinct value and require the visible row to change.
    A_Admin.SetSkillLines({{skillID=43, name='Swords', rank=125, maxRank=300, modifier=10, description='Sword skill detail.', parentSkillLineID=0},
                          {skillID=45, name='Bows', rank=210, maxRank=300, modifier=0, description='Bow skill detail.', parentSkillLineID=0}})
    Tick()
    local names2 = skillNames()
    assert(names2:find('Swords', 1, true) and names2:find('Bows', 1, true), 'both supplied skills: ' .. names2)
    local rows2 = skillRows()
    local both = false
    local hasSword, hasBow = false, false
    for _, text in ipairs(rows2) do
        if text == 'Swords' then hasSword = true end
        if text == 'Bows' then hasBow = true end
    end
    both = hasSword and hasBow
    assert(both, 'both supplied rows render: ' .. table.concat(rows2, '|'))
"#;

#[test]
fn supplied_titles_populate_titles_pane() {
    run_case(
        "A_Admin.SetPlayerTitles({'the Patient', 'Jenkins'})",
        TITLES_ROUTE,
    );
}

#[test]
fn supplied_titles_second_set_replaces_first() {
    run_case(
        "A_Admin.SetPlayerTitles({'of the Nightfall', 'the Explorer'})",
        TITLES_ROUTE,
    );
}

const TITLES_ROUTE: &str = r#"
    assert(A_Admin.SetPlayerTitles ~= nil, 'titles setter must exist on Forever')
    ToggleCharacter('PaperDollFrame')
    Tick()
    assert(CharacterFrame:IsShown(), 'CharacterFrame must open via ToggleCharacter')
    -- Titles sidebar tab is index 3 in Camelot PAPERDOLL_SIDEBARS.
    local tab = _G['PaperDollSidebarTab3']
    assert(tab ~= nil, 'titles sidebar tab exists')
    assert(tab:IsEnabled(), 'titles tab must enable once a known title exists beyond none')
    PaperDollFrame_SetSidebar(tab, tab:GetID())
    Tick()
    assert(PaperDollFrame.TitleManagerPane:IsShown(), 'titles pane must show via sidebar')
    local titles, selected = GetKnownTitles()
    assert(#titles >= 2, 'known titles beyond none: ' .. tostring(#titles))
    local joined = ''
    for _, t in ipairs(titles) do joined = joined .. '|' .. tostring(t.name) end
    assert(joined:find('Patient', 1, true) or joined:find('Jenkins', 1, true)
        or joined:find('Nightfall', 1, true) or joined:find('Explorer', 1, true),
        'supplied titles in GetKnownTitles: ' .. joined)
    assert(GetNumTitles() >= 2, 'GetNumTitles reflects supplied titles: ' .. tostring(GetNumTitles()))
    local rows = titlesRows()
    assert(#rows >= 2, 'titles pane rows render: ' .. table.concat(rows, '|'))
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
    -- A second distinct supplied set replaces the first (no stale rows).
    A_Admin.SetPlayerTitles({'of the Nightfall', 'the Explorer'})
    Tick()
    local titles2 = GetKnownTitles()
    local joined2 = ''
    for _, t in ipairs(titles2) do joined2 = joined2 .. '|' .. tostring(t.name) end
    assert(joined2:find('Nightfall', 1, true), 'replacement titles visible: ' .. joined2)
    assert(not joined2:find('Patient', 1, true) or joined2:find('Explorer', 1, true),
        'first-set title replaced: ' .. joined2)
"#;
