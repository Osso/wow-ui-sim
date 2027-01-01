//! R82 (70688) hyperlink service. Native UNKNOWN paths publish no fabricated rows.
//! PTR/Forever reuse of the Retail routing contract is INFERRED.
use sim_items::c_api::c_tooltip_info_hyperlink::HyperlinkOutput;
use sim_items::c_api::c_tooltip_info_hyperlink::currency_hyperlink_tooltip;
use sim_items::c_api::c_tooltip_info_hyperlink::parse_hyperlink_request;
use sim_items::c_api::c_tooltip_info_hyperlink::pvp_talent_spell;
use sim_items::c_api::c_tooltip_info_hyperlink::quest_hyperlink_tooltip;
pub(crate) mod catalog;
pub mod inputs;
pub mod parse;
use crate::lua_api::globals::missing_surface::tooltip_info::append_line;
use crate::lua_api::globals::missing_surface::tooltip_info::compose_tooltip;
use crate::lua_api::globals::missing_surface::tooltip_info::tooltip_for_item_context_with_sell_price;
use crate::lua_api::globals::missing_surface::tooltip_info::tooltip_for_item_hyperlink;
use crate::lua_api::globals::missing_surface::tooltip_info::tooltip_for_link_spell;
use crate::lua_api::methods::borrow_state;
use parse::{HyperlinkRequest, KeystoneLink, Marker};
use rilua::{LuaResult, Val, vm::state::LuaState};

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
