-- Camelot/SpellBook/Blizzard_SpellBookFrame.lua:115-128 builds one real tab per
-- skill line. The class table of build 70707 has no passive spell in a paladin
-- class tab; the passive Block (107) is on the General tab.
local book = PlayerSpellsFrame.SpellBookFrame
local skillLine = C_SpellBook.GetSpellBookSkillLineInfo(1)
assert(skillLine.name == "General")
book.CategoryTabSystem:GetTabButton(1):Click()
assert(book:GetTab() == 1)
for _, item in book.PagedSpellsFrame:EnumerateFrames() do
    if item:IsShown() and item.spellBookItemInfo and item.spellBookItemInfo.spellID == 107 then
        assert(item.spellBookItemInfo.isPassive and item.Button:IsShown())
        return
    end
end
error("Block must be visible on the General page")
