local content = PlayerFrame.PlayerFrameContent
local context = content.PlayerFrameContentContextual
local status = content.PlayerFrameContentMain.StatusTexture
local loop = context.PlayerRestLoop
A_Admin.SetInCombat(true)
A_Admin.FireEvent('PLAYER_ENTER_COMBAT')
assert(status:IsVisible() and context.AttackIcon:IsVisible(), 'portrait not showing combat on entry')
A_Admin.SetResting(true)
local r,g,b = status:GetVertexColor()
assert(IsResting() and status:IsVisible() and context.AttackIcon:IsVisible() and not loop:IsVisible())
assert(r == 1 and g == 0 and b == 0, 'rest refresh overwrote the red combat overlay')
A_Admin.FireEvent('PLAYER_LEAVE_COMBAT')
A_Admin.SetInCombat(false)
assert(status:IsVisible() and not context.AttackIcon:IsVisible() and loop:IsVisible(),
    'rest loop did not resume after leaving combat')
