//! GroupLootFrame uses FunctionContainer callbacks with C_Timer.After.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "tooltip_full_env_helpers.rs"]
mod tooltip_full_env_helpers;

use std::path::Path;
use wow_ui_sim::loader::{find_toc_file, load_addon};

const GROUP_LOOT_EVENT_LIFECYCLE: &str = r#"
A_Admin.SetManualClock(0)
A_Admin.StartLootRoll(71, 60, "First", "", 4, 0)
A_Admin.StartLootRoll(72, 60, "Second", "", 4, 0)
A_Admin.FireEvent("MAIN_SPEC_NEED_ROLL", 71, 3, true)
A_Admin.FireEvent("MAIN_SPEC_NEED_ROLL", 72, 4, false)
local first, second = GroupLootFrame1, GroupLootFrame2
local firstTimer = first.NeedRollAnimFinishedCallback
local secondTimer = second.NeedRollAnimFinishedCallback
assert(first and second, "two distinct rolls must use two frames")
assert(
    firstTimer and secondTimer and firstTimer ~= secondTimer,
    ("timer mismatch: first=%s second=%s rollIDs=%s/%s animations=%s/%s"):format(
        tostring(firstTimer), tostring(secondTimer), tostring(first.rollID),
        tostring(second.rollID), tostring(first.NeedRollAnim:IsShown()),
        tostring(second.NeedRollAnim:IsShown())
    )
)
assert(first.rollID == 71 and second.rollID == 72, "frames must keep distinct roll IDs")
assert(first.NeedRollAnim:IsShown() and second.NeedRollAnim:IsShown(), "both roll animations must start")
A_Admin.FireEvent("CANCEL_LOOT_ROLL", 71)
assert(firstTimer:IsCancelled(), "cancel event must cancel its After container")
assert(not first.NeedRollAnim:IsShown(), "cancelled roll must stop its animation")
assert(not first:IsShown(), "cancel event must remove the first roll")
assert(second:IsShown() and not secondTimer:IsCancelled(), "cancelling first roll must leave second active")
A_Admin.AdvanceTime(5)
assert(not second:IsShown(), "uncancelled roll must finish through its timer")
assert(not first:IsShown(), "cancelled roll must stay removed")
"#;

#[test]
fn group_loot_events_cancel_only_the_matching_container_timer() {
    let env = tooltip_full_env_helpers::load_full_env_without_post_load();
    load_retail_game_event_router(&env);
    env.exec(GROUP_LOOT_EVENT_LIFECYCLE).unwrap();
}

#[cfg(feature = "client-retail")]
fn load_retail_game_event_router(env: &wow_ui_sim::lua_api::WowLuaEnv) {
    let ui = wow_ui_sim::client_profile::blizzard_ui_addons_dir_under(Path::new(env!(
        "WOW_UI_SIM_TEST_SOURCE_ROOT"
    )));
    let game_addon = ui.join("Blizzard_Game");
    let toc = find_toc_file(&game_addon).expect("Retail Blizzard_Game TOC must exist");
    load_addon(&env.loader_env(), &toc)
        .unwrap_or_else(|error| panic!("load Blizzard_Game from {}: {error}", toc.display()));
}

#[cfg(feature = "client-wowforever")]
fn load_retail_game_event_router(_: &wow_ui_sim::lua_api::WowLuaEnv) {}

#[cfg(feature = "client-retail")]
#[test]
fn original_group_loot_row_uses_transmog_and_native_tuple() {
    let env = tooltip_full_env_helpers::load_full_env_without_post_load();
    load_retail_game_event_router(&env);
    env.exec(LOOT_ROLL_TUPLE).unwrap();
}

#[cfg(feature = "client-retail")]
const LOOT_ROLL_TUPLE: &str = r##"
    for i, case in ipairs({{8, true, -1, 'Token'}, {7, false, 0, 'Heirloom'}}) do
        local quality, transmog, skill, name = unpack(case)
        A_Admin.StartLootRoll(i, 60000, name, 'Interface\\Icons\\INV_Misc_QuestionMark', quality, 0, '',
            {canTransmog=transmog, deSkillRequired=skill})
        local row = _G['GroupLootFrame'..i]
        assert(row:IsShown() and row.Name:GetText() == name, 'original row name')
        assert(row.TransmogButton:IsShown() == transmog and row.GreedButton:IsShown() ~= transmog,
            'original row transmog toggle')
        local borderQuality = quality == 8 and Enum.ItemQuality.Uncommon or quality
        assert(row.IconFrame.Border:GetAtlas() == ColorManager.GetAtlasDataForLootBorderItemQuality(borderQuality))
        local color = ColorManager.GetColorDataForItemQuality(quality)
        local r,g,b = row.Border:GetVertexColor()
        assert(math.abs(r-color.r)<0.001 and math.abs(g-color.g)<0.001 and math.abs(b-color.b)<0.001)
        assert(select('#', GetLootRollItemInfo(i)) == 13)
        assert(select(12, GetLootRollItemInfo(i)) == skill)
        assert(select(13, GetLootRollItemInfo(i)) == transmog)
    end
"##;
