//! Host-supplied campaign catalogue; native catalogue and selection policy UNKNOWN (R88h129).

use crate::c_api::helpers::{ensure_namespace, set_table_array};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_get, table_set_static,
    val_to_string,
};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

/// R88h129: ChromieTimeUIDocumentation.lua:54–66.
#[derive(Clone, Debug)]
pub struct ChromieCampaign {
    id: u32,
    name: String,
    description: String,
    map_atlas: String,
    preview_atlas: String,
    completed: bool,
    already_on: bool,
    recommended: bool,
    sort_priority: f64,
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetChromieTimeCampaigns", set_campaigns)
}

pub(crate) fn register_c_chromie_time_surface(state: &mut LuaState) -> LuaResult<()> {
    // Forever ChromieTimeUIDocumentation.lua declares the same four blocks.
    if !matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        return Ok(());
    }

    let chromie_time = ensure_namespace(state, "C_ChromieTime")?;
    table_set_rust_fn_static(state, chromie_time, "CloseUI", close_ui)?;
    table_set_rust_fn_static(
        state,
        chromie_time,
        "GetChromieTimeExpansionOption",
        get_chromie_time_expansion_option,
    )?;
    table_set_rust_fn_static(
        state,
        chromie_time,
        "GetChromieTimeExpansionOptions",
        get_chromie_time_expansion_options,
    )?;
    table_set_rust_fn_static(
        state,
        chromie_time,
        "SelectChromieTimeOption",
        select_chromie_time_option,
    )
}

// ChromieTimeUIDocumentation.lua:11 and PlayerInteractionManagerConstantsDocumentation.lua:58.
fn close_ui(state: &mut LuaState) -> LuaResult<u32> {
    const CHROMIE_TIME: i32 = 45;
    // The original manager can already be handling a hide notification.
    // Consume the interaction without emitting a second hide event (R88h167).
    borrow_state_mut(state)?
        .active_player_interactions
        .remove(&CHROMIE_TIME);
    Ok(0)
}

fn get_chromie_time_expansion_option(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let campaign = borrow_state(state)?
        .chromie_campaigns
        .iter()
        .find(|c| c.id == id)
        .cloned();
    let value = campaign
        .as_ref()
        .map_or(Val::Nil, |c| campaign_table(state, c));
    state.push(value);
    Ok(1)
}

fn get_chromie_time_expansion_options(state: &mut LuaState) -> LuaResult<u32> {
    let campaigns = borrow_state(state)?.chromie_campaigns.clone();
    let options = create_table(state);
    for (i, campaign) in campaigns.iter().enumerate() {
        let value = campaign_table(state, campaign);
        set_table_array(state, options, i as i64 + 1, value);
    }
    state.push(options);
    Ok(1)
}

fn select_chromie_time_option(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    // INFERRED: accept only a supplied, selectable campaign. No level, quest, or
    // world-state transition is implied by this local catalogue observation.
    if sim.player.chromie_time_eligible
        && sim
            .chromie_campaigns
            .iter()
            .any(|c| c.id == id && !c.completed && !c.already_on)
    {
        for campaign in &mut sim.chromie_campaigns {
            campaign.already_on = campaign.id == id;
        }
    }
    Ok(0)
}

fn campaign_table(state: &mut LuaState, campaign: &ChromieCampaign) -> Val {
    let table = create_table(state);
    for (key, text) in [
        ("name", &campaign.name),
        ("description", &campaign.description),
        ("mapAtlas", &campaign.map_atlas),
        ("previewAtlas", &campaign.preview_atlas),
    ] {
        let value = create_string(state, text);
        table_set_static(state, table, key, value);
    }
    for (key, value) in [
        ("id", Val::Num(f64::from(campaign.id))),
        ("sortPriority", Val::Num(campaign.sort_priority)),
        ("completed", Val::Bool(campaign.completed)),
        ("alreadyOn", Val::Bool(campaign.already_on)),
        ("recommended", Val::Bool(campaign.recommended)),
    ] {
        table_set_static(state, table, key, value);
    }
    table
}

fn set_campaigns(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Table(array) = stack_val(state, 1) else {
        return Err(runtime_error("Expected campaign array"));
    };
    let len = state
        .gc
        .tables
        .get(array)
        .map_or(0, |t| t.len(&state.gc.string_arena));
    let mut campaigns = Vec::with_capacity(len);
    for i in 1..=len {
        let row = state
            .gc
            .tables
            .get(array)
            .map_or(Val::Nil, |t| t.get_int(i as i64));
        let campaign = read_campaign(state, row)?;
        if campaigns
            .iter()
            .any(|c: &ChromieCampaign| c.id == campaign.id)
        {
            return Err(runtime_error("Duplicate campaign id"));
        }
        campaigns.push(campaign);
    }
    borrow_state_mut(state)?.chromie_campaigns = campaigns;
    Ok(0)
}

fn read_campaign(state: &mut LuaState, row: Val) -> LuaResult<ChromieCampaign> {
    if !matches!(row, Val::Table(_)) {
        return Err(runtime_error("Expected campaign record"));
    }
    let id = campaign_number(state, row, "id")?;
    if id <= 0.0 || id > u32::MAX as f64 || id.fract() != 0.0 {
        return Err(runtime_error("Invalid campaign id"));
    }
    Ok(ChromieCampaign {
        id: id as u32,
        name: campaign_string(state, row, "name")?,
        description: campaign_string(state, row, "description")?,
        map_atlas: campaign_string(state, row, "mapAtlas")?,
        preview_atlas: campaign_string(state, row, "previewAtlas")?,
        completed: campaign_bool(state, row, "completed")?,
        already_on: campaign_bool(state, row, "alreadyOn")?,
        recommended: campaign_bool(state, row, "recommended")?,
        sort_priority: campaign_number(state, row, "sortPriority")?,
    })
}

fn campaign_number(state: &mut LuaState, row: Val, key: &str) -> LuaResult<f64> {
    match table_get(state, row, key) {
        Val::Num(n) if n.is_finite() => Ok(n),
        _ => Err(runtime_error(format!("Expected numeric campaign {key}"))),
    }
}

fn campaign_string(state: &mut LuaState, row: Val, key: &str) -> LuaResult<String> {
    let value = table_get(state, row, key);
    val_to_string(state, value)
        .ok_or_else(|| runtime_error(format!("Expected string campaign {key}")))
}

fn campaign_bool(state: &mut LuaState, row: Val, key: &str) -> LuaResult<bool> {
    match table_get(state, row, key) {
        Val::Bool(b) => Ok(b),
        _ => Err(runtime_error(format!("Expected boolean campaign {key}"))),
    }
}
