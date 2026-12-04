for _,input in ipairs({{PLAYER_DIFFICULTY2,2},{PLAYER_DIFFICULTY1,1}}) do
    openMenu(DUNGEON_DIFFICULTY)
    row(input[1]):Click('LeftButton'); tick()
    assert(GetDungeonDifficultyID()==input[2])
    assert(not Menu.GetManager():GetOpenMenu())
end
