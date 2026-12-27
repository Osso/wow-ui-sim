//! keep-models-81: Forever LFG encounter arity (R88h277 direct contract plus
//! original LFGFrame selection), Forever currency tooltip account labels
//! (VERIFIED Retail gates on the selected Camelot TokenFrame), and mount
//! lore through the original detail pane (supplied lore vs catalog absence).

#[cfg(feature = "client-wowforever")]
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
// Slice 1 — R88h277/R88h281 (Forever direct contract): valid numeric calls
// publish four values (string-or-nil, opener, boolean, boolean) for a
// missing dungeon and a failed proposal gate (VERIFIED); an exhausted
// index reaching the lookup failure is INFERRED (arity verified). Invalid
// arguments raise the literal usage strings (pcall false INFERRED).
// Retail R88h254 shapes are preserved separately.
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
-- Populated dungeon row (supplied from Rust below): a killed encounter
-- must reject the all-zero filler.
local name, opener, killed, fourth = GetLFGDungeonEncounterInfo(1203, 1)
assert(name == "Supplied Boss" and killed == true and type(fourth) == "boolean",
    "populated encounter must publish its row, got: " .. tostring(name)
        .. "/" .. tostring(killed) .. "/" .. tostring(fourth))
assert(pcall(GetLFGDungeonEncounterInfo, 1203, 1),
    "known dungeon call must not raise")
"#;

#[cfg(feature = "client-wowforever")]
fn supply_killed_encounter(env: &WowLuaEnv) {
    use wow_ui_sim::lua_api::state::LfgProposalEncounter;
    env.state().borrow_mut().lfg_proposal_encounters.insert(
        1203,
        vec![LfgProposalEncounter {
            name: "Supplied Boss".to_owned(),
            killed: true,
        }],
    );
}

#[cfg(feature = "client-wowforever")]
const LFG_PROPOSAL_VALID: &str = r#"
local function arity(...) return select('#', ...) end
assert(arity(GetLFGProposalEncounter(1)) == 4,
    "no proposal must publish 4 values on Forever")
local p1, p2, p3, p4 = GetLFGProposalEncounter(1)
assert(type(p3) == "boolean" and type(p4) == "boolean",
    "proposal filler positions 3 and 4 must be booleans")
"#;

#[cfg(feature = "client-wowforever")]
const LFG_PROPOSAL_MATCHED: &str = r#"
local pname, popener, pkilled, pfourth = GetLFGProposalEncounter(1)
assert(pname == "Proposal Boss" and pkilled == true and type(pfourth) == "boolean",
    "gated proposal must publish its row, got: " .. tostring(pname)
        .. "/" .. tostring(pkilled) .. "/" .. tostring(pfourth))
"#;

#[cfg(feature = "client-wowforever")]
const LFG_PROPOSAL_UNMATCHED: &str = r#"
local function arity(...) return select('#', ...) end
local uname, uopener, ukilled, ufourth =
    GetLFGProposalEncounter(1)
assert(arity(GetLFGProposalEncounter(1)) == 4,
    "unmatched proposal must publish the empty filler")
assert(uname == nil and ukilled == false and ufourth == false,
    "failed proposal gate must not publish the supplied row, got: "
        .. tostring(uname) .. "/" .. tostring(ukilled))
"#;

#[cfg(feature = "client-wowforever")]
fn dungeon_record(id: i32) -> wow_ui_sim::lua_api::state::LfdDungeonInfo {
    use wow_ui_sim::lua_api::state::LfdDungeonInfo;
    LfdDungeonInfo {
        dungeon_id: id,
        name: format!("Supplied dungeon {id}"),
        type_id: 1,
        subtype_id: 1,
        min_level: 1,
        max_level: 60,
        rec_level: 1,
        min_rec_level: 1,
        max_rec_level: 60,
        expansion_level: 0,
        group_id: 0,
        texture_filename: String::new(),
        difficulty: 0,
        max_players: 5,
        description: String::new(),
        is_holiday: false,
        min_players: 1,
        map_name: String::new(),
        min_gear: 0,
        is_scaling_dungeon: false,
        is_random: false,
        is_follower_dungeon: false,
        training_ground_kind: None,
    }
}

#[cfg(feature = "client-wowforever")]
fn supply_active_proposal(env: &WowLuaEnv, dungeon_id: i32) {
    use wow_ui_sim::lua_api::state::{LfgProposalEncounter, LfgProposalState};
    env.state().borrow_mut().lfg_active_proposal = Some(LfgProposalState {
        category: 1,
        dungeon_id,
        encounters: vec![LfgProposalEncounter {
            name: "Proposal Boss".to_owned(),
            killed: true,
        }],
    });
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_lfg_encounter_getters_publish_four_on_valid_calls() {
    let env = forever_env();
    supply_killed_encounter(&env);
    env.exec(LFG_VALID).unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_lfg_proposal_gate_publishes_row_or_empty_filler() {
    let absent = forever_env();
    absent.exec(LFG_PROPOSAL_VALID).unwrap();
    let matched = forever_env();
    matched.state().borrow_mut().lfd_dungeons = vec![dungeon_record(1203)];
    supply_active_proposal(&matched, 1203);
    matched.exec(LFG_PROPOSAL_MATCHED).unwrap();
    let unmatched = forever_env();
    unmatched.state().borrow_mut().lfd_dungeons = vec![dungeon_record(1203)];
    supply_active_proposal(&unmatched, 999999002);
    unmatched.exec(LFG_PROPOSAL_UNMATCHED).unwrap();
}

#[cfg(feature = "client-wowforever")]
const LFG_INVALID: &str = r#"
-- R88h281: helper raise and literal usage strings VERIFIED; pcall false
-- at Lua level is INFERRED. Compare the exact usage suffix; an optional
-- location prefix before it is allowed.
local function expectUsage(fn, expected, ...)
    local ok, err = pcall(fn, ...)
    assert(not ok, "invalid argument must raise the usage error (pcall false INFERRED)")
    assert(type(err) == "string" and err:sub(-#expected) == expected,
        "usage suffix mismatch, got: " .. tostring(err))
end
expectUsage(GetLFGDungeonEncounterInfo,
    "Usage: GetLFGDungeonEncounterInfo(dungeonID, encounterIndex)")
expectUsage(GetLFGDungeonEncounterInfo,
    "Usage: GetLFGDungeonEncounterInfo(dungeonID, encounterIndex)", "x", 1)
expectUsage(GetLFGProposalEncounter,
    "Usage: GetLFGProposalEncounter(index)")
expectUsage(GetLFGProposalEncounter,
    "Usage: GetLFGProposalEncounter(index)", "x")
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_lfg_encounter_getters_reject_invalid_arguments() {
    forever_env().exec(LFG_INVALID).unwrap();
}

// ============================================================================
// Slice 2 - Currency tooltip account labels on Forever (Camelot TokenFrame,
// selected by Blizzard_TokenUI.toc:6-7 [AllowLoadGameType camelot]). Bits are
// VERIFIED facts about the CSV rows; native label gating on Forever stays
// INFERRED (gates verified on Retail 70688, R84 via R88h253). Forever rows
// (data/db2/wowforever-1.60.1.70707/CurrencyTypes.csv, tail MCRCurrencyID,
// Flags_0, Flags_1): 3485 Renown - Legacy Rank Flags_0=85721088 (bit 24 set;
// the only bit-24 row) is the positive control; 3402 Merchant's Favor
// Flags_0=33562624 (bits 13+25), Flags_1=4 (bit 2) and 1792 Honor Points
// Flags_0=2097152 (bit 21) are negatives. 3485 is absent from the shipped
// scenario list, so it is supplied as a visible row below; coverage is the
// tooltip builder line set at a supplied index (SetCurrencyToken path),
// not a shipped-pane row. Transfer percentage publishes nil for the
// shipped rows (None modeled; CSV zero does not prove a Lua numeric zero).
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
fn legacy_rank_entry() -> wow_ui_sim::lua_api::globals::currency_data::CurrencyEntry {
    use wow_ui_sim::lua_api::globals::currency_data::CurrencyEntry;
    CurrencyEntry {
        currency_id: 3485,
        name: "Renown - Legacy Rank",
        quantity: 0,
        max_quantity: 90,
        icon_file_id: 0,
        quality: 0,
        is_header: false,
        is_header_expanded: false,
        depth: 0,
        is_discovered: true,
        is_show_in_backpack: false,
    }
}

#[cfg(feature = "client-wowforever")]
fn supply_legacy_rank_row(env: &WowLuaEnv) {
    use wow_ui_sim::lua_api::state::CurrencyInfo;
    let mut sim = env.state().borrow_mut();
    sim.currency_info.insert(
        3485,
        CurrencyInfo {
            currency_id: 3485,
            name: "Renown - Legacy Rank".to_owned(),
            discovered: true,
            ..CurrencyInfo::default()
        },
    );
    sim.currency_list
        .complete_account_request(vec![legacy_rank_entry()]);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_currency_tooltip_labels_follow_account_flags() {
    let env = forever_env();
    supply_legacy_rank_row(&env);
    env.exec(&format!("{CURRENCY_HELPERS}{}", CURRENCY_CASES))
        .unwrap();
}

#[cfg(feature = "client-wowforever")]
const CURRENCY_CASES: &str = r#"
-- Positive (INFERRED gating): 3485 is the only Flags_0 bit-24 Forever row.
-- It is supplied as a visible account row above and driven through the
-- original SetCurrencyToken path at its supplied index.
local info3485 = C_CurrencyInfo.GetCurrencyInfo(3485)
assert(info3485 and info3485.transferPercentage == nil,
    "3485 transfer percentage must publish nil")
-- The supplied account row projects only under account filter 2
-- (currency_list.rs projection gate; precedent
-- tests/currency_displayed_indices.rs). Restore filter 1 afterwards.
C_CurrencyInfo.SetCurrencyFilter(2)
local idx3485
for i = 1, C_CurrencyInfo.GetCurrencyListSize() do
    local row = C_CurrencyInfo.GetCurrencyListInfo(i)
    if row and row.currencyTypesID == 3485 then idx3485 = i; break end
end
assert(idx3485, "supplied 3485 row must be reachable by list index")
GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
GameTooltip:SetCurrencyToken(idx3485)
GameTooltip:Show()
assert(GameTooltip:IsShown(), "3485 tooltip must show")
assert(tooltipHas("ACCOUNT_LEVEL_CURRENCY"),
    "account-wide label must publish for the bit-24 Forever currency")
assert(not tooltipHas("ACCOUNT_TRANSFERRABLE_CURRENCY"),
    "transfer label must stay off without a positive transfer percentage")
GameTooltip:Hide()
C_CurrencyInfo.SetCurrencyFilter(1)
-- Negative: 3402 (bits 13+25, Flags_1 bit 2) and 1792 (bit 21) through the
-- selected Camelot pane hover: no account labels, nil transfer percentage.
local info3402 = C_CurrencyInfo.GetCurrencyInfo(3402)
assert(info3402 and info3402.transferPercentage == nil,
    "3402 transfer percentage must publish nil")
hoverRow(3402, "Merchant's Favor")
assert(not tooltipHas("ACCOUNT_LEVEL_CURRENCY"),
    "account-wide label must stay off for 3402")
assert(not tooltipHas("ACCOUNT_TRANSFERRABLE_CURRENCY"),
    "transfer label must stay off for 3402")
GameTooltip:Hide()
HideUIPanel(CharacterFrame)
A_Admin.AdvanceTime(.4)
local info1792 = C_CurrencyInfo.GetCurrencyInfo(1792)
assert(info1792 and info1792.transferPercentage == nil,
    "1792 transfer percentage must publish nil")
hoverRow(1792, "Honor Points")
assert(not tooltipHas("ACCOUNT_LEVEL_CURRENCY"),
    "account-wide label must stay off for 1792")
assert(not tooltipHas("ACCOUNT_TRANSFERRABLE_CURRENCY"),
    "transfer label must stay off for 1792")
GameTooltip:Hide()
HideUIPanel(CharacterFrame)
"#;

// ============================================================================
// Slice 3 — Mount lore through the original detail pane. VERIFIED (70783
// consumer): result 2 binds to Lore text, result 3 to Source text. No Mount
// catalog is committed, so seeded mounts publish empty lore. Supplied lore
// (host record) must reach the pane; unsupplied mounts stay empty. Consumer:
// original MountJournal detail pane. Provenance: src/toc/mod.rs family_subdir
// maps Forever to Mainline; Blizzard_Collections.toc selects
// [Family]\Blizzard_MountCollection.lua (line 25), i.e. the Forever cache
// Mainline/Blizzard_MountCollection.lua, whose info bind (lines 686,
// 709-710) reads result 2 as lore and result 3 as source.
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
-- Runtime provenance (best effort): the pane update function declared in
-- the selected Mainline file (:680) should name that file. debug.getinfo
-- needs a function (frame/file arguments error in this runtime), so probe
-- the function and only assert when a source is present.
local updateFn = _G["MountJournal_UpdateMountDisplay"]
if type(updateFn) == "function" then
    local info = debug.getinfo(updateFn, "S")
    if info and info.source then
        assert(info.source:find("Blizzard_MountCollection", 1, true),
            "mount update fn must come from the selected Mainline file")
    end
end
"#;

#[cfg(feature = "client-wowforever")]
fn supply_mount_lore(env: &WowLuaEnv) {
    let mut sim = env.state().borrow_mut();
    for mount in sim.world.mounts.iter_mut() {
        // The seeded rows of this client have no source text.
        mount.source_text = format!("Fixture source {}", mount.mount_id);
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
