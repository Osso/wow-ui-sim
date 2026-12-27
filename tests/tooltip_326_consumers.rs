//! Tooltip lane 326: three defects on Retail/Forever/PTR hover paths.
//!
//! 1. `GetAchievementByID` by-ID payload on Retail/PTR/Forever (number).
//!    Retail opener: Pet Journal (`Shared/Blizzard_PetCollection.lua`
//!    :750-753 via `TooltipDataHandler.lua:573`; digit-string ids).
//!    Forever/PTR: accessor-level only, no selected opener here
//!    (Forever loads Classic PetCollection). Forever achievement
//!    hyperlinks stay title-only (base) and must not fabricate
//!    completion — see `forever_hyperlink_*` regression below.
//! 2. `GetLFGDungeonReward` / `GetLFGDungeonShortageReward` returned no
//!    values on Forever/PTR; the original GroupFinder hover
//!    (`LFGDungeonReadyDialogReward_OnEnter`, `LFGFrame.lua`) reaches
//!    them through `GameTooltip:SetLFGDungeonReward` (:549-550).
//! 3. `C_TooltipInfo.GetLFGDungeon` was registered on every profile
//!    although no profile declares it and no original consumer calls it.

#![cfg(all(
    feature = "optional-tests",
    any(
        feature = "client-retail",
        feature = "client-wowforever",
        feature = "client-ptr"
    )
))]

#[path = "tooltip_full_env_helpers.rs"]
mod tooltip_full_env_helpers;

use crate::common::blizzard_addon_harness::{
    blizzard_ui_dir, load_blizzard_addon_closure_into_env, new_blizzard_addon_env,
};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{AchievementInfo, LfgTooltipReward, LfgTooltipRewardGroup};
use wow_ui_sim::screen::ScreenKind;

const ACH_ONE: i32 = 180001;
const ACH_TWO: i32 = 180002;
/// Forever has the Classic dungeon list: Wailing Caverns.
const DUNGEON_ID: i32 = if cfg!(feature = "client-wowforever") {
    1
} else {
    1203
};

fn require_source(env: &WowLuaEnv, call: &str, suffix: &str) {
    env.exec(&format!(
        "local source = debug.getinfo({call}, 'S').source:gsub('\\\\', '/'); \
         assert(source:find('{suffix}', 1, true), 'consumer must come from {suffix}: ' .. source)"
    ))
    .unwrap();
}

fn achievement(title: &str, desc: &str) -> AchievementInfo {
    AchievementInfo {
        achievement_id: 0,
        name: title.to_string(),
        points: 10,
        description: desc.to_string(),
        flags: 0,
        icon: 136243,
        reward_text: String::new(),
        is_guild: false,
        is_statistic: false,
        reward_item_id: None,
    }
}

fn seed_achievements(env: &WowLuaEnv) {
    let mut one = achievement("Alpha Pup", "Raise the alpha pup.");
    one.achievement_id = ACH_ONE;
    let mut two = achievement("Beta Pup", "Raise the beta pup.");
    two.achievement_id = ACH_TWO;
    let mut sim = env.state().borrow_mut();
    sim.achievements.insert(ACH_ONE, one);
    sim.achievements.insert(ACH_TWO, two);
}

fn assert_achievement_hover(env: &WowLuaEnv, id: i32, title: &str, desc: &str) {
    env.exec(&format!(
        "GameTooltip:Hide(); GameTooltip:ClearLines(); \
         GameTooltip:SetAchievementByID({id}); \
         local data = GameTooltip:GetPrimaryTooltipData(); \
         assert(data, 'achievement {id} must publish tooltip data'); \
         assert(data.type == Enum.TooltipDataType.Achievement, 'type=' .. tostring(data.type)); \
         assert(data.id == {id}, 'id=' .. tostring(data.id)); \
         assert(data.lines[1].leftText == '{title}', 'title=' .. tostring(data.lines[1].leftText)); \
         local last = data.lines[#data.lines]; \
         assert(last.leftText == '{desc}', 'description=' .. tostring(last.leftText)); \
         assert(last.wrapText, 'description must wrap')"
    ))
    .unwrap();
}

fn assert_string_id_policy(env: &WowLuaEnv, is_retail: bool) {
    // Retail only: digit-string resolves; Forever/PTR declare number.
    if is_retail {
        env.exec(&format!(
            "local d = C_TooltipInfo.GetAchievementByID('{ACH_ONE}'); \
             assert(d and d.id == {ACH_ONE}, 'digit-string id must resolve')"
        ))
        .unwrap();
    } else {
        env.exec(&format!(
            "local ok = pcall(C_TooltipInfo.GetAchievementByID, '{ACH_ONE}'); \
             assert(not ok, 'digit-string id must error off Retail')"
        ))
        .unwrap();
    }
}

#[test]
fn achievement_by_id_publishes_achievement_payload_on_all_declaring_profiles() {
    let env = tooltip_full_env_helpers::load_full_env_without_post_load();
    require_source(
        &env,
        "GameTooltip.SetAchievementByID",
        "TooltipDataHandler.lua",
    );
    seed_achievements(&env);
    assert_achievement_hover(&env, ACH_ONE, "Alpha Pup", "Raise the alpha pup.");
    assert_achievement_hover(&env, ACH_TWO, "Beta Pup", "Raise the beta pup.");
    let is_retail =
        wow_ui_sim::client_profile::ACTIVE == wow_ui_sim::client_profile::ClientProfile::Retail;
    assert_string_id_policy(&env, is_retail);
    env.exec("assert(C_TooltipInfo.GetAchievementByID(999999) == nil)")
        .unwrap();
}

fn assert_hyperlink_rows(env: &WowLuaEnv, is_forever: bool) {
    if is_forever {
        env.exec(
            "local d = C_TooltipInfo.GetHyperlink(GetAchievementLink(776)); \
             assert(#d.lines == 1, 'Forever hyperlink must stay title-only')",
        )
        .unwrap();
    } else {
        env.exec(
            "local d = C_TooltipInfo.GetHyperlink(GetAchievementLink(776)); \
             local f = false; for _, l in ipairs(d.lines) do f = f or l.leftText == 'Raise the future pup.'; end; \
             assert(f, 'non-Forever hyperlink keeps description row')",
        )
        .unwrap();
    }
}

#[test]
fn forever_hyperlink_achievement_does_not_fabricate_completion() {
    // Blocker 1: Forever hyperlinks title-only; no fabricated completion.
    let env = tooltip_full_env_helpers::load_full_env_without_post_load();
    let mut ach = achievement("Future Pup", "Raise the future pup.");
    ach.achievement_id = 776;
    env.state().borrow_mut().achievements.insert(776, ach);
    env.exec(
        "A_Admin.SetAchievementEarned(776, false); \
         local link = GetAchievementLink(776); assert(link); \
         local d = C_TooltipInfo.GetHyperlink(link); \
         assert(d and d.type == Enum.TooltipDataType.Achievement); \
         assert(d.lines[1].leftText == 'Future Pup')",
    )
    .unwrap();
    let is_forever =
        wow_ui_sim::client_profile::ACTIVE == wow_ui_sim::client_profile::ClientProfile::WowForever;
    assert_hyperlink_rows(&env, is_forever);
}

fn group_finder_env() -> WowLuaEnv {
    // VERIFIED (tooltip-326): Forever excludes Blizzard_GroupFinder
    // (`ExcludeLoadGameType: camelot`), so its LFGFrame hover is not
    // runtime-selected there; the accessor path below still proves the
    // shared TooltipDataHandler dispatch. Retail/PTR load the closure.
    if wow_ui_sim::client_profile::ACTIVE == wow_ui_sim::client_profile::ClientProfile::WowForever {
        return tooltip_full_env_helpers::load_full_env_without_post_load();
    }
    let ui = blizzard_ui_dir();
    let discovered = wow_ui_sim::loader::discover_blizzard_addons_for_screen(&ui, ScreenKind::Game);
    assert!(
        discovered
            .iter()
            .any(|(name, _)| name == "Blizzard_GroupFinder"),
        "game-screen TOC selection must include Blizzard_GroupFinder"
    );
    let env = new_blizzard_addon_env(&ui);
    let loaded = load_blizzard_addon_closure_into_env(&env, &ui, &["Blizzard_GroupFinder"], &[]);
    assert!(
        loaded.iter().any(|name| name == "Blizzard_GroupFinder"),
        "selected Blizzard_GroupFinder closure must load"
    );
    env
}

fn reward_item(id: u32) -> LfgTooltipReward {
    LfgTooltipReward {
        reward_id: id,
        quantity: 1,
        is_currency: false,
    }
}

fn assert_no_values(env: &WowLuaEnv) {
    // Misses stay no-values (modeled empty input publishes nothing).
    env.exec(&format!(
        "assert(select('#', C_TooltipInfo.GetLFGDungeonReward({DUNGEON_ID}, 9)) == 0, 'miss must return no values'); \
         assert(select('#', C_TooltipInfo.GetLFGDungeonShortageReward({DUNGEON_ID}, 4, 1)) == 0, 'bad tier must return no values')"
    ))
    .unwrap();
}

fn seed_lfg_group(env: &WowLuaEnv) {
    let dungeon_type_id = env
        .state()
        .borrow()
        .lfd_dungeons
        .iter()
        .find(|d| d.dungeon_id == DUNGEON_ID)
        .map(|d| d.type_id)
        .expect("fixture dungeon must exist in the default LFD catalog");
    let mut group = LfgTooltipRewardGroup {
        dungeon_id: DUNGEON_ID,
        dungeon_type_id,
        ..LfgTooltipRewardGroup::default()
    };
    group.rewards = vec![reward_item(6948), reward_item(159)];
    group.shortage_rewards[0] = vec![reward_item(6948)];
    group.shortage_rewards[2] = vec![reward_item(159)];
    let mut sim = env.state().borrow_mut();
    sim.lfg_tooltip_reward_groups.push(group);
    sim.lfg_tooltip_rewards_ready = true;
}

fn assert_accessor_hover(env: &WowLuaEnv, index: i32, getter: &str, want: u32) {
    env.exec(&format!(
        "GameTooltip:Hide(); GameTooltip:ClearLines(); \
         GameTooltip:SetLFGDungeonReward({DUNGEON_ID}, {index}); \
         local info = GameTooltip:GetPrimaryTooltipInfo(); \
         local data = GameTooltip:GetPrimaryTooltipData(); \
         assert(data, 'selected reward must publish tooltip data'); \
         assert(info and info.getterName == '{getter}', 'wrong getter'); \
         assert(data.type == Enum.TooltipDataType.Item and data.id == {want}, 'identity mismatch')"
    ))
    .unwrap();
}

fn assert_accessor_shortage(env: &WowLuaEnv, severity: i32, index: i32, getter: &str, want: u32) {
    env.exec(&format!(
        "GameTooltip:Hide(); GameTooltip:ClearLines(); \
         GameTooltip:SetLFGDungeonShortageReward({DUNGEON_ID}, {severity}, {index}); \
         local info = GameTooltip:GetPrimaryTooltipInfo(); \
         local data = GameTooltip:GetPrimaryTooltipData(); \
         assert(data, 'selected reward must publish tooltip data'); \
         assert(info and info.getterName == '{getter}', 'wrong getter'); \
         assert(data.type == Enum.TooltipDataType.Item and data.id == {want}, 'identity mismatch')"
    ))
    .unwrap();
}

fn assert_lfg_hover(
    env: &WowLuaEnv,
    reward_type: &str,
    reward_index: i32,
    severity: i32,
    getter: &str,
    want: u32,
) {
    env.exec(&format!(
        "local button = CreateFrame('Button', nil, UIParent); \
         button.rewardType = '{reward_type}'; button.rewardID = {reward_index}; \
         button.rewardArg = {severity}; \
         LFGDungeonReadyPopup.dungeonID = {DUNGEON_ID}; \
         LFGDungeonReadyDialogReward_OnEnter(button, {DUNGEON_ID}); \
         local info = GameTooltip:GetPrimaryTooltipInfo(); \
         local data = GameTooltip:GetPrimaryTooltipData(); \
         assert(data, 'selected reward must publish tooltip data'); \
         assert(info and info.getterName == '{getter}', 'wrong getter: ' .. tostring(info and info.getterName)); \
         assert(data.type == Enum.TooltipDataType.Item, 'type=' .. tostring(data.type)); \
         assert(data.id == {want}, 'id=' .. tostring(data.id))"
    ))
    .unwrap();
}

fn assert_group_finder_loaded(env: &WowLuaEnv) {
    env.exec(
        "assert(C_AddOns.IsAddOnLoaded('Blizzard_GroupFinder'), 'GroupFinder must be loaded'); \
         local source = debug.getinfo(LFGDungeonReadyDialogReward_OnEnter, 'S').source:gsub('\\\\', '/'); \
         assert(source:find('Blizzard_GroupFinder/Shared/LFGFrame.lua', 1, true), source)",
    )
    .unwrap();
}

fn assert_rewards(env: &WowLuaEnv, is_forever: bool) {
    if is_forever {
        assert_accessor_hover(env, 1, "GetLFGDungeonReward", 6948);
        assert_accessor_hover(env, 2, "GetLFGDungeonReward", 159);
        assert_accessor_shortage(env, 1, 1, "GetLFGDungeonShortageReward", 6948);
        assert_accessor_shortage(env, 3, 1, "GetLFGDungeonShortageReward", 159);
    } else {
        assert_lfg_hover(env, "reward", 1, 0, "GetLFGDungeonReward", 6948);
        assert_lfg_hover(env, "reward", 2, 0, "GetLFGDungeonReward", 159);
        assert_lfg_hover(env, "shortage", 1, 1, "GetLFGDungeonShortageReward", 6948);
        assert_lfg_hover(env, "shortage", 1, 3, "GetLFGDungeonShortageReward", 159);
    }
}

#[test]
fn lfg_reward_consumers_publish_supplied_rewards_on_all_declaring_profiles() {
    let env = group_finder_env();
    let is_forever =
        wow_ui_sim::client_profile::ACTIVE == wow_ui_sim::client_profile::ClientProfile::WowForever;
    if !is_forever {
        assert_group_finder_loaded(&env);
    }
    env.exec("assert(GameTooltip.GetPrimaryTooltipInfo ~= nil)")
        .unwrap();
    require_source(
        &env,
        "GameTooltip.SetLFGDungeonReward",
        "TooltipDataHandler.lua",
    );
    require_source(
        &env,
        "GameTooltip.SetLFGDungeonShortageReward",
        "TooltipDataHandler.lua",
    );
    seed_lfg_group(&env);
    assert_rewards(&env, is_forever);
    assert_no_values(&env);
}

#[test]
fn undeclared_lfg_dungeon_getter_is_absent() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        "assert(C_TooltipInfo.GetLFGDungeon == nil, 'undeclared GetLFGDungeon must be absent'); \
         assert(type(C_TooltipInfo.GetLFGDungeonReward) == 'function', 'declared reward getter must stay'); \
         assert(type(C_TooltipInfo.GetLFGDungeonShortageReward) == 'function', 'declared shortage getter must stay')",
    )
    .unwrap();
}
