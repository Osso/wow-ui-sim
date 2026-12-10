A_Admin.SetPlayerBattleNetInfo('Uther#1234',42,nil,nil,nil,nil,nil,true,true)
A_Admin.SetGuildInfo('Audit Guild','Guild Master',2)
A_Admin.SetManualClock(100)
local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if popup then popup:GetButton2():Click() end
A_Admin.SetGuildChallenges({{challengeType=3,current=2,max=5,gold=20,maxGold=50},{challengeType=2,current=0,max=0,gold=0,maxGold=0},{challengeType=1,current=1,max=7,gold=10,maxGold=70}})
ToggleGuildFrame(); A_Admin.AdvanceTime(.6)
CommunitiesFrame.GuildInfoTab:Click(); A_Admin.AdvanceTime(.6)
local info = CommunitiesFrame.GuildDetailsFrame.Info
assert(info:IsVisible())
local second
for _, row in ipairs(info.Challenges) do if row.orderIndex==2 and row:IsVisible() then second=row end end
assert(second and second.label:GetText()==GUILD_CHALLENGE_TYPE3 and second.count:GetText()=='2 / 5','ordinal 2 must show physical slot 3')
