#[cfg(feature = "retail-12-1-5")]
use crate::lua_api::globals::missing_surface::tooltip_info::append_line;
#[cfg(feature = "retail-12-1-5")]
use crate::lua_api::globals::missing_surface::tooltip_info::empty_untyped_tooltip;
#[cfg(feature = "retail-12-1-5")]
use crate::lua_api::globals::missing_surface::tooltip_info::format_global_text;
#[cfg(any(feature = "client-wowforever", feature = "retail-12-1-5"))]
use crate::lua_api::globals::missing_surface::tooltip_info::tooltip_for_spell;
#[cfg(any(feature = "client-wowforever", feature = "retail-12-1-5"))]
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
#[cfg(feature = "retail-12-1-5")]
use crate::spell_cast_rows::{CastRowRule, cast_row_rules};
use rilua::LuaResult;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[cfg(feature = "retail-12-1-5")]
use rilua::Val;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub use sim_base::c_api::c_tooltip_info_pvp_talent::PvpTalentSlotInput;
#[cfg(feature = "retail-12-1-5")]
pub use sim_base::c_api::c_tooltip_info_pvp_talent::PvpTalentTooltipInputs;
#[cfg(feature = "retail-12-1-5")]
pub use sim_base::c_api::c_tooltip_info_pvp_talent::PvpTalentTooltipRecord;
#[cfg(feature = "retail-12-1-5")]
use sim_items::c_api::c_tooltip_info_pvp_talent::PLAIN_LINE_TYPE;
#[cfg(feature = "retail-12-1-5")]
use sim_items::c_api::c_tooltip_info_pvp_talent::PvpTalentArguments;
#[cfg(feature = "retail-12-1-5")]
use sim_items::c_api::c_tooltip_info_pvp_talent::RetailPvpTalentContext;
#[cfg(feature = "retail-12-1-5")]
use sim_items::c_api::c_tooltip_info_pvp_talent::append_talent_annotation;
use sim_items::c_api::c_tooltip_info_pvp_talent::read_pvp_talent_arguments;
#[cfg(feature = "retail-12-1-5")]
pub(crate) use sim_items::c_api::c_tooltip_info_pvp_talent::register_admin;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[cfg(any(feature = "client-wowforever", feature = "retail-12-1-5"))]
pub(crate) use sim_items::c_api::c_tooltip_info_pvp_talent::register_slot_info;
#[cfg(feature = "retail-12-1-5")]
use sim_items::c_api::c_tooltip_info_pvp_talent::resolve_spell_id;

pub(crate) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetPvpTalent", get_pvp_talent)
}

fn get_pvp_talent(state: &mut LuaState) -> LuaResult<u32> {
    let arguments = read_pvp_talent_arguments(state)?;
    #[cfg(feature = "client-wowforever")]
    {
        publish_forever_pvp_talent(state, arguments.talent_id)
    }
    #[cfg(feature = "retail-12-1-5")]
    {
        publish_retail_pvp_talent(state, arguments)
    }
}

#[cfg(feature = "client-wowforever")]
fn publish_forever_pvp_talent(state: &mut LuaState, talent_id: i32) -> LuaResult<u32> {
    let spell_id = borrow_state(state)?
        .forever_pvp_talent_spell_ids
        .get(&talent_id)
        .copied();
    let Some(spell_id) = spell_id else {
        return Ok(0);
    };
    let tooltip = tooltip_for_spell(state, spell_id);
    state.push(tooltip);
    Ok(1)
}

#[cfg(feature = "retail-12-1-5")]
fn publish_retail_pvp_talent(
    state: &mut LuaState,
    arguments: PvpTalentArguments,
) -> LuaResult<u32> {
    if arguments.talent_id == 0 {
        return crate::c_api::tooltip_data::unknown_getter_failure();
    }
    let context = {
        let sim = borrow_state(state)?;
        sim.pvp_talent_tooltip
            .catalog
            .get(&arguments.talent_id)
            .cloned()
            .map(|record| RetailPvpTalentContext {
                record,
                active_group_index: sim.pvp_talent_tooltip.active_group_index,
                player_present: sim.player.present,
            })
    };
    let Some(context) = context else {
        return crate::c_api::tooltip_data::unknown_getter_failure();
    };
    if !crate::spell_lookup::spell_exists(context.record.spell_id) {
        return crate::c_api::tooltip_data::unknown_getter_failure();
    }
    let resolved_spell_id = resolve_spell_id(state, context.record.spell_id, None)?;
    let ordinary_content =
        context.player_present && crate::spell_lookup::spell_exists(resolved_spell_id);
    compose_retail_pvp_talent(
        state,
        arguments,
        context,
        resolved_spell_id,
        ordinary_content,
    )
}

#[cfg(feature = "retail-12-1-5")]
fn compose_retail_pvp_talent(
    state: &mut LuaState,
    arguments: PvpTalentArguments,
    context: RetailPvpTalentContext,
    spell_id: u32,
    ordinary_content: bool,
) -> LuaResult<u32> {
    let tooltip = if ordinary_content {
        tooltip_for_spell(state, spell_id)
    } else {
        empty_untyped_tooltip(state)
    };
    if ordinary_content {
        append_replacement_line(state, tooltip, &context.record)?;
    }
    let local_group = if arguments.retail.is_inspect {
        None
    } else if arguments.retail.group_was_supplied {
        arguments.retail.parsed_group
    } else {
        Some(context.active_group_index)
    };
    append_talent_annotation(
        state,
        tooltip,
        arguments.talent_id,
        arguments.retail.talent_position,
        arguments.retail.is_inspect,
        local_group,
        &context.record,
    )?;
    state.push(tooltip);
    Ok(1)
}

#[cfg(feature = "retail-12-1-5")]
fn append_replacement_line(
    state: &mut LuaState,
    tooltip: Val,
    record: &PvpTalentTooltipRecord,
) -> LuaResult<()> {
    if record.overrides_spell_id == 0 {
        return Ok(());
    }

    let replacement_id = resolve_spell_id(state, record.overrides_spell_id, Some(record.spell_id))?;
    let Some(replacement) = crate::spell_lookup::get_spell_name(replacement_id) else {
        return Ok(());
    };
    if !crate::spell_lookup::spell_exists(record.overrides_spell_id) {
        return Ok(());
    }
    if cast_row_rules(record.overrides_spell_id).has(CastRowRule::HidesReplaces) {
        return Ok(());
    }

    let text = format_global_text(state, "REPLACES_SPELL", replacement)?;
    append_line(state, tooltip, PLAIN_LINE_TYPE, &text, None);
    Ok(())
}
