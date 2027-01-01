use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::RustFn;
use rilua::vm::state::LuaState;
pub use sim_base::c_api::c_weekly_rewards::vault::VaultSeason;
use sim_quests::c_api::c_weekly_rewards::vault::activity_encounters;
use sim_quests::c_api::c_weekly_rewards::vault::claim_reward;
use sim_quests::c_api::c_weekly_rewards::vault::close;
use sim_quests::c_api::c_weekly_rewards::vault::current_period;
use sim_quests::c_api::c_weekly_rewards::vault::difficulty;
use sim_quests::c_api::c_weekly_rewards::vault::dungeon_runs;
use sim_quests::c_api::c_weekly_rewards::vault::enabled;
use sim_quests::c_api::c_weekly_rewards::vault::example_links;
use sim_quests::c_api::c_weekly_rewards::vault::final_retirement_warning;
use sim_quests::c_api::c_weekly_rewards::vault::has_interaction;
use sim_quests::c_api::c_weekly_rewards::vault::interact;
use sim_quests::c_api::c_weekly_rewards::vault::next_increase;
pub(crate) use sim_quests::c_api::c_weekly_rewards::vault::register_admin;
use sim_quests::c_api::c_weekly_rewards::vault::retirement_warning;

// Both declarations: WeeklyRewardsDocumentation.lua:11,39,58,84,100,117,
// 133,169,214,232,236,245. The host's tier order defines progression.
pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !enabled() {
        return Ok(());
    }
    let ns = super::super::ensure_namespace(state, "C_WeeklyRewards")?;
    for (name, method) in METHODS {
        table_set_rust_fn_static(state, ns, name, *method)?;
    }
    Ok(())
}

const METHODS: &[(&str, RustFn)] = &[
    ("AreRewardsForCurrentRewardPeriod", current_period),
    ("HasInteraction", has_interaction),
    ("ClaimReward", claim_reward),
    ("OnUIInteract", interact),
    ("CloseInteraction", close),
    ("ShouldShowRetirementMessage", retirement_warning),
    ("ShouldShowFinalRetirementMessage", final_retirement_warning),
    ("GetNumCompletedDungeonRuns", dungeon_runs),
    ("GetDifficultyIDForActivityTier", difficulty),
    ("GetNextActivitiesIncrease", next_increase),
    ("GetActivityEncounterInfo", activity_encounters),
    ("GetExampleRewardItemHyperlinks", example_links),
    (
        "GetItemHyperlink",
        super::super::c_tooltip_info_weekly::item_hyperlink,
    ),
];
