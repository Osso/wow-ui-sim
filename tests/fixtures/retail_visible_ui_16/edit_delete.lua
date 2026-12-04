local pop=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if pop then pop:GetButton2():Click() end; A_Admin.SetManualClock(100);
ShowUIPanel(EditModeManagerFrame); A_Admin.AdvanceTime(.3);
local f=EditModeManagerFrame;
local function row(text)
 local menu=assert(Menu.GetManager():GetOpenMenu());
 for _,x in ipairs({menu:GetChildren()}) do
  if x:IsVisible() and x.fontString and x.fontString:GetText()==text then return x end
 end; error('menu row '..text)
end
for _,name in ipairs({'Audit Raid Layout','Audit Second Layout'}) do
 local count=#C_EditMode.GetLayouts().layouts;
 f.LayoutDropdown:OpenMenu(); A_Admin.AdvanceTime(.3); row(EditModeLayoutManagerUtil.GetNewLayoutText(false)):Click();
 local d=EditModeLayoutDialog; d.LayoutNameEditBox:SetText(name); A_Admin.AdvanceTime(.3);
 assert(d.AcceptButton:IsEnabled()); d.AcceptButton:Click(); A_Admin.AdvanceTime(.4);
 assert(f:GetActiveLayoutInfo().layoutName==name and #C_EditMode.GetLayouts().layouts==count+1);
 f.LayoutDropdown:OpenMenu(); A_Admin.AdvanceTime(.3); local option=row(name); local cancel;
 for _,child in ipairs({option:GetChildren()}) do
  if child.Texture and child.Texture:GetTexture()==MenuVariants.CancelButtonTexture then cancel=child end
 end;
 assert(cancel and cancel:GetScript('OnClick'),'original delete utility');
 cancel:GetScript('OnClick')(cancel,'LeftButton',false); A_Admin.AdvanceTime(.3);
 assert(d:IsVisible() and d.AcceptButton:IsEnabled()); d.AcceptButton:Click(); A_Admin.AdvanceTime(.3);
 assert(not d:IsVisible() and #C_EditMode.GetLayouts().layouts==count);
 assert(f:GetActiveLayoutInfo() and f:GetActiveLayoutInfo().layoutName~=name);
end
