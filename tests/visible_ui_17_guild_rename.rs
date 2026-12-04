#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/visible_ui_17.rs"]
mod shared;

#[test]
fn original_guild_rename_checks_and_submits_the_confirmed_name() {
    let env = shared::startup();
    env.exec(RENAME).unwrap();
    let state = env.state();
    let sim = state.borrow();
    assert_eq!(sim.guild_rename_status.as_ref().unwrap().current_guild_money, 5_000_000.0);
}

const RENAME: &str = r#"
A_Admin.SetTarget('Guild Registrar',60,1,false)
A_Admin.SetGuildInfo('Vault Keepers','Guild Master',4)
A_Admin.SetGuildRenameStatus({isNameChangeEnabled=true,isPlayerGuildMaster=true,
    refundEligibleEndTime=0,nextRenameTime=0,renamePrice=5000000,refundAmount=0,
    currentGuildMoney=10000000,result=Enum.GuildErrorType.Success,oldGuildName='Vault Keepers',
    reservedName='',reservedNameExpirationTime=0})
A_Admin.OpenGuildRename()
A_Admin.AdvanceTime(.6)
assert(C_AddOns.IsAddOnLoaded('Blizzard_GuildRename'))
local frame=GuildRenameFrame
local box=frame.RenameFlow.NameBox
assert(box:IsVisible() and frame.ContextButton:IsVisible())
local function check(name,passed)
    box:SetText('')
    box:Insert(name)
    assert(box:GetText()==name,'name input mismatch')
    for i=1,5 do A_Admin.AdvanceTime(.4) end
    local checked,result=frame:GetNameCheckStatus()
    local expected=passed and Enum.GuildErrorType.Success or Enum.GuildErrorType.NameAlreadyExists
    assert(checked==name and result==expected,'missing or incorrect check reply for '..name)
    assert(frame:GetNameCheckPassed()==passed and frame.ContextButton:IsEnabled()==passed,name)
    assert(not frame.RenameFlow.Spinner:IsShown(),'name check did not finish')
end
check('Vault Keepers',false)
check('Audit Guild',true)
frame.ContextButton:Click()
local dialog=assert(StaticPopup_FindVisible('CONFIRM_PURCHASE_GUILD_RENAME'))
assert(dialog.data.desiredName=='Audit Guild')
dialog:GetButton2():Click()
assert(GetGuildInfo('player')=='Vault Keepers')
check('Audit Vanguard',true)
frame.ContextButton:Click()
dialog=assert(StaticPopup_FindVisible('CONFIRM_PURCHASE_GUILD_RENAME'))
assert(dialog.data.desiredName=='Audit Vanguard')
dialog:GetButton1():Click()
A_Admin.AdvanceTime(.6)
assert(not dialog:IsShown() and not frame:IsVisible())
assert(GetGuildInfo('player')=='Audit Vanguard')
"#;
