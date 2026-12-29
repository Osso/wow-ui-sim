//! R82 (70688) hyperlink service. Native UNKNOWN paths publish no fabricated rows.
//! PTR/Forever reuse of the Retail routing contract is INFERRED.
pub(crate) mod catalog;
pub mod inputs;
pub mod parse;

use crate::c_api::tooltip_getter_args::{optional_bool, optional_signed};
use crate::lua_api::globals::missing_surface::tooltip_info::{
    append_line, compose_tooltip, tooltip_for_currency, tooltip_for_item_context_with_sell_price,
    tooltip_for_item_hyperlink, tooltip_for_link_spell,
};
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::FromStack;
use parse::{HyperlinkRequest, KeystoneLink, Marker};
use rilua::{LuaResult, Val, vm::state::LuaState};

enum HyperlinkOutput {
    Tooltip(Val),
    False,
    Unknown,
    AlreadyPublished(u32),
}

pub(crate) fn get_hyperlink(state: &mut LuaState) -> LuaResult<u32> {
    let Some(request) = parse_hyperlink_request(state)? else {
        return crate::c_api::tooltip_data::unknown_getter_failure();
    };
    match route_hyperlink(state, request)? {
        HyperlinkOutput::Tooltip(tooltip) => {
            state.push(tooltip);
            Ok(1)
        }
        HyperlinkOutput::False => {
            state.push(Val::Bool(false));
            Ok(1)
        }
        HyperlinkOutput::Unknown => crate::c_api::tooltip_data::unknown_getter_failure(),
        HyperlinkOutput::AlreadyPublished(results) => Ok(results),
    }
}

const HYPERLINK_USAGE: &str = "Usage: local data = C_TooltipInfo.GetHyperlink(hyperlink [, optionalArg1, optionalArg2, hideVendorPrice])";

fn parse_hyperlink_request(state: &mut LuaState) -> LuaResult<Option<HyperlinkRequest>> {
    let text = String::from_stack(state, 1)?;
    let first = optional_signed(state, 2, HYPERLINK_USAGE)?;
    let second = optional_signed(state, 3, HYPERLINK_USAGE)?;
    let hide_price = optional_bool(state, 4, HYPERLINK_USAGE)?;
    // The initializer's pre-existing second field is zero in our request model.
    Ok(parse::parse(&text, first, second, hide_price, 0))
}

fn route_hyperlink(state: &mut LuaState, request: HyperlinkRequest) -> LuaResult<HyperlinkOutput> {
    match request {
        // VERIFIED (R88h270): hyperlink item-miss returns zero values.
        HyperlinkRequest::Item(request) => {
            Ok(
                tooltip_for_item_hyperlink(state, &request.link, request.hide_vendor_price)?
                    .map_or(HyperlinkOutput::Unknown, HyperlinkOutput::Tooltip),
            )
        }
        HyperlinkRequest::Spell(request) => Ok(HyperlinkOutput::Tooltip(tooltip_for_link_spell(
            state,
            request.spell_id,
        ))),
        HyperlinkRequest::Keystone(link) => Ok(keystone_hyperlink_tooltip(state, &link)?
            .map_or(HyperlinkOutput::Unknown, HyperlinkOutput::Tooltip)),
        HyperlinkRequest::Currency { id, quantity } => {
            Ok(currency_hyperlink_tooltip(state, id, quantity)?
                .map_or(HyperlinkOutput::Unknown, HyperlinkOutput::Tooltip))
        }
        // R82 proves the service's false result, not a synchronous server response.
        HyperlinkRequest::Trade { .. } => Ok(HyperlinkOutput::False),
        other => route_special_hyperlink(state, other),
    }
}

fn route_special_hyperlink(
    state: &mut LuaState,
    request: HyperlinkRequest,
) -> LuaResult<HyperlinkOutput> {
    let output = match request {
        HyperlinkRequest::Single {
            marker: Marker::Quest,
            id,
        } => quest_hyperlink_tooltip(state, id)?
            .map_or(HyperlinkOutput::Unknown, HyperlinkOutput::Tooltip),
        HyperlinkRequest::Single {
            marker: Marker::PvpTalent,
            id,
        } => pvp_talent_hyperlink_tooltip(state, id)?
            .map_or(HyperlinkOutput::Unknown, HyperlinkOutput::Tooltip),
        HyperlinkRequest::AzeriteEssence { id, rank } => {
            essence_hyperlink_tooltip(state, id, rank)?
                .map_or(HyperlinkOutput::Unknown, HyperlinkOutput::Tooltip)
        }
        HyperlinkRequest::Achievement(link) => catalog::achievement(state, &link)?
            .map_or(HyperlinkOutput::Unknown, HyperlinkOutput::Tooltip),
        // Producer-specific descriptor rows are composed by the hyperlink route.
        other => HyperlinkOutput::AlreadyPublished(power_route(state, other)?),
    };
    Ok(output)
}

fn keystone_hyperlink_tooltip(state: &mut LuaState, link: &KeystoneLink) -> LuaResult<Option<Val>> {
    if !crate::client_profile::ACTIVE.uses_retail_model() {
        return Ok(None);
    }
    // VERIFIED R88aw: mode zero, with preview clear. Preserve common item rows.
    let item = borrow_state(state)?.item_info(link.item_id);
    let tooltip = tooltip_for_item_context_with_sell_price(state, link.item_id, item);
    if let Some(item) = item {
        super::c_tooltip_info_round7::append_linked_keystone_rows(state, tooltip, item, link)?;
    }
    Ok(Some(tooltip))
}

fn currency_hyperlink_tooltip(
    state: &mut LuaState,
    id: u32,
    quantity: i32,
) -> LuaResult<Option<Val>> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    // PTR declares GetCurrencyByID/GetHyperlink identically to Retail
    // (TooltipInfoDocumentation.lua:221,337) and seeds currency_info below.
    if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        return modeled_currency_hyperlink_tooltip(state, id, quantity);
    }
    non_retail_currency_hyperlink_tooltip(state, id, quantity)
}

fn modeled_currency_hyperlink_tooltip(
    state: &mut LuaState,
    id: u32,
    quantity: i32,
) -> LuaResult<Option<Val>> {
    let Ok(currency_id) = i32::try_from(id) else {
        return Ok(None);
    };
    let tooltip = crate::c_api::c_tooltip_info_currency::build_currency_tooltip(
        state,
        currency_id,
        Some(quantity),
    )?;
    // Forever shares the hyperlink identity contract, not Retail's D56 color rules.
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever
        && let Some(tooltip) = tooltip
    {
        crate::c_api::tooltip_data::stamp_instance(state, tooltip);
    }
    Ok(tooltip)
}

fn non_retail_currency_hyperlink_tooltip(
    state: &mut LuaState,
    id: u32,
    quantity: i32,
) -> LuaResult<Option<Val>> {
    let Some(currency) = i32::try_from(id)
        .ok()
        .and_then(crate::lua_api::globals::currency_data::get_currency_by_id)
    else {
        return Ok(None);
    };
    let tooltip = tooltip_for_currency(state, currency, Some(quantity));
    Ok(Some(tooltip))
}

fn quest_hyperlink_tooltip(state: &mut LuaState, id: u32) -> LuaResult<Option<Val>> {
    let title = quest_hyperlink_title(state, id)?;
    let Some(title) = title else {
        return Ok(None);
    };
    let tooltip = compose_tooltip(state, 23.0, (id != 0).then_some(f64::from(id)));
    append_line(state, tooltip, 0.0, &title, None);
    if crate::client_profile::ACTIVE.uses_retail_model() {
        append_quest_requirements(state, tooltip, id)?;
    }
    Ok(Some(tooltip))
}

// VERIFIED R88h226: a positive requirements count adds a spacer and plain rows.
// INFERRED: the model's supplied objective count and rows drive this branch.
fn append_quest_requirements(state: &mut LuaState, tooltip: Val, id: u32) -> LuaResult<()> {
    use crate::c_api::quest_objectives::{objective_count, objectives_for_quest};
    let Ok(id) = i32::try_from(id) else {
        return Ok(());
    };
    let text = {
        let sim = borrow_state(state)?;
        let log = &sim.quest_log_entries;
        let count = objective_count(log, id);
        if count <= 0 {
            return Ok(());
        }
        objectives_for_quest(log, id)
            .iter()
            .take(count as usize)
            .map(|row| format!(" - {}", row.text))
            .collect::<Vec<_>>()
    };
    let heading = crate::c_api::global_val(state, "QUEST_TOOLTIP_REQUIREMENTS");
    let heading = crate::lua_api::methods::val_to_string(state, heading)
        .ok_or_else(|| rilua::runtime_error("Missing QUEST_TOOLTIP_REQUIREMENTS string"))?;
    let color = crate::lua_api::global_colors::client_color_rgb(state, "HIGHLIGHT_FONT_COLOR");
    append_line(state, tooltip, 1.0, " ", None);
    append_line(state, tooltip, 0.0, &heading, None);
    for row in text {
        append_line(state, tooltip, 0.0, &row, color);
    }
    Ok(())
}

fn quest_hyperlink_title(state: &LuaState, id: u32) -> LuaResult<Option<String>> {
    use crate::client_profile::ACTIVE;
    if ACTIVE.shares_retail_12_api() {
        // INFERRED R88h218/R88h226: known catalog records resolve after abandon.
        // Native record availability after abandonment is UNKNOWN.
        let Ok(id) = i32::try_from(id) else {
            return Ok(None);
        };
        return crate::lua_api::globals::quest_surface::quest_title_for_id(state, id);
    }
    Ok(borrow_state(state)?
        .quest_log_entries
        .entries
        .iter()
        .find(|entry| entry.quest_id as u32 == id)
        .map(|entry| entry.title.clone()))
}

fn pvp_talent_hyperlink_tooltip(state: &mut LuaState, id: u32) -> LuaResult<Option<Val>> {
    let Some(spell_id) = pvp_talent_spell(state, id)? else {
        return Ok(None);
    };
    // R82 secondaryFlag=true suppresses all grant/inspect annotations.
    Ok(Some(tooltip_for_link_spell(state, spell_id)))
}

fn essence_hyperlink_tooltip(state: &mut LuaState, id: u32, rank: u32) -> LuaResult<Option<Val>> {
    let input = borrow_state(state)?
        .hyperlink_tooltip
        .essence_spells
        .get(&(id, rank))
        .cloned();
    let Some(input) = input else {
        return Ok(None);
    };
    let tooltip = compose_tooltip(state, 8.0, Some(f64::from(id)));
    append_line(state, tooltip, 0.0, &input.main_heading, None);
    append_spell_lines(state, tooltip, input.main_spell_id);
    append_line(state, tooltip, 0.0, &input.passive_heading, None);
    append_spell_lines(state, tooltip, input.passive_spell_id);
    Ok(Some(tooltip))
}

fn pvp_talent_spell(state: &LuaState, id: u32) -> LuaResult<Option<u32>> {
    #[cfg(feature = "retail-12-1-5")]
    {
        return Ok(borrow_state(state)?
            .pvp_talent_tooltip
            .catalog
            .get(&(id as i32))
            .map(|row| row.spell_id));
    }
    #[cfg(not(feature = "retail-12-1-5"))]
    {
        let _ = (state, id);
        Ok(None)
    }
}

fn power_route(state: &mut LuaState, request: HyperlinkRequest) -> LuaResult<u32> {
    let tooltip = match request {
        HyperlinkRequest::ArtifactPower { id, base, total } => {
            catalog::artifact(state, id, base, total)?
        }
        HyperlinkRequest::Conduit { id, rank } => catalog::conduit(state, id, rank)?,
        HyperlinkRequest::Single {
            marker: Marker::Mount,
            id,
        } if crate::client_profile::ACTIVE.uses_retail_model() => {
            crate::lua_api::globals::missing_surface::tooltip_info::tooltip_for_mount_link(
                state, id,
            )
        }
        _ => None,
    };
    match tooltip {
        Some(tooltip) => {
            state.push(tooltip);
            Ok(1)
        }
        None => crate::c_api::tooltip_data::unknown_getter_failure(),
    }
}

fn append_spell_lines(state: &mut LuaState, tooltip: Val, spell_id: u32) {
    use crate::lua_api::methods::{table_get, table_set_num};
    let saved_top = state.top;
    state.push(tooltip);
    let spell = tooltip_for_link_spell(state, spell_id);
    state.push(spell);
    let source = table_get(state, spell, "lines");
    let destination = table_get(state, tooltip, "lines");
    let (Val::Table(source), Val::Table(destination)) = (source, destination) else {
        state.top = saved_top;
        return;
    };
    let rows: Vec<_> = (1..)
        .map_while(|index| {
            let row = state.gc.tables.get(source)?.get_int(index);
            (row != Val::Nil).then_some(row)
        })
        .collect();
    let mut index = 1;
    while state
        .gc
        .tables
        .get(destination)
        .is_some_and(|rows| rows.get_int(index) != Val::Nil)
    {
        index += 1;
    }
    for row in rows {
        table_set_num(state, destination, index as f64, row);
        index += 1;
    }
    state.top = saved_top;
}
