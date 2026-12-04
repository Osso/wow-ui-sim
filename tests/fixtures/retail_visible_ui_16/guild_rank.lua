local pop=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if pop then pop:GetButton2():Click() end; A_Admin.SetManualClock(100);
A_Admin.SetPlayerBattleNetInfo('Uther#1234',42,nil,nil,nil,nil,nil,true,true); assert(BNConnected());
A_Admin.SetGuildRanks({{name='Guild Leader',flags={}},{name='Officer',flags={}},{name='Member',flags={}}});
A_Admin.SetGuildInfo('Audit Guild','Guild Master',3); A_Admin.SetGuildRoster(string.format([=[ [{"name":"%s","guid":"%s","rankIndex":1,"online":true},{"name":"Audit Member","guid":"Player-0-00000031","rankIndex":3,"online":true},{"name":"Audit Other","guid":"Player-0-00000032","rankIndex":2,"online":true}] ]=],UnitName('player'),UnitGUID('player'))); A_Admin.FireEvent('GUILD_ROSTER_UPDATE'); ToggleGuildFrame(); A_Admin.AdvanceTime(.5); local f=CommunitiesFrame; local club=C_Club.GetGuildClubId(); print('SELF',C_Club.GetMemberInfoForSelf(club).guildRankOrder,IsGuildLeader(),CanGuildPromote()); for _,v in ipairs({{'Audit Member','Officer',2,'Player-0-00000031'},{'Audit Other','Member',3,'Player-0-00000032'}}) do
 local row=assert(f.MemberList.ScrollBox:FindFrameByPredicate(function(_,data) return data.memberInfo and data.memberInfo.name==v[1] end));
 assert(row:IsVisible() and row:GetMemberInfo().guid==v[4]); row:Click('LeftButton'); A_Admin.AdvanceTime(.3);
 local d=f.GuildMemberDetailFrame; assert(d:IsVisible() and d.RankDropdown:IsVisible());
 d.RankDropdown:OpenMenu(); A_Admin.AdvanceTime(.2);
 local menu=assert(Menu.GetManager():GetOpenMenu()); local target;
 for _,c in ipairs({menu:GetChildren()}) do if c.fontString and c.fontString:GetText()==v[2] then target=c end end;
 assert(target and target:IsVisible() and target:IsEnabled()); target:Click(); A_Admin.AdvanceTime(.3);
 assert(d:GetMemberInfo().guildRankOrder==v[3] and d.RankDropdown:GetText()==v[2]);
 f:CloseGuildMemberDetailFrame();
end
