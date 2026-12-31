//! Regression tests for the retail-visible-ui-61 audit (R88h267 evidence).
//!
//! Rank 1: spell descriptions must not invent the 10000 combat fallback.
//! Rank 2: the loss-of-control registrar value reaches the original frame.
//! Rank 3: guild-bank stacks label and money allowance stay separate (preservation).
//! Rank 4: reputation bar value set by the original initializer (preservation).
//! Rank 5: bank offer canAfford is player money >= tab cost (R88h267 VERIFIED).
//! Rank 6: premade panel hides NoResultsFound when the total is two (preservation).

use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(modern_retail_api)]
const FIREBALL_NO_INVENTED: &str = r#"
local ok, info = pcall(C_TooltipInfo.GetSpellByID, 133)
assert(ok, info)
local text = nil
for _, line in ipairs(info.lines or {}) do
    if line.type == Enum.TooltipDataLineType.SpellDescription then text = line.leftText end
end
assert(text and text:find("Fire damage", 1, true), "Fireball description line missing: " .. tostring(text))
assert(not text:find("10000", 1, true), "invented 10000 must not appear: " .. text)
"#;

/// The durations in the text of Divine Shield in the client tables.
#[cfg(modern_retail_api)]
fn divine_shield_durations() -> &'static [&'static str] {
    match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => &["for 8 sec", "Forbearance for 30 sec"],
        ClientProfile::WowForever => &["for 10 sec", "Forbearance for 1 min"],
        ClientProfile::Mists => &["for 8 sec", "Forbearance for 1 min"],
        ClientProfile::Wrath => &["for 12 sec", "again for 2 min"],
        ClientProfile::Era | ClientProfile::Anniversary => &["for 10 sec", "again for 1 min"],
    }
}

const LOC_CONSTANT_AND_RANGE: &str = r#"
assert(Constants.LossOfControlConsts.LOSS_OF_CONTROL_ACTIVE_INDEX == 1)
local count = 0
for _ in pairs(Constants.LossOfControlConsts) do count = count + 1 end
assert(count == 1, "registrar installs exactly one member, got " .. count)
"#;

const LOC_ORIGINAL_SHOW: &str = r#"
assert(LossOfControlFrame, "original FrameXML consumer must load")
LossOfControlFrame.isInEditMode = false
LossOfControlFrame:Hide()
A_Admin.AddLossOfControl("player", {
    locType = "STUN", spellID = 408, displayText = "Kidney Shot",
    iconTexture = 132298, timeRemaining = 4, duration = 4,
    lockoutSchool = 0, priority = 1, displayType = 2,
})
LossOfControlFrame:UpdateDisplay()
assert(LossOfControlFrame:IsShown(), "original consumer must show supplied LOC")
assert(LossOfControlFrame.AbilityName:GetText() == "Kidney Shot")
A_Admin.ClearLossOfControl("player")
LossOfControlFrame:UpdateDisplay()
assert(not LossOfControlFrame:IsShown(), "original consumer must hide after clear")
"#;

#[cfg(modern_retail_api)]
const BANK_CAN_AFFORD_PAIRS: &str = r#"
for _, pair in ipairs({
    { money = 5000, afford = false },
    { money = 10000, afford = true },
    { money = 15000, afford = true },
    { money = 9999, afford = false },
}) do
    A_Admin.SetMoney(pair.money)
    local data = C_Bank.FetchNextPurchasableBankTabData(Enum.BankType.Character)
    assert(data ~= nil and data.tabCost == 10000, "offer must exist")
    assert(data.canAfford == pair.afford,
        "canAfford at money " .. pair.money .. " must be " .. tostring(pair.afford)
        .. ", got " .. tostring(data.canAfford))
end
"#;

#[cfg(modern_retail_api)]
const BANK_SUPPLIED_FLAG_IGNORED: &str = r#"
A_Admin.SetMoney(5000)
local data = C_Bank.FetchNextPurchasableBankTabData(Enum.BankType.Character)
assert(data.canAfford == false, "supplied canAfford=true must not override money")
"#;

const GUILD_BANK_SETUP: &str = r#"
A_Admin.SetGuildInfo("Vault Keepers", "Banker", 12)
A_Admin.AddGuildBankTab("Main", "Interface\\Icons\\INV_Misc_QuestionMark", true, true, 50, 50, false)
A_Admin.SetGuildBankMoney(100000)
A_Admin.SetGuildBankRankPermissions(1, 20000, {7,7,7,7,7,7}, {50,50,50,50,50,50}, true)
A_Admin.OpenGuildBank()
"#;

const GUILD_BANK_LABEL_AND_MONEY: &str = r#"
assert(GuildBankFrame:IsShown())
local label = GuildBankFrame.LimitLabel:GetText()
assert(label:find("50", 1, true), "stacks label must show supplied stacks: " .. label)
assert(GetGuildBankWithdrawMoney() == 20000)
WithdrawGuildBankMoney(5000)
assert(GetGuildBankWithdrawMoney() == 15000, "money allowance must decrement")
assert(GetGuildBankMoney() == 95000)
local name, _, _, _, numW, remW = GetGuildBankTabInfo(1)
assert(numW == 50 and remW == 50, "money withdrawal must not consume stack withdrawals")
"#;

const PREMADE_HIDES_NO_RESULTS: &str = r#"
local panel = LFGListFrame.SearchPanel
assert(panel, "original search panel must exist")
assert(panel.totalResults == 2, "total must be two, got " .. tostring(panel.totalResults))
assert(not panel.ScrollBox.NoResultsFound:IsVisible(),
    "NoResultsFound must hide when total is two")
assert(panel.ScrollBox:GetDataProvider():GetSize() == 2, "two rows must be presented")
"#;

#[cfg(modern_retail_api)]
fn tooltip_text(env: &WowLuaEnv, spell_id: u32) -> String {
    let chunk = format!(
        "local info = C_TooltipInfo.GetSpellByID({spell_id})\n\
         for _, line in ipairs(info.lines or {{}}) do\n\
             if line.type == Enum.TooltipDataLineType.SpellDescription then return line.leftText end\n\
         end\n\
         return nil"
    );
    env.eval::<String>(&chunk).unwrap()
}

#[cfg(modern_retail_api)]
#[test]
fn fireball_description_has_no_invented_10000() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(FIREBALL_NO_INVENTED).unwrap();
    let text = tooltip_text(&env, 133);
    assert!(!text.contains("10000"), "Fireball text: {text}");
}

#[cfg(modern_retail_api)]
#[test]
fn divine_shield_uses_separate_durations() {
    let env = WowLuaEnv::new().unwrap();
    let shield = tooltip_text(&env, 642);
    for duration in divine_shield_durations() {
        assert!(shield.contains(duration), "Divine Shield text: {shield}");
    }
    assert!(!shield.contains("10000"), "Divine Shield text: {shield}");
}

#[test]
fn loss_of_control_constant_published() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(LOC_CONSTANT_AND_RANGE).unwrap();
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn loss_of_control_original_frame_shows_supplied_state(env: &WowLuaEnv) {
    env.exec(LOC_ORIGINAL_SHOW).unwrap();
}
}

/// No Classic client has bank tabs to buy (`C_Bank`).
#[cfg(modern_retail_api)]
#[test]
fn bank_can_afford_derives_from_player_money() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(BANK_SUPPLIED_SETUP).unwrap();
    env.exec(BANK_CAN_AFFORD_PAIRS).unwrap();
}

#[cfg(modern_retail_api)]
#[test]
fn bank_can_afford_ignores_supplied_flag() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(BANK_SUPPLIED_SETUP).unwrap();
    env.exec(BANK_SUPPLIED_FLAG_IGNORED).unwrap();
}

prefork_full_ui_case! {
fn guild_bank_stacks_label_separate_from_money_allowance(env: &WowLuaEnv) {
    env.exec(GUILD_BANK_SETUP).unwrap();
    env.exec(GUILD_BANK_LABEL_AND_MONEY).unwrap();
}
}

prefork_full_ui_case! {
fn premade_panel_hides_no_results_with_two_results(env: &WowLuaEnv) {
    crate::common::example_activities::name_example_activities(env);
    env.exec(PREMADE_SETUP).unwrap();
    env.exec(PREMADE_HIDES_NO_RESULTS).unwrap();
}
}

#[cfg(modern_retail_api)]
const BANK_SUPPLIED_SETUP: &str = r#"
A_Admin.SetBankViewableTypes({Enum.BankType.Character})
A_Admin.SetPurchasedBankTabData(Enum.BankType.Character, {
    { ID = 10, name = 'Main Bank', icon = 134400, depositFlags = 0,
      tabCleanupConfirmation = 'clean', tabNameEditBoxHeader = 'Rename' },
})
local offer = '{"money":0,"moneyTransfer":true,"autoDeposit":true,'
    .. '"nextTab":{"ID":11,"name":"Equipment","icon":134401,"depositFlags":0,'
    .. '"tabCleanupConfirmation":"clean2","tabNameEditBoxHeader":"Rename2"},'
    .. '"offer":{"tabCost":10000,"canAfford":true,'
    .. '"purchasePromptTitle":"Buy a new bank tab","purchasePromptBody":"Cost body",'
    .. '"purchasePromptConfirmation":"Confirm?"}}'
A_Admin.SetBankAccess(Enum.BankType.Character, offer)
A_Admin.SetMoney(5000)
"#;

const PREMADE_SETUP: &str = r#"
A_Admin.SetManualClock(100)
A_Admin.ClearPremadeListings()
A_Admin.AddPremadeListing('Alpha Raid', 'Bring snacks', ExampleActivity.dungeon, 3, 5)
A_Admin.AddPremadeListing('Beta Dungeon', 'Fast run', ExampleActivity.thirdDungeon, 1, 5)
PVEFrame_ShowFrame('GroupFinderFrame', 'LFGListPVEStub')
local categories = LFGListFrame.CategorySelection
for _, button in ipairs(categories.CategoryButtons) do
    if button:IsVisible() and button.categoryID == 2 then button:Click() break end
end
categories.FindGroupButton:Click()
A_Admin.AdvanceTime(0.6)
"#;

/// `reputation_model::active`: only Retail and Forever host the reputation rows
/// that `A_Admin.SetReputationFactions` supplies.
macro_rules! reputation_model_items {
    ($($item:item)*) => {$(
        #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
        $item
    )*};
}

reputation_model_items! {
#[test]
fn reputation_bars_receive_original_values() {
    let env = load_reputation_panel();
    env.exec(if cfg!(feature = "client-wowforever") {
        FOREVER_REPUTATION_BAR_VALUES
    } else {
        REPUTATION_BAR_VALUES
    })
    .unwrap();
}

fn load_reputation_panel() -> WowLuaEnv {
    let env = crate::common::panel_fixtures::setup_env();
    env.exec(REPUTATION_SEED).unwrap();
    env
}

const REPUTATION_SEED: &str = r#"
A_Admin.SetReputationFactions({
    { factionID = 901, name = "Stormwind", reaction = 5,
      currentReactionThreshold = 3000, nextReactionThreshold = 9000, currentStanding = 4500 },
    { factionID = 902, name = "Ironforge", reaction = 4,
      currentReactionThreshold = 3000, nextReactionThreshold = 6000, currentStanding = 4200 },
})
"#;

/// Camelot/ReputationFrame.lua:641-656 gives the bar a fill share and a text, not a range.
const FOREVER_REPUTATION_BAR_VALUES: &str = r#"
local panel = assert(ReputationFrame)
local character = assert(CharacterFrame)
character.activeSubframe = "ReputationFrame"
ShowUIPanel(character)
panel:Show()
panel:Update()
for _, case in ipairs({{901, 0.25, "1,500 / 6,000"}, {902, 0.4, "1,200 / 3,000"}}) do
    local id, fill, text = unpack(case)
    local row = assert(panel.ScrollBox:FindFrameByPredicate(
        function(_, entry) return entry.factionID == id end), "row " .. id)
    local bar = row.Content.ReputationBar
    assert(math.abs(bar.fillPercent - fill) < 0.0001, id .. " fill " .. tostring(bar.fillPercent))
    assert(bar.barProgressText:find(text, 1, true), id .. " text " .. tostring(bar.barProgressText))
end
"#;

const REPUTATION_BAR_VALUES: &str = r#"
local panel = assert(ReputationFrame)
local character = assert(CharacterFrame)
character.activeSubframe = "ReputationFrame"
ShowUIPanel(character)
panel:Show()
panel:Update()
local function bar_value(id)
    local row = assert(panel.ScrollBox:FindFrameByPredicate(
        function(_, entry) return entry.factionID == id end), "row " .. id)
    local bar = row.Content.ReputationBar
    local lo, hi = bar:GetMinMaxValues()
    return bar:GetValue(), lo, hi
end
local v1, lo1, hi1 = bar_value(901)
assert(lo1 == 0 and hi1 == 6000 and v1 == 1500, "Stormwind bar " .. v1 .. "/" .. lo1 .. "-" .. hi1)
local v2, lo2, hi2 = bar_value(902)
assert(lo2 == 0 and hi2 == 3000 and v2 == 1200, "Ironforge bar " .. v2 .. "/" .. lo2 .. "-" .. hi2)
"#;
}
