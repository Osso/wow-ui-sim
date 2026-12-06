WeeklyRewards_ShowUI(); tick()
for _,case in ipairs({{2,4},{3,8}}) do
    local slot=WeeklyRewardsFrame:GetActivityFrame(Enum.WeeklyRewardChestThresholdType.World,case[1])
    hover(slot)
    assert(slot.info.threshold==case[2] and slot.info.progress==3)
    assert(hasLine(string.format(WEEKLY_REWARDS_WORLD_TOP_ACTIVITIES,case[2])))
    assert(hasLine(string.format(WEEKLY_REWARDS_DELVE_TIER_INFO,8,3)), 'missing completed activities')
    GameTooltip:Hide()
end
