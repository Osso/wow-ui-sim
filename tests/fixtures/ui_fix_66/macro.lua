SetCVar('UberTooltips', 1)
local castSpell = assert(C_Spell.GetSpellInfo(castID))
local tipSpell = assert(C_Spell.GetSpellInfo(tooltipID))
-- A macro tooltip finds only known spells (clean room answer 241 section 4), and a slot casts
-- only a known spell (answer 287).
A_Admin.LearnSpell(tooltipID)
A_Admin.LearnSpell(castID)
local body = '#showtooltip '..tipSpell.name..'\n/cast '..castSpell.name
local macro = CreateMacro('AuditPlacedCast', tipSpell.iconID, body, false)
local button = ActionButton1
local bar = PlayerCastingBarFrame
local function click()
    assert(button:IsVisible() and button:IsEnabled() and button:GetAttribute('type') == 'action')
    local onClick = assert(button:GetScript('OnClick'))
    onClick(button, 'LeftButton', true)
    onClick(button, 'LeftButton', false)
    tick(.25)
end

local starts = {}
local watcher = CreateFrame('Frame')
watcher:RegisterUnitEvent('UNIT_SPELLCAST_START', 'player')
watcher:SetScript('OnEvent', function(_, _, _, _, spellID) starts[#starts + 1] = spellID end)
local function checkCast(route)
    click()
    assert(UnitCastingInfo('player') == castSpell.name, route..' did not cast '..castSpell.name)
    assert(#starts == 1 and starts[1] == castID, route..' did not start the selected cast once')
    assert(bar:IsVisible() and bar.Text:GetText() == castSpell.name, route..' did not update the original cast bar')
end

A_Admin.SetActionSlot(1, castID)
tick()
assert(GetActionInfo(1) == 'spell')
checkCast('direct spell control')
SpellStopCasting()
starts = {}
assert(not UnitCastingInfo('player'))

PickupMacro(macro)
assert(GetCursorInfo() == 'macro')
button:GetScript('OnReceiveDrag')(button)
tick()
assert(GetActionInfo(1) == 'macro' and button.icon:IsVisible())
GameTooltip:Hide()
GameTooltip:ClearHandlerInfo()
GameTooltip:ClearLines()
A_Admin.SetMouseOverFrame(button)
button:GetScript('OnEnter')(button, true)
tick()
assert(GameTooltip:IsVisible() and GameTooltip:GetLeftLine(1):GetText() == tipSpell.name, 'macro hover must still show '..tipSpell.name)
button:GetScript('OnLeave')(button)
checkCast('placed macro')
