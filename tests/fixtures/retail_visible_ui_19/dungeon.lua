for _,input in ipairs({{PLAYER_DIFFICULTY2,2},{PLAYER_DIFFICULTY1,1}}) do
    openMenu(DUNGEON_DIFFICULTY)
    local choice=row(input[1]); choice:Click('LeftButton'); tick()
    assert(GetDungeonDifficultyID()==input[2])
    assert(not choice:IsVisible())
end
