for _,input in ipairs({{PLAYER_DIFFICULTY2,15,5},{PLAYER_DIFFICULTY1,14,3}}) do
    openMenu(RAID_DIFFICULTY)
    row(input[1]):Click('LeftButton'); tick()
    assert(GetRaidDifficultyID()==input[2] and GetLegacyRaidDifficultyID()==input[3])
    assert(not Menu.GetManager():GetOpenMenu())
end
