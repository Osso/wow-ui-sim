local objectives = AchievementFrameAchievementsObjectives
objectives:Clear()
objectives.completed = false
AchievementObjectives_DisplayCriteria(objectives, 6)
assert(objectives.RepCriteria:IsShown())
local label = GetText('FACTION_STANDING_LABEL' .. rep_level, UnitSex('player'))
assert(objectives.RepCriteria:GetText() == ACHIEVEMENT_REQUIRES_GUILD_REPUTATION:format(label))
local r, g, b = objectives.RepCriteria:GetTextColor()
assert(r == (has_rep and 0 or 1) and g == (has_rep and 1 or 0) and b == 0)
assert(select('#', GetAchievementGuildRep(6)) == 3)
