A_Admin.SetManualClock(100)
local popup=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if popup then popup:GetButton2():Click() end
local function tick() A_Admin.AdvanceTime(.4) end
tick()
A_Admin.SetPlayerBattleNetInfo('Uther#1234',42,nil,nil,nil,nil,nil,true,true)
A_Admin.SetGuildInfo('Audit Guild','Guild Master',3)
A_Admin.SetGuildRoster(string.format([[ [{"name":"%s","guid":"%s","rankIndex":1,"online":true},{"name":"Audit Member","guid":"Player-0-00000031","rankIndex":3,"online":true}] ]],UnitName('player'),UnitGUID('player')))
A_Admin.SetGuildPerks(83944,1,83958,2); A_Admin.SetGuildReputationEnabled(true)
A_Admin.SetReputationFactions({}, {factionID=1168,name='Audit Guild',description='Guild standing describes two ranks',reaction=5,currentReactionThreshold=3000,nextReactionThreshold=9000,currentStanding=4500})
A_Admin.FireEvent('GUILD_ROSTER_UPDATE'); ToggleGuildFrame(); tick()
CommunitiesFrame.GuildBenefitsTab:Click(); tick()
assert(CommunitiesFrame:IsVisible())
local f=EnumerateFrames(); local target
while f do
    if f:IsVisible() and f.spellID==spell and f.Name and f.Icon then target=f; break end
    f=EnumerateFrames(f)
end
local index=spell==83944 and 1 or 2
local _,_,icon=GetGuildPerkInfo(index)
assert(target and target.Name:GetText()==title and target.Icon:GetTexture()==icon, "guild perk row icon and title")
GameTooltip:Hide(); GameTooltip:ClearHandlerInfo(); GameTooltip:ClearLines()
A_Admin.SetMouseOverFrame(target); target:GetScript('OnEnter')(target); tick()
assert(GameTooltip:IsVisible() and GameTooltip:GetLeftLine(1):GetText()==title)
local text={}
for i=1,GameTooltip:NumLines() do
    local row=GameTooltip:GetLeftLine(i)
    text[#text+1]=row and row:GetText() or ''
end
text=table.concat(text,'\n')
assert(text:find(description,1,true),text)
assert(C_Spell.GetSpellDescription(spell)==description)
