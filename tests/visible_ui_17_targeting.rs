#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

prefork_full_ui_case! {
fn slash_targetenemy_cycles_both_directions(env: &WowLuaEnv) {
    run(env, r#"
    enemies()
    ClearTarget()
    select('/targetenemy false', 'enemy1')
    select('/targetenemy false', 'enemy2')
    select('/targetenemy false', 'enemy3')
    select('/targetenemy true', 'enemy2')
    select('/targetenemy true', 'enemy1')
    "#);
}
}

prefork_full_ui_case! {
fn slash_targetlastenemy_restores_distinct_hostiles(env: &WowLuaEnv) {
    run(env, r#"
    enemies()
    for _, hostile in ipairs({'enemy1','enemy2'}) do
        select('/targetexact '..hostile, hostile)
        select('/targetexact party1', 'party1')
        select('/targetexact party2', 'party2')
        select('/targetlastenemy false', hostile)
    end
    "#);
}
}

prefork_full_ui_case! {
fn slash_targetparty_cycles_distinct_members(env: &WowLuaEnv) {
    run(env, r#"
    ClearTarget()
    select('/targetparty false', 'party1')
    select('/targetparty false', 'party2')
    select('/targetparty true', 'party1')
    "#);
}
}

fn run(env: &WowLuaEnv, body: &str) {
    env.exec(&format!("{SETUP}\n{body}")).unwrap();
}

const SETUP: &str = r#"
local p=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if p then p:GetButton2():Click() end
assert(C_AddOns.IsAddOnLoaded('Blizzard_ChatFrameBase'))
A_Admin.SetManualClock(100)
A_Admin.SetPartySize(2)
A_Admin.SetPartyMember(1,'Thrynn',1,20)
A_Admin.SetPartyMember(2,'Alyth',2,21)
local function enemies()
    A_Admin.SetEnemyPool({name='Audit Ogre'},{name='Audit Gnoll'},{name='Audit Wolf'})
    assert(UnitGUID('enemy1')~=UnitGUID('enemy2') and UnitGUID('enemy2')~=UnitGUID('enemy3'))
end
local function select(command, token)
    ChatFrameUtil.OpenChat(command,ChatFrame1)
    local edit=assert(ChatFrameUtil.GetActiveWindow())
    assert(edit:IsVisible() and edit:GetText()==command)
    edit:GetScript('OnEnterPressed')(edit)
    A_Admin.AdvanceTime(.6)
    assert(UnitGUID('target')==assert(UnitGUID(token)),command..' failed to select '..token)
    assert(TargetFrame:IsVisible(), command..' did not show the target frame')
end
"#;
