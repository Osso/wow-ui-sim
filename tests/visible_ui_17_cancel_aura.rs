#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/visible_ui_17.rs"]
mod shared;

#[test]
fn original_buff_buttons_cancel_two_distinct_visible_auras() {
    shared::startup().exec(RIGHT_CLICK).unwrap();
}

#[test]
fn original_cancel_aura_slash_removes_by_id_and_name() {
    shared::startup().exec(SLASH).unwrap();
}

const RIGHT_CLICK: &str = r#"
assert(C_AddOns.IsAddOnLoaded('Blizzard_BuffFrame'))
A_Admin.ClearBuffs()
A_Admin.AddBuff(1459,'Arcane Intellect',135932,60,0)
A_Admin.AddBuff(21562,'Power Word: Fortitude',135987,120,0)
A_Admin.AdvanceTime(.6)
local function visibleBuff(id)
    for _, button in ipairs(BuffFrame.auraFrames) do
        if button:IsVisible() and button.auraType=='Buff' and button.buttonInfo then
            local data=C_UnitAuras.GetBuffDataByIndex('player',button.buttonInfo.index)
            if data and data.spellId==id then return button end
        end
    end
end
for _, pair in ipairs({{1459,21562},{21562}}) do
    local button=assert(visibleBuff(pair[1]),'missing visible buff '..pair[1])
    assert(button:IsEnabled())
    button:Click('RightButton')
    A_Admin.AdvanceTime(.6)
    assert(not visibleBuff(pair[1]) and not C_UnitAuras.GetPlayerAuraBySpellID(pair[1]))
    if pair[2] then assert(visibleBuff(pair[2]),'removed the other buff') end
end
"#;

const SLASH: &str = r#"
assert(C_AddOns.IsAddOnLoaded('Blizzard_ChatFrameBase'))
A_Admin.ClearBuffs()
A_Admin.AddBuff(1459,'Arcane Intellect',135932,60,0)
A_Admin.AddBuff(21562,'Power Word: Fortitude',135987,120,0)
A_Admin.AdvanceTime(.6)
for _, pair in ipairs({{'1459',1459,21562},{'Power Word: Fortitude',21562}}) do
    assert(C_UnitAuras.GetPlayerAuraBySpellID(pair[2]))
    local command='/cancelaura '..pair[1]
    ChatFrameUtil.OpenChat(command,ChatFrame1)
    A_Admin.AdvanceTime(.6)
    local edit=assert(ChatFrameUtil.GetActiveWindow())
    assert(edit:IsVisible() and edit:GetText()==command)
    edit:GetScript('OnEnterPressed')(edit)
    A_Admin.AdvanceTime(.6)
    assert(not C_UnitAuras.GetPlayerAuraBySpellID(pair[2]))
    if pair[3] then assert(C_UnitAuras.GetPlayerAuraBySpellID(pair[3])) end
end
"#;
