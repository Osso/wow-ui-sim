for _,input in ipairs({{PLAYER_DIFFICULTY2,15,5},{PLAYER_DIFFICULTY1,14,3}}) do
    openMenu(RAID_DIFFICULTY)
    local choice=row(input[1]); choice:Click('LeftButton'); tick()
    assert(GetRaidDifficultyID()==input[2] and GetLegacyRaidDifficultyID()==input[3])
    assert(not choice:IsVisible())
end
