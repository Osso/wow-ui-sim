#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/visible_ui_17.rs"]
mod shared;

#[test]
fn original_quick_filters_replay_only_distinct_matching_rows_once() {
    shared::startup().exec(QUICK_FILTERS).unwrap();
}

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
