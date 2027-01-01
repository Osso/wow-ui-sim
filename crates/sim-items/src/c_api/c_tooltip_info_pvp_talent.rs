//! Retail `C_TooltipInfo.GetPvpTalent` composition and the Forever supplied-input path.
//!
//! R44-Q20, R53 and R56 establish the Retail success path. The Retail talent catalog
//! is generated from the local-CASC export recorded in provenance; resolved
//! spell IDs and eligibility/grant outcomes remain host inputs. Forever validates
//! its arguments and composes only supplied talent-to-spell rows.

#[cfg(any(feature = "client-wowforever", feature = "retail-12-1-5"))]
use crate::c_api::tooltip_getter_args::allowed_when_untainted;
#[cfg(any(feature = "client-wowforever", feature = "retail-12-1-5"))]
use crate::c_api::tooltip_getter_args::one_based_index;
#[cfg(any(feature = "client-wowforever", feature = "retail-12-1-5"))]
use crate::c_api::tooltip_getter_args::optional_bool;
#[cfg(any(feature = "client-wowforever", feature = "retail-12-1-5"))]
use crate::c_api::tooltip_getter_args::optional_signed;
use crate::c_api::tooltip_getter_args::signed;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[cfg(any(feature = "client-wowforever", feature = "retail-12-1-5"))]
use crate::lua_api::SimState;
#[cfg(feature = "retail-12-1-5")]
use crate::lua_api::globals::missing_surface::tooltip_info::append_line;
#[cfg(feature = "retail-12-1-5")]
use crate::lua_api::globals::missing_surface::tooltip_info::format_global_numeric;
#[cfg(feature = "retail-12-1-5")]
use crate::lua_api::globals::missing_surface::tooltip_info::format_global_text;
#[cfg(feature = "retail-12-1-5")]
use crate::lua_api::globals::missing_surface::tooltip_info::global_text;
#[cfg(feature = "retail-12-1-5")]
use crate::lua_api::globals::missing_surface::tooltip_info::named_color;
use crate::lua_api::methods::borrow_state;
#[cfg(feature = "retail-12-1-5")]
use crate::lua_api::methods::borrow_state_mut;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_api::methods::table_set;
#[cfg(feature = "retail-12-1-5")]
use crate::lua_bridge::TableBuilder;
#[cfg(feature = "retail-12-1-5")]
use crate::lua_bridge::stack_val;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use rilua::Val;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub use sim_base::c_api::c_tooltip_info_pvp_talent::PvpTalentSlotInput;
#[cfg(feature = "retail-12-1-5")]
pub use sim_base::c_api::c_tooltip_info_pvp_talent::PvpTalentTooltipRecord;
#[cfg(feature = "retail-12-1-5")]
use sim_base::c_api::c_tooltip_info_pvp_talent::TALENT_POSITION_COUNT;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[cfg(feature = "retail-12-1-5")]
pub(crate) use sim_base::c_api::c_tooltip_info_pvp_talent::slot_unlock_level;

const API_NAME: &str = "C_TooltipInfo.GetPvpTalent";
const USAGE: &str = "Usage: local data = C_TooltipInfo.GetPvpTalent(talentID [, isInspect, groupIndex, talentIndex])";
#[cfg(feature = "retail-12-1-5")]
pub const PLAIN_LINE_TYPE: f64 = 0.0;
#[cfg(feature = "retail-12-1-5")]
const BLANK_LINE_TYPE: f64 = 1.0;
#[cfg(feature = "retail-12-1-5")]
const BLANK_LINE_TEXT: &str = " ";

#[cfg(feature = "retail-12-1-5")]
pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if !crate::client_profile::ACTIVE.uses_retail_model() {
        return Ok(builder);
    }
    builder
        .set_function("SetPvpTalentTooltipRecord", set_pvp_talent_tooltip_record)?
        .set_function(
            "SetPvpTalentTooltipResolution",
            set_pvp_talent_tooltip_resolution,
        )
}

#[cfg(feature = "retail-12-1-5")]
fn set_pvp_talent_tooltip_record(state: &mut LuaState) -> LuaResult<u32> {
    let talent_id = read_i32(state, 1, "talentID")?;
    let spell_id = read_u32(state, 2, "spellID")?;
    let overrides_spell_id = read_u32(state, 3, "overridesSpellID")?;
    let level_required = read_i32(state, 4, "levelRequired")?;
    let category_position_mask = read_u8(state, 5, "categoryPositionMask")?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(row) = sim.pvp_talents.info_by_id.get_mut(&talent_id) {
        row.spell_id = spell_id;
    }
    sim.pvp_talent_tooltip.catalog.insert(
        talent_id,
        PvpTalentTooltipRecord {
            spell_id,
            overrides_spell_id,
            level_required,
            category_position_mask,
            ..PvpTalentTooltipRecord::default()
        },
    );
    Ok(0)
}

#[cfg(feature = "retail-12-1-5")]
fn set_pvp_talent_tooltip_resolution(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = read_u32(state, 1, "spellID")?;
    let resolved = if stack_val(state, 2).is_nil() {
        None
    } else {
        Some(read_u32(state, 2, "resolvedSpellID")?)
    };
    let mut sim = borrow_state_mut(state)?;
    if let Some(resolved) = resolved {
        sim.pvp_talent_tooltip
            .resolved_spell_ids
            .insert(spell_id, resolved);
    } else {
        sim.pvp_talent_tooltip.resolved_spell_ids.remove(&spell_id);
    }
    Ok(0)
}

#[cfg(feature = "retail-12-1-5")]
fn read_u32(state: &LuaState, position: i32, field: &str) -> LuaResult<u32> {
    read_integer(state, position, field, 0.0, f64::from(u32::MAX)).map(|value| value as u32)
}

#[cfg(feature = "retail-12-1-5")]
fn read_i32(state: &LuaState, position: i32, field: &str) -> LuaResult<i32> {
    read_integer(
        state,
        position,
        field,
        f64::from(i32::MIN),
        f64::from(i32::MAX),
    )
    .map(|value| value as i32)
}

#[cfg(feature = "retail-12-1-5")]
fn read_u8(state: &LuaState, position: i32, field: &str) -> LuaResult<u8> {
    read_integer(state, position, field, 0.0, f64::from(u8::MAX)).map(|value| value as u8)
}

#[cfg(feature = "retail-12-1-5")]
fn read_integer(
    state: &LuaState,
    position: i32,
    field: &str,
    minimum: f64,
    maximum: f64,
) -> LuaResult<f64> {
    match stack_val(state, position) {
        Val::Num(value)
            if value.is_finite()
                && value.fract() == 0.0
                && (minimum..=maximum).contains(&value) =>
        {
            Ok(value)
        }
        _ => Err(rilua::runtime_error(format!(
            "A_Admin.SetPvpTalentTooltipRecord: {field} must be an integer in [{minimum}, {maximum}]"
        ))),
    }
}

#[derive(Clone, Copy)]
pub struct PvpTalentArguments {
    pub talent_id: i32,
    #[cfg(feature = "retail-12-1-5")]
    pub retail: RetailPvpTalentArguments,
}

#[cfg(feature = "retail-12-1-5")]
#[derive(Clone, Copy)]
pub struct RetailPvpTalentArguments {
    pub is_inspect: bool,
    pub group_was_supplied: bool,
    pub parsed_group: Option<usize>,
    pub talent_position: i32,
}

#[cfg(feature = "retail-12-1-5")]
pub struct RetailPvpTalentContext {
    pub record: PvpTalentTooltipRecord,
    pub active_group_index: usize,
    pub player_present: bool,
}

pub fn read_pvp_talent_arguments(state: &LuaState) -> LuaResult<PvpTalentArguments> {
    let talent_id = signed(state, 1, USAGE)?;
    #[cfg(feature = "client-wowforever")]
    validate_forever_optional_pvp_talent_arguments(state)?;
    #[cfg(feature = "retail-12-1-5")]
    let retail = read_retail_pvp_talent_arguments(state)?;

    Ok(PvpTalentArguments {
        talent_id,
        #[cfg(feature = "retail-12-1-5")]
        retail,
    })
}

#[cfg(feature = "client-wowforever")]
fn validate_forever_optional_pvp_talent_arguments(state: &LuaState) -> LuaResult<()> {
    // Forever's supplied source map indexes only talent ID. Other selectors are
    // validated, but they do not select records.
    let _is_inspect = optional_bool(state, 2, USAGE)?;
    let group_value = allowed_when_untainted(state, 3, API_NAME)?;
    if !group_value.is_nil() {
        let _group_index = one_based_index(state, 3, USAGE)?;
    }
    let _talent_position = optional_signed(state, 4, USAGE)?;
    Ok(())
}

#[cfg(feature = "retail-12-1-5")]
fn read_retail_pvp_talent_arguments(state: &LuaState) -> LuaResult<RetailPvpTalentArguments> {
    let is_inspect = optional_bool(state, 2, USAGE)?;
    let group_value = allowed_when_untainted(state, 3, API_NAME)?;
    let group_was_supplied = !group_value.is_nil();
    let parsed_group = if group_was_supplied {
        one_based_index(state, 3, USAGE)?
    } else {
        None
    };
    let talent_position = optional_signed(state, 4, USAGE)?.unwrap_or(0);
    Ok(RetailPvpTalentArguments {
        is_inspect,
        group_was_supplied,
        parsed_group,
        talent_position,
    })
}

#[cfg(feature = "retail-12-1-5")]
pub fn resolve_spell_id(
    state: &LuaState,
    spell_id: u32,
    excluded_spell_id: Option<u32>,
) -> LuaResult<u32> {
    let resolved = borrow_state(state)?
        .pvp_talent_tooltip
        .resolved_spell_ids
        .get(&spell_id)
        .copied()
        .unwrap_or(spell_id);
    Ok(if Some(resolved) == excluded_spell_id {
        spell_id
    } else {
        resolved
    })
}

#[cfg(feature = "retail-12-1-5")]
pub fn append_talent_annotation(
    state: &mut LuaState,
    tooltip: Val,
    talent_id: i32,
    talent_position: i32,
    is_inspect: bool,
    local_group: Option<usize>,
    record: &PvpTalentTooltipRecord,
) -> LuaResult<()> {
    if is_inspect {
        append_inspect_grant_line(state, tooltip, talent_id)?;
        return Ok(());
    }

    let Some(group_index) = local_group else {
        return Ok(());
    };
    let context = local_annotation_context(state, group_index)?;
    let Some(context) = context else {
        return Ok(());
    };
    if context.active_group_index != group_index {
        return Ok(());
    }
    if context.player_level < record.level_required {
        append_unlock_line(state, tooltip, record.level_required, false)?;
        return Ok(());
    }
    if context.selected_talents.contains(&Some(talent_id)) {
        return Ok(());
    }
    if !(0..TALENT_POSITION_COUNT).contains(&talent_position) {
        return Ok(());
    }
    let position_mask = 1_u32 << (talent_position as u32 & 31);
    if u32::from(record.category_position_mask) & position_mask == 0 {
        return Ok(());
    }

    let eligibility = record
        .eligibility_by_position
        .get(&talent_position)
        .copied();
    if eligibility.is_none() && context.rest_permission.is_none() {
        return Ok(());
    }
    append_local_eligibility_line(state, tooltip, context, record, eligibility)
}

#[cfg(feature = "retail-12-1-5")]
#[derive(Clone, Copy)]
struct LocalAnnotationContext {
    active_group_index: usize,
    player_level: i32,
    in_combat: bool,
    rest_permission: Option<bool>,
    selected_talents: [Option<i32>; TALENT_POSITION_COUNT as usize],
}

#[cfg(feature = "retail-12-1-5")]
fn local_annotation_context(
    state: &LuaState,
    group_index: usize,
) -> LuaResult<Option<LocalAnnotationContext>> {
    let sim = borrow_state(state)?;
    if !sim.player.present {
        return Ok(None);
    }
    let Some(selected_talents) = sim.pvp_talent_tooltip.groups.get(&group_index).copied() else {
        return Ok(None);
    };
    let player_level = if sim.player.effective_level != 0 {
        sim.player.effective_level
    } else {
        sim.player.level
    };
    Ok(Some(LocalAnnotationContext {
        active_group_index: sim.pvp_talent_tooltip.active_group_index,
        player_level,
        in_combat: sim.player.in_combat,
        rest_permission: sim.pvp_talent_tooltip.rest_permission,
        selected_talents,
    }))
}

#[cfg(feature = "retail-12-1-5")]
fn append_unlock_line(
    state: &mut LuaState,
    tooltip: Val,
    required_level: i32,
    wrap: bool,
) -> LuaResult<()> {
    let text = format_global_numeric(state, "UNLOCKED_AT_LEVEL", f64::from(required_level))?;
    append_colored_text_line(state, tooltip, &text, "HOSTILE_STATUS_COLOR", wrap);
    Ok(())
}

#[cfg(feature = "retail-12-1-5")]
fn append_local_eligibility_line(
    state: &mut LuaState,
    tooltip: Val,
    context: LocalAnnotationContext,
    record: &PvpTalentTooltipRecord,
    eligibility: Option<bool>,
) -> LuaResult<()> {
    // INFERRED (simulator mapping): R88at.1/at3 orders these supplied failures as
    // late level, grant rejection, then combat; display priority does not reorder eligibility.
    if record.eligibility_level_failed {
        return append_unlock_line(state, tooltip, record.level_required, true);
    }
    if record.grant_rejected_by_item {
        append_local_grant_line(state, tooltip, record)?;
        return Ok(());
    }
    if context.in_combat {
        return append_combat_error_line(state, tooltip);
    }
    if eligibility == Some(false) || context.rest_permission == Some(false) {
        return append_rest_error_line(state, tooltip);
    }
    append_preview_line(state, tooltip)
}

#[cfg(feature = "retail-12-1-5")]
fn append_combat_error_line(state: &mut LuaState, tooltip: Val) -> LuaResult<()> {
    append_key_line(
        state,
        tooltip,
        "TALENT_TOOLTIP_ADD_COMBAT_ERROR",
        "HOSTILE_STATUS_COLOR",
        true,
    )
}

#[cfg(feature = "retail-12-1-5")]
fn append_rest_error_line(state: &mut LuaState, tooltip: Val) -> LuaResult<()> {
    append_key_line(
        state,
        tooltip,
        "TALENT_TOOLTIP_ADD_REST_ERROR_PVP",
        "HOSTILE_STATUS_COLOR",
        true,
    )
}

#[cfg(feature = "retail-12-1-5")]
fn append_preview_line(state: &mut LuaState, tooltip: Val) -> LuaResult<()> {
    append_key_line(
        state,
        tooltip,
        "TALENT_TOOLTIP_ADDPREVIEWPOINT",
        "FRIENDLY_STATUS_COLOR",
        true,
    )
}

#[cfg(feature = "retail-12-1-5")]
fn append_local_grant_line(
    state: &mut LuaState,
    tooltip: Val,
    record: &PvpTalentTooltipRecord,
) -> LuaResult<bool> {
    if !record.grant_rejected_by_item {
        return Ok(false);
    }
    let Some(item_id) = record.granted_item_id.filter(|item_id| *item_id != 0) else {
        return Ok(false);
    };
    let Some(item) = borrow_state(state)?.item_info(item_id) else {
        return Ok(false);
    };

    append_blank_line(state, tooltip);
    if record.granted_by_essence {
        append_key_line(
            state,
            tooltip,
            "PVP_TALENT_GRANTED_BY_AZERITE_ESSENCE",
            "REFUND_TOOLTIP_COLOR",
            true,
        )?;
    } else {
        append_blank_line(state, tooltip);
        append_item_grant_line(state, tooltip, item.name, "REFUND_TOOLTIP_COLOR")?;
    }
    Ok(true)
}

#[cfg(feature = "retail-12-1-5")]
fn append_inspect_grant_line(state: &mut LuaState, tooltip: Val, talent_id: i32) -> LuaResult<()> {
    let item = {
        let sim = borrow_state(state)?;
        sim.inspect_specialization_cache
            .as_ref()
            .and_then(|(inspect_guid, _)| {
                sim.pvp_talent_tooltip
                    .inspect_grant_item_ids
                    .get(&(inspect_guid.clone(), talent_id))
            })
            .and_then(|item_id| sim.item_info(*item_id))
    };
    let Some(item) = item else {
        return Ok(());
    };
    append_item_grant_line(state, tooltip, item.name, "ITEM_LEGENDARY_COLOR")
}

#[cfg(feature = "retail-12-1-5")]
fn append_item_grant_line(
    state: &mut LuaState,
    tooltip: Val,
    item_name: &str,
    color_key: &str,
) -> LuaResult<()> {
    let text = format_global_text(state, "TALENT_GRANTED_BY_ITEM", item_name)?;
    append_colored_text_line(state, tooltip, &text, color_key, true);
    Ok(())
}

#[cfg(feature = "retail-12-1-5")]
fn append_key_line(
    state: &mut LuaState,
    tooltip: Val,
    key: &str,
    color_key: &str,
    wrap: bool,
) -> LuaResult<()> {
    let text = global_text(state, key)
        .ok_or_else(|| rilua::runtime_error(format!("missing localized global {key}")))?;
    append_colored_text_line(state, tooltip, &text, color_key, wrap);
    Ok(())
}

#[cfg(feature = "retail-12-1-5")]
fn append_colored_text_line(
    state: &mut LuaState,
    tooltip: Val,
    text: &str,
    color_key: &str,
    wrap: bool,
) {
    let color = named_color(state, color_key);
    let line = append_line(state, tooltip, PLAIN_LINE_TYPE, text, color);
    if wrap {
        table_set(state, line, "wrapText", Val::Bool(true));
    }
}

#[cfg(feature = "retail-12-1-5")]
fn append_blank_line(state: &mut LuaState, tooltip: Val) {
    let color = named_color(state, "NORMAL_FONT_COLOR");
    append_line(state, tooltip, BLANK_LINE_TYPE, BLANK_LINE_TEXT, color);
}

/// The record of the host, or the slot of the player with the talents of the specialization. A level
/// lock keeps the record and its talents (VERIFIED on Retail, answer 656, Q18).
#[cfg(feature = "retail-12-1-5")]
fn slot_record(sim: &SimState, slot: i32) -> Option<(PvpTalentSlotInput, Option<i32>)> {
    let inputs = &sim.pvp_talent_tooltip;
    let position = usize::try_from(slot).ok()?;
    let group = inputs.groups.get(&inputs.active_group_index);
    let selected = position
        .checked_sub(1)
        .and_then(|index| group?.get(index).copied().flatten());
    let record = match inputs.slots.get(&position) {
        Some(record) => record.clone(),
        None => {
            let level = slot_unlock_level(sim, slot)?;
            PvpTalentSlotInput {
                enabled: sim.player.level >= level,
                level,
                available_talent_ids: available_talents(sim, slot),
            }
        }
    };
    Some((record, selected))
}

#[cfg(feature = "retail-12-1-5")]
fn available_talents(sim: &SimState, slot: i32) -> Vec<i32> {
    let spec = crate::lua_api::globals::missing_surface::traits::player_spec_id(sim);
    let rows = sim.pvp_talent_tooltip.catalog.iter();
    let mut talents: Vec<i32> = rows
        .filter(|(_, row)| Some(row.spec_id) == spec && row.category_position_mask >> slot & 1 == 1)
        .map(|(&id, _)| id)
        .collect();
    talents.sort_unstable();
    talents
}

#[cfg(feature = "client-wowforever")]
fn slot_record(sim: &SimState, slot: i32) -> Option<(PvpTalentSlotInput, Option<i32>)> {
    let record = sim.pvp_talents.slot_infos.get(&slot).cloned()?;
    let index = usize::try_from(slot.checked_sub(1)?).ok()?;
    let selected = sim.pvp_talents.selected_talent_ids.get(index).copied();
    Some((record, selected.flatten()))
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub fn register_slot_info(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetPvpTalentSlotInfo", get_slot_info)
}

/// Retail `SpecializationInfoDocumentation.lua:153-165,491-499`. No record gives one nil.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_slot_info(state: &mut LuaState) -> LuaResult<u32> {
    let slot = super::helpers::read_untainted_signed32_argument(
        state,
        1,
        "GetPvpTalentSlotInfo",
        "Usage: local slotInfo = C_SpecializationInfo.GetPvpTalentSlotInfo(talentIndex)",
    )?;
    let record = slot_record(&*borrow_state(state)?, slot);
    let result = match record {
        Some((record, selected)) => push_slot_info(state, &record, selected),
        None => Val::Nil,
    };
    state.push(result);
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn push_slot_info(state: &mut LuaState, slot: &PvpTalentSlotInput, selected: Option<i32>) -> Val {
    let result = crate::lua_api::methods::create_table(state);
    table_set(state, result, "enabled", Val::Bool(slot.enabled));
    table_set(state, result, "level", Val::Num(f64::from(slot.level)));
    if let Some(id) = selected {
        table_set(state, result, "selectedTalentID", Val::Num(f64::from(id)));
    }
    let available = crate::lua_api::methods::create_table(state);
    for (position, id) in slot.available_talent_ids.iter().enumerate() {
        super::helpers::set_table_array(
            state,
            available,
            (position + 1) as i64,
            Val::Num(f64::from(*id)),
        );
    }
    table_set(state, result, "availableTalentIDs", available);
    result
}
