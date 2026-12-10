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


const MACRO_HOVER: &str = r#"
SetCVar('UberTooltips', 1)
local button = ActionButton1
local function hover(expectedType, expectedID)
    assert(button:IsVisible() and button.action == 1 and button:GetWidth() > 0)
    GameTooltip:Hide(); GameTooltip:ClearLines()
    A_Admin.SetMouseOverFrame(button)
    button:GetScript('OnEnter')(button, true)
    local data = GameTooltip:GetTooltipData()
    local line = GameTooltip:GetLeftLine(1)
    return GameTooltip:IsVisible() and data and data.type == expectedType and data.id == expectedID and line and line:GetText() == C_Spell.GetSpellName(spell)
end
C_Spell.PickupSpell(spell); PlaceAction(1)
A_Admin.FireEvent('ACTIONBAR_SLOT_CHANGED', 1); A_Admin.AdvanceTime(.9)
assert(hover(Enum.TooltipDataType.Spell, spell), 'direct spell hover control')
local name = C_Spell.GetSpellName(spell)
if spell == 133 then CreateMacro('Other', 'Interface\\Icons\\INV_Misc_Star_01', '/say Other') end
local id = CreateMacro('Audit', 'Interface\\Icons\\INV_Misc_QuestionMark', '#showtooltip '..name..'\n/cast '..name)
PickupMacro(id); PlaceAction(1); ClearCursor()
A_Admin.FireEvent('ACTIONBAR_SLOT_CHANGED', 1); A_Admin.AdvanceTime(.9)
assert(GetActionInfo(1) == 'macro' and button.icon:GetTexture())
assert(hover(Enum.TooltipDataType.Macro, id), 'macro tooltip missing for '..name)
"#;

prefork_full_ui_case! {
fn macro_hover_frostbolt(env: &WowLuaEnv) {
    replay(env, "local spell = 116", MACRO_HOVER);
}
}
prefork_full_ui_case! {
fn macro_hover_fireball(env: &WowLuaEnv) {
    replay(env, "local spell = 133", MACRO_HOVER);
}
}

const ACHIEVEMENT_LINK: &str = r#"
local frame, tip = ChatFrame1, ItemRefTooltip
assert(frame:IsVisible())
local function openLink(link)
    frame:AddMessage(link)
    A_Admin.AdvanceTime(.3)
    tip:Hide(); tip:ClearLines()
    frame:GetScript('OnHyperlinkClick')(frame, assert(link:match('|H([^|]+)|h')), link, 'LeftButton')
    A_Admin.AdvanceTime(.3)
end
openLink(C_Spell.GetSpellLink(19750))
assert(tip:IsVisible() and tip:GetLeftLine(1):GetText() == C_Spell.GetSpellName(19750))
local catalog = C_TooltipInfo.GetAchievementByID(id)
openLink(GetAchievementLink(id))
assert(tip:IsVisible(), 'achievement tooltip hidden: '..id)
local data = tip:GetPrimaryTooltipData()
assert(data.type == Enum.TooltipDataType.Achievement and data.id == id)
assert(tip:GetLeftLine(1):GetText() == catalog.lines[1].leftText)
local title = id == 7 and 'Level 20' or 'Eastern Kingdoms Explorer'
local description = id == 7 and 'Reach level 20.' or 'Explore the regions of Eastern Kingdoms.'
assert(data.lines[1].leftText == title and data.lines[2].type == Enum.TooltipDataLineType.Blank)
assert(data.lines[3].leftText:find(UnitName('player'), 1, true))
assert(data.lines[4].type == Enum.TooltipDataLineType.Blank)
assert(data.lines[5].leftText == description and data.lines[5].wrapText)
"#;

prefork_full_ui_case! {
fn achievement_chat_link_level_twenty(env: &WowLuaEnv) {
    replay(env, "local id = 7", ACHIEVEMENT_LINK);
}
}
prefork_full_ui_case! {
fn achievement_chat_link_eastern_kingdoms(env: &WowLuaEnv) {
    replay(env, "local id = 42", ACHIEVEMENT_LINK);
}
}

const MACRO_DELETE: &str = r#"
local ids, names = {}, {'Audit One', 'Audit Two'}
for i, name in ipairs(names) do
    ids[i] = CreateMacro(name, 'Interface\\Icons\\INV_Misc_Star_01', '/say '..name)
    A_Admin.SetMacroActionSlot(i, ids[i]); A_Admin.FireEvent('ACTIONBAR_SLOT_CHANGED', i)
end
A_Admin.AdvanceTime(.9)
C_AddOns.LoadAddOn('Blizzard_MacroUI'); MacroFrame_Show(); A_Admin.AdvanceTime(.9)
local button = _G['ActionButton'..slot]
assert(button:IsVisible() and button.icon:IsShown() and button.Name:GetText() == names[slot])
MacroFrame:SelectMacro(ids[slot], true); A_Admin.AdvanceTime(.9)
assert(MacroDeleteButton:IsVisible() and MacroDeleteButton:IsEnabled())
MacroDeleteButton:Click()
assert(StaticPopup_FindVisible('CONFIRM_DELETE_SELECTED_MACRO')):GetButton1():Click()
A_Admin.AdvanceTime(.9)
assert(not HasAction(slot))
assert(not button.icon:IsShown() and (button.Name:GetText() or '') == '', 'stale deleted macro slot '..slot)
local other = 3-slot
local survivor = _G['ActionButton'..other]
assert(HasAction(other) and survivor.icon:IsShown() and survivor.Name:GetText() == names[other])
assert(GetMacroInfo(select(2, GetActionInfo(other))) == names[other])
"#;

prefork_full_ui_case! {
fn deleting_first_macro_refreshes_action_bar(env: &WowLuaEnv) {
    replay(env, "local slot = 1", MACRO_DELETE);
}
}
prefork_full_ui_case! {
fn deleting_second_macro_refreshes_action_bar(env: &WowLuaEnv) {
    replay(env, "local slot = 2", MACRO_DELETE);
}
}

const WHO_COMPOUND: &str = r#"
ShowWhoPanel(); A_Admin.AdvanceTime(.9)
local function search(query, expected, count)
    WhoFrameEditBox:SetText(query); WhoFrameEditBox:SetFocus()
    assert(WhoFrameWhoButton:IsVisible() and WhoFrameWhoButton:IsEnabled())
    WhoFrameWhoButton:Click(); A_Admin.AdvanceTime(.9)
    local provider = WhoFrame.ScrollBox:GetDataProvider()
    assert(provider:GetSize() == count, 'wrong Who row count: '..query)
    if expected then
        assert(C_FriendList.GetWhoInfo(1).fullName == expected)
    end
end
search('79-81', nil, 2)
search('z-"Stormwind City" 79-81', 'Alyth', 1)
search('c-'..class, player, 1)
search('c-'..class..' 79-81', player, 1)
search('c-"'..class..'" 79-81', player, 1)
search('c-'..class..' 1-10', nil, 0)
"#;

prefork_full_ui_case! {
fn who_paladin_level_range(env: &WowLuaEnv) {
    replay(env, "local class, player = 'Paladin', 'Alyth'", WHO_COMPOUND);
}
}
prefork_full_ui_case! {
fn who_warrior_level_range(env: &WowLuaEnv) {
    replay(env, "local class, player = 'Warrior', 'Brennor'", WHO_COMPOUND);
}
}

// Audit 53: selected original consumer hover, with no API replacements.
const AUDIT53_HOVER: &str = r#"
local function hover(frame)
    assert(frame and frame:IsVisible(), 'original row not visible')
    GameTooltip:Hide(); GameTooltip:ClearHandlerInfo(); GameTooltip:ClearLines()
    A_Admin.SetMouseOverFrame(frame)
    frame:GetScript('OnEnter')(frame)
    A_Admin.AdvanceTime(.4)
end
local function tooltipContains(text)
    for i=1,GameTooltip:NumLines() do
        local left=GameTooltip:GetLeftLine(i)
        if left and left:GetText() and left:GetText():find(text,1,true) then return true end
    end
    return false
end
A_Admin.AdvanceTime(.4)
"#;

const AUDIT53_PET: &str = r#"
ToggleCollectionsJournal(2); A_Admin.AdvanceTime(.4)
C_PetJournal.SetSearchFilter(name); A_Admin.AdvanceTime(.4)
local row=PetJournal.ScrollBox:FindFrameByPredicate(function(_,data) return data.index==1 end)
assert(row and row:IsVisible()); row:Click(); A_Admin.AdvanceTime(.4)
local card=PetJournalPetCard
assert(card.speciesID==species and card.PetInfo.name:GetText()==name)
local _,_,_,_,source,description= C_PetJournal.GetPetInfoByItemID(item)
assert(source:find(sourceFragment,1,true) and description:find(descriptionFragment,1,true))
hover(card.PetInfo)
assert(GameTooltip:IsVisible(), 'missing acquisition tooltip: '..name)
assert(tooltipContains(name) and tooltipContains(sourceFragment) and tooltipContains(descriptionFragment), 'missing catalog text: '..name)
"#;

const AUDIT53_CURRENCY: &str = r#"
for _,wide in ipairs({true,false}) do
    A_Admin.SetCurrencyAccountWide(id,wide)
    ToggleCharacter('TokenFrame'); A_Admin.AdvanceTime(.4)
    local row=TokenFrame.ScrollBox:FindFrameByPredicate(function(_,data) return data.currencyID==id end)
    assert(row and row:IsVisible())
    assert(C_CurrencyInfo.GetCurrencyInfo(id).isAccountWide==wide)
    hover(row)
    assert(GameTooltip:IsVisible() and tooltipContains(C_CurrencyInfo.GetCurrencyInfo(id).name))
    assert(tooltipContains(ACCOUNT_LEVEL_CURRENCY)==wide, 'currency account-wide label mismatch: '..id..' '..tostring(wide))
    if wide then
        assert(not tooltipContains(ACCOUNT_TRANSFERRABLE_CURRENCY) and not tooltipContains(REPUTATION_TOOLTIP_ACCOUNT_WIDE_LABEL))
    elseif id==1792 then
        assert(tooltipContains(ACCOUNT_TRANSFERRABLE_CURRENCY), 'Honor transfer label absent')
    end
    HideUIPanel(CharacterFrame); A_Admin.AdvanceTime(.4)
end
"#;

const AUDIT53_PVP: &str = r#"
A_Admin.SetPvpTalentUiAvailability(true,''); A_Admin.SetSelectedPvpTalentIDs({})
local name=C_Spell.GetSpellName(spell)
A_Admin.SetPvpTalentInfo(id,name,135920,false,true,spell,true,true,false,false,nil,2,3)
for i=1,3 do A_Admin.SetPvpTalentSlotInfo(i,true,60,{id}) end
PlayerSpellsUtil.ToggleClassTalentFrame(); A_Admin.AdvanceTime(.4)
local talents=PlayerSpellsFrame.TalentsFrame
 talents.PvPTalentSlotTray.TalentSlot1:Click(); A_Admin.AdvanceTime(.4)
local row=talents.PvPTalentList.ScrollBox:FindFrameByPredicate(function(f) return f.talentID==id end)
assert(row and row:IsVisible() and C_SpecializationInfo.GetPvpTalentInfo(id).spellID==spell)
hover(row)
assert(GameTooltip:IsVisible() and tooltipContains(name), 'missing supplied PvP talent tooltip: '..name)
"#;

prefork_full_ui_case! {
fn audit53_pet_squirrel(env: &WowLuaEnv) {
    replay(env, r#"local name, species, item, sourceFragment, descriptionFragment = "Mechanical Squirrel", 39, 4401, "Engineering", "nuts and bolts""#, &[AUDIT53_HOVER, AUDIT53_PET].join("\n"));
}
}
prefork_full_ui_case! {
fn audit53_pet_cat(env: &WowLuaEnv) {
    replay(env, r#"local name, species, item, sourceFragment, descriptionFragment = "Bombay Cat", 40, 8485, "Donni Anthania", "much better use""#, &[AUDIT53_HOVER, AUDIT53_PET].join("\n"));
}
}
prefork_full_ui_case! {
fn audit53_currency_honor(env: &WowLuaEnv) {
    replay(env, r#"local id=1792"#, &[AUDIT53_HOVER, AUDIT53_CURRENCY].join("\n"));
}
}
prefork_full_ui_case! {
fn audit53_currency_flightstones(env: &WowLuaEnv) {
    replay(env, r#"local id=2245"#, &[AUDIT53_HOVER, AUDIT53_CURRENCY].join("\n"));
}
}
prefork_full_ui_case! {
fn audit53_pvp_frostbolt(env: &WowLuaEnv) {
    replay(env, r#"local id,spell=900001,116"#, &[AUDIT53_HOVER, AUDIT53_PVP].join("\n"));
}
}
prefork_full_ui_case! {
fn audit53_pvp_fireball(env: &WowLuaEnv) {
    replay(env, r#"local id,spell=900002,133"#, &[AUDIT53_HOVER, AUDIT53_PVP].join("\n"));
}
}

const AUDIT53_SPELL: &str = r#"
PlayerSpellsUtil.ToggleSpellBookFrame(); A_Admin.AdvanceTime(.4)
local found
local f=EnumerateFrames()
while f do
    if f:IsVisible() and f.spellBookItemInfo and f.spellBookItemInfo.spellID==spell and f.Button and f.OnIconEnter then found=f; break end
    f=EnumerateFrames(f)
end
assert(found and found.spellBookItemInfo.name==name)
hover(found.Button)
assert(GameTooltip:IsVisible() and tooltipContains(name), 'missing spell tooltip')
assert(tooltipContains(body), 'incorrect spell radius/amount: '..name)
"#;

const AUDIT53_AURA: &str = r#"
A_Admin.ClearBuffs(); A_Admin.AddBuff(spell,name,icon,duration,1,'player'); A_Admin.AdvanceTime(.4)
assert(C_UnitAuras.GetAuraDataByIndex('player',1,'HELPFUL').spellId==spell)
local f=EnumerateFrames()
local found
while f do
    if f:IsVisible() and f.buttonInfo and f.auraType=='Buff' and f:GetScript('OnEnter') then found=f; break end
    f=EnumerateFrames(f)
end
assert(found)
hover(found)
assert(GameTooltip:IsVisible() and tooltipContains(name), 'missing aura tooltip')
assert(tooltipContains(body), 'missing aura-specific description: '..name)
"#;

prefork_full_ui_case! {
fn audit53_spell_devotion(env: &WowLuaEnv) {
    replay(env, r#"local spell,name,body=465,'Devotion Aura','Party and raid members within 40 yds are bolstered by their devotion, reducing damage taken by 3%.'"#, &[AUDIT53_HOVER,AUDIT53_SPELL].join("\n"));
}
}
prefork_full_ui_case! {
fn audit53_spell_crusader(env: &WowLuaEnv) {
    replay(env, r#"local spell,name,body=32223,'Crusader Aura','Increases mounted speed by 20% for all party and raid members within 40 yds.'"#, &[AUDIT53_HOVER,AUDIT53_SPELL].join("\n"));
}
}
prefork_full_ui_case! {
fn audit53_aura_intellect(env: &WowLuaEnv) {
    replay(env, r#"local spell,name,icon,duration,body=1459,'Arcane Intellect',135932,25,'Intellect increased by 3%.'"#, &[AUDIT53_HOVER,AUDIT53_AURA].join("\n"));
}
}
prefork_full_ui_case! {
fn audit53_aura_fortitude(env: &WowLuaEnv) {
    replay(env, r#"local spell,name,icon,duration,body=21562,'Power Word: Fortitude',135987,70,'Stamina increased by 5%.'"#, &[AUDIT53_HOVER,AUDIT53_AURA].join("\n"));
}
}

// R88h247: the equipped durability pair is suppressed at zero maximum.
fn audit52_zero_max_durability(env: &WowLuaEnv, slot: i32, item: u32) {
    env.exec(&format!("A_Admin.EquipItem({slot},{item}); A_Admin.SetEquippedItemDurability({slot},0,100)")).unwrap();
    let location = format!("ITEM_INVENTORY_LOCATION_PLAYER + {slot}");
    let query = format!("local id,_,_,_,current,maximum=EquipmentManager_GetItemInfoByLocation({location});");
    env.exec(&format!("{query} assert(id=={item} and current==0 and maximum==100)")).unwrap();
    env.state().borrow_mut().equipped_item_durability.insert(slot, (0, 0));
    env.exec(&format!("{query} assert(id=={item} and current==nil and maximum==nil, 'zero maximum published a durability pair'); assert(select('#',GetInventoryItemDurability({slot}))==0)")).unwrap();
    env.exec(&format!("A_Admin.UnequipItem({slot}); assert(select('#',GetInventoryItemDurability({slot}))==0, 'empty slot published a value')")).unwrap();
}

prefork_full_ui_case! {
fn audit52_head_zero_max_durability(env: &WowLuaEnv) {
    audit52_zero_max_durability(env, 1, 221125);
}
}
prefork_full_ui_case! {
fn audit52_weapon_zero_max_durability(env: &WowLuaEnv) {
    audit52_zero_max_durability(env, 16, 1728);
}
}
