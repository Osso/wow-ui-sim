assert(C_AddOns.LoadAddOn('Blizzard_Commentator'))
assert(C_AddOns.IsAddOnLoaded('Blizzard_Commentator'))
local board = assert(Commentator.Scoreboard)
local playerName = GetUnitName('player', true)
local plate = CreateFromMixins(CommentatorNamePlateMixin)
plate.unit = 'player'
local holder = CreateFrame('Frame', nil, UIParent)
plate.name = holder:CreateFontString(nil, 'OVERLAY', 'GameFontNormal')
plate.teamBorder = holder:CreateTexture()
plate.CastBarsContainer = {castBar = {border = holder:CreateTexture()}}
plate.CCCooldown = CreateFrame('Cooldown', nil, holder)
plate.CCIcon = holder:CreateTexture()
plate.CCText = holder:CreateFontString(nil, 'OVERLAY', 'GameFontNormal')

for _, case in ipairs({
    {left='Gold', right='Silver', alias='Gold Knight', score=1, dampening=12, color={0.25,0.5,0.75,1}, spell=118, duration=8},
    {left='Jade', right='Ruby', alias='Ruby Knight', score=2, dampening=38, color={0.75,0.25,0.5,1}, spell=853, duration=12},
}) do
    local expiration = GetTime() + case.duration
    local snapshot = string.format([[{"teamNames":["%s","%s"],"dampeningPercent":%d,"unitColors":{"player":[%s]},"crowdControl":{"player":{"spellId":%d,"expiration":%.6f,"duration":%d}}}]],
        case.left, case.right, case.dampening, table.concat(case.color, ','), case.spell, expiration, case.duration)
    A_Admin.SetCommentatorMatch(snapshot)
    CommentatorSave.history = {
        series = {{teams = {{name=case.left,score=case.score},{name=case.right,score=0}}}},
        teamDirectory = {{playerName=playerName,teamName=case.left}},
        overrideNameDirectory = {{originalName=playerName,newName=case.alias}},
    }
    board:OnEvent('ADDON_LOADED','Blizzard_Commentator')
    A_Admin.SetSpectating(true)
    board:Reinitialize()
    assert(board.TeamNameLabels[1]:GetText() == case.left)
    assert(board.TeamNameLabels[2]:GetText() == case.right)
    assert(tonumber(board.ScoreLabels[1]:GetText()) == case.score)
    assert(tonumber(board.ScoreLabels[2]:GetText()) == 0)
    for _=1,3-case.score do board:AddScore(2) end
    assert(tonumber(board.ScoreLabels[2]:GetText()) == 3-case.score)
    board:OnEvent('ADDONS_UNLOADING')
    local history = CommentatorSave.history
    assert(history.series[1].teams[2].score == 3-case.score)
    assert(history.teamDirectory[1].teamName == case.left)
    assert(history.overrideNameDirectory[1].newName == case.alias)
    history.series[1].teams[1].score = 99
    assert(board:GetScore(case.left) == case.score)
    -- Swapping the supplied team order must retain scores by name.
    A_Admin.SetCommentatorMatch(string.format([[{"teamNames":["%s","%s"]}]],case.right,case.left))
    board:Reinitialize()
    assert(tonumber(board.ScoreLabels[1]:GetText()) == 3-case.score)
    assert(tonumber(board.ScoreLabels[2]:GetText()) == case.score)
    A_Admin.SetCommentatorMatch(snapshot)
    board:ResetScores()
    board:Reinitialize()
    assert(tonumber(board.ScoreLabels[1]:GetText()) == 0)
    assert(tonumber(board.ScoreLabels[2]:GetText()) == 0)
    -- A different team pairing creates an independent series in the original scoreboard.
    A_Admin.SetCommentatorMatch(string.format([[{"teamNames":["%s","%s II"]}]],case.left,case.right))
    board:Reinitialize()
    assert(tonumber(board.ScoreLabels[1]:GetText()) == 0)
    assert(tonumber(board.ScoreLabels[2]:GetText()) == 0)
    board:AddScore(1)
    assert(board:GetScore(case.left) == 1)
    A_Admin.SetCommentatorMatch(snapshot)
    board:Reinitialize()
    assert(board:GetScore(case.left) == 0)
    board:OnUpdate()
    assert(board.Dampener.Label:GetText() == COMMENTATOR_DAMPENING_PERCENT_ABS:format(case.dampening))
    plate:UpdateNameText()
    assert(plate.name:GetText() == case.alias)
    plate:SetBorderColors()
    local r,g,b,a = plate.teamBorder:GetVertexColor()
    -- Texture vertex colour is stored as bytes: floor(v*255 + 0.5) (clean-room
    -- items 48/49, 71f2c295de). The tolerance covers only float32 n/255.
    for i, stored in ipairs({r, g, b, a}) do
        local byte = math.floor(case.color[i] * 255 + 0.5)
        assert(math.abs(stored - byte / 255) < 1e-6, 'border colour byte '..i)
    end
    plate:UpdateCrowdControlAuras()
    assert(plate.ccSpellID == case.spell and plate.CCIcon:IsShown())
    assert(math.abs(plate.ccExpirationTime - expiration) < 0.001)
    local _, duration = plate.CCCooldown:GetCooldownTimes()
    assert(math.abs(duration - case.duration*1000) <= 1)
    A_Admin.SetSpectating(false)
    if forever then
        -- R88h180, 70707: stale supplied CC must not render outside commentary.
        plate:UpdateCrowdControlAuras()
        assert(not plate.CCIcon:IsShown() and not plate.CCText:IsShown())
        assert(plate.ccSpellID == nil and plate.ccExpirationTime == nil)
        -- The same original nameplate consumes zero RGB for an unmatched unit.
        A_Admin.SetCommentatorMatch('{}')
        plate:SetBorderColors()
        local r,g,b = plate.teamBorder:GetVertexColor()
        assert(r == 0 and g == 0 and b == 0)
    end
end
-- Original consumer removes an expired/absent status rather than keeping the prior snapshot.
A_Admin.SetCommentatorMatch('{}')
plate:UpdateCrowdControlAuras()
assert(not plate.CCIcon:IsShown() and not plate.CCText:IsShown())
CommentatorSave.history = {series={},teamDirectory={},overrideNameDirectory={}}
board:OnEvent('ADDON_LOADED','Blizzard_Commentator')
plate:UpdateNameText()
assert(plate.name:GetText() == playerName)
