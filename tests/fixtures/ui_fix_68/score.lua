A_Admin.SetChallengeModeMapInfo(id, {
    name = name, id = id, mapID = mapID,
    timeLimit = 1800, texture = 134400, backgroundTexture = 134400,
})
A_Admin.SetPlayerLevel(GetMaxLevelForPlayerExpansion())
local onTime = timed == 1
A_Admin.RecordMythicPlusRun(id, level, onTime and 1700 or 1900, onTime, 100, true)
PVEFrame_ShowFrame('ChallengesFrame')
assert(ChallengesFrame and ChallengesFrame:IsVisible(), 'original Mythic+ panel did not open')
tick()
local notice = ChallengesFrame.SeasonChangeNoticeFrame
if notice and notice:IsVisible() then notice.Leave:Click(); tick() end
local scoreButton = ChallengesFrame.WeeklyInfo.Child.DungeonScoreInfo
assert(scoreButton:IsVisible(), 'original Dungeon Score button is hidden')
assert(scoreButton.Score:GetText() == '100', 'original Dungeon Score button did not show the current score')
SetModifiedClick('CHATLINK', 'SHIFT')
local map = ('[{"mapChallengeModeID":%d,"level":%d,"completedInTime":%d,"dungeonScore":100,"name":"%s"}]')
    :format(id, level, timed, name)
local tooltip = ItemRefTooltip

local function share_score(bestField)
    A_Admin.SetMythicPlusScoreLinks('{' .. bestField .. '"maps":' .. map .. '}')
    tooltip:Hide()
    tooltip:ClearLines()
    tooltip:ClearHandlerInfo()
    local draft = 'Audit '
    ChatFrameUtil.OpenChat(draft)
    local editBox = ChatFrame1.EditBox or ChatFrame1EditBox
    assert(editBox:IsVisible(), 'General chat draft is hidden')
    editBox:SetText(draft)
    editBox:SetCursorPosition(#draft)
    A_Admin.SetShiftKeyDown(true)
    assert(IsModifiedClick('CHATLINK'))
    scoreButton:GetScript('OnClick')(scoreButton, 'LeftButton')
    A_Admin.SetShiftKeyDown(false)
    local text = editBox:GetText()
    assert(text:sub(1, #draft) == draft and #text > #draft, 'Dungeon Score did not insert a link')
    click_chat_link(text:sub(#draft + 1))
    assert(tooltip:IsVisible(), 'score link did not open the chat tooltip')
end

local function find_score_lines()
    local dungeon, previousHigh
    local previousPrefix = DUNGEON_SCORE_LINK_PREVIOUS_HIGH:match('^(.-)%%')
    for i = 1, tooltip:NumLines() do
        local left = tooltip:GetLeftLine(i):GetText() or ''
        if left == DUNGEON_SCORE_LINK_TEXT1:format(name) then
            local right = assert(tooltip:GetRightLine(i))
            assert(right:GetText() == DUNGEON_SCORE_LINK_TEXT2:format(level), 'wrong key level')
            dungeon = true
        elseif left:sub(1, #previousPrefix) == previousPrefix then
            previousHigh = left
        end
    end
    assert(dungeon, 'the score tooltip did not show ' .. name)
    return previousHigh
end

share_score('')
assert(not find_score_lines(), 'an unsupplied season appeared as a previous high')
share_score('"bestSeason":{"score":1234,"season":4},')
local color = C_ChallengeMode.GetDungeonScoreRarityColor(1234) or HIGHLIGHT_FONT_COLOR
assert(find_score_lines() == DUNGEON_SCORE_LINK_PREVIOUS_HIGH:format(color:WrapTextInColorCode(1234), 4),
    'the supplied previous high is missing or incorrect')
