use crate::lua_bridge::TableBuilder;
use rilua::LuaResult;
pub(super) use sim_system::c_api::scenario_observations::modeled_reads::register;
use sim_system::c_api::scenario_observations::modeled_reads::supply_account_wide_currency;
use sim_system::c_api::scenario_observations::modeled_reads::supply_campaigns;
use sim_system::c_api::scenario_observations::modeled_reads::supply_last_weekly_best;
use sim_system::c_api::scenario_observations::modeled_reads::supply_season_values;

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    #[cfg(feature = "client-wowforever")]
    let builder = builder.set_function(
        "AddBuybackItem",
        crate::lua_api::globals::real::merchant_buyback::add_buyback_item,
    )?;
    builder
        .set_function("SetQuestCampaignAssociations", supply_campaigns)?
        .set_function("SetCurrencyAccountWide", supply_account_wide_currency)?
        .set_function("SetMythicPlusSeasonValues", supply_season_values)?
        .set_function("SetLastMythicPlusWeeklyBest", supply_last_weekly_best)
}
