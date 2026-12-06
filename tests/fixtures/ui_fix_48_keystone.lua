local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if popup then popup:GetButton2():Click() end
A_Admin.SetManualClock(100)
local cases = {{180653,2,960,'Keystone Map Alpha',17,25,40}, {158923,56,961,'Keystone Map Beta',12,18,22}}
local item, map, selector, name, level, damage, health = unpack(cases[auditIndex])
A_Admin.AddBagItem(0,3,item,1)
A_Admin.SetChallengeModeMapInfo(map,{name=name,id=map,timeLimit=1800,texture=0,backgroundTexture=0,mapID=selector})
A_Admin.SetChallengePowerLevelMods(level,damage,health)
A_Admin.SetKeystoneItemInfo(0,3,item,selector,map,level,6,9)
A_Admin.FireEvent('CHALLENGE_MODE_KEYSTONE_RECEPTABLE_OPEN')
local f = ChallengesKeystoneFrame
assert(f:IsVisible() and f.KeystoneSlot:IsVisible() and not f.StartButton:IsEnabled())
C_Container.PickupContainerItem(0,3); f.KeystoneSlot:Click()
for i=1,20 do A_Admin.AdvanceTime(.1) end
local challenge, affixes, power = C_ChallengeMode.GetSlottedKeystoneInfo()
assert(C_ChallengeMode.HasSlottedKeystone() and challenge==map and power==level)
assert(affixes[1]==6 and affixes[2]==9 and f.StartButton:IsEnabled())
assert(f.DungeonName:GetText()==name and f.PowerLevel:GetText()==CHALLENGE_MODE_POWER_LEVEL:format(level))
local function hover(target)
    assert(target:IsVisible())
    GameTooltip:Hide(); GameTooltip:ClearLines(); A_Admin.SetMouseOverFrame(target)
    assert(target:GetScript('OnEnter'))(target,true); A_Admin.AdvanceTime(.3)
    assert(GameTooltip:IsVisible())
end
local function hasText(text)
    for i=1,GameTooltip:NumLines() do
        local line=GameTooltip:GetLeftLine(i):GetText()
        if line and line:find(text,1,true) then return true end
    end
    return false
end
hover(f.Affixes[1]); assert(hasText(damage..'%'), 'damage affix control')
hover(f.KeystoneSlot)
local title = CHALLENGE_MODE_KEYSTONE_NAME:format(name)
local powerLine = CHALLENGE_MODE_ITEM_POWER_LEVEL:format(level)
assert(hasText(title), 'missing tooltip dungeon: '..title)
assert(hasText(powerLine), 'missing tooltip key level: '..powerLine)
local data = assert(C_TooltipInfo.GetSlottedKeystone())
assert(data.id==item and data.guid=='Item-0-3-'..item)
