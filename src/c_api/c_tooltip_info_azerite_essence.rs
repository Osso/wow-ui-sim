use crate::c_api::number_argument::read_enum_number;
use crate::c_api::tooltip_azerite_catalog_data::AzeriteEssencePowerRecord;
use crate::c_api::tooltip_getter_args;
use crate::client_profile::ACTIVE;
use crate::lua_api::globals::missing_surface::tooltip_info::{
    append_line, append_spell_to_tooltip, compose_tooltip, format_global_text, item_quality_color,
    spell_description_text,
};
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::table_set;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};
use sim_items::c_api::c_tooltip_info_azerite_essence::ESSENCE_SLOT_USAGE;
use sim_items::c_api::c_tooltip_info_azerite_essence::ESSENCE_USAGE;
use sim_items::c_api::c_tooltip_info_azerite_essence::LINE_TYPE_ESSENCE_TEXT;
use sim_items::c_api::c_tooltip_info_azerite_essence::LINE_TYPE_POWER_DESCRIPTION;
use sim_items::c_api::c_tooltip_info_azerite_essence::MAX_ESSENCE_SLOT;
use sim_items::c_api::c_tooltip_info_azerite_essence::SOURCE_STAGE_DISABLED_NEXT_RANK;
use sim_items::c_api::c_tooltip_info_azerite_essence::TOOLTIP_TYPE_AZERITE_ESSENCE;
use sim_items::c_api::c_tooltip_info_azerite_essence::active_essence_for_slot;
use sim_items::c_api::c_tooltip_info_azerite_essence::append_source_description;
use sim_items::c_api::c_tooltip_info_azerite_essence::append_source_heading;
use sim_items::c_api::c_tooltip_info_azerite_essence::essence_record;
use sim_items::c_api::c_tooltip_info_azerite_essence::failed_producer;
use sim_items::c_api::c_tooltip_info_azerite_essence::format_essence_heading;
use sim_items::c_api::c_tooltip_info_azerite_essence::major_power_row_style;
use sim_items::c_api::c_tooltip_info_azerite_essence::no_values;
use sim_items::c_api::c_tooltip_info_azerite_essence::player_owns_essence;
use sim_items::c_api::c_tooltip_info_azerite_essence::power_record;
use sim_items::c_api::c_tooltip_info_azerite_essence::required_power_records;
use sim_items::c_api::c_tooltip_info_azerite_essence::selected_essence_spell_ids;
use sim_items::c_api::c_tooltip_info_azerite_essence::selected_ranks;
use sim_items::c_api::c_tooltip_info_azerite_essence::selected_source_text;
use sim_items::c_api::c_tooltip_info_azerite_essence::slot_spell_ids;
use sim_items::c_api::c_tooltip_info_azerite_essence::source_stage_for_next_rank;
use sim_items::c_api::c_tooltip_info_azerite_essence::source_stage_for_rank;

pub(crate) fn register_essence(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        namespace,
        "GetAzeriteEssence",
        produce_azerite_essence_tooltip,
    )
}

pub(crate) fn register_slot(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        namespace,
        "GetAzeriteEssenceSlot",
        produce_azerite_essence_slot_tooltip,
    )
}

fn produce_azerite_essence_tooltip(state: &mut LuaState) -> LuaResult<u32> {
    let essence_id = tooltip_getter_args::signed(state, 1, ESSENCE_USAGE)?;
    let requested_rank = tooltip_getter_args::optional_unsigned(state, 2, ESSENCE_USAGE)?;
    // INFERRED for Forever: reuse Retail's supplied essence catalog and state model.
    if !ACTIVE.shares_retail_12_api() || essence_id < 0 {
        return no_values();
    }
    let tooltip = compose_tooltip(
        state,
        TOOLTIP_TYPE_AZERITE_ESSENCE,
        Some(f64::from(essence_id)),
    );
    build_essence_tooltip(state, tooltip, essence_id, requested_rank)
}

fn build_essence_tooltip(
    state: &mut LuaState,
    tooltip: Val,
    essence_id: i32,
    requested_rank: Option<u32>,
) -> LuaResult<u32> {
    let Some(essence) = essence_record(essence_id) else {
        return no_values();
    };
    let Some((source_rank, rank)) = selected_ranks(state, essence_id, requested_rank) else {
        return no_values();
    };
    let Some(next_rank) = source_stage_for_rank(essence_id, source_rank) else {
        return no_values();
    };
    let Some((rank_one_power, selected_power)) = required_power_records(essence_id, rank) else {
        return no_values();
    };
    let (main_spell, passive_spell) =
        selected_essence_spell_ids(state, essence_id, rank_one_power, selected_power)?;
    let source_stage = source_stage_for_next_rank(essence_id, next_rank);
    publish_essence_tooltip(
        state,
        tooltip,
        Some((essence.name, rank)),
        Some(main_spell),
        passive_spell,
        source_stage,
    )
}

fn produce_azerite_essence_slot_tooltip(state: &mut LuaState) -> LuaResult<u32> {
    // Answer 350: only the low byte counts, and a value outside the enum gives the usage alone.
    let slot = read_enum_number(state, 1, ESSENCE_SLOT_USAGE)? as u8;
    if slot > MAX_ESSENCE_SLOT {
        return Err(super::helpers::bad_argument(
            1,
            "GetAzeriteEssenceSlot",
            ESSENCE_SLOT_USAGE,
        ));
    }
    // INFERRED for Forever: reuse Retail's supplied milestone and essence state.
    if !ACTIVE.shares_retail_12_api() {
        return no_values();
    }
    let Some(essence_id) = active_essence_for_slot(state, i32::from(slot)) else {
        return no_values();
    };
    let Some((_, rank)) = selected_ranks(state, essence_id, None) else {
        return no_values();
    };
    let tooltip = compose_tooltip(
        state,
        TOOLTIP_TYPE_AZERITE_ESSENCE,
        Some(f64::from(essence_id)),
    );
    let Some((main_spell, passive_spell)) = slot_spell_ids(essence_id, rank, slot) else {
        return no_values();
    };
    publish_essence_tooltip(state, tooltip, None, main_spell, passive_spell, None)
}

fn publish_essence_tooltip(
    state: &mut LuaState,
    tooltip: Val,
    heading: Option<(&str, u32)>,
    main_spell: Option<u32>,
    passive_spell: u32,
    source_stage: Option<(i32, u32)>,
) -> LuaResult<u32> {
    let saved_top = state.top;
    state.push(tooltip);
    let result = append_essence_tooltip_rows(
        state,
        tooltip,
        heading,
        main_spell,
        passive_spell,
        source_stage,
    );
    state.top = saved_top;
    if let Err(error) = result {
        return failed_producer(state, error);
    }
    state.push(tooltip);
    Ok(1)
}

fn append_essence_tooltip_rows(
    state: &mut LuaState,
    tooltip: Val,
    heading: Option<(&str, u32)>,
    main_spell: Option<u32>,
    passive_spell: u32,
    source_stage: Option<(i32, u32)>,
) -> LuaResult<()> {
    if let Some((name, rank)) = heading {
        let text = format_essence_heading(state, name, rank)?;
        let quality = (rank + 1) as u8;
        let color = item_quality_color(quality);
        append_line(state, tooltip, LINE_TYPE_ESSENCE_TEXT, &text, Some(color));
    }
    if let Some(spell_id) = main_spell {
        append_spell_to_tooltip(state, tooltip, spell_id)?;
    }
    append_spell_to_tooltip(state, tooltip, passive_spell)?;
    if let Some((essence_id, next_rank)) = source_stage {
        append_next_rank_rows(state, tooltip, essence_id, next_rank)?;
    }
    Ok(())
}

fn append_next_rank_rows(
    state: &mut LuaState,
    tooltip: Val,
    essence_id: i32,
    next_rank: u32,
) -> LuaResult<()> {
    let Some(power) = power_record(essence_id, next_rank) else {
        return Ok(());
    };
    let source = selected_source_text(state, power)?;
    if next_rank == 1 {
        if source.is_empty() {
            return Ok(());
        }
        append_source_heading(state, tooltip, next_rank)?;
        append_source_description(state, tooltip, &source);
        return Ok(());
    }
    append_source_heading(state, tooltip, next_rank)?;
    append_source_description(state, tooltip, &source);
    append_next_rank_power_rows(state, tooltip, essence_id, next_rank, power)
}

fn append_next_rank_power_rows(
    state: &mut LuaState,
    tooltip: Val,
    essence_id: i32,
    next_rank: u32,
    power: &AzeriteEssencePowerRecord,
) -> LuaResult<()> {
    if !player_owns_essence(state, essence_id)? {
        return Ok(());
    }
    let (power_state, heading_key) = major_power_row_style(next_rank);
    append_inline_power_row(
        state,
        tooltip,
        power.major_power_description,
        heading_key,
        power_state,
    )?;
    if next_rank < SOURCE_STAGE_DISABLED_NEXT_RANK {
        append_inline_power_row(
            state,
            tooltip,
            power.minor_power_description,
            Some("AZERITE_ESSENCE_TOOLTIP_PASSIVE_POWER_INLINE"),
            "minor",
        )?;
    }
    Ok(())
}

fn append_inline_power_row(
    state: &mut LuaState,
    tooltip: Val,
    spell_id: u32,
    heading_key: Option<&str>,
    power_state: &str,
) -> LuaResult<()> {
    if crate::spell_descriptions::get_spell_description(spell_id).is_none() {
        return Ok(());
    }
    let description = spell_description_text(state, spell_id);
    if description.is_empty() {
        return Ok(());
    }
    let text = match heading_key {
        Some(key) => format_global_text(state, key, &description)?,
        None => description,
    };
    let line = append_line(state, tooltip, LINE_TYPE_POWER_DESCRIPTION, &text, None);
    table_set(state, line, "wrapText", Val::Bool(true));
    let power_state = create_string(state, power_state);
    table_set(state, line, "powerState", power_state);
    Ok(())
}
