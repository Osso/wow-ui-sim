A_Admin.SetTarget(npc, 52, 1, true)
tick()
assert(TargetFrame:IsVisible() and UnitClassification('target') == 'normal')
local guid = assert(UnitGUID('target'))
local main = TargetFrame.TargetFrameContainer
local bar = TargetFrame.TargetFrameContent.TargetFrameContentMain.ManaBar
local normal = 'UI-HUD-UnitFrame-Target-PortraitOn'
assert(main.FrameTexture:GetAtlas() == normal and not main.BossPortraitFrameTexture:IsVisible() and bar:IsVisible())
A_Admin.SetTargetType(kind, 'Humanoid', 2)
tick()
assert(UnitGUID('target') == guid and UnitName('target') == npc and UnitClassification('target') == kind)
local atlas = main.FrameTexture:GetAtlas()
assert(atlas == 'UI-HUD-UnitFrame-Target-' .. art .. '-PortraitOn',
    ('%s target kept portrait atlas %s'):format(kind, tostring(atlas)))
assert(main.BossPortraitFrameTexture:IsVisible() == ornament and bar:IsVisible() == mana,
    ('%s target ornament or mana bar did not refresh'):format(kind))
