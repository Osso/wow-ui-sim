local pop=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if pop then pop:GetButton2():Click() end; A_Admin.SetManualClock(100);
JoinChannelByName('Audit Expedition'); JoinChannelByName('Audit Outriders'); ChannelInvite('Audit Expedition','Selwyn'); ChannelInvite('Audit Outriders','Brakka'); ChannelInvite('Audit Outriders','Neth'); ToggleChannelFrame(); A_Admin.AdvanceTime(.5); local function pick(name) for _,b in ipairs(ChannelFrame.ChannelList.buttons) do if b:IsVisible() and b:GetChannelName()==name then assert(b:IsEnabled()); return b end end error('no row '..name) end; for _,v in ipairs({{'Audit Expedition',{'Selwyn'}},{'Audit Outriders',{'Brakka','Neth'}}}) do
 local b=pick(v[1]); b:Click(); A_Admin.AdvanceTime(.5);
 local rr=ChannelFrame.ChannelRoster; local actual={};
 assert(rr.ChannelName:GetText()==v[1] and rr.count==#v[2]+1);
 rr.ScrollBox:ForEachFrame(function(row)
  if row:IsVisible() then local name=row:GetMemberName(); assert(name and row.Name:GetText()==name); actual[name]=true end
 end);
 assert(actual[UnitName('player')]); actual[UnitName('player')]=nil;
 for _,name in ipairs(v[2]) do assert(actual[name],name); actual[name]=nil end;
 assert(next(actual)==nil);
end
