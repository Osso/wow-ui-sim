//! Projections of existing player, merchant, campaign, and Mythic+ state.
use super::{borrow_state, borrow_state_mut, read_input, register_methods};
use crate::lua_api::globals::real::merchant_buyback::buyback_at;
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use std::collections::{HashMap, HashSet};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_CampaignInfo",
        &[("IsCampaignQuest", campaign_quest)],
    )?;
    register_methods(
        state,
        "C_CurrencyInfo",
        &[("IsAccountWideCurrency", account_wide_currency)],
    )?;
    register_methods(
        state,
        "C_MerchantFrame",
        &[("GetBuybackItemID", buyback_item_id)],
    )?;
    register_transmog(state)?;
    register_mythic_plus(state)
}

fn register_transmog(state: &mut LuaState) -> LuaResult<()> {
    // TransmogSetsDocumentation.lua:14 (both), 372 (Retail), 381 (Forever).
    register_methods(
        state,
        "C_TransmogSets",
        &[
            ("IsNewSource", new_source),
            ("ClearNewSource", clear_new_source),
        ],
    )
}

fn register_mythic_plus(state: &mut LuaState) -> LuaResult<()> {
    // MythicPlusInfoDocumentation.lua:29,64 (Retail and Forever).
    register_methods(
        state,
        "C_MythicPlus",
        &[
            ("GetCurrentSeasonValues", season_values),
            ("GetLastWeeklyBestInformation", last_weekly_best),
        ],
    )
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    #[cfg(feature = "client-wowforever")]
    let builder = builder.set_function(
        "AddBuybackItem",
        crate::lua_api::globals::real::merchant_buyback::add_buyback_item,
    )?;
    builder
        .set_function("SetQuestCampaignAssociations", supply_campaigns)?
        .set_function("SetCurrencyAccountWide", supply_account_wide_currency)?
        .set_function("SetNewTransmogSources", supply_new_sources)?
        .set_function("SetMythicPlusSeasonValues", supply_season_values)?
        .set_function("SetLastMythicPlusWeeklyBest", supply_last_weekly_best)
}

fn supply_campaigns(state: &mut LuaState) -> LuaResult<u32> {
    let campaigns: HashMap<i32, i32> = read_input(state)?;
    if campaigns
        .iter()
        .any(|(&quest, &campaign)| quest <= 0 || campaign <= 0)
    {
        return Err(runtime_error("quest and campaign IDs must be positive"));
    }
    borrow_state_mut(state)?.quest_log_entries.campaign_ids = campaigns;
    Ok(0)
}

// WarCampaignDocumentation.lua:124 (Retail and Forever).
fn campaign_quest(state: &mut LuaState) -> LuaResult<u32> {
    let quest = i32::from_stack(state, 1)?;
    let is_campaign = borrow_state(state)?
        .quest_log_entries
        .campaign_ids
        .get(&quest)
        .is_some_and(|id| *id > 0);
    state.push(Val::Bool(is_campaign));
    Ok(1)
}

fn supply_account_wide_currency(state: &mut LuaState) -> LuaResult<u32> {
    let currency = i32::from_stack(state, 1)?;
    let account_wide = bool::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    let info = sim
        .currency_info
        .get_mut(&currency)
        .ok_or_else(|| runtime_error("unknown currency ID"))?;
    info.is_account_wide = account_wide;
    #[cfg(feature = "client-retail")]
    {
        // INFERRED R88h253: the scenario supplies the declared account-wide flag.
        let mask = crate::c_api::c_tooltip_info_currency::FLAGS_0_ACCOUNT_WIDE;
        let flags = sim
            .currency_tooltip_inputs
            .entry(currency)
            .or_insert_with(|| {
                crate::c_api::c_tooltip_info_currency::base_currency_tooltip_inputs(currency)
            })
            .flags_0
            .get_or_insert(0);
        *flags = (*flags & !mask) | if account_wide { mask } else { 0 };
    }
    Ok(0)
}

// CurrencyInfoDocumentation.lua:426 (Retail and Forever).
fn account_wide_currency(state: &mut LuaState) -> LuaResult<u32> {
    let currency = i32::from_stack(state, 1)?;
    let account_wide = borrow_state(state)?
        .currency_info
        .get(&currency)
        .is_some_and(|info| info.is_account_wide);
    state.push(Val::Bool(account_wide));
    Ok(1)
}

// MerchantFrameDocumentation.lua:10 (Retail and Forever).
fn buyback_item_id(state: &mut LuaState) -> LuaResult<u32> {
    let Some(item) = buyback_at(state)? else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(item.item_id)));
    Ok(1)
}

fn supply_new_sources(state: &mut LuaState) -> LuaResult<u32> {
    let sources: HashSet<i64> = read_input(state)?;
    borrow_state_mut(state)?.transmog_new_sources = sources;
    Ok(0)
}

fn new_source(state: &mut LuaState) -> LuaResult<u32> {
    let source = i64::from_stack(state, 1)?;
    let is_new = borrow_state(state)?.transmog_new_sources.contains(&source);
    state.push(Val::Bool(is_new));
    Ok(1)
}

fn clear_new_source(state: &mut LuaState) -> LuaResult<u32> {
    let source = i64::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .transmog_new_sources
        .remove(&source);
    Ok(0)
}

fn supply_season_values(state: &mut LuaState) -> LuaResult<u32> {
    let display = i32::from_stack(state, 1)?;
    let milestone = i32::from_stack(state, 2)?;
    let reward = i32::from_stack(state, 3)?;
    let mut sim = borrow_state_mut(state)?;
    let model = &mut sim.mythic_plus;
    model.display_season_id = display;
    model.milestone_season_id = milestone;
    model.reward_season_id = reward;
    Ok(0)
}

fn season_values(state: &mut LuaState) -> LuaResult<u32> {
    let values = {
        let sim = borrow_state(state)?;
        let model = &sim.mythic_plus;
        [
            model.display_season_id,
            model.milestone_season_id,
            model.reward_season_id,
        ]
    };
    for value in values {
        state.push(Val::Num(f64::from(value)));
    }
    Ok(3)
}

fn supply_last_weekly_best(state: &mut LuaState) -> LuaResult<u32> {
    let best: Option<(i32, i32)> = read_input(state)?;
    borrow_state_mut(state)?.mythic_plus.last_weekly_best = best;
    Ok(0)
}

fn last_weekly_best(state: &mut LuaState) -> LuaResult<u32> {
    let best = borrow_state(state)?.mythic_plus.last_weekly_best;
    let Some((map, level)) = best else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(map)));
    state.push(Val::Num(f64::from(level)));
    Ok(2)
}
