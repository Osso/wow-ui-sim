local chat=ChatFrame1
local tip=ItemRefTooltip
local click=assert(chat:GetScript('OnHyperlinkClick'))
for _, case in ipairs({{1459,2},{10157,31}}) do
    local id, points=unpack(case)
    local text=assert(C_Spell.GetSpellLink(id))
    local rank=assert(C_Spell.GetSpellSubtext(id))
    local payload=assert(text:match('|H([^|]+)|h'))
    chat:AddMessage(text)
    tip:Hide(); tip:ClearHandlerInfo(); tip:ClearLines()
    click(chat,payload,text,'LeftButton'); A_Admin.AdvanceTime(.4)
    assert(tip:IsVisible() and tip:GetLeftLine(1):GetText()=='Arcane Intellect')
    local right=tip:GetRightLine(1)
    assert(not right or not right:GetText() or right:GetText()=='','unexpected rank text on right: '..rank)
    local found=false
    for i=1,tip:NumLines() do
        assert(tip:GetLeftLine(i):GetText() ~= rank, 'unexpected rank row')
        found=found or tip:GetLeftLine(i):GetText()==("Increases the target's Intellect by %d for 1 |4hour:hrs;."):format(points)
    end
    assert(found,'missing distinct rank description '..rank)
end
