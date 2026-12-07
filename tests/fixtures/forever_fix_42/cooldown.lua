local observed = {}
for _, case in ipairs({{6948, 31}, {159, 47}}) do
    local item, duration = unpack(case)
    A_Admin.ClearBags()
    A_Admin.AddBagItem(0, 2, item, 1)
    OpenBackpack(); tick()
    local cooldown = bag(2).Cooldown
    local _, initial = cooldown:GetCooldownTimes()
    assert(initial == 0 and not cooldown:IsVisible(), 'inactive cooldown is not cleared')
    A_Admin.SetItemCooldown(item, duration); tick()
    local _, active = cooldown:GetCooldownTimes()
    local swipe = cooldown:IsVisible() and cooldown:GetDrawSwipe()
    observed[#observed + 1] = ('%d:%d:%s'):format(item, active, tostring(swipe))
    A_Admin.SetItemCooldown(item, 0); tick()
    local _, cleared = cooldown:GetCooldownTimes()
    observed[#observed + 1] = ('%d:%s'):format(cleared, tostring(cooldown:IsVisible()))
    assert(bag(2):IsVisible(), 'clearing the cooldown hid the item button')
    CloseBackpack(); tick()
end
local actual = table.concat(observed, ', ')
assert(actual == '6948:31000:true, 0:false, 159:47000:true, 0:false', 'item:duration:swipe, cleared duration:visibility = ' .. actual)
