assert(PlayerFrame:IsVisible())
local content = PlayerFrame.PlayerFrameContent
local status = content.PlayerFrameContentMain.StatusTexture
local contextual = content.PlayerFrameContentContextual
local loop = contextual.PlayerRestLoop
local restXP = GetXPExhaustion()
local function check(expected, phase)
    assert(IsResting() == expected and GetXPExhaustion() == restXP, 'rest flag and rest XP differ')
    local overlay, visible, playing = status:IsVisible(), loop:IsVisible(), loop.PlayerRestLoopAnim:IsPlaying()
    assert(overlay == expected and visible == expected and playing == expected,
        ('%s: expected resting=%s; overlay=%s; loop=%s; playing=%s'):format(
            phase, tostring(expected), tostring(overlay), tostring(visible), tostring(playing)))
    assert(not contextual.AttackIcon:IsVisible())
end
check(before, 'initial portrait')
A_Admin.SetResting(not before)
A_Admin.AdvanceTime(1.2)
check(not before, 'portrait after host rest transition')
