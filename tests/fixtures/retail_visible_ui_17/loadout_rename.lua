local id = create('Audit First Build')
local old = 'Audit First Build'
for _, name in ipairs({'Audit Renamed Build', 'Audit Separate Build'}) do
    local d = edit(old)
    d.NameControl:GetEditBox():SetText(name)
    assert(d.AcceptButton:IsEnabled())
    d.AcceptButton:Click()
    A_Admin.AdvanceTime(.3)
    assert(not d:IsVisible() and C_Traits.GetConfigInfo(id).name == name)
    old = name
end
local d = edit(old)
assert(d.NameControl:GetText() == old)
