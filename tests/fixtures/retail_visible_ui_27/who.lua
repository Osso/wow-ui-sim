ShowWhoPanel(); tick()
for _,case in ipairs({
    {'c-Paladin',{'Alyth'}}, {'c-Warrior',{'Brennor'}}, {'c-Mage',{}},
    {'r-Human',{'Alyth','Brennor'}}, {'r-Dwarf',{}},
    {'79-81',{'Alyth','Brennor'}}, {'81-90',{}},
    {'n-Alyth',{'Alyth'}}, {'z-Duskwood',{'Brennor'}},
}) do
    WhoFrameEditBox:SetText(case[1]); WhoFrameEditBox:SetFocus()
    WhoFrameEditBox:GetScript('OnEnterPressed')(WhoFrameEditBox); tick()
    local p=WhoFrame.ScrollBox:GetDataProvider()
    assert(p:GetSize()==#case[2], 'wrong original Who row count: '..case[1])
    for _,name in ipairs(case[2]) do
        local row=WhoFrame.ScrollBox:FindFrameByPredicate(function(_,d) return d.info and d.info.fullName==name end)
        assert(row and row:IsVisible(), 'missing visible Who row: '..name)
    end
end
