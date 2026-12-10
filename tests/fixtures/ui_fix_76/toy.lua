ToggleCollectionsJournal(3); tick()
local frame, button = EnumerateFrames()
while frame do
    if frame:IsVisible() and frame.itemID == id and frame:GetScript('OnEnter') == ToySpellButton_OnEnter then
        button = frame; break
    end
    frame = EnumerateFrames(frame)
end
assert(button)
ChatFrameUtil.OpenChat('', ChatFrame1); tick()
local edit = assert(ChatFrameUtil.GetActiveWindow())
SetModifiedClick('CHATLINK', 'SHIFT'); SetModifiedClick('SPLITSTACK', 'CTRL')
edit:SetText(''); A_Admin.SetShiftKeyDown(true)
assert(IsModifiedClick('CHATLINK')); button:Click('LeftButton'); A_Admin.SetShiftKeyDown(false); tick()
local link = edit:GetText(); assert(link == C_ToyBox.GetToyLink(id))
local tip = openLink(link)
local r,g,b = tip:GetLeftLine(1):GetTextColor()
local expected = format('ff%02x%02x%02x', math.floor(r*255+.5), math.floor(g*255+.5), math.floor(b*255+.5))
assert(expected == (quality == 1 and 'ffffffff' or 'ff1fff00'))
local actual = link:match('^|c(%x%x%x%x%x%x%x%x)')
-- Green catalogue colour is 30/255 or 31/255 depending on palette conversion.
assert(actual == expected or (quality == 2 and actual == 'ff1eff00'), 'toy link colour: '..tostring(actual))
