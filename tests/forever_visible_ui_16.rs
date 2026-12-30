#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn startup() -> WowLuaEnv {
    startup_with(|_| {})
}

fn startup_with(prepare: impl FnOnce(&WowLuaEnv)) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    prepare(&env);
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec("local p=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if p then p:GetButton2():Click() end; A_Admin.SetManualClock(100)").unwrap();
    env
}

#[test]
fn original_general_formats_distinct_incoming_chat_lines() {
    startup().exec(CHAT).unwrap();
}

const CHAT: &str = r#"
-- The native popout-only setting deliberately suppresses whispers in General.
SetCVar('whisperMode','inline'); assert(GetCVar('whisperMode')=='inline')
local f=ChatFrame1
assert(f:ContainsMessageGroup('SAY') and f:ContainsMessageGroup('WHISPER'), 'General routing')
assert(f:IsEventRegistered('CHAT_MSG_SAY') and f:IsEventRegistered('CHAT_MSG_WHISPER'), 'General event routing')
assert(not ChatFrame2:ContainsMessageGroup('SAY') and not ChatFrame2:ContainsMessageGroup('WHISPER'), 'Combat Log routing')
A_Admin.SetPartySize(1); A_Admin.SetPartyMember(1,'Thrynn',1,20); A_Admin.AdvanceTime(.6)
local name,guid=UnitName('party1'),UnitGUID('party1')
assert(name=='Thrynn' and guid, 'supplied sender identity')
local function receive(event, text, id)
    local before=f:GetNumMessages()
    A_Admin.FireEvent(event,text,name,'','','','',0,0,'',0,id,guid,0,false,false,false,false,{userID=0})
    A_Admin.AdvanceTime(.6)
    assert(f:GetNumMessages()==before+1, 'incoming line '..id..' count '..before..' -> '..f:GetNumMessages())
    return f:GetMessageInfo(before+1)
end
local text='Audit message from party member'
local message=receive('CHAT_MSG_SAY',text,321)
assert(message~=text and message:find(text,1,true) and message:find(name,1,true),message)
local whisper='Audit whisper from party member'
message=receive('CHAT_MSG_WHISPER',whisper,322)
assert(message~=whisper and message:find(whisper,1,true) and message:find(name,1,true),message)
A_Admin.SetChatLineCensored(323,true)
assert(receive('CHAT_MSG_SAY','[censored]',323)=='[censored]', 'censored line is unformatted')
A_Admin.SetChatLineCensored(323,false)
assert(receive('CHAT_MSG_SAY','Approved',323):find(name,1,true), 'approved line is formatted')
"#;

#[test]
fn original_instance_lock_buttons_record_distinct_responses() {
    let env = startup();
    for (button, accept) in [(1, true), (2, false)] {
        env.exec(&format!("local button={button}\n{LOCK}")).unwrap();
        assert_eq!(
            env.state()
                .borrow()
                .interaction_dialogs
                .timers
                .instance_lock_response,
            Some(accept)
        );
    }
}

const LOCK: &str = r#"
A_Admin.SetInstanceInfo('Molten Core','raid',9,40)
A_Admin.SetInInstance(true)
A_Admin.SetInstanceLock(60,false,true,{{name='Lucifron',killed=true},{name='Magmadar',killed=false},{name='Gehennas',killed=true}})
A_Admin.AdvanceTime(.6)
local q=StaticPopup_FindVisible('INSTANCE_LOCK')
assert(q and q:IsVisible() and q:GetButton1():IsEnabled() and q:GetButton2():IsEnabled())
assert(q.data.encountersComplete==2 and q.data.encountersTotal==3)
q:GetButton(button):Click(); A_Admin.AdvanceTime(.6)
assert(not StaticPopup_FindVisible('INSTANCE_LOCK'))
assert(GetInstanceLockTimeRemaining()==0 and select(3,GetInstanceLockTimeRemaining())==0)
"#;

#[test]
fn original_guild_bank_purchases_tabs_from_guild_funds() {
    let env = startup();
    env.exec(BANK).unwrap();
    env.exec(BUY).unwrap();
}

const BANK: &str = r#"
A_Admin.SetGuildInfo('Vault Keepers','Guild Master',4)
A_Admin.SetGuildRoster(string.format([[ [{"name":"%s","guid":"%s","rankIndex":1,"online":true}] ]],UnitName('player'),UnitGUID('player')))
A_Admin.SetGuildBankRankPermissions(1,-1,{7,7,7,7,7,7},{10,10,10,10,10,10},true)
A_Admin.AddGuildBankTab('General','Interface\\Icons\\INV_Misc_Bag_10',true,true,-1,-1,false)
A_Admin.AddGuildBankTab('Supplies','Interface\\Icons\\INV_Misc_Bag_10',true,true,-1,-1,false)
A_Admin.SetMoney(1000000)
A_Admin.SetGuildBankMoney(100000)
A_Admin.OpenGuildBank(); A_Admin.AdvanceTime(.6)
assert(GuildBankFrame:IsVisible() and IsGuildLeader())
"#;

const BUY: &str = r#"
local f=GuildBankFrame
for _,cost in ipairs({25000,40000}) do
    local count,funds=GetNumGuildBankTabs(),GetGuildBankMoney()
    A_Admin.SetGuildBankTabCost(cost)
    local t=f.BankTabs[count+1].Button
    assert(t:IsVisible() and t:IsEnabled()); t:Click()
    local b=f.BuyInfo.PurchaseButton
    assert(b:IsVisible() and b:IsEnabled()); b:Click()
    local q=StaticPopup_FindVisible('CONFIRM_BUY_GUILDBANK_TAB')
    assert(q and q:IsVisible()); q:GetButton2():Click()
    assert(GetNumGuildBankTabs()==count and GetGuildBankMoney()==funds)
    b:Click(); q=StaticPopup_FindVisible('CONFIRM_BUY_GUILDBANK_TAB'); assert(q)
    q:GetButton1():Click(); A_Admin.AdvanceTime(.6)
    assert(not StaticPopup_FindVisible('CONFIRM_BUY_GUILDBANK_TAB'))
    assert(GetNumGuildBankTabs()==count+1 and GetGuildBankMoney()==funds-cost and GetMoney()==1000000)
    assert(f.BankTabs[count+1].Button:IsVisible() and f.BankTabs[count+2].Button:IsVisible())
end
f.BankTabs[GetNumGuildBankTabs()+1].Button:Click()
assert(not f.BuyInfo.PurchaseButton:IsEnabled())
"#;

#[test]
fn original_guild_bank_edits_two_distinct_tabs() {
    let env = startup();
    env.exec(BANK).unwrap();
    env.exec(RENAME).unwrap();
}

const RENAME: &str = r#"
local f=GuildBankFrame
for i,name in ipairs({'Audit Supplies','Audit Armor'}) do
    local t=f.BankTabs[i].Button
    assert(t:IsVisible()); t:Click('RightButton'); A_Admin.AdvanceTime(.6)
    local popup=GuildBankPopupFrame
    assert(popup:IsVisible())
    local b=popup.BorderBox
    assert(b.IconSelectorEditBox:GetText()==GetGuildBankTabInfo(i))
    b.IconSelectorEditBox:SetText(name)
    assert(b.OkayButton:IsVisible() and b.OkayButton:IsEnabled())
    b.OkayButton:Click(); A_Admin.AdvanceTime(.6)
    assert(not popup:IsVisible() and GetGuildBankTabInfo(i)==name)
    assert(f.TabTitle:IsVisible() and f.TabTitle:GetText():find(name,1,true))
end
assert(GetGuildBankTabInfo(1)=='Audit Supplies' and GetGuildBankTabInfo(2)=='Audit Armor')
"#;

#[test]
#[cfg(feature = "client-wowforever")]
fn original_gamepad_delete_removes_only_selected_owned_stack() {
    startup_with(crate::common::start_in_gamepad_style)
        .exec(DELETE)
        .unwrap();
}

#[cfg(feature = "client-wowforever")]
const DELETE: &str = r#"
A_Admin.ClearBags(); A_Admin.AddBagItem(0,5,2840,3); A_Admin.AddBagItem(0,6,2840,5)
A_Admin.AdvanceTime(.6)
OpenBackpack(); A_Admin.AdvanceTime(.6)
assert(InputUtil.IsGamepadUIEnabled())
for _,slot in ipairs({5,6}) do
    local guid=C_Item.GetItemGUID({bagID=0,slotIndex=slot})
    local count=C_Container.GetContainerItemInfo(0,slot).stackCount
    assert(count==(slot==5 and 3 or 5) and C_Item.IsItemGUIDInInventory(guid))
    A_Admin.FireEvent('DELETE_ITEM_CONFIRM','Copper Bar',1,count,0,guid)
    A_Admin.AdvanceTime(.6)
    local d=StaticPopup_FindVisible('DELETE_ITEM'); assert(d and d:IsVisible())
    d:GetButton2():Click(); assert(C_Item.IsItemGUIDInInventory(guid))
    A_Admin.FireEvent('DELETE_ITEM_CONFIRM','Copper Bar',1,count,0,guid)
    A_Admin.AdvanceTime(.6)
    d=StaticPopup_FindVisible('DELETE_ITEM'); assert(d and d:IsVisible())
    d:GetButton1():Click(); A_Admin.AdvanceTime(.6)
    assert(not StaticPopup_FindVisible('DELETE_ITEM'))
    assert(not C_Item.IsItemGUIDInInventory(guid) and not C_Container.GetContainerItemID(0,slot))
    if slot==5 then assert(C_Container.GetContainerItemInfo(0,6).stackCount==5) end
end
"#;

fn slash_fixture(env: &WowLuaEnv, fixture: &str) {
    env.exec(&format!(
        "{}\n{}",
        include_str!("fixtures/retail_visible_ui_19/common.lua")
            .replace("A_Admin.SetManualClock(100)", ""),
        fixture
    ))
    .unwrap();
}

#[test]
fn original_guild_info_reports_two_supplied_guilds() {
    slash_fixture(
        &startup(),
        include_str!("fixtures/retail_visible_ui_19/guild_info.lua"),
    );
}

#[test]
fn original_owner_reports_two_joined_channel_owners() {
    let env = startup();
    env.exec("JoinChannelByName('AuditLounge'); JoinChannelByName('OtherLounge')")
        .unwrap();
    for (channel, owner) in [
        ("AuditLounge", "Audit Leader"),
        ("OtherLounge", "Other Leader"),
    ] {
        env.state()
            .borrow_mut()
            .chat_channels
            .iter_mut()
            .find(|entry| entry.name == channel)
            .unwrap()
            .owner = Some(owner.into());
    }
    slash_fixture(
        &env,
        include_str!("fixtures/retail_visible_ui_19/channel_owner.lua"),
    );
}

#[test]
fn original_logging_commands_toggle_both_logs_independently() {
    slash_fixture(
        &startup(),
        r#"
for _,case in ipairs({{'/chatlog',LoggingChat,CHATLOGENABLED,CHATLOGDISABLED}, {'/combatlog',LoggingCombat,COMBATLOGENABLED,COMBATLOGDISABLED}}) do
    local command,query,enabled,disabled=unpack(case)
    assert(query()==false)
    send(command)
    assert(query()==true and ChatFrame1:GetMessageInfo(ChatFrame1:GetNumMessages())==enabled)
    send(command)
    assert(query()==false and ChatFrame1:GetMessageInfo(ChatFrame1:GetNumMessages())==disabled)
end
"#,
    );
}

#[test]
fn original_bank_split_moves_two_distinct_partial_stacks() {
    let env = startup();
    env.exec("SetModifiedClick('EXPANDITEM','ALT'); SetModifiedClick('CHATLINK','CTRL'); SetModifiedClick('SPLITSTACK','SHIFT')").unwrap();
    env.exec(
        &include_str!("fixtures/retail_visible_ui_18/guild_split.lua")
            .replace("A_Admin.SetManualClock(100);", ""),
    )
    .unwrap();
}

#[test]
fn original_bank_deposit_refreshes_the_visible_gold_balance() {
    let env = startup();
    env.exec(BANK).unwrap();
    env.exec(
        r#"
A_Admin.SetGuildBankMoney(250000); A_Admin.SetMoney(100000)
local f, gold = GuildBankFrame, GuildBankMoneyFrameGoldButton
local function confirm(amount, accept)
    assert(f.DepositButton:IsVisible() and f.DepositButton:IsEnabled())
    f.DepositButton:Click(); A_Admin.AdvanceTime(.4)
    local dlg=assert(StaticPopup_FindVisible('GUILDBANK_DEPOSIT'))
    MoneyInputFrame_SetCopper(dlg.MoneyInputFrame, amount)
    A_Admin.AdvanceTime(.4)
    local b=accept and dlg:GetButton1() or dlg:GetButton2()
    assert(b:IsEnabled()); b:Click(); A_Admin.AdvanceTime(.4)
    assert(not dlg:IsVisible())
end
assert(gold:IsVisible() and tonumber(gold:GetText())==25)
confirm(10000, false)
assert(GetMoney()==100000 and GetGuildBankMoney()==250000 and tonumber(gold:GetText())==25)
confirm(10000, true)
assert(GetMoney()==90000 and GetGuildBankMoney()==260000 and tonumber(gold:GetText())==26)
confirm(20000, true)
assert(GetMoney()==70000 and GetGuildBankMoney()==280000 and tonumber(gold:GetText())==28)
"#,
    )
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_maintank_command_assigns_two_distinct_raid_members() {
    slash_fixture(
        &startup(),
        r#"
A_Admin.SetPartySize(2); A_Admin.SetPartyMember(1,"Thrynn",1,20); A_Admin.SetPartyMember(2,"Branna",2,20); C_PartyInfo.ConvertToRaid(); tick()
assert(IsInRaid() and UnitIsGroupLeader('player'))
assert(UnitName('party1')~=UnitName('party2'))
for i=1,2 do
    local unit='party'..i
    assert(not GetPartyAssignment('MAINTANK',unit))
    send('/maintank '..unit)
    assert(GetPartyAssignment('MAINTANK',unit) and GetPartyAssignment('MAINTANK','raid'..(i+1)))
    assert(not GetPartyAssignment('MAINASSIST',unit))
end
"#,
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_saved_equipment_rows_draw_above_the_right_pane_background() {
    use sim_gui::iced_app::{RegistryQuadBatchParams, build_quad_batch_for_registry};
    let env = startup();
    env.exec(include_str!(
        "fixtures/forever_visible_ui_19/equipment_rows.lua"
    ))
    .unwrap();
    let points: Vec<(f32, f32)> = ["Audit Gear", "Audit Travel"]
        .iter()
        .map(|name| {
            env.eval(&format!("return AuditEquipmentIconPoint('{name}')"))
                .unwrap()
        })
        .collect();
    let mut state = env.state().borrow_mut();
    state.ensure_layout_rects();
    let buckets = state.get_strata_buckets().unwrap().clone();
    let batch = build_quad_batch_for_registry(RegistryQuadBatchParams::new(
        &state.widgets,
        (1600.0, 1200.0),
        &buckets,
    ));
    for point in points {
        let background = last_covering_texture(&batch, point, "paperdollinfopart2c60");
        let icon = last_covering_texture(&batch, point, "inv_misc_questionmark");
        assert!(
            background < icon,
            "saved-set icon must appear above the right-pane texture at {point:?}: {background} >= {icon}"
        );
    }
}

#[cfg(feature = "client-wowforever")]
fn last_covering_texture(
    batch: &wow_ui_sim::render::QuadBatch,
    (x, y): (f32, f32),
    path: &str,
) -> u32 {
    batch
        .texture_requests
        .iter()
        .filter(|r| r.path.to_ascii_lowercase().contains(path))
        .filter(|r| {
            let vertices = &batch.vertices
                [r.vertex_start as usize..(r.vertex_start + r.vertex_count) as usize];
            let bounds = vertices.iter().fold(
                (
                    f32::INFINITY,
                    f32::INFINITY,
                    f32::NEG_INFINITY,
                    f32::NEG_INFINITY,
                ),
                |(l, t, r, b), v| {
                    (
                        l.min(v.position[0]),
                        t.min(v.position[1]),
                        r.max(v.position[0]),
                        b.max(v.position[1]),
                    )
                },
            );
            x > bounds.0 && x < bounds.2 && y > bounds.1 && y < bounds.3
        })
        .map(|r| r.vertex_start)
        .max()
        .unwrap_or_else(|| panic!("missing rendered {path} at ({x},{y})"))
}

#[test]
fn original_reset_instances_confirmation_records_only_acceptance() {
    let env = startup();
    for (confirm, expected) in [(false, 0), (true, 1)] {
        env.exec(&format!(
            "local confirm={}\n{}{}",
            confirm,
            include_str!("fixtures/forever_visible_ui_20/menu.lua"),
            include_str!("fixtures/forever_visible_ui_20/reset.lua")
        ))
        .unwrap();
        assert_eq!(env.state().borrow().world.instance_reset_requests, expected);
    }
}

#[test]
fn original_toy_favorite_menu_refreshes_both_star_states() {
    let env = startup();
    crate::common::collection_rows::supply_toys(&env);
    env.exec(concat!(
        include_str!("fixtures/forever_visible_ui_20/menu.lua"),
        include_str!("fixtures/forever_visible_ui_20/toy.lua"),
    ))
    .unwrap();
}

#[test]
fn original_mount_modified_click_inserts_two_distinct_links() {
    startup()
        .exec(include_str!("fixtures/forever_visible_ui_20/mount.lua"))
        .unwrap();
}

#[cfg(feature = "client-wowforever")]
fn companion_fixture(route: &str) {
    startup()
        .exec(&format!(
            "{}\n{}",
            include_str!("fixtures/forever_visible_ui_21/common.lua"),
            route
        ))
        .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_named_companion_slash_summons_two_pets() {
    companion_fixture(include_str!("fixtures/forever_visible_ui_21/named.lua"));
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_companion_row_and_icon_insert_distinct_links() {
    companion_fixture(include_str!("fixtures/forever_visible_ui_21/link.lua"));
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_random_companion_slash_selects_owned_and_favorite_pets() {
    companion_fixture(include_str!("fixtures/forever_visible_ui_21/random.lua"));
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_targetraid_cycles_two_members() {
    startup()
        .exec(concat!(
            include_str!("fixtures/forever_visible_ui_22/chat.lua"),
            include_str!("fixtures/forever_visible_ui_22/raid.lua"),
        ))
        .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_usetoy_submits_two_owned_names() {
    let env = startup();
    crate::common::collection_rows::supply_toys(&env);
    env.exec(concat!(
        include_str!("fixtures/forever_visible_ui_22/chat.lua"),
        include_str!("fixtures/forever_visible_ui_22/toy.lua"),
    ))
    .unwrap();
    for id in [18660, 18639] {
        env.exec(&format!("AuditUseToy({id})")).unwrap();
        assert_eq!(env.state().borrow().world.last_toy_use_request, Some(id));
    }
    env.state()
        .borrow_mut()
        .world
        .toys
        .iter_mut()
        .find(|toy| toy.item_id == 18660)
        .unwrap()
        .is_usable = false;
    env.exec("AuditTryToy('World Enlarger'); AuditTryToy('Missing Audit Toy')")
        .unwrap();
    assert_eq!(env.state().borrow().world.last_toy_use_request, Some(18639));
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_equipment_click_opens_two_socketed_items() {
    let env = startup();
    // The Forever client table has no item with sockets.
    for id in [2933, 18404] {
        let item = wow_ui_sim::items::ItemInfo {
            socket_types: [7, 0, 0],
            ..wow_ui_sim::items::get_item(id).unwrap().clone()
        };
        env.state().borrow_mut().item_overrides.insert(id, item);
    }
    env.exec(concat!(
        "local auditForever = true\n",
        include_str!("fixtures/forever_visible_ui_22/socket.lua")
    ))
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_trade_cancel_restores_cursor_money() {
    startup().exec(TRADE_MONEY_CANCEL).unwrap();
}

#[cfg(feature = "client-wowforever")]
const TRADE_MONEY_CANCEL: &str = r#"
for _, amount in ipairs({12345, 23456}) do
    A_Admin.SetMoney(100000)
    A_Admin.RequestTrade('Audit Partner')
    assert(StaticPopup_FindVisible('TRADE')):GetButton1():Click()
    A_Admin.AdvanceTime(.6)
    assert(TradeFrame:IsVisible() and TradeFrameCancelButton:IsVisible())
    PickupPlayerMoney(amount)
    assert(GetCursorMoney()==amount and GetMoney()==100000-amount)
    TradeFrame:GetScript('OnMouseUp')(TradeFrame,'LeftButton')
    A_Admin.AdvanceTime(.6)
    assert(GetCursorMoney()==0 and GetPlayerTradeMoney()==amount)
    assert(GetMoney()==100000-amount, 'deposit must remain in trade custody')
    local input = MoneyInputFrame_GetCopper(TradePlayerInputMoneyFrame)
    TradeFrameCancelButton:Click(); A_Admin.AdvanceTime(.6)
    assert(not TradeFrame:IsVisible() and GetPlayerTradeMoney()==0)
    assert(GetMoney()==100000, 'cancel must return deposited copper: '..GetMoney())
    assert(input==amount, 'original money input must reflect deposit: '..input)
    A_Admin.RequestTrade('Audit Partner')
    assert(StaticPopup_FindVisible('TRADE')):GetButton1():Click()
    A_Admin.AdvanceTime(.6)
    MoneyInputFrame_SetCopper(TradePlayerInputMoneyFrame, amount)
    A_Admin.AdvanceTime(.6)
    assert(GetPlayerTradeMoney()==amount and GetMoney()==100000, 'typed offer must not debit the wallet')
    TradeFrameCancelButton:Click(); A_Admin.AdvanceTime(.6)
    assert(not TradeFrame:IsVisible() and GetMoney()==100000)
end
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn original_learned_recipe_rows_insert_distinct_chat_links() {
    let env = startup();
    env.exec(include_str!("fixtures/recipe_list_rows.lua"))
        .unwrap();
    env.exec(RECIPE_CHAT_LINKS).unwrap();
}

#[cfg(feature = "client-wowforever")]
const RECIPE_CHAT_LINKS: &str = r#"
A_Admin.AddBagItem(0,5,2840,20)
OpenProfessionUIToSkillLine(164); A_Admin.AdvanceTime(.6)
local page=ProfessionsFrame.CraftingPage
assert(page:IsVisible())
SetModifiedClick('CHATLINK','SHIFT'); SetModifiedClick('EXPANDITEM','ALT')
for _, recipe in ipairs({{2662,'Copper Chain Pants'}, {2660,'Rough Sharpening Stone'}}) do
    local row=assert(recipeListRows(recipe[2])[1], 'original visible recipe row '..recipe[2])
    row:Click('LeftButton'); A_Admin.AdvanceTime(.4)
    local selected=page.SchematicForm:GetRecipeInfo()
    assert(selected.recipeID==recipe[1] and selected.learned)
    ChatFrameUtil.OpenChat('',ChatFrame1); A_Admin.AdvanceTime(.4)
    local edit=assert(ChatFrameUtil.GetActiveWindow()); edit:SetText('')
    assert(edit:IsVisible())
    A_Admin.SetShiftKeyDown(true); assert(IsModifiedClick('CHATLINK'))
    row:Click('LeftButton'); A_Admin.SetShiftKeyDown(false); A_Admin.AdvanceTime(.4)
    local expected=('|Henchant:%d|h[%s]|h'):format(recipe[1],recipe[2])
    assert(edit:GetText():find(expected,1,true), 'original chat link: '..edit:GetText())
end
"#;

#[test]
fn original_compact_raid_hover_displays_distinct_member_tooltips() {
    startup()
        .exec(include_str!(
            "fixtures/retail_visible_ui_25/raid_tooltip.lua"
        ))
        .unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn original_retail_empty_slot_lookup_displays_distinct_labels() {
    startup()
        .exec(
            r#"
        A_Admin.UnequipItem(INVSLOT_HEAD)
        A_Admin.UnequipItem(INVSLOT_NECK)
        ToggleCharacter('PaperDollFrame')
        A_Admin.AdvanceTime(.3)
        for _, case in ipairs({{CharacterHeadSlot,HEADSLOT},{CharacterNeckSlot,NECKSLOT}}) do
            local button, label = unpack(case)
            assert(button:IsVisible())
            button:SetTooltipAnchor(GameTooltip)
            ItemUtil.DisplayEquipSlotTooltip(button,GameTooltip,button:GetID(),true,false)
            assert(GameTooltip:IsVisible() and GameTooltip:NumLines() == 1)
            assert(GameTooltip:GetLeftLine(1):GetText() == label)
            GameTooltip:Hide()
        end
    "#,
        )
        .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_raid_roster_hover_displays_name_level_and_class() {
    startup().exec(RAID_ROSTER_TOOLTIPS).unwrap();
}

#[cfg(feature = "client-wowforever")]
const RAID_ROSTER_TOOLTIPS: &str = r#"
    A_Admin.SetPartySize(3)
    A_Admin.SetPartyMember(1, 'Audit Brakka', 1, 42)
    A_Admin.SetPartyMember(2, 'Audit Jaina', 8, 35)
    A_Admin.FireEvent('GROUP_ROSTER_UPDATE')
    A_Admin.AdvanceTime(.3)
    C_PartyInfo.ConvertToRaid()
    A_Admin.FireEvent('GROUP_ROSTER_UPDATE')
    A_Admin.AdvanceTime(.3)
    ToggleRaidFrame()
    A_Admin.AdvanceTime(.3)
    for _, case in ipairs({{2,'Audit Brakka','Level 42','Warrior'},{3,'Audit Jaina','Level 35','Mage'}}) do
        local row = _G['RaidGroupButton'..case[1]]
        assert(row:IsVisible() and row.unit == 'raid'..case[1], 'raid row '..case[1])
        A_Admin.SetMouseOverFrame(row)
        row:GetScript('OnEnter')(row)
        A_Admin.AdvanceTime(.3)
        assert(GameTooltip:IsVisible() and GameTooltip:NumLines() >= 4, 'tooltip lines for '..case[2])
        assert(GameTooltipTextLeft1:GetText() == case[2], 'name')
        assert(GameTooltipTextLeft2:GetText() == case[3], 'level')
        assert(GameTooltipTextLeft4:GetText() == case[4], 'class')
        local name, unit, guid = GameTooltip:GetUnit()
        assert(name == case[2] and guid == UnitGUID(row.unit) and guid == UnitGUID(unit), 'tooltip identity')
        row:GetScript('OnLeave')(row)
    end
"#;

#[test]
fn original_world_map_hover_displays_distinct_quest_tooltips() {
    let env = startup();
    let (ids, map, ordinary) = if cfg!(feature = "client-retail") {
        ([90101, 80000], 2248, "Ironforge Relics collected: 3/5")
    } else {
        ([12, 9], 1436, "Harvest Watchers slain: 3/20")
    };
    supply_map_hover_rows(&env, ids, map);
    env.exec(&format!(
        "auditMap={map}; auditQuestIDs={{ {}, {} }}; auditQuestText={{ 'Audit relics: 2/4', '{ordinary}' }}",
        ids[0], ids[1]
    )).unwrap();
    env.exec(include_str!(
        "fixtures/retail_visible_ui_25/quest_tooltip.lua"
    ))
    .unwrap();
}

fn supply_map_hover_rows(env: &WowLuaEnv, ids: [i32; 2], map: i32) {
    let mut state = env.state().borrow_mut();
    for (id, x) in ids.into_iter().zip([0.25, 0.65]) {
        let row = state
            .quest_log_entries
            .entries
            .iter_mut()
            .find(|row| row.quest_id == id)
            .unwrap();
        row.map_id = Some(map);
        row.waypoint = Some((x, 0.4));
    }
    let drops = [("Audit relics: 2/4", 2, 4), ("Audit shards: 1/5", 1, 5)]
        .into_iter()
        .map(
            |(text, fulfilled, required)| wow_ui_sim::c_api::quest_objectives::QuestObjective {
                text: text.into(),
                objective_type: "item".into(),
                finished: false,
                num_fulfilled: fulfilled,
                num_required: required,
                criteria_id: None,
            },
        )
        .collect();
    state
        .quest_log_entries
        .item_drop_tooltips
        .insert(ids[0], drops);
}

fn toy_action_hover(item: u32, title: &str) {
    let env = startup();
    crate::common::collection_rows::supply_toys(&env);
    env.exec(&format!(
        "local id={item}; local title={title:?}\n{}",
        include_str!("fixtures/forever_visible_ui_30/toy_action.lua")
    ))
    .unwrap();
}

#[test]
fn original_reflector_action_tooltip() {
    toy_action_hover(18639, "Ultra-Flash Shadow Reflector");
}

#[test]
fn original_enlarger_action_tooltip() {
    toy_action_hover(18660, "World Enlarger");
}

fn quest_special_hover(item: u32, title: &str) {
    let retail = cfg!(feature = "client-retail");
    startup()
        .exec(&format!(
            "local id={item}; local title={title:?}; local retail={retail}\n{}",
            include_str!("fixtures/forever_visible_ui_30/quest_special.lua")
        ))
        .unwrap();
}

#[test]
fn original_tracker_hearthstone_tooltip() {
    quest_special_hover(6948, "Hearthstone");
}

#[test]
fn original_tracker_sword_tooltip() {
    quest_special_hover(19168, "Blackguard");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_hud_shadow_word_pain() {
    let env = crate::common::forever_game_env();
    env.set_screen_size(1600.0, 1200.0);
    env.exec(concat!(
        "local spell, name, icon = 589, 'Shadow Word: Pain', 136207\n",
        include_str!("fixtures/retail_visible_ui_34/aura.lua")
    ))
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_hud_faerie_fire() {
    let env = crate::common::forever_game_env();
    env.set_screen_size(1600.0, 1200.0);
    env.exec(concat!(
        "local spell, name, icon = 770, 'Faerie Fire', 136033\n",
        include_str!("fixtures/retail_visible_ui_34/aura.lua")
    ))
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_minimap_dalaran_hover() {
    let env = crate::common::forever_game_env();
    env.set_screen_size(1600.0, 1200.0);
    env.exec(concat!(
        "local zone, mapID, subzone = 'Dalaran', 4395, 'Krasus Landing'\n",
        include_str!("fixtures/retail_visible_ui_34/minimap.lua")
    ))
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_minimap_orgrimmar_hover() {
    let env = crate::common::forever_game_env();
    env.set_screen_size(1600.0, 1200.0);
    env.exec(concat!(
        "local zone, mapID, subzone = 'Orgrimmar', 1637, 'Valley of Strength'\n",
        include_str!("fixtures/retail_visible_ui_34/minimap.lua")
    ))
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_upgrade_equipped_sword() {
    let env = crate::common::forever_game_env();
    env.set_screen_size(1600.0, 1200.0);
    env.state()
        .borrow_mut()
        .r88s_inventory_inputs
        .inventory_count = Some(16);
    env.state()
        .borrow_mut()
        .r88s_inventory_inputs
        .inventory_mode_active = Some(false);
    env.exec(concat!(
        "local id, slot, level, name, icon, itemName = 19168, 16, 201, 'Teebu', 135349, 'Blackguard'\n",
        include_str!("fixtures/retail_visible_ui_34/upgrade.lua")
    ))
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_upgrade_equipped_helm() {
    let env = crate::common::forever_game_env();
    env.set_screen_size(1600.0, 1200.0);
    env.state()
        .borrow_mut()
        .r88s_inventory_inputs
        .inventory_count = Some(16);
    env.state()
        .borrow_mut()
        .r88s_inventory_inputs
        .inventory_mode_active = Some(false);
    env.exec(concat!(
        "local id, slot, level, name, icon, itemName = 12633, 1, 201, 'Audit Helm', 133111, 'Whitesoul Helm'\n",
        include_str!("fixtures/retail_visible_ui_34/upgrade.lua")
    )).unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_equipment_set_lost_tooltip() {
    startup()
        .exec(concat!(
            include_str!("fixtures/forever_visible_ui_43/equipment.lua"),
            "\nverifyEquipment(true)"
        ))
        .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_equipment_set_lost_row() {
    startup()
        .exec(concat!(
            include_str!("fixtures/forever_visible_ui_43/equipment.lua"),
            "\nverifyEquipment(false)"
        ))
        .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_pet_ownership_filter_menu() {
    startup()
        .exec(include_str!("fixtures/forever_visible_ui_43/pets.lua"))
        .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_chat_retained_quest_hyperlinks() {
    startup()
        .exec(include_str!("fixtures/forever_visible_ui_43/quests.lua"))
        .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_chat_ranked_spell_hyperlinks() {
    startup()
        .exec(include_str!("fixtures/forever_visible_ui_43/ranked.lua"))
        .unwrap();
}
