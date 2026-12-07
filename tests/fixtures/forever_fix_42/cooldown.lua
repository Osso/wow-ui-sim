local observed = {}
for _, case in ipairs({{6948, 31}, {159, 47}}) do
    local item, duration = unpack(case)
    A_Admin.ClearBags()
    A_Admin.AddBagItem(0, 2, item, 1)
    OpenBackpack(); tick()
    local cooldown = bag(2).Cooldown
    local _, initial = cooldown:GetCooldownTimes()
    assert(initial == 0, 'inactive item has a positive cooldown')
    A_Admin.SetItemCooldown(item, duration); tick()
    local _, active = cooldown:GetCooldownTimes()
    local swipe = cooldown:IsVisible() and cooldown:GetDrawSwipe()
    observed[#observed + 1] = ('%d:%d:%s'):format(item, active, tostring(swipe))
    A_Admin.SetItemCooldown(item, 0); tick()
    local _, cleared = cooldown:GetCooldownTimes()
    observed[#observed + 1] = tostring(cleared)
    CloseBackpack(); tick()
end
local actual = table.concat(observed, ', ')
assert(actual == '6948:31000:true, 0, 159:47000:true, 0', 'item:duration:swipe, cleared duration = ' .. actual)
