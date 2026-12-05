A_Admin.SetPlayerClass(11); A_Admin.SetSpec(2); tick()
local button=StanceButton1
for _,cmd in ipairs({'/cancelform','/cancelform [nomod]'}) do
    assert(button:IsVisible() and button:IsEnabled())
    button:Click('LeftButton'); tick()
    assert(GetShapeshiftForm()==1 and button:GetChecked())
    send(cmd)
    assert(GetShapeshiftForm()==0 and not button:GetChecked())
end

assert(select('#', CancelShapeshiftForm())==0 and GetShapeshiftForm()==0)
button:Click('LeftButton'); tick()
assert(select('#', CancelShapeshiftForm())==0 and GetShapeshiftForm()==0)
