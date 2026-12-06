local other = choice == 'Alliance' and 'Inactive' or 'Alliance'
local function check_header(name, collapsed)
    local frame = visible(name)
    assert(frame:IsCollapsed() == collapsed, name .. ' displayed collapse state')
    assert(C_Reputation.GetFactionDataByIndex(index(name)).isCollapsed == collapsed)
    if frame.StateIcon then
        assert(frame.StateIcon:GetAtlas() == (collapsed and 'common-button-list-plus' or 'common-button-list-minus'))
    else
        assert(frame.Right:GetAtlas() == (collapsed and 'Options_ListExpand_Right' or 'Options_ListExpand_Right_Expanded'))
    end
end
check_header(choice, false)
check_header(other, false)
visible(choice):Click()
tick()
assert(C_Reputation.GetNumFactions() == (choice == 'Alliance' and 3 or 4))
check_header(choice, true)
check_header(other, false)
if choice == 'Alliance' then
    check_order({'Alliance', 'Inactive', 'Darnassus'})
    assert(not row('Stormwind') and not row('Ironforge'))
else
    check_order({'Alliance', 'Stormwind', 'Ironforge', 'Inactive'})
    assert(not row('Darnassus'))
end
visible(choice):Click()
tick()
check_header(choice, false)
check_header(other, false)
check_order(initial)
