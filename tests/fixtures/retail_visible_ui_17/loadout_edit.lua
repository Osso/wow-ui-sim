local pop = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if pop then pop:GetButton2():Click() end
A_Admin.SetManualClock(100)
PlayerSpellsUtil.ToggleClassTalentFrame()
A_Admin.AdvanceTime(.3)
local dropdown = PlayerSpellsFrame.TalentsFrame.LoadSystem:GetDropdown()
local function row(text)
    local f = EnumerateFrames()
    while f do
        if f:IsVisible() and f:IsObjectType('Button') and f:GetWidth() < 195 then
            if f:GetText() == text then return f end
            for _, r in ipairs({f:GetRegions()}) do
                if r:IsObjectType('FontString') and r:GetText() == text then return f end
            end
        end
        f = EnumerateFrames(f)
    end
    return nil
end
local function create(name)
    dropdown:OpenMenu()
    A_Admin.AdvanceTime(.3)
    assert(row(TALENT_FRAME_DROP_DOWN_NEW_LOADOUT), 'new loadout row missing: '..name):Click()
    local d = ClassTalentLoadoutCreateDialog
    assert(d:IsVisible())
    d.NameControl:GetEditBox():SetText(name)
    assert(d.AcceptButton:IsEnabled())
    d.AcceptButton:Click()
    A_Admin.AdvanceTime(.8)
    for _, id in ipairs(C_ClassTalents.GetConfigIDsBySpecID(PlayerUtil.GetCurrentSpecID())) do
        if C_Traits.GetConfigInfo(id).name == name then return id end
    end
    error('loadout not created: '..name)
end
local function edit(name)
    dropdown:OpenMenu()
    A_Admin.AdvanceTime(.3)
    local r = assert(row(name), 'edit loadout row missing: '..name)
    assert(r:GetScript('OnEnter'), 'hover script missing: '..name)(r)
    for _, gear in ipairs({r:GetChildren()}) do
        if gear:IsObjectType('Button') and gear.Texture and gear.Texture:GetTexture() == 311226 and gear:IsVisible() then
            gear:Click('LeftButton')
            A_Admin.AdvanceTime(.3)
            local d = ClassTalentLoadoutEditDialog
            assert(d:IsVisible())
            return d
        end
    end
    error('visible gear missing')
end
