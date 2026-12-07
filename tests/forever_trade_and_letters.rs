#![cfg(feature = "client-wowforever")]

use wow_ui_sim::{event::EventArg, lua_api::WowLuaEnv};

fn with_game(test: impl FnOnce(&WowLuaEnv) + Send + 'static) {
    crate::common::with_timeout(120, move || {
        let env = WowLuaEnv::new().unwrap();
        crate::common::load_game_startup_inventory(&env);
        env.sync_addon_names_to_lua();
        env.apply_post_load_workarounds();
        wow_ui_sim::startup::fire_startup_events_for_screen(
            &env,
            wow_ui_sim::screen::ScreenKind::Game,
        );
        test(&env);
    });
}

fn dispatch_queued(env: &WowLuaEnv) {
    for _ in 0..16 {
        let events = env.state().borrow_mut().events.drain();
        if events.is_empty() {
            return;
        }
        for event in events {
            let args: Vec<_> = event
                .args
                .iter()
                .map(|arg| match arg {
                    EventArg::Number(n) => rilua::Val::Num(*n),
                    EventArg::Boolean(b) => rilua::Val::Bool(*b),
                    EventArg::String(s) => env.lua_string(s),
                    EventArg::Nil => rilua::Val::Nil,
                })
                .collect();
            env.fire_event_with_args(&event.name, &args).unwrap();
        }
    }
    panic!("game event queue did not quiesce");
}

fn trade_cancel(item: u32, count: u32) {
    with_game(move |env| {
        env.exec(&format!("offerItem, offerCount = {item}, {count}"))
            .unwrap();
        env.exec(TRADE_ACCEPT).unwrap();
        dispatch_queued(env);
        env.exec(TRADE_CANCEL_ACCEPT).unwrap();
        dispatch_queued(env);
        env.exec(TRADE_CANCEL_UNACCEPTED).unwrap();
        dispatch_queued(env);
        env.exec(TRADE_RESTORED).unwrap();
    });
}

#[test]
fn accepted_trade_cancel_keeps_water_offer() {
    trade_cancel(159, 3);
}

#[test]
fn accepted_trade_cancel_keeps_copper_offer() {
    trade_cancel(2840, 8);
}

const TRADE_ACCEPT: &str = r#"
A_Admin.ClearBags()
A_Admin.SetMoney(100000)
A_Admin.SetTarget('Audit Partner',20,8,false)
A_Admin.RequestTrade('Audit Partner')
assert(StaticPopup_FindVisible('TRADE')):GetButton1():Click()
assert(TradeFrame:IsVisible() and TradeFrameTradeButton:IsEnabled())
A_Admin.AddBagItem(0,5,offerItem,offerCount)
C_Container.PickupContainerItem(0,5)
TradePlayerItem1ItemButton:Click()
assert(TradePlayerItem1Name:GetText() == C_Item.GetItemNameByID(offerItem))
TradeFrameTradeButton:Click()
"#;

const TRADE_CANCEL_ACCEPT: &str = r#"
assert(TradeHighlightPlayer:IsVisible() and not TradeFrameTradeButton:IsEnabled(), 'Accept notification did not reach TradeFrame')
assert(TradeFrameCancelButton:IsVisible())
TradeFrameCancelButton:Click()
"#;

const TRADE_CANCEL_UNACCEPTED: &str = r#"
assert(TradeFrame:IsVisible() and TradeFrameTradeButton:IsEnabled(), 'Cancel did not unlock the accepted trade')
assert(not TradeHighlightPlayer:IsVisible())
local name, _, count = GetTradePlayerItemInfo(1)
assert(name == C_Item.GetItemNameByID(offerItem) and count == offerCount)
assert(TradePlayerItem1Name:GetText() == name and GetMoney() == 100000)
assert(not C_Container.GetContainerItemID(0,5))
TradeFrameCancelButton:Click()
"#;

const TRADE_RESTORED: &str = r#"
assert(not TradeFrame:IsVisible() and GetMoney() == 100000)
local item = C_Container.GetContainerItemInfo(0,5)
assert(item and item.itemID == offerItem and item.stackCount == offerCount)
"#;

const OPEN_LETTERS: &str = r#"
A_Admin.ClearBags()
A_Admin.ClearInbox()
A_Admin.SetMoney(100000)
A_Admin.AddMail('Jaina', 'Audit survey', 'Survey notes from the west tower.')
A_Admin.AddMail('Thrynn', 'Audit dispatch', 'Bring three torches at dawn.')
A_Admin.AddMail('Banker', 'Copper only', '', 123)
A_Admin.AddMail('Banker', 'System notice', 'Do not copy this notice.', 0, nil, nil, false)
A_Admin.OpenMailbox()
assert(MailFrame:IsVisible())
letters = {
    {'Audit survey', 'Survey notes from the west tower.'},
    {'Audit dispatch', 'Bring three torches at dawn.'},
}
function OpenAuditLetter(index)
    local button = _G['MailItem' .. index .. 'Button']
    assert(button:IsVisible())
    button:Click()
    assert(OpenMailFrame:IsVisible())
    if letters[index] then
        assert(OpenMailSubject:GetText() == letters[index][1])
        assert(OpenMailBodyText:GetText() == letters[index][2])
    end
    return button
end
"#;

fn read_letter(index: u8) {
    with_game(move |env| {
        env.exec(OPEN_LETTERS).unwrap();
        env.exec(&format!("letterIndex = {index}\n{READ_LETTER}"))
            .unwrap();
    });
}

#[test]
fn original_inbox_marks_survey_read_only() {
    read_letter(1);
}

#[test]
fn original_inbox_marks_dispatch_read_only() {
    read_letter(2);
}

const READ_LETTER: &str = r#"
local function check(index, read)
    local r, g, b = _G['MailItem' .. index .. 'Subject']:GetTextColor()
    local shade = read and 0.75 or 1
    assert(r == shade and g == shade and b == shade, 'wrong inbox subject color for row ' .. index)
    assert(_G['MailItem' .. index .. 'ButtonIcon']:IsDesaturated() == read)
    assert(select(9, GetInboxHeaderInfo(index)) == read)
end
check(1, false)
check(2, false)
OpenAuditLetter(letterIndex):Click()
assert(not OpenMailFrame:IsVisible())
check(letterIndex, true)
check(3 - letterIndex, false)
"#;

fn copy_letter(index: u8) {
    with_game(move |env| {
        env.exec(OPEN_LETTERS).unwrap();
        env.exec(&format!("letterIndex = {index}\n{COPY_LETTER}"))
            .unwrap();
        dispatch_queued(env);
        env.exec(COPY_SETTLED).unwrap();
    });
}

#[test]
fn original_copy_letter_saves_survey() {
    copy_letter(1);
}

#[test]
fn original_copy_letter_saves_dispatch() {
    copy_letter(2);
}

const COPY_LETTER: &str = r#"
OpenAuditLetter(letterIndex)
assert(OpenMailLetterButton:IsVisible(), 'copy action missing for ' .. letters[letterIndex][1])
assert(not select(11, GetInboxHeaderInfo(letterIndex)))
assert(select(4, GetInboxText(letterIndex)))
assert(C_Item.GetItemCount(8383) == 0)
OpenMailLetterButton:Click()
"#;

const COPY_SETTLED: &str = r#"
assert(C_Item.GetItemCount(8383) == 1, 'copy did not create one Plain Letter')
assert(select(11, GetInboxHeaderInfo(letterIndex)))
assert(not select(4, GetInboxText(letterIndex)))
assert(not OpenMailLetterButton:IsVisible())
assert(OpenMailBodyText:GetText() == letters[letterIndex][2])
assert(not select(11, GetInboxHeaderInfo(3 - letterIndex)))
assert(GetMoney() == 100000 and select(5, GetInboxHeaderInfo(3)) == 123)
_G['MailItem' .. letterIndex .. 'Button']:Click()
for index = 3, 4 do
    local row = OpenAuditLetter(index)
    assert(not OpenMailLetterButton:IsVisible(), 'ineligible letter at row ' .. index)
    assert(not select(4, GetInboxText(index)))
    row:Click()
end
assert(C_Item.GetItemCount(8383) == 1)
CloseMail()
local function openSavedCopy()
    for bag = 0, NUM_BAG_SLOTS do
        for slot = 1, C_Container.GetContainerNumSlots(bag) do
            if C_Container.GetContainerItemID(bag, slot) == 8383 then
                C_Container.UseContainerItem(bag, slot)
                return
            end
        end
    end
    error('no readable Plain Letter in the bags')
end
openSavedCopy()
assert(ItemTextFrame:IsVisible(), 'the original reader did not open the saved copy')
assert(ItemTextGetText() == letters[letterIndex][2], 'saved copy has the wrong body')
"#;
