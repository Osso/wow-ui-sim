#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/visible_ui_17.rs"]
mod shared;

#[test]
fn slash_targetenemy_cycles_both_directions() {
    run(r#"
    enemies()
    ClearTarget()
    select('/targetenemy false', 'enemy1')
    select('/targetenemy false', 'enemy2')
    select('/targetenemy false', 'enemy3')
    select('/targetenemy true', 'enemy2')
    select('/targetenemy true', 'enemy1')
    "#);
}

#[test]
fn slash_targetlastenemy_restores_distinct_hostiles() {
    run(r#"
    enemies()
    for _, hostile in ipairs({'enemy1','enemy2'}) do
        select('/targetexact '..hostile, hostile)
        select('/targetexact party1', 'party1')
        select('/targetexact party2', 'party2')
        select('/targetlastenemy false', hostile)
    end
    "#);
}

#[test]
fn slash_targetparty_cycles_distinct_members() {
    run(r#"
    ClearTarget()
    select('/targetparty false', 'party2')
    select('/targetparty false', 'party1')
    select('/targetparty true', 'party2')
    "#);
}

fn run(body: &str) {
    shared::startup().exec(&format!("{SETUP}\n{body}")).unwrap();
}

const SETUP: &str = r#"
assert(C_AddOns.IsAddOnLoaded('Blizzard_ChatFrameBase'))
A_Admin.SetPartySize(2)
A_Admin.SetPartyMember(1,'Thrynn',1,20)
A_Admin.SetPartyMember(2,'Alyth',2,21)
local enemyGUIDs={}
local function submit(command)
    ChatFrameUtil.OpenChat(command,ChatFrame1)
    A_Admin.AdvanceTime(.6)
    local edit=assert(ChatFrameUtil.GetActiveWindow())
    assert(edit:IsVisible() and edit:GetText()==command)
    edit:GetScript('OnEnterPressed')(edit)
    A_Admin.AdvanceTime(.6)
end
local function enemies()
    A_Admin.SetEnemyPool({name='Audit Ogre'},{name='Audit Gnoll'},{name='Audit Wolf'})
    for _, token in ipairs({'enemy1','enemy2','enemy3'}) do
        submit('/targetexact '..token)
        enemyGUIDs[token]=assert(UnitGUID('target'))
    end
    assert(enemyGUIDs.enemy1~=enemyGUIDs.enemy2 and enemyGUIDs.enemy2~=enemyGUIDs.enemy3)
end
local function select(command, token)
    submit(command)
    local expected=enemyGUIDs[token] or assert(UnitGUID(token))
    assert(UnitGUID('target')==expected,command..' failed to select '..token)
    assert(TargetFrame:IsVisible(), command..' did not show the target frame')
end
"#;
