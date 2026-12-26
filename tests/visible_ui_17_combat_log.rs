#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/visible_ui_17.rs"]
mod shared;

#[test]
fn original_quick_filters_replay_only_distinct_matching_rows_once() {
    shared::startup().exec(QUICK_FILTERS).unwrap();
}

#[test]
#[cfg(feature = "retail-12-1-5")]
fn original_quick_filters_report_progress_using_matching_count() {
    shared::startup().exec(REFILTER_PROGRESS).unwrap();
}

#[test]
#[cfg(feature = "retail-12-1-5")]
fn tainted_aliases_cannot_call_secure_combat_log_members() {
    shared::startup().exec(COMBAT_LOG_RESTRICTIONS).unwrap();
}

#[test]
#[cfg(feature = "client-wowforever")]
fn original_combat_log_clear_removes_two_distinct_histories() {
    shared::startup().exec(CLEAR_HISTORY).unwrap();
}

#[cfg(feature = "client-wowforever")]
const CLEAR_HISTORY: &str = r#"
    assert(C_AddOns.IsAddOnLoaded('Blizzard_DeprecatedCombatLog'))
    assert(C_AddOns.IsAddOnLoaded('Blizzard_CombatLog'))
    local secure = __secureenv and __secureenv.C_CombatLogSecure or C_CombatLogSecure
    for _, row in ipairs({{100, 'First history'}, {200, 'Second history'}}) do
        A_Admin.SetCombatLogEntries({{row[1], 'SWING_DAMAGE', false}})
        ChatFrame2:AddMessage(row[2]); assert(ChatFrame2:GetNumMessages() > 0)
        assert(secure.GetEntryCount() == 1)
        CombatLogClearEntries()
        assert(secure.GetEntryCount() == 0 and ChatFrame2:GetNumMessages() == 0)
    end
"#;

#[test]
#[cfg(feature = "client-wowforever")]
fn original_combat_log_unit_colors_distinguish_shared_bits() {
    shared::startup().exec(UNIT_COLORS).unwrap();
}

#[cfg(feature = "client-wowforever")]
const UNIT_COLORS: &str = r#"
    assert(C_AddOns.IsAddOnLoaded('Blizzard_CombatLogBase'))
    local flags = Enum.CombatLogObject
    local shared = bit.bor(flags.AffiliationMine, flags.ReactionFriendly, flags.ControlPlayer)
    local player = bit.bor(shared, flags.TypePlayer)
    local pet = bit.bor(shared, flags.TypePet)
    local green = CreateColor(0, 1, 0, 1)
    local settings = {colors={unitColoring={[player]=green}}}
    assert(CombatLogUtil.GetColorByUnitType(player, settings) == green)
    assert(CombatLogUtil.GetColorByUnitType(pet, settings) ~= green)
"#;

#[cfg(feature = "retail-12-1-5")]
const REFILTER_PROGRESS: &str = r#"
    assert(C_AddOns.IsAddOnLoaded('Blizzard_CombatLogProcessor'))
    ChatFrame2Tab:Click()
    A_Admin.AdvanceTime(.6)
    local flags = Enum.CombatLogObject
    local own = bit.bor(flags.AffiliationMine, flags.ReactionFriendly, flags.ControlPlayer, flags.TypePlayer)
    local npc = bit.bor(flags.AffiliationOutsider, flags.ReactionHostile, flags.ControlNpc, flags.TypeNpc)
    local pg, pn = UnitGUID('player'), UnitName('player')
    local ogre = 'Creature-0-0-0-0-448-1'
    A_Admin.SetCombatLogEntries({
        {100,'SWING_DAMAGE',false,pg,pn,own,0,ogre,'Audit Ogre',npc,0,118,0,1,0,0,0,false,false,false,false},
        {101,'SWING_DAMAGE',false,pg,pn,own,0,ogre,'Audit Ogre',npc,0,72,0,1,0,0,0,false,false,false,false},
        {102,'SWING_DAMAGE',false,ogre,'Audit Ogre',npc,0,pg,pn,own,0,47,0,1,0,0,0,false,false,false,false},
    })
    local updates = {}
    EventRegistry:RegisterCallback('OnCombatLogRefilterUpdate', function(_, progress)
        updates[#updates + 1] = progress
    end, updates)
    for _, case in ipairs({{CombatLogQuickButtonFrameButton1, .5}, {CombatLogQuickButtonFrameButton2, 1}}) do
        updates = {}
        assert(case[1]:IsVisible())
        case[1]:Click()
        for i = 1, 6 do A_Admin.AdvanceTime(.15) end
        assert(updates[1] == case[2], ('first progress for %s: expected %s, got %s'):format(
            case[1]:GetText(), case[2], tostring(updates[1])))
    end
"#;

#[cfg(feature = "retail-12-1-5")]
const COMBAT_LOG_RESTRICTIONS: &str = r##"
    assert(C_AddOns.IsAddOnLoaded('Blizzard_CombatLogProcessor'))
    assert(rawget(_G, 'C_CombatLogSecure') == nil)
    local combat = __secureenv.C_CombatLogSecure
    local processor = __secureenv.CombatLogProcessor
    for _, input in ipairs({'SWING_DAMAGE', 'SWING_MISSED'}) do
        A_Admin.SetCombatLogEntries({{1, input}})
        processor:SetFilterSettings({settings = {}, filters = {{eventList = {[input] = true}}}})
        assert(combat.GetEntryCount() == 1 and combat.SeekToNewestEntry())
        local members = {
            {'AddEventFilter', 'OTHER'}, {'ClearEventFilters'}, {'CreateCombatLogMessage', 'unwanted', 1, 1, 1, 0},
            {'GetCurrentEntryInfo'}, {'GetCurrentEventInfo'}, {'GetEntryCount'},
            {'SeekToNewestEntry'}, {'SeekToPreviousEntry'}, {'ShouldShowCurrentEntry'},
        }
        local reports = {}
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('ADDON_ACTION_FORBIDDEN')
        listener:SetScript('OnEvent', function(_, _, source, name)
            if source == 'CombatLogFixture' then reports[#reports + 1] = name end
        end)
        for i, member in ipairs(members) do
            local alias = combat[member[1]]
            local function addon()
                return select('#', alias(unpack(member, 2)))
            end
            debug.setobjecttaint(addon, 'CombatLogFixture')
            local count = addon()
            assert(count == 0 and #reports == i, 'tainted call not refused: ' .. member[1])
        end
        listener:UnregisterEvent('ADDON_ACTION_FORBIDDEN')
        local _, event = combat.GetCurrentEntryInfo()
        assert(event == input, 'tainted calls changed the cursor')
        assert(combat.ShouldShowCurrentEntry(), 'tainted calls changed the filter')
    end
"##;

const QUICK_FILTERS: &str = r#"
assert(C_AddOns.IsAddOnLoaded('Blizzard_CombatLog'))
assert(C_AddOns.IsAddOnLoaded('Blizzard_CombatLogProcessor'))
local frame=ChatFrame2
ChatFrame2Tab:Click()
A_Admin.AdvanceTime(.6)
assert(frame:IsVisible())
local flags=Enum.CombatLogObject
local own=bit.bor(flags.AffiliationMine,flags.ReactionFriendly,flags.ControlPlayer,flags.TypePlayer)
local npc=bit.bor(flags.AffiliationOutsider,flags.ReactionHostile,flags.ControlNpc,flags.TypeNpc)
local pg,pn=UnitGUID('player'),UnitName('player')
local ogre='Creature-0-0-0-0-448-1'
A_Admin.SetCombatLogEntries({
    {100,'SWING_DAMAGE',false,pg,pn,own,0,ogre,'Audit Ogre',npc,0,118,0,1,0,0,0,false,false,false,false},
    {101,'SWING_DAMAGE',false,ogre,'Audit Ogre',npc,0,pg,pn,own,0,47,0,1,0,0,0,false,false,false,false},
})
local controls={
    {CombatLogQuickButtonFrameButton1,QUICKBUTTON_NAME_MY_ACTIONS,'118','47'},
    {CombatLogQuickButtonFrameButton2,QUICKBUTTON_NAME_ME,'47','118'},
}
for _, case in ipairs(controls) do
    local button=case[1]
    assert(button:IsVisible() and button:GetText()==case[2])
    button:Click()
    for i=1,6 do A_Admin.AdvanceTime(.15) end
    assert(frame:GetNumMessages()==1, case[2]..': got '..frame:GetNumMessages()..' rows')
    local text=assert(frame:GetMessageInfo(1))
    assert(text:find(case[3],1,true) and not text:find(case[4],1,true), text)
end
"#;
