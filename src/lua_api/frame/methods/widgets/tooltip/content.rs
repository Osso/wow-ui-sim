//! Tooltip content population methods.

use super::super::shared::opt_string;
use super::health_bar::{follow_unit_health, show_health_bar};
use super::line_frames::{table_array_get, tooltip_line_from_table};
use super::sizing::refresh_tooltip_geometry;
use crate::c_api::action_macros::{
    MacroTarget, ResolvedAction, resolve_action, takes_attack_branch,
};
use crate::c_api::c_tooltip_info_equipment_set::equipment_set_tooltip;
use crate::c_api::c_tooltip_info_hyperlink::parse::{HyperlinkRequest, parse};
use crate::c_api::helpers::parse_numeric_string;
use crate::c_api::merchant_repair::{bag_repair_quote, equipped_repair_quote};
use crate::client_profile::ACTIVE;
use crate::lua_api::frame::methods::core_state::show_or_hide;
use crate::lua_api::globals::missing_surface::tooltip_info::{
    TOOLTIP_GETTERS, tooltip_for_button_spell, trade_skill_item_tooltip, unit_guid,
};
use crate::lua_api::globals::real::wrath_spell_slots::SpellSlot;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, call_function_state_multi, create_string,
    create_table, frame_id_from_stack, frame_ref, registry_get, table_get, table_set,
    table_set_num, val_to_string,
};
use crate::lua_api::script_helpers::{ScriptRun, get_dispatch_script, run_script_entry_reporting};
use crate::lua_api::state::SimState;
use crate::lua_api::tooltip::TooltipLine;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn c_tooltip_info_method(
    state: &mut LuaState,
    method: &str,
    args: &[Val],
) -> LuaResult<Val> {
    let getters = registry_get(state, TOOLTIP_GETTERS);
    let func = table_get(state, getters, method);
    let tooltip = call_function_state(state, func, args)?;
    super::shown_item::stamp_link(state, tooltip, method, args)?;
    Ok(tooltip)
}

fn apply_tooltip_table(
    state: &mut LuaState,
    tooltip_id: u64,
    tooltip: Val,
    spell_id: Option<u32>,
) -> LuaResult<bool> {
    let lines = payload_lines(state, tooltip);
    apply_payload_lines(state, tooltip_id, tooltip, lines, spell_id)
}

fn payload_lines(state: &mut LuaState, tooltip: Val) -> Vec<TooltipLine> {
    let lines_table = table_get(state, tooltip, "lines");
    tooltip_lines_from_table(state, lines_table)
}

fn apply_payload_lines(
    state: &mut LuaState,
    tooltip_id: u64,
    tooltip: Val,
    lines: Vec<TooltipLine>,
    spell_id: Option<u32>,
) -> LuaResult<bool> {
    // The clear of the Mists rules ends this permission.
    let allow_show_with_no_lines = !ACTIVE.follows_mists_tooltip_rules()
        && tooltip_allows_showing_without_lines(state, tooltip_id)?;
    let has_lines = !lines.is_empty();
    set_primary_tooltip_data(state, tooltip_id, tooltip)?;

    apply_tooltip_lines(
        state,
        tooltip_id,
        lines,
        spell_id,
        has_lines || allow_show_with_no_lines,
    )?;
    super::row_textures::attach_socket_pictures(state, tooltip_id, tooltip)?;
    super::shown_item::record(state, tooltip_id, tooltip)?;
    Ok(has_lines)
}

fn set_primary_tooltip_data(
    state: &mut LuaState,
    tooltip_id: u64,
    tooltip_data: Val,
) -> LuaResult<()> {
    let tooltip = frame_ref(state, tooltip_id)?;
    let info = primary_tooltip_info(state, tooltip);
    table_set(state, info, "tooltipData", tooltip_data);
    table_set(state, tooltip, "processingInfo", info);

    let info_list = primary_tooltip_info_list(state, tooltip);
    if let Val::Table(info_list_ref) = info_list {
        table_set_num(state, info_list_ref, 1.0, info);
    }
    Ok(())
}

fn primary_tooltip_info(state: &mut LuaState, tooltip: Val) -> Val {
    match table_get(state, tooltip, "processingInfo") {
        Val::Table(_) => table_get(state, tooltip, "processingInfo"),
        _ => create_table(state),
    }
}

fn primary_tooltip_info_list(state: &mut LuaState, tooltip: Val) -> Val {
    match table_get(state, tooltip, "infoList") {
        Val::Table(_) => table_get(state, tooltip, "infoList"),
        _ => {
            let info_list = create_table(state);
            table_set(state, tooltip, "infoList", info_list);
            info_list
        }
    }
}

fn tooltip_allows_showing_without_lines(state: &LuaState, tooltip_id: u64) -> LuaResult<bool> {
    let sim = borrow_state(state)?;
    Ok(sim
        .tooltips
        .get(&tooltip_id)
        .map(|td| td.allow_show_with_no_lines)
        .unwrap_or(false))
}

/// Replaces the rows. The clients with the Mists rules clear the tooltip first, and the caller
/// ends with `run_script_then_show`. On these clients `visible` is false only for a payload
/// without rows: the stock `PaperDollItemSlotButton_OnEnter` writes a text after an empty
/// `SetInventoryItem`, so the tooltip hides but keeps its owner.
pub(super) fn apply_tooltip_lines(
    state: &mut LuaState,
    tooltip_id: u64,
    lines: Vec<TooltipLine>,
    spell_id: Option<u32>,
    visible: bool,
) -> LuaResult<()> {
    let shown_by_caller = visible && ACTIVE.follows_mists_tooltip_rules();
    if ACTIVE.follows_mists_tooltip_rules() {
        super::line_data::clear_tooltip(state, tooltip_id)?;
    }
    replace_tooltip_rows(state, tooltip_id, lines, spell_id)?;
    super::rows::sync_replaced_rows(state, tooltip_id)?;
    let wrath = crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath;
    let mut sim = borrow_state_mut(state)?;
    refresh_tooltip_geometry(&mut sim, tooltip_id);
    // 12340 content setters show the tooltip through `ShowThis`, which runs
    // `CalculateSize` synchronously (tooltip-addtexture-12340.md).
    if visible && wrath {
        super::sizing::size_wrath_tooltip_on_show(&mut sim, tooltip_id);
    }
    if !shown_by_caller {
        sim.set_frame_visible(tooltip_id, visible);
    }
    Ok(())
}

fn replace_tooltip_rows(
    state: &mut LuaState,
    tooltip_id: u64,
    mut lines: Vec<TooltipLine>,
    spell_id: Option<u32>,
) -> LuaResult<()> {
    lines.iter_mut().for_each(TooltipLine::choose_words);
    super::health_bar::hide_health_bar(state, tooltip_id)?;
    let mut sim = borrow_state_mut(state)?;
    let td = sim.tooltips.entry(tooltip_id).or_default();
    td.lines = lines;
    td.anchored_left_lines = 0;
    super::attachments::release_tooltip_attachments(&mut sim, tooltip_id);
    let td = sim.tooltips.entry(tooltip_id).or_default();
    td.spell_id = spell_id;
    td.shown_item = None;
    td.unit_token = None;
    td.unit_name = None;
    td.unit_guid = None;
    Ok(())
}

fn tooltip_lines_from_table(state: &mut LuaState, lines_table: Val) -> Vec<TooltipLine> {
    // Resolving named colors runs the `_G` `__index` bootstrap, which can
    // allocate. Keep the line tables reachable while they are parsed.
    let saved_top = state.top;
    state.push(lines_table);
    let mut lines = Vec::new();
    let mut index = 1;
    loop {
        let line = table_array_get(state, lines_table, index);
        if !matches!(line, Val::Table(_)) {
            state.top = saved_top;
            return lines;
        }
        lines.extend(row_from_table(state, line));
        index += 1;
    }
}

/// The row of a payload line; a plain line without text has none.
pub(super) fn row_from_table(state: &mut LuaState, line: Val) -> Option<TooltipLine> {
    // The stock Lua gives a line without a type of its own to `AddLine` or `AddDoubleLine`.
    let is_plain = table_get(state, line, "type") == Val::Num(0.0);
    tooltip_line_from_table(state, line).filter(|line| {
        !is_plain || super::line_data::has_text(&line.left_text, line.right_text.as_deref())
    })
}

fn populate_tooltip_from_method(
    state: &mut LuaState,
    tooltip_id: u64,
    method: &str,
    args: &[Val],
    spell_id: Option<u32>,
) -> LuaResult<bool> {
    let has_lines = fill_from_method(state, tooltip_id, method, args, spell_id)?;
    if has_lines {
        run_script_then_show(state, tooltip_id, None)?;
    }
    Ok(has_lines)
}

/// Replaces the rows. The caller runs the script and shows the tooltip.
fn fill_from_method(
    state: &mut LuaState,
    tooltip_id: u64,
    method: &str,
    args: &[Val],
    spell_id: Option<u32>,
) -> LuaResult<bool> {
    let tooltip = c_tooltip_info_method(state, method, args)?;
    apply_tooltip_table(state, tooltip_id, tooltip, spell_id)
}

/// As `populate_tooltip_from_method`, with `script` on the new rows.
fn populate_then_run(
    state: &mut LuaState,
    tooltip_id: u64,
    method: &str,
    args: &[Val],
    spell_id: Option<u32>,
    script: &str,
) -> LuaResult<bool> {
    let has_lines = fill_from_method(state, tooltip_id, method, args, spell_id)?;
    if has_lines {
        run_script_then_show(state, tooltip_id, Some(script))?;
    }
    Ok(has_lines)
}

/// The end of a content setter: `script`, then the `Show` of Lua. It hides a tooltip without
/// an owner, and `OnShow` runs only for a hidden one. VERIFIED on Mists (clean room answer 345,
/// part 1), INFERRED on Era and Anniversary. On the other clients the rows are already shown.
pub(super) fn run_script_then_show(
    state: &mut LuaState,
    tooltip_id: u64,
    script: Option<&str>,
) -> LuaResult<()> {
    if let Some(script) = script {
        fire_tooltip_script(state, tooltip_id, script);
    }
    if ACTIVE.follows_mists_tooltip_rules() {
        show_or_hide(state, tooltip_id, true)?;
    }
    Ok(())
}

fn set_displayed_unit(state: &mut LuaState, tooltip_id: u64, unit_token: String) -> LuaResult<()> {
    let unit_guid = unit_guid(state, &unit_token);
    let mut sim = borrow_state_mut(state)?;
    let Some(td) = sim.tooltips.get_mut(&tooltip_id) else {
        return Ok(());
    };
    td.unit_name = td.lines.first().map(|line| line.left_text.clone());
    td.unit_token = Some(unit_token);
    td.unit_guid = unit_guid;
    Ok(())
}

pub(super) fn fire_tooltip_script(state: &mut LuaState, tooltip_id: u64, script_name: &str) {
    let Some(handler) = get_dispatch_script(state, tooltip_id, script_name) else {
        return;
    };
    let Ok(self_ref) = frame_ref(state, tooltip_id) else {
        return;
    };
    let _ = run_script_entry_reporting(state, ScriptRun::STORED, &handler, &[self_ref]);
}

pub(super) fn fire_tooltip_script_with_args(
    state: &mut LuaState,
    tooltip_id: u64,
    script_name: &str,
    args: &[Val],
) {
    let Some(handler) = get_dispatch_script(state, tooltip_id, script_name) else {
        return;
    };
    let Ok(self_ref) = frame_ref(state, tooltip_id) else {
        return;
    };
    let mut call_args = Vec::with_capacity(args.len() + 1);
    call_args.push(self_ref);
    call_args.extend_from_slice(args);
    let _ = run_script_entry_reporting(state, ScriptRun::STORED, &handler, &call_args);
}

pub(super) fn set_wrath_spell(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let record = crate::lua_api::globals::real::wrath_spell_slots::find_numeric_spell_slot(
        state, 2, "SetSpell",
    )?;
    if let Some(record) = record {
        let spell_id = record.spell_id;
        let lines = wrath_spell_lines(state, record)?;
        apply_tooltip_lines(state, tooltip_id, lines, Some(spell_id), true)?;
    }
    state.push(Val::Nil);
    Ok(1)
}

/// `SetEquipmentSet(name)`: the set name, then its items (INFERRED content).
pub(super) fn set_wrath_equipment_set(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let argument = stack_val(state, 2);
    let name = val_to_string(state, argument).unwrap_or_default();
    let lines = {
        let sim = borrow_state(state)?;
        let sets = &sim.equipment_manager.sets;
        let Some(set) = sets.iter().find(|set| set.name == name) else {
            return Ok(0);
        };
        let items: std::collections::BTreeMap<_, _> = set.item_ids.iter().collect();
        let names = items
            .values()
            .filter_map(|&&item_id| sim.item_info(item_id))
            .map(|item| item.name.to_string());
        std::iter::once(name)
            .chain(names)
            .map(plain_tooltip_line)
            .collect()
    };
    apply_tooltip_lines(state, tooltip_id, lines, None, true)?;
    Ok(0)
}

/// The rows of the tooltip by spell ID, with the rank on the right of the name (INFERRED).
fn wrath_spell_lines(state: &mut LuaState, record: SpellSlot) -> LuaResult<Vec<TooltipLine>> {
    let title = TooltipLine {
        right_text: Some(record.rank).filter(|rank| !rank.is_empty()),
        right_color: (0.5, 0.5, 0.5),
        ..plain_tooltip_line(record.name)
    };
    let rows = spell_lines(state, record.spell_id)?;
    Ok(std::iter::once(title)
        .chain(rows.into_iter().skip(1))
        .collect())
}

pub(super) fn set_spell_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    if ACTIVE.follows_mists_tooltip_rules() {
        return super::native_setters::set_spell_by_id(state, tooltip_id);
    }
    let spell_id = stack_val(state, 2);
    let spell_id_num = match spell_id {
        Val::Num(value) if value > 0.0 => Some(value as u32),
        _ => None,
    };
    populate_then_run(
        state,
        tooltip_id,
        "GetSpellByID",
        &[spell_id],
        spell_id_num,
        "OnTooltipSetSpell",
    )?;
    Ok(0)
}

pub(super) fn set_shapeshift(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let slot = match stack_val(state, 2) {
        Val::Num(value) if value > 0.0 => value as usize,
        _ => return Ok(0),
    };
    let Some((name, spell_id)) = shapeshift_tooltip_data(state, slot)? else {
        return Ok(0);
    };

    if crate::lua_api::globals::missing_surface::tooltip_info::uses_stance_spell_content() {
        fill_from_method(
            state,
            tooltip_id,
            "GetShapeshift",
            &[Val::Num(slot as f64)],
            Some(spell_id),
        )?;
    } else {
        set_tooltip_single_line(state, tooltip_id, name, Some(spell_id))?;
        let tooltip_data = spell_tooltip_data(state, spell_id);
        set_primary_tooltip_data(state, tooltip_id, tooltip_data)?;
    }
    run_script_then_show(state, tooltip_id, Some("OnTooltipSetSpell"))?;
    Ok(0)
}

fn shapeshift_tooltip_data(state: &mut LuaState, slot: usize) -> LuaResult<Option<(String, u32)>> {
    let zero_based = slot.saturating_sub(1);
    Ok(borrow_state(state)?
        .shapeshift_forms
        .get(zero_based)
        .map(|form| (form.name.clone(), form.spell_id)))
}

/// The `SetItemByID` content for an item the caller resolved.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub(super) fn set_item_tooltip(
    state: &mut LuaState,
    tooltip_id: u64,
    item_id: u32,
) -> LuaResult<()> {
    let item = [Val::Num(f64::from(item_id))];
    populate_then_run(
        state,
        tooltip_id,
        "GetItemByID",
        &item,
        None,
        "OnTooltipSetItem",
    )?;
    Ok(())
}

pub(super) fn set_item_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    if ACTIVE.follows_mists_tooltip_rules() {
        return super::native_setters::set_item_by_id(state, tooltip_id);
    }
    let item_id = stack_val(state, 2);
    populate_then_run(
        state,
        tooltip_id,
        "GetItemByID",
        &[item_id],
        None,
        "OnTooltipSetItem",
    )?;
    Ok(0)
}

pub(super) fn set_toy_by_item_id(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let item_id = stack_val(state, 2);
    populate_then_run(
        state,
        tooltip_id,
        "GetToyByItemID",
        &[item_id],
        None,
        "OnTooltipSetItem",
    )?;
    Ok(0)
}

pub(super) fn set_heirloom_by_item_id(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let item_id = stack_val(state, 2);
    populate_then_run(
        state,
        tooltip_id,
        "GetHeirloomByItemID",
        &[item_id],
        None,
        "OnTooltipSetItem",
    )?;
    Ok(0)
}

pub(super) fn set_talent(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let args = [
        stack_val(state, 2),
        stack_val(state, 3),
        stack_val(state, 4),
    ];
    populate_then_run(
        state,
        tooltip_id,
        "GetTalent",
        &args,
        None,
        "OnTooltipSetSpell",
    )?;
    Ok(0)
}

pub(super) fn set_glyph(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let socket_id = stack_val(state, 2);
    let talent_group = stack_val(state, 3);
    let info = glyph_socket_info(state, socket_id, talent_group)?;
    let label = glyph_tooltip_label(state, socket_id, info.glyph_id)?;
    set_tooltip_single_line(state, tooltip_id, label, info.spell_id)?;
    run_script_then_show(state, tooltip_id, Some("OnTooltipSetSpell"))?;
    Ok(0)
}

struct GlyphSocketTooltipInfo {
    glyph_id: Option<u32>,
    spell_id: Option<u32>,
}

fn glyph_socket_info(
    state: &mut LuaState,
    socket_id: Val,
    talent_group: Val,
) -> LuaResult<GlyphSocketTooltipInfo> {
    let globals = Val::Table(state.global);
    let get_socket_info = table_get(state, globals, "GetGlyphSocketInfo");
    if !matches!(get_socket_info, Val::Function(_)) {
        return Ok(GlyphSocketTooltipInfo {
            glyph_id: None,
            spell_id: None,
        });
    }

    let values = call_function_state_multi(state, get_socket_info, &[socket_id, talent_group])?;
    Ok(GlyphSocketTooltipInfo {
        glyph_id: value_as_u32(values.get(5).copied()),
        spell_id: value_as_u32(values.get(3).copied()),
    })
}

fn glyph_tooltip_label(
    state: &mut LuaState,
    socket_id: Val,
    glyph_id: Option<u32>,
) -> LuaResult<String> {
    if let Some(glyph_id) = glyph_id
        && let Some(name) = glyph_name_by_id(state, glyph_id)?
    {
        return Ok(name);
    }

    let slot = value_as_u32(Some(socket_id)).unwrap_or(0);
    Ok(format!("Glyph Slot {slot}"))
}

fn glyph_name_by_id(state: &mut LuaState, glyph_id: u32) -> LuaResult<Option<String>> {
    let globals = Val::Table(state.global);
    let namespace = table_get(state, globals, "C_GlyphInfo");
    let get_glyph_info = table_get(state, namespace, "GetGlyphInfoByID");
    if !matches!(get_glyph_info, Val::Function(_)) {
        return Ok(None);
    }

    let values = call_function_state_multi(state, get_glyph_info, &[Val::Num(glyph_id as f64)])?;
    Ok(values
        .first()
        .copied()
        .and_then(|value| val_to_string(state, value)))
}

fn value_as_u32(value: Option<Val>) -> Option<u32> {
    match value {
        Some(Val::Num(number)) if number > 0.0 => Some(number as u32),
        _ => None,
    }
}

/// The caller ends with `run_script_then_show`.
pub(super) fn set_tooltip_single_line(
    state: &mut LuaState,
    tooltip_id: u64,
    label: String,
    spell_id: Option<u32>,
) -> LuaResult<()> {
    let line = plain_tooltip_line(label);
    apply_tooltip_lines(state, tooltip_id, vec![line], spell_id, true)
}

pub(super) fn plain_tooltip_line(text: String) -> TooltipLine {
    TooltipLine {
        left_text: text,
        left_color: (1.0, 1.0, 1.0),
        left_segments: Vec::new(),
        right_text: None,
        right_color: (1.0, 1.0, 1.0),
        right_segments: Vec::new(),
        wrap: false,
        attachments: Vec::new(),
        inset: 0.0,
    }
}

fn spell_tooltip_data(state: &mut LuaState, spell_id: u32) -> Val {
    let tooltip = create_table(state);
    let lines = create_table(state);
    table_set(state, tooltip, "type", Val::Num(1.0));
    table_set(state, tooltip, "id", Val::Num(spell_id as f64));
    table_set(state, tooltip, "lines", lines);
    tooltip
}

pub(super) fn set_mount_by_spell_id(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let args = [stack_val(state, 2), stack_val(state, 3)];
    let spell_id = match args[0] {
        Val::Num(value) if value > 0.0 => Some(value as u32),
        _ => None,
    };
    populate_then_run(
        state,
        tooltip_id,
        "GetMountBySpellID",
        &args,
        spell_id,
        "OnTooltipSetSpell",
    )?;
    Ok(0)
}

pub(super) fn set_companion_pet(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let pet_id = stack_val(state, 2);
    let _ = populate_tooltip_from_method(state, tooltip_id, "GetCompanionPet", &[pet_id], None)?;
    Ok(0)
}

/// The content script of a link; the other links have none.
pub(super) fn link_script(request: &HyperlinkRequest) -> Option<&'static str> {
    match request {
        HyperlinkRequest::Item(_) => Some("OnTooltipSetItem"),
        HyperlinkRequest::Spell(_) => Some("OnTooltipSetSpell"),
        _ => None,
    }
}

pub(super) fn set_hyperlink(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    if ACTIVE.follows_mists_tooltip_rules() {
        return super::native_setters::set_hyperlink(state, tooltip_id);
    }
    let Some(link) = opt_string(state, 2) else {
        return Ok(0);
    };
    let request = parse(&link, None, None, false, 0);
    let spell_id = match &request {
        Some(HyperlinkRequest::Spell(spell)) => Some(spell.spell_id),
        _ => None,
    };
    let args = [
        create_string(state, &link),
        stack_val(state, 3),
        stack_val(state, 4),
        stack_val(state, 5),
    ];
    let has_lines =
        populate_tooltip_from_method(state, tooltip_id, "GetHyperlink", &args, spell_id)?;
    if has_lines && let Some(script) = request.as_ref().and_then(link_script) {
        fire_tooltip_script(state, tooltip_id, script);
    }
    Ok(0)
}

pub(super) fn set_action(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let slot = stack_val(state, 2);
    let resolved = match lua_number(state, slot) {
        Some(number) => resolve_action(state, number as u32)?,
        None => None,
    };
    if let Some(resolved) = resolved {
        return set_resolved_action(state, tooltip_id, slot, resolved);
    }
    let _ = populate_tooltip_from_method(state, tooltip_id, "GetAction", &[slot], None)?;
    Ok(0)
}

/// `SetAction` of a macro, spell or item on the original clients returns one boolean.
fn set_resolved_action(
    state: &mut LuaState,
    tooltip_id: u64,
    slot: Val,
    resolved: ResolvedAction,
) -> LuaResult<u32> {
    // `GetSpell` reads this ID.
    let spell = match resolved.shown() {
        Some(MacroTarget::Spell(spell)) => (!takes_attack_branch(spell)).then_some(spell),
        Some(MacroTarget::Item(_) | MacroTarget::EquipmentSet(_)) | None => None,
    };
    populate_tooltip_from_method(state, tooltip_id, "GetAction", &[slot], spell)?;
    let counts = resolved.set_action_result(&*borrow_state(state)?);
    state.push(Val::Bool(counts));
    Ok(1)
}

pub(super) fn set_bag_item(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let args = [stack_val(state, 2), stack_val(state, 3)];
    let script = Some("OnTooltipSetItem");
    apply_carried_item(state, tooltip_id, "GetBagItem", &args, script)?;
    let cost = match args {
        [Val::Num(bag), Val::Num(slot)] => original_repair_cost(state, |sim| {
            bag_repair_quote(sim, (bag as i32, slot as i32))
        })?,
        _ => Val::Nil,
    };
    state.push(Val::Bool(false));
    state.push(cost);
    Ok(2)
}

/// Repair cost result of `SetBagItem` and `SetInventoryItem`. The Retail family reads the
/// cost from the tooltip data instead.
fn original_repair_cost(
    state: &LuaState,
    quote: impl FnOnce(&SimState) -> Option<i64>,
) -> LuaResult<Val> {
    if ACTIVE.shares_retail_12_api() {
        return Ok(Val::Nil);
    }
    let cost = quote(&*borrow_state(state)?);
    Ok(cost.map_or(Val::Nil, |cost| Val::Num(cost as f64)))
}

pub(super) fn set_backpack_token(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let index = stack_val(state, 2);
    let _ = populate_tooltip_from_method(state, tooltip_id, "GetBackpackToken", &[index], None)?;
    Ok(0)
}

pub(super) fn set_currency_token(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let index = stack_val(state, 2);
    let _ = populate_tooltip_from_method(state, tooltip_id, "GetCurrencyToken", &[index], None)?;
    Ok(0)
}

pub(super) fn set_unit(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let unit = stack_val(state, 2);
    let unit_token = val_to_string(state, unit.clone());
    if ACTIVE.follows_mists_tooltip_rules() {
        let known = super::native_setters::unit_has_guid(state, tooltip_id, &unit_token)?;
        if !known {
            state.push(Val::Bool(false));
            return Ok(1);
        }
    }
    let classic = ACTIVE.is_classic();
    if classic {
        super::line_data::clear_lines(state)?;
        if let Some(unit_token) = &unit_token {
            show_health_bar(state, tooltip_id, unit_token)?;
        }
    }
    let has_lines = fill_from_method(state, tooltip_id, "GetUnit", &[unit], None)?;
    if has_lines {
        if let Some(unit_token) = unit_token {
            follow_unit_health(state, tooltip_id, &unit_token)?;
            set_displayed_unit(state, tooltip_id, unit_token)?;
        }
        fire_tooltip_script(state, tooltip_id, "OnTooltipSetUnit");
    }
    if classic && (has_lines || ACTIVE.follows_mists_tooltip_rules()) {
        show_or_hide(state, tooltip_id, has_lines)?;
    }
    state.push(Val::Bool(has_lines));
    Ok(1)
}

pub(super) fn set_unit_buff(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let args = [
        stack_val(state, 2),
        stack_val(state, 3),
        stack_val(state, 4),
    ];
    let _ = populate_tooltip_from_method(state, tooltip_id, "GetUnitBuff", &args, None)?;
    Ok(0)
}

pub(super) fn set_unit_buff_by_aura_instance_id(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let args = [
        stack_val(state, 2),
        stack_val(state, 3),
        stack_val(state, 4),
    ];
    let _ = populate_tooltip_from_method(
        state,
        tooltip_id,
        "GetUnitBuffByAuraInstanceID",
        &args,
        None,
    )?;
    Ok(0)
}

pub(super) fn set_unit_debuff(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let args = [
        stack_val(state, 2),
        stack_val(state, 3),
        stack_val(state, 4),
    ];
    let _ = populate_tooltip_from_method(state, tooltip_id, "GetUnitDebuff", &args, None)?;
    Ok(0)
}

pub(super) fn set_unit_debuff_by_aura_instance_id(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let args = [
        stack_val(state, 2),
        stack_val(state, 3),
        stack_val(state, 4),
    ];
    let _ = populate_tooltip_from_method(
        state,
        tooltip_id,
        "GetUnitDebuffByAuraInstanceID",
        &args,
        None,
    )?;
    Ok(0)
}

pub(super) fn set_unit_aura(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let args = [
        stack_val(state, 2),
        stack_val(state, 3),
        stack_val(state, 4),
    ];
    let _ = populate_tooltip_from_method(state, tooltip_id, "GetUnitAura", &args, None)?;
    Ok(0)
}

pub(super) fn set_unit_aura_by_aura_instance_id(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let args = [stack_val(state, 2), stack_val(state, 3)];
    let _ = populate_tooltip_from_method(
        state,
        tooltip_id,
        "GetUnitAuraByAuraInstanceID",
        &args,
        None,
    )?;
    Ok(0)
}

pub(super) fn set_inventory_item(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let args = [stack_val(state, 2), stack_val(state, 3)];
    // The other clients have no evidence for an item script on this setter.
    let has_lines = apply_carried_item(state, tooltip_id, "GetInventoryItem", &args, None)?;
    state.push(Val::Bool(has_lines));
    if ACTIVE.shares_retail_12_api() {
        return Ok(1);
    }
    let [unit, slot] = args;
    let is_player = val_to_string(state, unit).as_deref() == Some("player");
    let cost = match slot {
        Val::Num(slot) if is_player => {
            original_repair_cost(state, |sim| equipped_repair_quote(sim, slot as i32))?
        }
        _ => Val::Nil,
    };
    // hasItem, hasCooldown, repairCost
    state.push(Val::Bool(false));
    state.push(cost);
    Ok(3)
}

#[cfg(not(any(feature = "client-era", feature = "client-anniversary")))]
pub(super) fn set_spell_book_item(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    #[cfg(feature = "client-mists")]
    if crate::lua_api::globals::real::pet_spell_book::is_pet_book(state, 3) {
        return super::profession::set_pet_spell(state, tooltip_id);
    }
    let slot = stack_val(state, 2);
    let book_type = stack_val(state, 3);
    let spell = shown_book_spell(state, slot)?;
    let args = [slot, book_type];
    let has_lines = fill_from_method(state, tooltip_id, "GetSpellBookItem", &args, spell)?;
    if has_lines {
        run_script_then_show(state, tooltip_id, spell.map(|_| "OnTooltipSetSpell"))?;
    }
    state.push(Val::Bool(has_lines));
    Ok(1)
}

/// The spell that `GetSpell` reads after `SetSpellBookItem`: the replacing one (VERIFIED on Mists,
/// clean room answers 241 and 638). INFERRED on Wrath. Retail, PTR and Forever read the tooltip data.
#[cfg(not(any(feature = "client-era", feature = "client-anniversary")))]
fn shown_book_spell(state: &LuaState, slot: Val) -> LuaResult<Option<u32>> {
    use crate::c_api::spell_overrides::replacement;
    use crate::lua_api::globals::spellbook_data::player_slot;
    if ACTIVE.shares_retail_12_api() {
        return Ok(None);
    }
    let slot = lua_number(state, slot).map(|slot| slot as i32);
    let Some((_, entry, _)) = slot.and_then(|slot| player_slot(state, slot)) else {
        return Ok(None);
    };
    Ok(Some(replacement(&*borrow_state(state)?, entry.spell_id)))
}

pub(super) fn set_socketed_item(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let _ = populate_tooltip_from_method(state, tooltip_id, "GetSocketedItem", &[], None)?;
    Ok(0)
}

/// Native method the Mists `Blizzard_ReforgingUI.xml` item slot calls.
pub(super) fn set_reforge_item(state: &mut LuaState) -> LuaResult<u32> {
    use crate::c_api::item_location::ItemSlot;
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let Some(slot) = crate::c_api::c_reforge::selected_slot(&*borrow_state(state)?) else {
        return Ok(0);
    };
    let (method, args) = match slot {
        ItemSlot::Bag(bag, index) => {
            let args = [Val::Num(f64::from(bag)), Val::Num(f64::from(index))];
            ("GetBagItem", args)
        }
        ItemSlot::Equipment(index) => {
            let unit = create_string(state, "player");
            ("GetInventoryItem", [unit, Val::Num(f64::from(index))])
        }
    };
    let _ = populate_tooltip_from_method(state, tooltip_id, method, &args, None)?;
    Ok(0)
}

/// Rows of a known spell; an unknown spell has none.
pub(super) fn spell_lines(state: &mut LuaState, spell_id: u32) -> LuaResult<Vec<TooltipLine>> {
    if !crate::spell_lookup::spell_exists(spell_id) {
        return Ok(Vec::new());
    }
    let args = [Val::Num(f64::from(spell_id))];
    let tooltip = c_tooltip_info_method(state, "GetSpellByID", &args)?;
    let lines_table = table_get(state, tooltip, "lines");
    Ok(tooltip_lines_from_table(state, lines_table))
}

/// Replaces the lines with the `getter` payload. A getter without data keeps the old
/// content, and `script` runs on the new lines before the tooltip shows (Mists 5.5.4,
/// clean room answer 195).
pub(super) fn replace_then_show(
    state: &mut LuaState,
    tooltip_id: u64,
    getter: &str,
    args: &[Val],
    script: Option<&str>,
) -> LuaResult<()> {
    let tooltip = c_tooltip_info_method(state, getter, args)?;
    if !matches!(tooltip, Val::Table(_)) {
        return Ok(());
    }
    if let Some(script) = script {
        apply_then_show(state, tooltip_id, tooltip, None, script)?;
    } else {
        show_payload(state, tooltip_id, tooltip, None, None)?;
    }
    Ok(())
}

/// The rows of a payload with the end of a content setter.
pub(super) fn show_payload(
    state: &mut LuaState,
    tooltip_id: u64,
    tooltip: Val,
    spell_id: Option<u32>,
    script: Option<&str>,
) -> LuaResult<()> {
    if apply_tooltip_table(state, tooltip_id, tooltip, spell_id)? {
        run_script_then_show(state, tooltip_id, script)?;
    }
    Ok(())
}

/// Applies a payload and runs `script` on its lines before the tooltip shows. A payload
/// without lines runs no script. Returns whether the payload has lines.
fn apply_then_show(
    state: &mut LuaState,
    tooltip_id: u64,
    tooltip: Val,
    spell_id: Option<u32>,
    script: &str,
) -> LuaResult<bool> {
    show_after_script(state, tooltip_id, script, |state| {
        apply_tooltip_table(state, tooltip_id, tooltip, spell_id)
    })
}

/// The rows of an item payload below `heading`, with `OnTooltipSetItem` before the tooltip
/// shows.
pub(super) fn apply_item_below_heading_then_show(
    state: &mut LuaState,
    tooltip_id: u64,
    tooltip: Val,
    heading: TooltipLine,
) -> LuaResult<bool> {
    show_after_script(state, tooltip_id, "OnTooltipSetItem", |state| {
        let mut lines = vec![heading];
        lines.extend(payload_lines(state, tooltip));
        apply_payload_lines(state, tooltip_id, tooltip, lines, None)
    })
}

fn show_after_script(
    state: &mut LuaState,
    tooltip_id: u64,
    script: &str,
    apply: impl FnOnce(&mut LuaState) -> LuaResult<bool>,
) -> LuaResult<bool> {
    if ACTIVE.follows_mists_tooltip_rules() {
        let has_lines = apply(state)?;
        if has_lines {
            run_script_then_show(state, tooltip_id, Some(script))?;
        }
        return Ok(has_lines);
    }
    let was_visible = borrow_state(state)?
        .widgets
        .get(tooltip_id)
        .is_some_and(|frame| frame.visible);
    let has_lines = apply(state)?;
    if has_lines {
        borrow_state_mut(state)?.set_frame_visible(tooltip_id, was_visible);
        fire_tooltip_script(state, tooltip_id, script);
        borrow_state_mut(state)?.set_frame_visible(tooltip_id, true);
    }
    Ok(has_lines)
}

/// The rows of a spell, with `OnTooltipSetSpell` before the tooltip shows. An unknown
/// spell keeps the old content. Returns whether the spell shows.
pub(super) fn replace_with_spell_then_show(
    state: &mut LuaState,
    tooltip_id: u64,
    spell_id: u32,
) -> LuaResult<bool> {
    if !crate::spell_lookup::spell_exists(spell_id) {
        return Ok(false);
    }
    let args = [Val::Num(f64::from(spell_id))];
    let tooltip = c_tooltip_info_method(state, "GetSpellByID", &args)?;
    apply_spell_then_show(state, tooltip_id, tooltip, spell_id)
}

/// As `replace_with_spell_then_show`, with the rows of a button.
pub(super) fn replace_with_button_spell_then_show(
    state: &mut LuaState,
    tooltip_id: u64,
    spell_id: u32,
) -> LuaResult<bool> {
    if !crate::spell_lookup::spell_exists(spell_id) {
        return Ok(false);
    }
    let tooltip = tooltip_for_button_spell(state, spell_id);
    apply_spell_then_show(state, tooltip_id, tooltip, spell_id)
}

fn apply_spell_then_show(
    state: &mut LuaState,
    tooltip_id: u64,
    tooltip: Val,
    spell_id: u32,
) -> LuaResult<bool> {
    let script = "OnTooltipSetSpell";
    apply_then_show(state, tooltip_id, tooltip, Some(spell_id), script)
}

/// The rows of `SetBagItem` and `SetInventoryItem`. The clients with the Mists rules run
/// `OnTooltipSetItem` before the tooltip shows; `other_script` is what the other clients
/// run after it shows.
fn apply_carried_item(
    state: &mut LuaState,
    tooltip_id: u64,
    getter: &str,
    args: &[Val],
    other_script: Option<&str>,
) -> LuaResult<bool> {
    let tooltip = c_tooltip_info_method(state, getter, args)?;
    if ACTIVE.follows_mists_tooltip_rules() {
        return apply_then_show(state, tooltip_id, tooltip, None, "OnTooltipSetItem");
    }
    let has_lines = apply_tooltip_table(state, tooltip_id, tooltip, None)?;
    if has_lines && let Some(script) = other_script {
        fire_tooltip_script(state, tooltip_id, script);
    }
    Ok(has_lines)
}

/// A number argument of a tooltip setter. Numeric strings count.
pub(super) fn lua_number(state: &LuaState, value: Val) -> Option<f64> {
    match value {
        Val::Num(number) => Some(number),
        Val::Str(reference) => state
            .gc
            .string_arena
            .get(reference)
            .and_then(|string| parse_numeric_string(string.data())),
        _ => None,
    }
}

/// Mists `Cata/PaperDollFrame.lua:3428` passes the set ID. The method also takes the
/// set name; an unknown set keeps the old content (Mists 5.5.4, clean room answer 195).
pub(super) fn set_equipment_set(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let Some(set_id) = equipment_set_id(state, stack_val(state, 2))? else {
        return Ok(0);
    };
    if let Some(tooltip) = equipment_set_tooltip(state, set_id)? {
        let script = "OnTooltipSetEquipmentSet";
        apply_then_show(state, tooltip_id, tooltip, None, script)?;
    }
    Ok(0)
}

/// Numbers and numeric strings are IDs; another string is an exact set name.
fn equipment_set_id(state: &LuaState, value: Val) -> LuaResult<Option<i32>> {
    if let Some(number) = lua_number(state, value) {
        return Ok(Some(number as i32));
    }
    let Val::Str(_) = value else {
        return Err(rilua::runtime_error(
            "Usage: GameTooltip:SetEquipmentSet(setID or name)",
        ));
    };
    let name = val_to_string(state, value).unwrap_or_default();
    let sim = borrow_state(state)?;
    let set = sim
        .equipment_manager
        .sets
        .iter()
        .find(|set| set.name == name);
    Ok(set.map(|set| set.id))
}

/// Mists `Blizzard_PetCollection.lua:753` passes the achievement ID as a string. An
/// argument without a number does nothing; an unknown ID raises before the tooltip
/// changes (Mists 5.5.4, clean room answer 195).
pub(super) fn set_achievement_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let Some(number) = lua_number(state, stack_val(state, 2)) else {
        return Ok(0);
    };
    let id = number as i32;
    if !borrow_state(state)?.achievements.contains_key(&id) {
        let message = format!("Achievement ID {id} not found");
        return Err(rilua::runtime_error(message));
    }
    let args = [Val::Num(f64::from(id))];
    let script = Some("OnTooltipSetAchievement");
    replace_then_show(state, tooltip_id, "GetAchievementByID", &args, script)?;
    Ok(0)
}

pub(super) fn set_socket_gem(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let index = stack_val(state, 2);
    let _ = populate_tooltip_from_method(state, tooltip_id, "GetSocketGem", &[index], None)?;
    Ok(0)
}

pub(super) fn set_existing_socket_gem(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let index = stack_val(state, 2);
    let _ =
        populate_tooltip_from_method(state, tooltip_id, "GetExistingSocketGem", &[index], None)?;
    Ok(0)
}

pub(super) fn set_trade_player_item(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let slot = stack_val(state, 2);
    populate_then_run(
        state,
        tooltip_id,
        "GetTradePlayerItem",
        &[slot],
        None,
        "OnTooltipSetItem",
    )?;
    Ok(0)
}

pub(super) fn set_trade_target_item(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let slot = stack_val(state, 2);
    populate_then_run(
        state,
        tooltip_id,
        "GetTradeTargetItem",
        &[slot],
        None,
        "OnTooltipSetItem",
    )?;
    Ok(0)
}

pub(super) fn set_inbox_item(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let args = [stack_val(state, 2), stack_val(state, 3)];
    populate_then_run(
        state,
        tooltip_id,
        "GetInboxItem",
        &args,
        None,
        "OnTooltipSetItem",
    )?;
    Ok(0)
}

pub(super) fn set_send_mail_item(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let args = [stack_val(state, 2)];
    populate_then_run(
        state,
        tooltip_id,
        "GetSendMailItem",
        &args,
        None,
        "OnTooltipSetItem",
    )?;
    Ok(0)
}

pub(super) fn set_trade_skill_item(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let recipe_id = i32::from_stack(state, 2)?;
    let reagent_index = Option::<i32>::from_stack(state, 3)?;
    let tooltip = trade_skill_item_tooltip(state, recipe_id, reagent_index)?;
    let args = [stack_val(state, 2), stack_val(state, 3)];
    super::shown_item::stamp_link(state, tooltip, "GetTradeSkillItem", &args)?;
    let has_lines = apply_tooltip_table(state, tooltip_id, tooltip, None)?;
    if has_lines {
        run_script_then_show(state, tooltip_id, Some("OnTooltipSetItem"))?;
    }
    Ok(0)
}

/// This and `AdvanceSecondaryCompareItem` store an item that `SetCompareItem` does not read,
/// so they have no visible effect (clean room answer 339: VERIFIED on Mists).
pub(super) fn reset_secondary_compare_item(state: &mut LuaState) -> LuaResult<u32> {
    let _tooltip_id = frame_id_from_stack(state, 1)?;
    Ok(0)
}

pub(super) fn advance_secondary_compare_item(state: &mut LuaState) -> LuaResult<u32> {
    let _tooltip_id = frame_id_from_stack(state, 1)?;
    Ok(0)
}
