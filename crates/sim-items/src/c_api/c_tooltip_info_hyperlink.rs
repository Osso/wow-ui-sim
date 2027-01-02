//! R82 (70688) hyperlink service. Native UNKNOWN paths publish no fabricated rows.
//! PTR/Forever reuse of the Retail routing contract is INFERRED.
pub mod catalog;
pub mod inputs;
pub mod parse;

use crate::c_api::tooltip_getter_args::{optional_bool, optional_signed};
use crate::lua_api::global_colors::client_color_rgb;
use crate::lua_api::globals::missing_surface::tooltip_info::append_line;
use crate::lua_api::globals::missing_surface::tooltip_info::compose_tooltip;
use crate::lua_api::globals::missing_surface::tooltip_info::global_text;
use crate::lua_api::globals::missing_surface::tooltip_info::tooltip_for_currency;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::table_set;
use crate::lua_bridge::FromStack;
use parse::HyperlinkRequest;
use rilua::{LuaResult, Val, vm::state::LuaState};

pub enum HyperlinkOutput {
    Tooltip(Val),
    False,
    Unknown,
    AlreadyPublished(u32),
}

const HYPERLINK_USAGE: &str = "Usage: local data = C_TooltipInfo.GetHyperlink(hyperlink [, optionalArg1, optionalArg2, hideVendorPrice])";

pub fn parse_hyperlink_request(state: &mut LuaState) -> LuaResult<Option<HyperlinkRequest>> {
    let text = String::from_stack(state, 1)?;
    let first = optional_signed(state, 2, HYPERLINK_USAGE)?;
    let second = optional_signed(state, 3, HYPERLINK_USAGE)?;
    let hide_price = optional_bool(state, 4, HYPERLINK_USAGE)?;
    // The initializer's pre-existing second field is zero in our request model.
    Ok(parse::parse(&text, first, second, hide_price, 0))
}

pub fn currency_hyperlink_tooltip(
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

pub fn quest_hyperlink_tooltip(state: &mut LuaState, id: u32) -> LuaResult<Option<Val>> {
    let title = quest_hyperlink_title(state, id)?;
    let Some(title) = title else {
        return Ok(None);
    };
    let tooltip = compose_tooltip(state, 23.0, (id != 0).then_some(f64::from(id)));
    append_line(state, tooltip, 0.0, &title, None);
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        append_quest_state_rows(state, tooltip, id)?;
        append_quest_requirements(state, tooltip, id)?;
    }
    Ok(Some(tooltip))
}

/// The row of a quest in the log, then the text of the quest. VERIFIED on Retail and Forever (clean room answer
/// 681-8). INFERRED: the text is the short one of the objectives.
fn append_quest_state_rows(state: &mut LuaState, tooltip: Val, id: u32) -> LuaResult<()> {
    let Ok(id) = i32::try_from(id) else {
        return Ok(());
    };
    let (is_on_quest, text) = {
        let sim = borrow_state(state)?;
        let log = &sim.quest_log_entries;
        let is_on_quest = log.entries.iter().any(|entry| entry.quest_id == id);
        (is_on_quest, log.objective_narratives.get(&id).cloned())
    };
    if is_on_quest && let Some(active) = global_text(state, "QUEST_TOOLTIP_ACTIVE") {
        let color = client_color_rgb(state, "FRIENDLY_STATUS_COLOR");
        append_line(state, tooltip, 0.0, &active, color);
    }
    if let Some(text) = text.filter(|text| !text.is_empty()) {
        let color = client_color_rgb(state, "HIGHLIGHT_FONT_COLOR");
        append_line(state, tooltip, 0.0, " ", None);
        let line = append_line(state, tooltip, 0.0, &text, color);
        table_set(state, line, "wrapText", Val::Bool(true));
    }
    Ok(())
}

// VERIFIED R88h226 and answer 681-8: a positive requirements count adds a spacer and plain rows.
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
    let color = client_color_rgb(state, "HIGHLIGHT_FONT_COLOR");
    append_line(state, tooltip, 0.0, " ", None);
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

pub fn pvp_talent_spell(state: &LuaState, id: u32) -> LuaResult<Option<u32>> {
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
