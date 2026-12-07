local observed = {}
for _, case in ipairs({{6948, 31}, {159, 47}}) do
    local item, duration = unpack(case)
    A_Admin.ClearBags()
    A_Admin.AddBagItem(0, 2, item, 1)
    OpenBackpack(); tick()
    local cooldown = bag(2).Cooldown
    assert(not cooldown:IsVisible(), 'inactive item has a visible cooldown')
    A_Admin.SetItemCooldown(item, duration); tick()
    local _, active = cooldown:GetCooldownTimes()
    observed[#observed + 1] = ('%d:%d:%s'):format(item, active, tostring(cooldown:IsVisible()))
    A_Admin.SetItemCooldown(item, 0); tick()
    observed[#observed + 1] = tostring(cooldown:IsVisible())
    CloseBackpack(); tick()
end
local actual = table.concat(observed, ', ')
assert(actual == '6948:31000:true, false, 159:47000:true, false', 'item:duration:swipe, cleared swipe = ' .. actual)
