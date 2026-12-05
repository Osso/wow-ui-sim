for _,input in ipairs({{'25 Player',4},{'10 Player',3}}) do
    openMenu(RAID_DIFFICULTY)
    row(input[1]):Click('LeftButton'); tick()
    assert(GetLegacyRaidDifficultyID()==input[2])
    assert(not Menu.GetManager():GetOpenMenu())
end
