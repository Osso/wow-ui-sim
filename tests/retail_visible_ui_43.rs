#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

const START: &str = r#"
local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if popup then popup:GetButton2():Click() end
A_Admin.SetManualClock(100)
"#;

fn replay(env: &WowLuaEnv, fixture: &str, script: &str) {
    env.set_screen_size(1600.0, 1200.0);
    env.exec(&[START, fixture, script].join("\n")).unwrap();
}

const REPAIR: &str = r#"
local item, slot = 1728, 16
A_Admin.ClearBags()
A_Admin.EquipItem(slot, item)
A_Admin.SetEquippedItemDurability(slot, wear, 100)
A_Admin.AddBagItem(0, 1, item, 1)
A_Admin.SetBagItemDurability(0, 1, wear, 100)
A_Admin.SetMoney(100000)
A_Admin.OpenMerchant(true)
A_Admin.AdvanceTime(.25)
ToggleCharacter('PaperDollFrame')
A_Admin.AdvanceTime(.25)
local function hoverHasQuote()
    GameTooltip:Hide()
    assert(CharacterMainHandSlot:IsVisible())
    CharacterMainHandSlot:GetScript('OnEnter')(CharacterMainHandSlot)
    assert(GameTooltip:IsVisible() and GameTooltip:GetTooltipData().id == item)
    for i = 1, GameTooltip:NumLines() do
        if _G['GameTooltipTextLeft' .. i]:GetText() == REPAIR_COST then return true end
    end
    return false
end
assert(MerchantRepairItemButton:IsVisible() and MerchantRepairItemButton:IsEnabled())
assert(not InRepairMode() and not hoverHasQuote(), 'quote shown outside repair mode')
MerchantRepairItemButton:Click()
assert(InRepairMode())
assert(C_TooltipInfo.GetBagItem(0, 1).repairCost == cost and GetRepairAllCost() == 2 * cost, 'wrong repair quote for wear ' .. wear)
assert(hoverHasQuote(), 'equipped hover did not show Repair cost at wear ' .. wear)
assert(GameTooltip:GetTooltipData().repairCost == cost, 'equipped and bag quotes differ')
A_Admin.SetEquippedItemDurability(slot, 100, 100)
A_Admin.SetBagItemDurability(0, 1, 100, 100)
assert(GetRepairAllCost() == 0 and not hoverHasQuote(), 'full durability has a repair quote')
GameTooltip:Hide()
MerchantRepairItemButton:Click()
HideUIPanel(MerchantFrame)
HideUIPanel(CharacterFrame)
A_Admin.AdvanceTime(.25)
"#;

prefork_full_ui_case! {
fn equipped_repair_hover_at_32_percent(env: &WowLuaEnv) {
    env.state().borrow_mut().merchant_repair_pricing = Some(repair_pricing());
    replay(env, "local wear, cost = 32, 27", REPAIR);
}
}

prefork_full_ui_case! {
fn equipped_repair_hover_at_67_percent(env: &WowLuaEnv) {
    env.state().borrow_mut().merchant_repair_pricing = Some(repair_pricing());
    replay(env, "local wear, cost = 67, 14", REPAIR);
}
}

// Synthetic host rates and keys; not native table-row observations.
fn repair_pricing() -> wow_ui_sim::c_api::merchant_repair::RepairPricing {
    use wow_ui_sim::c_api::merchant_repair::{RepairCostRow, RepairDiscount, RepairItemKeys, RepairPricing};
    let mut pricing = RepairPricing::default();
    pricing.item_keys.insert(1728, RepairItemKeys { cost: 10, stored_cost: 20, quality: 30 });
    let mut row = RepairCostRow::default();
    row.weapon[7] = 0.5;
    pricing.costs.insert(20, row);
    pricing.quality.insert(30, 1.0);
    pricing.discount = Some(RepairDiscount::RaceFlag);
    pricing
}

prefork_full_ui_case! {
fn equipped_repair_hover_uses_supplied_native_stages(env: &WowLuaEnv) {
    env.state().borrow_mut().merchant_repair_pricing = Some(repair_pricing());
    replay(env, "local wear, cost = 95, 2", REPAIR);
    env.exec(&["local wear, cost = 85, 6", REPAIR].join("\n")).unwrap();
}
}

const REPAIR_BUTTON_SETUP: &str = r#"
A_Admin.ClearBags()
A_Admin.AddBagItem(0, 1, 1728, 1)
A_Admin.SetBagItemDurability(0, 1, 90, 100)
A_Admin.OpenMerchant(true)
A_Admin.AdvanceTime(.25)
assert(MerchantRepairAllButton:IsVisible())
"#;

fn assert_repair_button_quote(env: &WowLuaEnv, expected: i64) {
    env.exec(&format!(r#"
        MerchantFrame_UpdateCanRepairAll()
        local value = C_TooltipInfo.GetBagItem(0, 1).repairCost
        assert((value or 0) == {expected}, 'unexpected bag quote: '..tostring(value))
        assert((value ~= nil) == ({expected} > 0), 'zero must omit repairCost')
        assert(MerchantRepairAllButton:IsEnabled() == ({expected} > 0), 'repair button state')
    "#)).unwrap();
}

prefork_full_ui_case! {
fn repair_all_button_reads_discount_and_row_success(env: &WowLuaEnv) {
    use wow_ui_sim::c_api::merchant_repair::RepairDiscount;
    env.exec(START).unwrap();
    env.exec(REPAIR_BUTTON_SETUP).unwrap();
    for (discount, expected) in [(None, 5), (Some(RepairDiscount::FactionTier(4)), 5), (Some(RepairDiscount::FactionTier(5)), 4), (Some(RepairDiscount::FactionTier(6)), 4), (Some(RepairDiscount::FactionTier(7)), 4)] {
        let mut pricing = repair_pricing();
        pricing.discount = discount;
        env.state().borrow_mut().merchant_repair_pricing = Some(pricing);
        assert_repair_button_quote(env, expected);
    }
    let mut pricing = repair_pricing();
    let row = pricing.costs.get_mut(&20).unwrap();
    row.weapon[7] = 0.01; // base rounds to zero but successful quality row supplies one
    env.state().borrow_mut().merchant_repair_pricing = Some(pricing.clone());
    assert_repair_button_quote(env, 1);
    pricing.quality.clear();
    env.state().borrow_mut().merchant_repair_pricing = Some(pricing);
    assert_repair_button_quote(env, 0);
    let mut pricing = repair_pricing();
    pricing.costs.clear();
    env.state().borrow_mut().merchant_repair_pricing = Some(pricing);
    assert_repair_button_quote(env, 0);
}
}

const MAIL: &str = r#"
A_Admin.ClearBags()
A_Admin.ClearInbox()
A_Admin.AddMail(sender, subject, body, 0, {}, 30, true)
A_Admin.OpenMailbox()
A_Admin.AdvanceTime(.4)
local function openLetter()
    assert(MailFrame:IsVisible() and MailItem1Button:IsVisible())
    MailItem1Button:Click('LeftButton')
    A_Admin.AdvanceTime(.3)
    assert(OpenMailFrame:IsVisible() and OpenMailSubject:GetText() == subject)
    assert(GetInboxText(1) == body)
end
local function closeLetter()
    assert(OpenMailCancelButton:IsVisible() and OpenMailCancelButton:IsEnabled())
    OpenMailCancelButton:Click()
    A_Admin.AdvanceTime(.4)
end
openLetter()
closeLetter()
assert(not OpenMailFrame:IsVisible() and GetInboxNumItems() == 1 and MailItem1Button:IsVisible(),
    'Close deleted the uncopied letter from ' .. sender)
assert(C_Item.GetItemCount(8383) == 0)
openLetter()
local _, _, _, takeable = GetInboxText(1)
assert(takeable and not select(11, GetInboxHeaderInfo(1)))
assert(OpenMailLetterButton:IsVisible() and OpenMailLetterButton:IsEnabled())
OpenMailLetterButton:Click('LeftButton')
A_Admin.AdvanceTime(.4)
assert(C_Item.GetItemCount(8383) == 1 and select(11, GetInboxHeaderInfo(1)))
assert(not OpenMailLetterButton:IsVisible() and not select(4, GetInboxText(1)))
closeLetter()
assert(GetInboxNumItems() == 0 and C_Item.GetItemCount(8383) == 1)

A_Admin.CloseMailbox()
A_Admin.AddMail(sender, subject, body, 0, {{item_id=2840,count=3}}, 30, false)
A_Admin.OpenMailbox()
A_Admin.AdvanceTime(.4)
openLetter()
assert(not OpenMailLetterButton:IsVisible() and not select(4, GetInboxText(1)))
assert(select(8, GetInboxHeaderInfo(1)) == 1 and not select(11, GetInboxHeaderInfo(1)))
closeLetter()
assert(GetInboxNumItems() == 1 and select(4, GetInboxItem(1, 1)) == 3)
"#;

prefork_full_ui_case! {
fn mailbox_close_preserves_uncopied_aster_letter(env: &WowLuaEnv) {
    replay(env, "local sender, subject, body = 'Audit Aster', 'Dispatch', 'The north bridge is open.'", MAIL);
}
}

prefork_full_ui_case! {
fn mailbox_close_preserves_uncopied_birch_letter(env: &WowLuaEnv) {
    replay(env, "local sender, subject, body = 'Audit Birch', 'Inventory', 'Three crates arrived.'", MAIL);
}
}

const BANK: &str = r#"
local wallet, vault, limit = 100000, 140000, 50000
A_Admin.SetGuildInfo('Vault Keepers', 'Banker', 12)
A_Admin.AddGuildBankTab('General', 'Interface\\Icons\\INV_Misc_Bag_10', true, true, -1, -1, false)
A_Admin.SetGuildBankRankPermissions(1, limit, {7,0,0,0,0,0}, {10,0,0,0,0,0}, false)
A_Admin.SetGuildBankMoney(vault)
A_Admin.SetMoney(wallet)
A_Admin.OpenGuildBank()
assert(GuildBankFrame:IsVisible())
local function confirm(button, key)
    assert(button:IsVisible() and button:IsEnabled())
    button:Click()
    local dialog = assert(StaticPopup_FindVisible(key))
    MoneyInputFrame_SetCopper(dialog.MoneyInputFrame, amount)
    assert(dialog:GetButton1():IsEnabled() and MoneyInputFrame_GetCopper(dialog.MoneyInputFrame) == amount)
    dialog:GetButton1():Click()
    assert(not dialog:IsShown())
end
local function shownCopper(name)
    local function coin(denomination)
        return tonumber(_G[name .. denomination .. 'Button']:GetText()) or 0
    end
    return coin('Gold') * 10000 + coin('Silver') * 100 + coin('Copper')
end
"#;

const DEPOSIT: &str = r#"
local button = EnumerateFrames()
while button and not (button:IsVisible() and button:GetID() == 1
    and button.OnClick == GuildBankItemButtonMixin.OnClick) do
    button = EnumerateFrames(button)
end
assert(button and button:IsEnabled())
PickupPlayerMoney(amount)
assert(GetCursorMoney() == amount and GetMoney() == wallet - amount)
button:Click('LeftButton')
A_Admin.AdvanceTime(.4)
assert(GetCursorMoney() == 0 and not GetCursorInfo(), 'deposit did not clear the cursor')
assert(GetGuildBankMoney() == vault + amount and GetMoney() == wallet - amount,
    'funded cursor deposit debited the wallet twice: ' .. GetMoney())
assert(shownCopper('GuildBankMoneyFrame') == vault + amount, 'cursor deposit left stale vault coins')

confirm(GuildBankFrame.DepositButton, 'GUILDBANK_DEPOSIT')
A_Admin.AdvanceTime(.4)
assert(GetGuildBankMoney() == vault + 2 * amount and GetMoney() == wallet - 2 * amount)
assert(shownCopper('GuildBankMoneyFrame') == vault + 2 * amount)
"#;

const WITHDRAW: &str = r#"
assert(shownCopper('GuildBankMoneyFrame') == vault)
assert(shownCopper('GuildBankWithdrawMoneyFrame') == limit)
confirm(GuildBankFrame.WithdrawButton, 'GUILDBANK_WITHDRAW')
A_Admin.AdvanceTime(.4)
assert(GetGuildBankMoney() == vault - amount and GetMoney() == wallet + amount)
assert(shownCopper('GuildBankMoneyFrame') == vault - amount, 'withdrawal left stale vault coins')
assert(shownCopper('GuildBankWithdrawMoneyFrame') == limit - amount, 'withdrawal left stale Available Amount')
assert(GetGuildBankWithdrawMoney() == limit - amount and GetGuildBankWithdrawGoldLimit() == limit / 10000)
confirm(GuildBankFrame.WithdrawButton, 'GUILDBANK_WITHDRAW')
A_Admin.AdvanceTime(.4)
assert(GetGuildBankMoney() == vault - amount and GetMoney() == wallet + amount)
assert(shownCopper('GuildBankMoneyFrame') == vault - amount)
assert(shownCopper('GuildBankWithdrawMoneyFrame') == limit - amount)
"#;

fn replay_bank(env: &WowLuaEnv, fixture: &str, script: &str) {
    replay(env, fixture, &[BANK, script].join("\n"));
}

prefork_full_ui_case! {
fn guild_bank_deposits_twenty_thousand_once(env: &WowLuaEnv) {
    replay_bank(env, "local amount = 20000", DEPOSIT);
}
}

prefork_full_ui_case! {
fn guild_bank_deposits_thirty_five_thousand_once(env: &WowLuaEnv) {
    replay_bank(env, "local amount = 35000", DEPOSIT);
}
}

prefork_full_ui_case! {
fn guild_bank_repaints_after_three_gold_withdrawal(env: &WowLuaEnv) {
    replay_bank(env, "local amount = 30000", WITHDRAW);
}
}

prefork_full_ui_case! {
fn guild_bank_repaints_after_four_gold_withdrawal(env: &WowLuaEnv) {
    replay_bank(env, "local amount = 40000", WITHDRAW);
}
}
