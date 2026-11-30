if not (PlayerSpellsUtil and type(PlayerSpellsUtil.ToggleClassTalentFrame) == "function") then
    return "missing_toggle_class_talent_frame"
end

if not (PlayerSpellsUtil.FrameTabs and PlayerSpellsUtil.FrameTabs.ClassSpecializations and PlayerSpellsUtil.FrameTabs.ClassTalents) then
    return "missing_frame_tabs"
end

PlayerSpellsUtil.ToggleClassTalentFrame()

if not (PlayerSpellsFrame and PlayerSpellsFrame:IsShown()) then
    return "talent_panel_not_open"
end

if not PlayerSpellsFrame:IsFrameTabActive(PlayerSpellsUtil.FrameTabs.ClassTalents) then
    return "talent_tab_not_initial"
end

if not PlayerSpellsFrame:TrySetTab(PlayerSpellsUtil.FrameTabs.ClassSpecializations) then
    return "spec_tab_unavailable"
end

if not PlayerSpellsFrame:IsFrameTabActive(PlayerSpellsUtil.FrameTabs.ClassSpecializations) then
    return "spec_tab_not_selected"
end

if not PlayerSpellsFrame:TrySetTab(PlayerSpellsUtil.FrameTabs.ClassTalents) then
    return "talent_tab_unavailable"
end

if not PlayerSpellsFrame:IsFrameTabActive(PlayerSpellsUtil.FrameTabs.ClassTalents) then
    return "talent_tab_not_reselected"
end

PlayerSpellsUtil.ToggleClassTalentFrame()

if PlayerSpellsFrame:IsShown() then
    return "talent_panel_not_closed"
end

return "ok"
