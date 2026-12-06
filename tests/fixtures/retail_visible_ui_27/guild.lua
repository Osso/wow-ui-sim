A_Admin.FireEvent('BN_CONNECTED'); A_Admin.FireEvent('PLAYER_GUILD_UPDATE'); tick()
for _,case in ipairs({{0,2,'Human','Paladin'},{2,1,'Dwarf','Warrior'}}) do
    A_Admin.SetPlayerRace(case[1]); A_Admin.SetPlayerClass(case[2])
    ToggleGuildFrame(); tick()
    local b=CommunitiesFrame.MemberList.ScrollBox:FindFrameByPredicate(function(_,d) return d.memberInfo and d.memberInfo.isSelf end)
    hover(b)
    assert(hasLine(COMMUNITY_MEMBER_CHARACTER_INFO_FORMAT:format(90,case[3],case[4])), 'missing player identity')
    GameTooltip:Hide(); HideUIPanel(CommunitiesFrame); tick()
end
