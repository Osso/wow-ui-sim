local name = assert(C_Spell.GetSpellName(id))
local other = id == 116 and 133 or 116
SetCVar('UberTooltips', 1); SetCVar('countdownForCooldowns', 1)
local icon = C_Spell.GetSpellTexture(id)
-- A macro finds only known spells (clean room answer 241 section 4).
A_Admin.LearnSpell(id); A_Admin.LearnSpell(other)
C_Spell.PickupSpell(id); PlaceAction(1); ClearCursor()
local function place(slot, label, body)
    local macro = CreateMacro(label, icon, body)
    PickupMacro(macro); PlaceAction(slot); ClearCursor()
    A_Admin.FireEvent('ACTIONBAR_SLOT_CHANGED', slot)
end
place(2, 'Audit explicit', '#showtooltip '..name..'\n/cast '..name)
place(3, 'Audit other', '#showtooltip '..C_Spell.GetSpellName(other)..'\n/cast '..C_Spell.GetSpellName(other))
place(4, 'Audit nonspell', '/say hello')
A_Admin.FireEvent('ACTIONBAR_SLOT_CHANGED', 1)
tick()
local a, b, c, d = ActionButton1, ActionButton2, ActionButton3, ActionButton4
local function refresh()
    A_Admin.FireEvent('ACTIONBAR_UPDATE_COOLDOWN'); A_Admin.FireEvent('SPELL_UPDATE_COOLDOWN')
    tick()
    for _, button in ipairs({a,b,c,d}) do
        assert(button:IsVisible(), 'hidden slot '..button.action); ActionButton_UpdateCooldown(button)
    end
    tick()
end
local function inactive(button)
    assert(not button.cooldown:IsShown(), 'unexpected active cooldown on slot '..button.action)
end
A_Admin.SetSpellCooldown(id, duration)
if id == 133 then A_Admin.SetSpellCooldown(343194, 23) end
refresh()
assert(a.icon:GetTexture() == b.icon:GetTexture(), 'icons differ')
local start, elapsed = a.cooldown:GetCooldownTimes()
assert(a.cooldown:IsShown() and start > 0 and elapsed == duration * 1000, 'direct cooldown: '..start..' / '..elapsed)
local bs, bd = b.cooldown:GetCooldownTimes()
assert(b.cooldown:IsShown() and bs == start and bd == elapsed, 'macro cooldown missing for '..name)
inactive(c); inactive(d)
A_Admin.AdvanceTime(duration + 1); refresh(); inactive(a); inactive(b)
