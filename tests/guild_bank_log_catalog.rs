#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::{screen::ScreenKind, startup::fire_startup_events_for_screen};

const CASE: &str = r#"
    A_Admin.SetGuildInfo('Vault Keepers','Banker',12)
    A_Admin.AddGuildBankTab('General','Interface\\Icons\\INV_Misc_QuestionMark',true,true,-1,-1,false)
    A_Admin.SetGuildBankMoney(500000)
    A_Admin.SetGuildBankLogs([[{"items":{"1":[{"action":"deposit","name":"Alice","itemLink":"|Hitem:6948|h[Hearthstone]|h","count":2,"elapsed":[0,0,1,0]}]},"money":[{"action":"deposit","name":"Bob","amount":12345,"elapsed":[0,0,0,2]}]}]])
    A_Admin.OpenGuildBank()
    assert(GuildBankFrame:IsShown())
    assert(GetNumGuildBankTransactions(1)==1 and GetNumGuildBankTransactions(2)==0)
    local action,name,item,count,fromTab,toTab,year,month,day,hour=GetGuildBankTransaction(1,1)
    assert(action=='deposit' and name=='Alice' and item:find('Hearthstone',1,true) and count==2 and day==1)
    GuildBankFrameTab2:Click()
    local messages=GuildBankFrame.Log.MessageFrame
    assert(messages:GetNumMessages()==1 and messages:GetMessageInfo(1):find('Alice',1,true))
    GuildBankFrameTab3:Click()
    assert(GetNumGuildBankMoneyTransactions()==1)
    local moneyAction,moneyName,amount=GetGuildBankMoneyTransaction(1)
    assert(moneyAction=='deposit' and moneyName=='Bob' and amount==12345)
    assert(messages:GetNumMessages()==1 and messages:GetMessageInfo(1):find('Bob',1,true))
    A_Admin.SetGuildBankLogs([[{"items":{"1":[{"action":"withdraw","name":"Cara","itemLink":"|Hitem:6948|h[Hearthstone]|h","count":1,"elapsed":[0,0,0,1]},{"action":"deposit","name":"Dana","itemLink":"|Hitem:6948|h[Hearthstone]|h","count":3,"elapsed":[0,0,0,0]}]},"money":[{"action":"withdraw","name":"Eve","amount":98765,"elapsed":[0,0,0,1]}]}]])
    QueryGuildBankLog(MAX_GUILDBANK_TABS+1)
    assert(messages:GetNumMessages()==1 and messages:GetMessageInfo(1):find('Eve',1,true))
    assert(select(3,GetGuildBankMoneyTransaction(1))==98765)
    GuildBankFrameTab2:Click()
    assert(GetNumGuildBankTransactions(1)==2 and select(2,GetGuildBankTransaction(1,2))=='Dana')
    assert(messages:GetNumMessages()==2 and messages:GetMessageInfo(2):find('Dana',1,true))
    SetGuildBankText(1,'First notice')
    GuildBankFrameTab4:Click()
    assert(GuildBankFrame.Info.ScrollFrame.EditBox:GetText()=='First notice')
    SetGuildBankText(1,'Updated notice')
    QueryGuildBankText(1)
    assert(GuildBankFrame.Info.ScrollFrame.EditBox:GetText()=='Updated notice')
"#;

#[test]
fn guild_bank_history_and_text_drive_original_tabs() {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    fire_startup_events_for_screen(&env, ScreenKind::Game);
    env.exec(CASE).unwrap();
}
