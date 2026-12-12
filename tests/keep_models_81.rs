//! keep-models-81: Forever LFG encounter arity (R88h277 direct contract plus
//! original LFGFrame selection), Forever currency tooltip account labels
//! (VERIFIED Retail gates on the selected Camelot TokenFrame), and mount
//! lore through the original detail pane (supplied lore vs catalog absence).

use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(feature = "client-wowforever")]
fn forever_env() -> WowLuaEnv {
    let env = crate::common::forever_game_env();
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec(
        "local p=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); \
         if p then p:GetButton2():Click() end; A_Admin.SetManualClock(100)",
    )
    .unwrap();
    env
}

// ============================================================================
// Slice 1 — R88h277 (Forever direct contract): valid numeric calls publish
// four values (string-or-nil, opener, boolean, boolean) for missing
// dungeon, exhausted index, and no active proposal; invalid arguments take
// the usage-error path. Retail R88h254 shapes are preserved separately.
// ============================================================================

#[cfg(feature = "client-wowforever")]
const LFG_VALID: &str = r#"
local function arity(...) return select('#', ...) end
assert(arity(GetLFGDungeonEncounterInfo(999999001, 1)) == 4,
    "missing dungeon must publish 4 values on Forever")
assert(arity(GetLFGDungeonEncounterInfo(1203, 99)) == 4,
    "exhausted index must publish 4 values on Forever")
local a, b, c, d = GetLFGDungeonEncounterInfo(1203, 99)
assert(type(c) == "boolean" and type(d) == "boolean",
    "filler positions 3 and 4 must be booleans")
assert(arity(GetLFGProposalEncounter(1)) == 4,
    "no proposal must publish 4 values on Forever")
local p1, p2, p3, p4 = GetLFGProposalEncounter(1)
assert(type(p3) == "boolean" and type(p4) == "boolean",
    "proposal filler positions 3 and 4 must be booleans")
assert(pcall(GetLFGDungeonEncounterInfo, 1203, 1),
    "known dungeon call must not raise")
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_lfg_encounter_getters_publish_four_on_valid_calls() {
    forever_env().exec(LFG_VALID).unwrap();
}

#[cfg(feature = "client-wowforever")]
const LFG_INVALID: &str = r#"
local function expectUsage(fn, ...)
    local ok, err = pcall(fn, ...)
    assert(not ok, "invalid argument must raise the usage error")
    return err
end
local err = expectUsage(GetLFGDungeonEncounterInfo)
assert(type(err) == "string" and err:find("GetLFGDungeonEncounterInfo", 1, true),
    "usage error must name the getter, got: " .. tostring(err))
err = expectUsage(GetLFGDungeonEncounterInfo, "x", 1)
assert(type(err) == "string" and err:find("GetLFGDungeonEncounterInfo", 1, true),
    "usage error must name the getter, got: " .. tostring(err))
err = expectUsage(GetLFGProposalEncounter)
assert(type(err) == "string" and err:find("GetLFGProposalEncounter", 1, true),
    "usage error must name the getter, got: " .. tostring(err))
err = expectUsage(GetLFGProposalEncounter, "x")
assert(type(err) == "string" and err:find("GetLFGProposalEncounter", 1, true),
    "usage error must name the getter, got: " .. tostring(err))
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_lfg_encounter_getters_reject_invalid_arguments() {
    forever_env().exec(LFG_INVALID).unwrap();
}

// ============================================================================
// Slice 1b — original selection: the Forever LFGFrame reward tooltip reads
// (bossName, _, isKilled). The handler body stays gated off when no
// encounters are completed; the call itself must still succeed and the
// global must resolve to the original LFGFrame.lua handler.
// ============================================================================

#[cfg(feature = "client-wowforever")]
const LFG_REWARD_HOVER: &str = r#"
assert(type(LFGRewardsFrameEncounterList_OnEnter) == "function",
    "original LFGFrame reward hover must be selected on Forever")
local source = debug.getinfo(LFGRewardsFrameEncounterList_OnEnter, "S").source
assert(source:find("LFGFrame.lua", 1, true),
    "reward hover must come from original LFGFrame.lua, got: " .. tostring(source))
local frame = CreateFrame("Frame")
frame.dungeonID = 1203
local ok, err = pcall(LFGRewardsFrameEncounterList_OnEnter, frame)
assert(ok, "original reward hover must run, got: " .. tostring(err))
GameTooltip:Hide()
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_lfg_frame_reward_hover_selects_original_handler() {
    forever_env().exec(LFG_REWARD_HOVER).unwrap();
}

// ============================================================================
// Slice 2 — Currency tooltip account labels on Forever (Camelot TokenFrame,
// selected by Blizzard_TokenUI.toc:6-7). VERIFIED (70688, R84 via R88h253):
// account-wide gate is Flags_0 bit 24 OR Flags_1 bit 3; the transfer label
// needs a positive transfer percentage. Forever rows from its own
// CurrencyTypes.csv: 1792 Honor sets neither account bit and 0 percent
// (negative control); 3402 Merchant's Favor sets both bits (positive
// control). Labels use the selected profile globals, never literal guesses.
// Consumer: original TokenEntryMixin hover (SetCurrencyToken).
// ============================================================================

#[cfg(feature = "client-wowforever")]
const CURRENCY_HELPERS: &str = r#"
local function tooltipHas(globalName)
    local text = _G[globalName]
    assert(type(text) == "string" and text ~= "",
        "selected profile global missing: " .. globalName)
    for i = 1, GameTooltip:NumLines() do
        local line = _G['GameTooltipTextLeft' .. i]
        if line and line:GetText() == text then return true end
    end
    return false
end
local function hoverRow(currency_id, expected_name)
    ToggleCharacter('TokenFrame')
    A_Admin.AdvanceTime(.4)
    local row = TokenFrame.ScrollBox:FindFrameByPredicate(
        function(_, data) return data.currencyID == currency_id end)
    assert(row and row:IsVisible(), "currency row missing: " .. currency_id)
    assert(row.elementData.name == expected_name,
        "row name mismatch for " .. currency_id)
    assert(row.ShowCurrencyTooltip == TokenEntryMixin.ShowCurrencyTooltip,
        "original Camelot row hover not selected")
    A_Admin.SetMouseOverFrame(row)
    row:ShowCurrencyTooltip()
    A_Admin.AdvanceTime(.2)
    assert(GameTooltip:IsVisible(), "currency tooltip hidden for " .. currency_id)
    assert(GameTooltipTextLeft1:GetText() == expected_name,
        "tooltip title mismatch for " .. currency_id)
end
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_currency_tooltip_labels_follow_account_flags() {
    forever_env()
        .exec(&format!("{CURRENCY_HELPERS}{}", CURRENCY_CASES))
        .unwrap();
}

#[cfg(feature = "client-wowforever")]
const CURRENCY_CASES: &str = r#"
-- Positive: 3402 sets Flags_0 bit 24 and Flags_1 bit 3, 0 percent.
hoverRow(3402, "Merchant's Favor")
assert(tooltipHas("ACCOUNT_LEVEL_CURRENCY"),
    "account-wide label must publish for a flagged Forever currency")
assert(not tooltipHas("ACCOUNT_TRANSFERRABLE_CURRENCY"),
    "transfer label must stay off at zero transfer percentage")
GameTooltip:Hide()
HideUIPanel(CharacterFrame)
A_Admin.AdvanceTime(.4)
-- Negative: 1792 sets neither account bit and 0 percent.
hoverRow(1792, "Honor Points")
assert(not tooltipHas("ACCOUNT_LEVEL_CURRENCY"),
    "account-wide label must stay off for an unflagged currency")
assert(not tooltipHas("ACCOUNT_TRANSFERRABLE_CURRENCY"),
    "transfer label must stay off at zero transfer percentage")
GameTooltip:Hide()
HideUIPanel(CharacterFrame)
"#;

// ============================================================================
// Slice 3 — Mount lore through the original detail pane. VERIFIED (70783
// consumer): result 2 binds to Lore text, result 3 to Source text. No Mount
// catalog is committed, so seeded mounts publish empty lore. Supplied lore
// (host record) must reach the pane; unsupplied mounts stay empty. Consumer:
// original MountJournal detail pane (Classic on Forever).
// ============================================================================

#[cfg(feature = "client-wowforever")]
const MOUNT_HELPERS: &str = r#"
local function tick() A_Admin.AdvanceTime(.9) end
local function click(f) f:Click('LeftButton'); tick() end
local function selectMount(expected_id, expected_name)
    ToggleCollectionsJournal(1); tick()
    local box = MountJournal.ScrollBox
    local matches = function(data) return data.mountID == expected_id end
    box:ScrollToElementDataByPredicate(matches); tick()
    local row = assert(box:FindFrameByPredicate(
        function(_, data) return matches(data) end), expected_name .. ' mount row')
    assert(row:IsVisible() and row.name:GetText() == expected_name,
        expected_name .. ' wrong mount row')
    click(row)
    assert(MountJournal.selectedMountID == expected_id,
        expected_name .. ' not selected')
    tick()
end
"#;

#[cfg(feature = "client-wowforever")]
const MOUNT_CASES: &str = r#"
GameTooltip:Hide()
-- Input 1: supplied lore reaches the pane for mount 91.
selectMount(91, "Swift Palomino")
local supplied = "Prized by horse breeders for their discipline and steadfastness."
assert(MountJournal.MountDisplay.InfoButton.Lore:GetText() == supplied,
    "supplied lore must reach the detail pane")
local sourceA = MountJournal.MountDisplay.InfoButton.Source:GetText()
assert(type(sourceA) == "string" and sourceA ~= "",
    "mount 91 source must stay populated")
-- Input 2: unsupplied mount 6 keeps empty lore and its own source.
selectMount(6, "Brown Horse")
local absent = MountJournal.MountDisplay.InfoButton.Lore:GetText()
assert(absent == nil or absent == "",
    "unsupplied lore must stay empty, got: " .. tostring(absent))
local sourceB = MountJournal.MountDisplay.InfoButton.Source:GetText()
assert(type(sourceB) == "string" and sourceB ~= "",
    "mount 6 source must stay populated")
assert(sourceA ~= sourceB, "seeded mounts must keep distinct sources")
assert(select('#', C_MountJournal.GetMountInfoExtraByID(999999001)) == 0,
    "unknown mount must publish zero values")
"#;

#[cfg(feature = "client-wowforever")]
fn supply_mount_lore(env: &WowLuaEnv) {
    let mut sim = env.state().borrow_mut();
    for mount in sim.world.mounts.iter_mut() {
        if mount.mount_id == 91 {
            mount.lore_text =
                "Prized by horse breeders for their discipline and steadfastness.".to_owned();
        }
    }
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_mount_pane_shows_supplied_lore_and_empty_absence() {
    let env = forever_env();
    supply_mount_lore(&env);
    env.exec(&format!("{MOUNT_HELPERS}{MOUNT_CASES}")).unwrap();
}
