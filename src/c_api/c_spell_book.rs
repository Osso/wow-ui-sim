//! `C_SpellBook` surface backed by spellbook data and `SimState`.

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
mod supplemental;

use crate::c_api::ensure_namespace;
use crate::c_api::helpers::{bad_argument, parse_numeric_string, read_untainted_signed32_argument};
use crate::lua_api::globals::spellbook_data;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_string_static, create_table,
    create_table_with_capacity, frame_ref, table_set_num, table_set_static,
};
use crate::lua_api::script_helpers::{
    call_error_handler_state, get_event_listeners, get_scripts_for_dispatch,
    protected_lua_pcall_state, run_script_entry,
};
use crate::lua_api::state::{SpellFlyoutInfo, SpellFlyoutSlot};
use crate::lua_api::state_types::CursorInfo;
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use crate::spells;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const CLASS_SKILL_LINE_INDEX: i32 = 2;
const SPELLBOOK_SKILL_LINE_INFO_HASH_FIELDS: usize = 7;
const SPELLBOOK_ITEM_INFO_HASH_FIELDS: usize = 9;
const FIND_SPELL_OVERRIDE_USAGE: &str =
    "Usage: local overrideSpellID = C_SpellBook.FindSpellOverrideByID(spellID)";
const FIND_FLYOUT_SLOT_USAGE: &str =
    "Usage: local flyoutSlot = C_SpellBook.FindFlyoutSlotBySpellID(spellID)";
const FIND_BASE_SPELL_USAGE: &str =
    "Usage: local baseSpellID = C_SpellBook.FindBaseSpellByID(spellID)";
const AUTO_CAST_USAGE: &str = "Usage: local autoCastAllowed, autoCastEnabled = C_SpellBook.GetSpellBookItemAutoCast(spellBookItem)";
const SET_AUTO_CAST_USAGE: &str =
    "Usage: C_SpellBook.SetSpellBookItemAutoCastEnabled(spellBookItem, spellBank, enabled)";
const TOGGLE_AUTO_CAST_USAGE: &str =
    "Usage: C_SpellBook.ToggleSpellBookItemAutoCast(spellBookItem, spellBank)";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpellBookItemAutoCast {
    pub auto_cast_allowed: bool,
    pub auto_cast_enabled: bool,
}

#[cfg(modern_retail_api)]
pub(crate) mod intro;

pub(crate) fn register_c_spell_book(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_SpellBook")?;
    register_spell_book_skill_line_queries(state, table_ref)?;
    register_spell_book_item_queries(state, table_ref)?;
    register_spell_book_item_actions(state, table_ref)?;
    register_spell_book_state_queries(state, table_ref)?;
    register_catalog_projections(state, table_ref)?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    supplemental::register(state, table_ref)?;
    #[cfg(modern_retail_api)]
    register_profile_spell_queries(state, table_ref)?;
    register_spell_flyout_queries(state, table_ref)?;
    #[cfg(modern_retail_api)]
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        intro::register(state, table_ref)?;
    }
    #[cfg(feature = "client-mists")]
    crate::c_api::legacy_spell_book::register_legacy_spell_book_globals(state)?;
    Ok(())
}

#[cfg(modern_retail_api)]
fn register_profile_spell_queries(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        table_set_rust_fn_static(
            state,
            table_ref,
            "IsSpellBookItemLowRank",
            is_spell_book_item_low_rank,
        )?;
        table_set_rust_fn_static(
            state,
            table_ref,
            "IsSpellBookItemLooseFlyoutMember",
            is_spell_book_item_loose_flyout_member,
        )?;
    }
    Ok(())
}

// Retail SpellBookDocumentation.lua:395,494,614,631; Forever:415,514,668,685.
fn register_catalog_projections(
    state: &mut LuaState,
    table: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    if supports_spell_book_auto_cast() {
        for (name, method) in [
            (
                "GetSpellBookItemSkillLineIndex",
                catalog_skill_line as rilua::RustFn,
            ),
            ("IsAutoAttackSpellBookItem", catalog_auto_attack),
            ("IsSpellBookItemOffSpec", catalog_off_spec),
            ("IsSpellBookItemPassive", catalog_passive),
            ("GetSpellBookItemDescription", catalog_description),
            ("GetSpellBookItemLink", catalog_link),
            ("GetSpellBookItemTradeSkillLink", catalog_trade_link),
            ("IsSpellBookItemHelpful", catalog_helpful),
            ("IsSpellBookItemHarmful", catalog_harmful),
        ] {
            table_set_rust_fn_static(state, table, name, method)?;
        }
    }
    Ok(())
}

type CatalogEntry = (
    i32,
    &'static spellbook_data::SpellBookEntry,
    &'static spellbook_data::SkillLineData,
);

fn catalog_entry(state: &LuaState) -> LuaResult<Option<CatalogEntry>> {
    let (slot, bank) = read_spell_book_item_arguments(state, "C_SpellBook", "slot, bank")?;
    Ok(if bank == 0 {
        i32::try_from(slot)
            .ok()
            .and_then(|slot| spellbook_data::player_slot(state, slot))
    } else {
        None
    })
}

fn catalog_skill_line(state: &mut LuaState) -> LuaResult<u32> {
    let value = catalog_entry(state)?.map_or(Val::Nil, |(line, _, _)| Val::Num(f64::from(line)));
    state.push(value);
    Ok(1)
}

fn catalog_auto_attack(state: &mut LuaState) -> LuaResult<u32> {
    let value = catalog_entry(state)?.is_some_and(|(_, entry, _)| entry.spell_id == 6603);
    state.push(Val::Bool(value));
    Ok(1)
}

fn catalog_off_spec(state: &mut LuaState) -> LuaResult<u32> {
    let value = catalog_entry(state)?.is_some_and(|(_, _, line)| line.off_spec_id.is_some());
    state.push(Val::Bool(value));
    Ok(1)
}

fn catalog_passive(state: &mut LuaState) -> LuaResult<u32> {
    let value = catalog_entry(state)?.is_some_and(|(_, entry, _)| entry.is_passive);
    state.push(Val::Bool(value));
    Ok(1)
}

fn catalog_spell_id(state: &LuaState) -> LuaResult<Option<u32>> {
    Ok(catalog_entry(state)?.map(|(_, entry, _)| entry.spell_id))
}

// INFERRED R88h83: resolve the slot and bank to the spell before reading its
// learned-level metadata. Retail SpellBookDocumentation.lua:287; Forever/PTR:307.
#[cfg(modern_retail_api)]
fn catalog_learn_level(state: &mut LuaState) -> LuaResult<u32> {
    let id = catalog_spell_id(state)?;
    let level = id
        .map(|id| borrow_state(state).map(|sim| super::c_spell::spell_level_learned(&sim, id)))
        .transpose()?
        .unwrap_or(0.0);
    state.push(Val::Num(level));
    Ok(1)
}

pub(crate) fn register_level_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        builder.set_function("SetSpellLearnLevel", set_spell_learn_level)
    } else {
        Ok(builder)
    }
}

fn set_spell_learn_level(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    if id == 0 {
        return Err(rilua::runtime_error("spell ID must be positive"));
    }
    let level = Option::<u32>::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(level) = level {
        sim.spell_learn_levels.insert(id, level);
    } else {
        sim.spell_learn_levels.remove(&id);
    }
    Ok(0)
}

fn catalog_description(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = catalog_spell_id(state)? else {
        return Ok(0);
    };
    let text = {
        let sim = borrow_state(state)?;
        crate::spell_description_resolver::resolve_spell_description_or_empty(&sim, id)
    };
    let value = create_string(state, &text);
    state.push(value);
    Ok(1)
}

fn catalog_link(state: &mut LuaState) -> LuaResult<u32> {
    let _glyph = rilua::table_security::unwrap_secret(state, stack_val(state, 3))?;
    let Some(link) = catalog_spell_id(state)?.and_then(super::item_spell::spell_link_for_id) else {
        return Ok(0);
    };
    let value = create_string(state, &link);
    state.push(value);
    Ok(1)
}

fn catalog_trade_link(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = catalog_spell_id(state)? else {
        return Ok(0);
    };
    let Some(link) = borrow_state(state)?
        .spell_trade_skill_links
        .get(&id)
        .cloned()
    else {
        return Ok(0);
    };
    let value = create_string(state, &link);
    state.push(value);
    Ok(1)
}

fn catalog_helpful(state: &mut LuaState) -> LuaResult<u32> {
    catalog_reach(state, super::item_spell::item_range::Reach::Helpful)
}

fn catalog_harmful(state: &mut LuaState) -> LuaResult<u32> {
    catalog_reach(state, super::item_spell::item_range::Reach::Harmful)
}

fn catalog_reach(
    state: &mut LuaState,
    reach: super::item_spell::item_range::Reach,
) -> LuaResult<u32> {
    let id = catalog_spell_id(state)?;
    let value = id.and_then(spells::get_spell).is_some_and(|spell| {
        // The spell catalog carries the first effect's implicit target. An
        // unrestricted unit target can be friendly or hostile.
        let target = u32::from(spell.implicit_target);
        target == 25
            || super::item_spell::item_range::classify_reach(None, &[(0, target, 0)]) == reach
    });
    state.push(Val::Bool(value));
    Ok(1)
}

fn register_spell_book_skill_line_queries(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetNumSpellBookSkillLines",
        c_spell_book_get_num_spell_book_skill_lines,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetSpellBookSkillLineInfo",
        c_spell_book_get_spell_book_skill_line_info,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetClassSkillLineInfo",
        c_spell_book_get_class_skill_line_info,
    )?;
    Ok(())
}

fn register_spell_book_item_queries(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    register_spell_book_item_identity_queries(state, table_ref)?;
    register_spell_book_item_runtime_queries(state, table_ref)?;
    #[cfg(modern_retail_api)]
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(
            state,
            table_ref,
            "GetSpellBookItemLevelLearned",
            catalog_learn_level,
        )?;
    }
    Ok(())
}

fn register_spell_book_item_identity_queries(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetSpellBookItemName",
        c_spell_book_get_spell_book_item_name,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetSpellBookItemInfo",
        c_spell_book_get_spell_book_item_info,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetSpellBookItemType",
        c_spell_book_get_spell_book_item_type,
    )?;
    Ok(())
}

fn register_spell_book_item_runtime_queries(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    register_spell_book_item_visual_queries(state, table_ref)?;
    register_spell_book_item_status_queries(state, table_ref)?;
    Ok(())
}

// Forever SpellBookDocumentation.lua:180,216,254,342. INFERRED spell-keyed duration and charge projections.
fn register_spell_book_item_visual_queries(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetSpellBookItemCooldown",
        cooldown_query::get,
    )?;
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetSpellBookItemCooldownDuration",
        c_spell_book_get_spell_book_item_cooldown_duration,
    )?;
    // Forever SpellBookDocumentation.lua:198; registered in Game (R17).
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetSpellBookItemChargeDuration",
        c_spell_book_get_spell_book_item_charge_duration,
    )?;
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetSpellBookItemCastCount",
        c_spell_book_get_spell_book_item_cast_count,
    )?;
    #[cfg(any(
        all(
            feature = "retail-12-0-5",
            any(feature = "profile-retail", feature = "client-ptr")
        ),
        feature = "client-wowforever"
    ))]
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetSpellBookItemCharges",
        c_spell_book_get_spell_book_item_charges,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetSpellBookItemTexture",
        c_spell_book_get_spell_book_item_texture,
    )?;
    Ok(())
}

fn register_spell_book_item_status_queries(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetSpellBookItemLossOfControlCooldownDuration",
        get_book_loss_of_control_duration,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetSpellBookItemPowerCost",
        c_spell_book_get_spell_book_item_power_cost,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetSpellBookItemAutoCast",
        c_spell_book_get_spell_book_item_auto_cast,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetSpellBookItemLossOfControlCooldownInfo",
        cooldown_query::get_loss_of_control,
    )?;
    Ok(())
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn get_book_loss_of_control_duration(state: &mut LuaState) -> LuaResult<u32> {
    let slot = rilua::table_security::unwrap_secret(state, crate::lua_bridge::stack_val(state, 1))?;
    let bank = rilua::table_security::unwrap_secret(state, crate::lua_bridge::stack_val(state, 2))?;
    let Some(spell_id) = cooldown_spell_for_book_entry(state, slot, bank) else {
        return Ok(0);
    };
    crate::c_api::c_spell::push_spell_loss_of_control_duration(state, spell_id)
}

fn register_spell_book_item_actions(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table_ref,
        "FindSpellBookSlotForSpell",
        c_spell_book_find_spell_book_slot_for_spell,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "CastSpellBookItem",
        c_spell_book_cast_spell_book_item,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "IsSpellInSpellBook",
        c_spell_book_is_spell_in_spell_book,
    )?;
    register_spell_book_auto_cast_actions(state, table_ref)?;
    register_retail_spell_book_item_actions(state, table_ref)
}

fn register_spell_book_auto_cast_actions(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    if supports_spell_book_auto_cast() {
        table_set_rust_fn_static(
            state,
            table_ref,
            "SetSpellBookItemAutoCastEnabled",
            c_spell_book_set_auto_cast_enabled,
        )?;
        table_set_rust_fn_static(
            state,
            table_ref,
            "ToggleSpellBookItemAutoCast",
            c_spell_book_toggle_auto_cast,
        )?;
    }
    Ok(())
}

fn register_retail_spell_book_item_actions(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    // Forever SpellBookDocumentation.lua declares these three blocks byte-identically.
    if !matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
    ) {
        return Ok(());
    }
    table_set_rust_fn_static(
        state,
        table_ref,
        "FindSpellOverrideByID",
        c_spell_book_find_spell_override_by_id,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "FindFlyoutSlotBySpellID",
        c_spell_book_find_flyout_slot_by_spell_id,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "FindBaseSpellByID",
        c_spell_book_find_base_spell_by_id,
    )?;
    Ok(())
}

fn register_spell_book_state_queries(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    register_spell_book_owned_state_queries(state, table_ref)?;
    if cfg!(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    )) {
        table_set_rust_fn_static(
            state,
            table_ref,
            "IsSpellKnownOrInSpellBook",
            is_spell_known_or_in_spell_book,
        )?;
    }
    Ok(())
}

fn register_spell_book_owned_state_queries(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table_ref,
        "IsSpellKnown",
        c_spell_book_is_spell_known,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "PickupSpellBookItem",
        c_spell_book_pickup_spell_book_item,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "HasPetSpells",
        c_spell_book_has_pet_spells,
    )?;
    // R88m.4: no Retail-selected original consumer of this census-absent
    // alias. Native publication outside the census remains UNKNOWN.
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Retail {
        table_set_rust_fn_static(
            state,
            table_ref,
            "GetOverrideSpell",
            c_spell_book_get_override_spell,
        )?;
    }
    Ok(())
}

fn register_spell_flyout_queries(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(state, table_ref, "GetFlyoutInfo", get_flyout_info)?;
    table_set_rust_fn_static(state, table_ref, "GetFlyoutSlotInfo", get_flyout_slot_info)?;
    Ok(())
}

fn spell_power_min_cost(player_power_max: f32, cost: &crate::spell_power::SpellPowerCost) -> i32 {
    if cost.mana_cost > 0 {
        return cost.mana_cost;
    }
    if cost.cost_pct > 0.0 {
        return (player_power_max * (cost.cost_pct / 100.0)).round() as i32;
    }
    0
}

fn set_spell_power_cost_identity_fields(
    state: &mut LuaState,
    info: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
    cost: &crate::spell_power::SpellPowerCost,
    power_name: Val,
) {
    let info = Val::Table(info);
    table_set_static(state, info, "type", Val::Num(cost.power_type as f64));
    table_set_static(state, info, "name", power_name);
    table_set_static(
        state,
        info,
        "requiredAuraID",
        Val::Num(cost.required_aura_id as f64),
    );
    table_set_static(
        state,
        info,
        "hasRequiredAura",
        Val::Bool(cost.required_aura_id == 0),
    );
}

fn set_spell_power_cost_amount_fields(
    state: &mut LuaState,
    info: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
    cost: &crate::spell_power::SpellPowerCost,
    min_cost: i32,
    total_cost: i32,
) {
    let info = Val::Table(info);
    table_set_static(state, info, "cost", Val::Num(total_cost as f64));
    table_set_static(state, info, "minCost", Val::Num(min_cost as f64));
    table_set_static(state, info, "costPercent", Val::Num(cost.cost_pct as f64));
    table_set_static(
        state,
        info,
        "costPerSec",
        Val::Num(cost.cost_per_sec as f64),
    );
}

fn build_spell_power_cost_info(
    state: &mut LuaState,
    cost: &crate::spell_power::SpellPowerCost,
    player_power_max: f32,
) -> Option<Val> {
    let Val::Table(info) = create_table(state) else {
        return None;
    };

    let min_cost = spell_power_min_cost(player_power_max, cost);
    let total_cost = min_cost + cost.optional_cost.max(0);
    let power_name = create_string(state, crate::spell_power::power_type_name(cost.power_type));

    set_spell_power_cost_identity_fields(state, info, cost, power_name);
    set_spell_power_cost_amount_fields(state, info, cost, min_cost, total_cost);

    Some(Val::Table(info))
}

fn spell_power_costs_table(state: &mut LuaState, spell_id: u32) -> Option<Val> {
    let costs = crate::spell_power::get_spell_power(spell_id)?;
    if costs.is_empty() {
        return None;
    }

    let player_power_max = borrow_state(state).ok()?.player.power_max.max(0) as f32;
    let Val::Table(power_costs) = create_table(state) else {
        return None;
    };

    for (index, cost) in costs.iter().enumerate() {
        let Some(info) = build_spell_power_cost_info(state, cost, player_power_max) else {
            continue;
        };
        table_set_num(state, power_costs, (index + 1) as f64, info);
    }

    Some(Val::Table(power_costs))
}

fn fire_cursor_changed(state: &mut LuaState) {
    for widget_id in get_event_listeners(state, "CURSOR_CHANGED") {
        let Ok(frame) = frame_ref(state, widget_id) else {
            continue;
        };
        for handler in get_scripts_for_dispatch(state, widget_id, "OnEvent") {
            if !matches!(handler.handler, Val::Function(_)) {
                continue;
            }
            let event_name = create_string(state, "CURSOR_CHANGED");
            if let Err(error) = run_script_entry(state, &handler, |state, handler| {
                protected_lua_pcall_state(state, handler, &[frame, event_name])
            }) {
                call_error_handler_state(state, &error);
            }
        }
    }
}

fn c_spell_book_get_spell_book_item_name(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let Some((_, entry, _)) = spellbook_data::player_slot(state, slot) else {
        return Ok(0);
    };
    let Some((name, subtext, _)) = spellbook_data::spell_metadata(entry.spell_id) else {
        return Ok(0);
    };
    let name = create_string_static(state, name);
    state.push(name);
    let sub_name = create_string_static(state, subtext);
    state.push(sub_name);
    Ok(2)
}

fn c_spell_book_get_spell_book_item_info(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    match spellbook_item_info(state, slot) {
        Some(info) => state.push(info),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn c_spell_book_get_spell_book_item_type(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let Some((_, entry, _)) = spellbook_data::player_slot(state, slot) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    state.push(Val::Num(1.0));
    state.push(Val::Num(entry.spell_id as f64));
    state.push(Val::Num(entry.spell_id as f64));
    Ok(3)
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn read_duration_spellbook_entry(state: &LuaState) -> Option<u32> {
    use crate::lua_bridge::stack_val;

    resolve_player_spellbook_entry(state, stack_val(state, 1), stack_val(state, 2))
}

/// Explicit cast count of the book entry's spell; zero when the entry or its count is
/// missing. Both selectors are VM-authenticated before resolution (`AllowedWhenUntainted`).
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
fn c_spell_book_get_spell_book_item_cast_count(state: &mut LuaState) -> LuaResult<u32> {
    let slot = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let bank = rilua::table_security::unwrap_secret(state, stack_val(state, 2))?;
    let spell_id = resolve_player_spellbook_entry(state, slot, bank);
    #[cfg(feature = "client-wowforever")]
    return super::c_spell_counts::push_resolved_cast_count(state, spell_id);
    #[cfg(not(feature = "client-wowforever"))]
    push_legacy_book_count(state, spell_id)
}

#[cfg(feature = "retail-12-0-5")]
fn push_legacy_book_count(state: &mut LuaState, spell_id: Option<u32>) -> LuaResult<u32> {
    let (count, restricted) = {
        let sim = borrow_state(state)?;
        let count = spell_id
            .and_then(|id| sim.spell_cast_counts.get(&id).copied())
            .unwrap_or(0);
        (
            f64::from(count),
            super::charge_state::cooldowns_are_restricted(&sim),
        )
    };
    let result = if restricted {
        rilua::table_security::wrap_host_secret_number(state, count)
    } else {
        Val::Num(count)
    };
    state.push(result);
    Ok(1)
}

#[cfg(modern_retail_api)]
fn is_spell_book_item_low_rank(state: &mut LuaState) -> LuaResult<u32> {
    read_spell_book_item_flag(state, |sim| &sim.spellbook_low_rank)
}

#[cfg(modern_retail_api)]
fn is_spell_book_item_loose_flyout_member(state: &mut LuaState) -> LuaResult<u32> {
    read_spell_book_item_flag(state, |sim| &sim.spellbook_loose_flyout_members)
}

#[cfg(modern_retail_api)]
fn read_spell_book_item_flag(
    state: &mut LuaState,
    select: fn(&crate::lua_api::state::SimState) -> &std::collections::HashSet<u32>,
) -> LuaResult<u32> {
    let slot = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let bank = rilua::table_security::unwrap_secret(state, stack_val(state, 2))?;
    if !matches!(slot, Val::Num(_)) || !matches!(bank, Val::Num(_)) {
        return Err(rilua::runtime_error(
            "spellbook slot and bank must be numbers",
        ));
    }
    let spell_id = resolve_player_spellbook_entry(state, slot, bank);
    let has_flag = {
        let sim = borrow_state(state)?;
        spell_id.is_some_and(|id| select(&sim).contains(&id))
    };
    state.push(Val::Bool(has_flag));
    Ok(1)
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn resolve_player_spellbook_entry(state: &LuaState, slot: Val, bank: Val) -> Option<u32> {
    const PLAYER_SPELL_BANK: f64 = 0.0;
    if !matches!(bank, Val::Num(bank) if bank == PLAYER_SPELL_BANK) {
        return None;
    }
    let Val::Num(slot) = slot else {
        return None;
    };
    let valid_slot = (1.0..=i32::MAX as f64).contains(&slot) && slot.fract() == 0.0;
    if !valid_slot {
        return None;
    }
    spellbook_data::player_slot(state, slot as i32).map(|(_, entry, _)| entry.spell_id)
}

/// Shared book identity selection for cooldown outputs and C_Secrets queries.
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub(crate) fn cooldown_spell_for_book_entry(state: &LuaState, slot: Val, bank: Val) -> Option<u32> {
    let spell_id = resolve_player_spellbook_entry(state, slot, bank)?;
    let Val::Num(slot) = slot else {
        return None;
    };
    let (_, _, skill_line) = spellbook_data::player_slot(state, slot as i32)?;
    if skill_line.off_spec_id.is_some() {
        return None;
    }
    Some(spell_id)
}

#[cfg(any(
    all(
        feature = "retail-12-0-5",
        any(feature = "profile-retail", feature = "client-ptr")
    ),
    feature = "client-wowforever"
))]
fn c_spell_book_get_spell_book_item_charges(state: &mut LuaState) -> LuaResult<u32> {
    // Authenticate both selectors before identity resolution, even for invalid slots.
    let slot = super::charge_state::read_charge_selector_number(state, 1)?;
    let bank = super::charge_state::read_charge_selector_number(state, 2)?;
    let spell_id = resolve_player_spellbook_entry(
        state,
        slot.map_or(Val::Nil, Val::Num),
        bank.map_or(Val::Nil, Val::Num),
    );
    super::charge_state::push_charge_info(state, spell_id)
}

#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
fn c_spell_book_get_spell_book_item_charge_duration(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = if super::c_spell::uses_r17_duration_behavior() {
        read_forever_duration_spellbook_entry(state)?
    } else {
        read_duration_spellbook_entry(state)
    };
    super::charge_state::push_charge_duration(state, spell_id)
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn read_forever_duration_spellbook_entry(state: &LuaState) -> LuaResult<Option<u32>> {
    let slot = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let bank = rilua::table_security::unwrap_secret(state, stack_val(state, 2))?;
    let (Val::Num(slot), Val::Num(bank)) = (slot, bank) else {
        return Err(rilua::runtime_error(
            "spellbook slot and bank must be numbers",
        ));
    };
    if !slot.is_finite() || !(0.0..=u32::MAX as f64).contains(&slot) {
        return Err(rilua::runtime_error("spellbook slot is out of range"));
    }
    if !bank.is_finite() || bank.fract() != 0.0 || !matches!(bank, 0.0 | 1.0) {
        return Err(rilua::runtime_error("invalid spellbook bank"));
    }
    let slot = slot.trunc() as u32;
    if slot == 0 || bank == 1.0 || slot > i32::MAX as u32 {
        return Ok(None);
    }
    Ok(resolve_player_spellbook_entry(
        state,
        Val::Num(slot as f64),
        Val::Num(bank),
    ))
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn c_spell_book_get_spell_book_item_cooldown_duration(state: &mut LuaState) -> LuaResult<u32> {
    let ignore_gcd = super::cooldown_duration::read_untainted_ignore_gcd(state, 3)?;
    let spell_id =
        if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
            read_forever_duration_spellbook_entry(state)?
        } else {
            read_duration_spellbook_entry(state)
        };
    let Some(spell_id) = spell_id else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let (start, seconds) = {
        let sim = borrow_state(state)?;
        let now = sim.clock_elapsed().as_secs_f64();
        super::cooldown_duration::select_cooldown_duration_times(&sim, spell_id, now, ignore_gcd)
    };
    crate::lua_api::globals::lua_duration_object::push_timed_duration_object(state, start, seconds)
}

#[cfg(all(
    feature = "retail-12-0-5",
    any(feature = "profile-retail", feature = "client-ptr")
))]
mod cooldown_query {
    use super::{
        LuaResult, LuaState, Val, cooldown_spell_for_book_entry, read_spell_book_item_arguments,
    };

    const COOLDOWN_API: &str = "C_SpellBook.GetSpellBookItemCooldown";
    const LOSS_OF_CONTROL_API: &str = "C_SpellBook.GetSpellBookItemLossOfControlCooldownInfo";
    const LOSS_OF_CONTROL_USAGE: &str = "Usage: local lossOfControlInfo = C_SpellBook.GetSpellBookItemLossOfControlCooldownInfo(spellBookItem)";

    fn authenticate_book_selector(state: &LuaState, position: i32, api: &str) -> LuaResult<Val> {
        rilua::table_security::unwrap_secret(state, crate::lua_bridge::stack_val(state, position))
            .map_err(|_| {
                rilua::runtime_error(format!(
                    "{api}: argument {position} requires an untainted caller"
                ))
            })
    }

    pub(super) fn get(state: &mut LuaState) -> LuaResult<u32> {
        // Authenticate both original arguments before type, identity or model access.
        let slot = authenticate_book_selector(state, 1, COOLDOWN_API)?;
        let bank = authenticate_book_selector(state, 2, COOLDOWN_API)?;
        let Some(spell_id) = cooldown_spell_for_book_entry(state, slot, bank) else {
            state.push(Val::Nil);
            return Ok(1);
        };
        crate::c_api::c_spell::push_spell_cooldown_info(state, spell_id)
    }

    fn get_retail_loss_of_control(state: &mut LuaState, slot: Val, bank: Val) -> LuaResult<u32> {
        // R88m.4: rejected/missing items and failed queries publish no values.
        // The existing player-book adapter cannot represent native pet rows,
        // row kinds or rejected flags; its off-spec rejection is preserved.
        let Some(spell_id) = cooldown_spell_for_book_entry(state, slot, bank).filter(|id| *id != 0)
        else {
            return Ok(0);
        };
        let (info, restricted) = {
            let sim = crate::lua_api::methods::borrow_state(state)?;
            (
                sim.spell_loss_of_control.get(&spell_id).cloned(),
                crate::c_api::charge_state::cooldowns_are_restricted(&sim),
            )
        };
        let Some(info) = info else {
            return Ok(0);
        };
        // Supplied decoded query DTO: milliseconds-to-seconds conversion,
        // active/replacement calculation and acquisition remain upstream
        // model seams, not newly inferred values in this serializer.
        crate::c_api::loss_of_control::push_loss_of_control_info(state, &info, restricted)
    }

    pub(super) fn get_loss_of_control(state: &mut LuaState) -> LuaResult<u32> {
        let (slot, bank) = if crate::client_profile::ACTIVE
            == crate::client_profile::ClientProfile::Retail
        {
            let (slot, bank) =
                read_spell_book_item_arguments(state, LOSS_OF_CONTROL_API, LOSS_OF_CONTROL_USAGE)?;
            (Val::Num(f64::from(slot)), Val::Num(f64::from(bank)))
        } else {
            (
                authenticate_book_selector(state, 1, LOSS_OF_CONTROL_API)?,
                authenticate_book_selector(state, 2, LOSS_OF_CONTROL_API)?,
            )
        };
        if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Retail {
            return get_retail_loss_of_control(state, slot, bank);
        }
        let Some(spell_id) = cooldown_spell_for_book_entry(state, slot, bank) else {
            state.push(Val::Nil);
            return Ok(1);
        };
        crate::c_api::c_spell::push_spell_loss_of_control_snapshot(state, spell_id)
    }
}

#[cfg(not(all(
    feature = "retail-12-0-5",
    any(feature = "profile-retail", feature = "client-ptr")
)))]
mod cooldown_query {
    use super::{
        FromStack, LuaResult, LuaState, Val, create_table, spellbook_data, table_set_static,
    };
    use crate::lua_api::methods::table_set;

    #[cfg(feature = "client-wowforever")]
    pub(super) fn get(state: &mut LuaState) -> LuaResult<u32> {
        // R88h264: the same-build declaration identifies a player book slot and bank.
        use crate::lua_bridge::stack_val;
        let slot = stack_val(state, 1);
        let bank = stack_val(state, 2);
        let Some(spell_id) = super::cooldown_spell_for_book_entry(state, slot, bank) else {
            state.push(Val::Nil);
            return Ok(1);
        };
        publish_ordinary_book_cooldown(state, spell_id)
    }

    #[cfg(feature = "client-wowforever")]
    fn publish_ordinary_book_cooldown(state: &mut LuaState, spell_id: u32) -> LuaResult<u32> {
        use crate::lua_api::methods::borrow_state;
        let (start, duration) = {
            let sim = borrow_state(state)?;
            let now = sim.clock_elapsed().as_secs_f64();
            // INFERRED (R88h264): ordinary supplied spell interval only; GCD policy unknown.
            crate::c_api::cooldown_duration::select_cooldown_duration_times(
                &sim, spell_id, now, true,
            )
        };
        let active = duration > 0.0;
        let cooldown = create_table(state);
        state.push(cooldown);
        table_set_static(state, cooldown, "startTime", Val::Num(start));
        table_set_static(state, cooldown, "duration", Val::Num(duration));
        table_set_static(state, cooldown, "isEnabled", Val::Bool(active));
        table_set_static(state, cooldown, "isActive", Val::Bool(active));
        table_set_static(state, cooldown, "modRate", Val::Num(1.0));
        Ok(1)
    }

    #[cfg(not(feature = "client-wowforever"))]
    pub(super) fn get(state: &mut LuaState) -> LuaResult<u32> {
        let slot = i32::from_stack(state, 1)?;
        if spellbook_data::player_slot(state, slot).is_none() {
            state.push(Val::Nil);
            return Ok(1);
        }

        let cooldown = create_table(state);
        table_set_static(state, cooldown, "startTime", Val::Num(0.0));
        table_set_static(state, cooldown, "duration", Val::Num(0.0));
        table_set_static(state, cooldown, "isEnabled", Val::Bool(false));
        table_set_static(state, cooldown, "modRate", Val::Num(1.0));
        state.push(cooldown);
        Ok(1)
    }

    pub(super) fn get_loss_of_control(state: &mut LuaState) -> LuaResult<u32> {
        let slot = i32::from_stack(state, 1)?;
        if spellbook_data::player_slot(state, slot).is_none() {
            state.push(Val::Nil);
            return Ok(1);
        }
        let info = create_table(state);
        table_set(state, info, "isActive", Val::Bool(false));
        table_set(state, info, "startTime", Val::Num(0.0));
        table_set(state, info, "duration", Val::Num(0.0));
        table_set(state, info, "modRate", Val::Num(1.0));
        table_set(state, info, "shouldReplaceNormalCooldown", Val::Bool(false));
        state.push(info);
        Ok(1)
    }
}

fn c_spell_book_get_spell_book_item_texture(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let Some((_, entry, _)) = spellbook_data::player_slot(state, slot) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let icon_id = spellbook_data::spell_metadata(entry.spell_id)
        .map(|(_, _, icon)| icon)
        .unwrap_or(136243);
    state.push(Val::Num(icon_id as f64));
    Ok(1)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(crate) fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
    ) {
        let builder = supplemental::register_admin(builder)?;
        builder
            .set_function("SetSpellTradeSkillLink", set_spell_trade_skill_link)?
            .set_function("SetSpellBookItemAutoCast", set_spell_book_item_auto_cast)?
            .set_function(
                "SetSpellBookOverrideObservation",
                set_spell_book_override_observation,
            )
    } else {
        Ok(builder)
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn set_spell_trade_skill_link(state: &mut LuaState) -> LuaResult<u32> {
    let id =
        read_untainted_u32_argument(state, 1, "A_Admin.SetSpellTradeSkillLink", "spellID, link")?;
    let link = Option::<String>::from_stack(state, 2)?;
    let known_recipe = i32::try_from(id)
        .ok()
        .and_then(crate::lua_api::globals::profession_data::get_recipe)
        .is_some();
    if spells::get_spell(id).is_none() && !known_recipe {
        return Err(rilua::runtime_error("unknown spell in trade skill link"));
    }
    let mut sim = borrow_state_mut(state)?;
    if let Some(link) = link {
        sim.spell_trade_skill_links.insert(id, link);
    } else {
        sim.spell_trade_skill_links.remove(&id);
    }
    Ok(0)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn set_spell_book_override_observation(state: &mut LuaState) -> LuaResult<u32> {
    let read_id = |index| match stack_val(state, index) {
        Val::Num(value)
            if value.is_finite()
                && value.fract() == 0.0
                && (1.0..=f64::from(i32::MAX)).contains(&value) =>
        {
            Ok(value as i32)
        }
        _ => Err(rilua::runtime_error(
            "A_Admin.SetSpellBookOverrideObservation: expected positive integer spell IDs",
        )),
    };
    let base = read_id(1)?;
    let result = read_id(2)?;
    if spells::get_spell(result as u32).is_none() {
        return Err(rilua::runtime_error(
            "A_Admin.SetSpellBookOverrideObservation: result is not in the spell catalog",
        ));
    }
    crate::lua_api::methods::borrow_state_mut(state)?
        .spellbook_override_observations
        .insert(base, result);
    Ok(0)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn set_spell_book_item_auto_cast(state: &mut LuaState) -> LuaResult<u32> {
    let (slot, bank) = read_spell_book_item_arguments(
        state,
        "A_Admin.SetSpellBookItemAutoCast",
        "Usage: A_Admin.SetSpellBookItemAutoCast(slot, bank, allowed, enabled)",
    )?;
    let flags = SpellBookItemAutoCast {
        auto_cast_allowed: bool::from_stack(state, 3)?,
        auto_cast_enabled: bool::from_stack(state, 4)?,
    };
    let valid_item = if bank == 1 {
        slot > 0
    } else {
        read_auto_cast_flags(state, slot, bank)?.is_some()
    };
    if !valid_item {
        return Err(rilua::runtime_error(
            "A_Admin.SetSpellBookItemAutoCast: invalid spellbook item",
        ));
    }
    borrow_state_mut(state)?
        .spellbook_auto_cast
        .insert((slot, bank), flags);
    Ok(0)
}

fn c_spell_book_get_spell_book_item_auto_cast(state: &mut LuaState) -> LuaResult<u32> {
    if supports_spell_book_auto_cast() {
        let (slot, bank) = read_spell_book_item_arguments(
            state,
            "C_SpellBook.GetSpellBookItemAutoCast",
            AUTO_CAST_USAGE,
        )?;
        let Some(flags) = read_auto_cast_flags(state, slot, bank)? else {
            return Ok(0);
        };
        state.push(Val::Bool(flags.auto_cast_allowed));
        state.push(Val::Bool(flags.auto_cast_enabled));
        return Ok(2);
    }
    let _ = i32::from_stack(state, 1)?;
    state.push(Val::Bool(false));
    state.push(Val::Bool(false));
    Ok(2)
}

fn supports_spell_book_auto_cast() -> bool {
    matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
    )
}

pub(super) fn read_auto_cast_flags(
    state: &LuaState,
    slot: u32,
    bank: i32,
) -> LuaResult<Option<SpellBookItemAutoCast>> {
    match bank {
        0 => read_player_auto_cast_flags(state, slot),
        1 => read_supplied_pet_auto_cast_flags(state, slot),
        _ => Ok(None),
    }
}

fn read_player_auto_cast_flags(
    state: &LuaState,
    slot: u32,
) -> LuaResult<Option<SpellBookItemAutoCast>> {
    let Some((_, entry, _)) = i32::try_from(slot)
        .ok()
        .and_then(|slot| spellbook_data::player_slot(state, slot))
    else {
        return Ok(None);
    };
    if entry.spell_id == 0 || spellbook_data::spell_metadata(entry.spell_id).is_none() {
        return Ok(None);
    }
    let flags = borrow_state(state)?
        .spellbook_auto_cast
        .get(&(slot, 0))
        .copied()
        .unwrap_or_default();
    Ok(Some(flags))
}

fn read_supplied_pet_auto_cast_flags(
    state: &LuaState,
    slot: u32,
) -> LuaResult<Option<SpellBookItemAutoCast>> {
    // Pet rows are available only when the host supplies their slot flags.
    Ok(borrow_state(state)?
        .spellbook_auto_cast
        .get(&(slot, 1))
        .copied())
}

fn c_spell_book_set_auto_cast_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let (slot, bank) = read_spell_book_item_arguments(
        state,
        "C_SpellBook.SetSpellBookItemAutoCastEnabled",
        SET_AUTO_CAST_USAGE,
    )?;
    let enabled = bool::from_stack(state, 3)?;
    update_auto_cast_enabled(state, slot, bank, enabled)?;
    Ok(0)
}

fn c_spell_book_toggle_auto_cast(state: &mut LuaState) -> LuaResult<u32> {
    let (slot, bank) = read_spell_book_item_arguments(
        state,
        "C_SpellBook.ToggleSpellBookItemAutoCast",
        TOGGLE_AUTO_CAST_USAGE,
    )?;
    let Some(flags) = read_auto_cast_flags(state, slot, bank)? else {
        return Ok(0);
    };
    update_auto_cast_enabled(state, slot, bank, !flags.auto_cast_enabled)?;
    Ok(0)
}

pub(super) fn update_auto_cast_enabled(
    state: &mut LuaState,
    slot: u32,
    bank: i32,
    enabled: bool,
) -> LuaResult<()> {
    let Some(mut flags) = read_auto_cast_flags(state, slot, bank)? else {
        return Ok(());
    };
    if flags.auto_cast_allowed {
        flags.auto_cast_enabled = enabled;
        borrow_state_mut(state)?
            .spellbook_auto_cast
            .insert((slot, bank), flags);
    }
    Ok(())
}

fn read_spell_book_item_arguments(
    state: &LuaState,
    function: &str,
    usage: &str,
) -> LuaResult<(u32, i32)> {
    let slot = read_untainted_u32_argument(state, 1, function, usage)?;
    let bank = read_untainted_signed32_argument(state, 2, function, usage)?;
    if !matches!(bank, 0 | 1) {
        return Err(bad_argument(
            2,
            function,
            &format!(
                "Invalid spellBank value {bank}. Must be an Enum.SpellBookSpellBank value. - {usage}"
            ),
        ));
    }
    Ok((slot, bank))
}

fn read_untainted_u32_argument(
    state: &LuaState,
    index: i32,
    function: &str,
    usage: &str,
) -> LuaResult<u32> {
    let original = stack_val(state, index);
    if matches!(original, Val::Nil) {
        return Err(bad_argument(index, function, usage));
    }
    let marked = rilua::table_security::is_secret_value(state, original);
    let value = rilua::table_security::unwrap_secret(state, original).map_err(|_| {
        bad_argument(
            index,
            function,
            &format!(
                "{usage}. Secret values are only allowed during untainted execution for this argument."
            ),
        )
    })?;
    let number = match value {
        Val::Num(number) => Some(number),
        Val::Str(reference) if !marked => state
            .gc
            .string_arena
            .get(reference)
            .and_then(|string| parse_numeric_string(string.data())),
        _ => None,
    };
    number
        .filter(|number| number.is_finite() && (0.0..=f64::from(u32::MAX)).contains(number))
        .map(|number| number.trunc() as u32)
        .ok_or_else(|| {
            bad_argument(
                index,
                function,
                &format!("outside of expected range 0 to {} - {usage}", u32::MAX),
            )
        })
}

fn c_spell_book_find_spell_override_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = read_untainted_signed32_argument(
        state,
        1,
        "C_SpellBook.FindSpellOverrideByID",
        FIND_SPELL_OVERRIDE_USAGE,
    )?;
    // R88m.4: no override link preserves the parsed ID, then Spell membership
    // determines one signed number or one nil. Supplied observations are not
    // inferred from identifier aliases or the distinct C_Spell override query.
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    let spell_id = borrow_state(state)?
        .spellbook_override_observations
        .get(&spell_id)
        .copied()
        .unwrap_or(spell_id);
    state.push(if spells::get_spell(spell_id as u32).is_some() {
        Val::Num(f64::from(spell_id))
    } else {
        Val::Nil
    });
    Ok(1)
}

fn c_spell_book_find_flyout_slot_by_spell_id(state: &mut LuaState) -> LuaResult<u32> {
    let _spell_id = read_untainted_signed32_argument(
        state,
        1,
        "C_SpellBook.FindFlyoutSlotBySpellID",
        FIND_FLYOUT_SLOT_USAGE,
    )?;
    // The simulator has no flyout-candidate list or flyout-kind book rows.
    // R88j.10 verifies that the normal miss path publishes one numeric zero.
    state.push(Val::Num(0.0));
    Ok(1)
}

fn c_spell_book_find_base_spell_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = read_untainted_signed32_argument(
        state,
        1,
        "C_SpellBook.FindBaseSpellByID",
        FIND_BASE_SPELL_USAGE,
    )?;
    // R88m.4: the no-link path retains the input before the final record test.
    // Native selected-context links are not modeled; the separate C_Spell
    // BaseSpellRelationships fixture is not evidence for this resolver.
    state.push(if spells::get_spell(spell_id as u32).is_some() {
        Val::Num(f64::from(spell_id))
    } else {
        Val::Nil
    });
    Ok(1)
}

fn c_spell_book_get_spell_book_item_power_cost(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let Some((_, entry, _)) = spellbook_data::player_slot(state, slot) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    match spell_power_costs_table(state, entry.spell_id) {
        Some(power_costs) => state.push(power_costs),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn c_spell_book_get_override_spell(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = u32::from_stack(state, 1)?;
    state.push(Val::Num(spell_id as f64));
    Ok(1)
}

fn is_spell_known_or_in_spell_book(state: &mut LuaState) -> LuaResult<u32> {
    const PLAYER_SPELL_BANK: i32 = 0;
    const PET_SPELL_BANK: i32 = 1;
    let spell_id = u32::from_stack(state, 1)?;
    let bank = Option::<i32>::from_stack(state, 2)?.unwrap_or(PLAYER_SPELL_BANK);
    let present = match bank {
        PLAYER_SPELL_BANK => {
            borrow_state(state)?.known_spells.contains(&spell_id)
                || spellbook_data::player_knows_catalogue_spell(&*borrow_state(state)?, spell_id)
                || spellbook_data::find_catalogue_slot(
                    spellbook_data::catalogue_for_lua(state),
                    spell_id,
                )
                .is_some()
        }
        PET_SPELL_BANK => borrow_state(state)?.pet_spells.contains(&spell_id),
        _ => false,
    };
    // The existing override model is identity-only; both includeOverrides modes
    // therefore project the same supplied membership.
    state.push(Val::Bool(present));
    Ok(1)
}

fn c_spell_book_is_spell_known(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = u32::from_stack(state, 1)?;
    let known = borrow_state(state)?.known_spells.contains(&spell_id)
        || spellbook_data::player_knows_catalogue_spell(&*borrow_state(state)?, spell_id);
    state.push(Val::Bool(known));
    Ok(1)
}

fn c_spell_book_pickup_spell_book_item(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let Some((_, entry, _)) = spellbook_data::player_slot(state, slot) else {
        return Ok(0);
    };
    let cursor = CursorInfo::Spell {
        spell_id: entry.spell_id,
    };
    crate::lua_api::globals::real::cursor_model::place(state, cursor)?;
    if !crate::lua_api::globals::real::cursor_model::modeled() {
        fire_cursor_changed(state);
    }
    Ok(0)
}

fn c_spell_book_find_spell_book_slot_for_spell(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = u32::from_stack(state, 1)?;
    match spellbook_data::find_catalogue_slot(spellbook_data::catalogue_for_lua(state), spell_id) {
        Some((slot, _spell_bank)) => state.push(Val::Num(slot as f64)),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn c_spell_book_cast_spell_book_item(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    if borrow_state(state)?.casting.is_some() {
        return Ok(0);
    }
    let Some((_, entry, _)) = spellbook_data::player_slot(state, slot) else {
        return Ok(0);
    };
    crate::lua_api::globals::combat_verbs::execute_spell_by_id(state, entry.spell_id)?;
    Ok(0)
}

fn c_spell_book_is_spell_in_spell_book(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = u32::from_stack(state, 1)?;
    let known = borrow_state(state)?.known_spells.contains(&spell_id)
        || spellbook_data::player_knows_catalogue_spell(&*borrow_state(state)?, spell_id);
    state.push(Val::Bool(known));
    Ok(1)
}

fn c_spell_book_get_num_spell_book_skill_lines(state: &mut LuaState) -> LuaResult<u32> {
    let count = spellbook_data::catalogue_for_lua(state).len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn c_spell_book_get_spell_book_skill_line_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    push_spell_book_skill_line_info(state, index)
}

fn c_spell_book_get_class_skill_line_info(state: &mut LuaState) -> LuaResult<u32> {
    push_spell_book_skill_line_info(state, CLASS_SKILL_LINE_INDEX)
}

fn push_spell_book_skill_line_info(state: &mut LuaState, index: i32) -> LuaResult<u32> {
    let lines = spellbook_data::catalogue_for_lua(state);
    let Some(skill_line) = spellbook_data::line_at(lines, index) else {
        state.push(Val::Nil);
        return Ok(1);
    };

    let info = create_table_with_capacity(state, SPELLBOOK_SKILL_LINE_INFO_HASH_FIELDS);
    let offset = spellbook_data::line_offset(lines, index);
    set_skill_line_identity_fields(state, info, offset, skill_line);
    set_skill_line_spec_fields(state, info, skill_line);
    state.push(info);
    Ok(1)
}

fn set_skill_line_identity_fields(
    state: &mut LuaState,
    info: Val,
    offset: i32,
    skill_line: &spellbook_data::SkillLineData,
) {
    let name = create_string(state, skill_line.name);
    table_set_static(state, info, "name", name);
    table_set_static(state, info, "itemIndexOffset", Val::Num(offset as f64));
    table_set_static(
        state,
        info,
        "numSpellBookItems",
        Val::Num(skill_line.spells.len() as f64),
    );
    table_set_static(state, info, "iconID", Val::Num(skill_line.icon_id as f64));
}

fn set_skill_line_spec_fields(
    state: &mut LuaState,
    info: Val,
    skill_line: &spellbook_data::SkillLineData,
) {
    table_set_static(
        state,
        info,
        "specID",
        skill_line
            .spec_id
            .map(|id| Val::Num(id as f64))
            .unwrap_or(Val::Nil),
    );
    table_set_static(
        state,
        info,
        "offSpecID",
        skill_line
            .off_spec_id
            .map(|id| Val::Num(id as f64))
            .unwrap_or(Val::Nil),
    );
    table_set_static(state, info, "shouldHide", Val::Bool(false));
}

fn c_spell_book_has_pet_spells(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.pet_spells.len();
    if count == 0 {
        state.push(Val::Bool(false));
    } else {
        state.push(Val::Num(count as f64));
    }
    Ok(1)
}

pub(crate) fn get_flyout_info(state: &mut LuaState) -> LuaResult<u32> {
    let flyout_id = u32::from_stack(state, 1)?;
    let Some(flyout) = spell_flyout_info(state, flyout_id)? else {
        push_empty_flyout_info(state);
        return Ok(4);
    };

    push_flyout_info(state, flyout);
    Ok(4)
}

// Retail 70688: compare the first slot ID, independent of override and known state.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(crate) fn flyout_has_spell(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let spell = u32::from_stack(state, 2)?;
    let found = borrow_state(state)?
        .spell_flyouts
        .get(&id)
        .map(|info| info.slots.iter().any(|slot| slot.spell_id == spell));
    match found {
        Some(found) => {
            state.push(Val::Bool(found));
            Ok(1)
        }
        None if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Retail => {
            Err(rilua::runtime_error(format!(
                "Error: No flyout found for ID={id}"
            )))
        }
        None => Ok(0),
    }
}

fn spell_flyout_info(state: &mut LuaState, flyout_id: u32) -> LuaResult<Option<SpellFlyoutInfo>> {
    Ok(borrow_state(state)?.spell_flyouts.get(&flyout_id).cloned())
}

fn push_flyout_info(state: &mut LuaState, flyout: SpellFlyoutInfo) {
    let name = create_string(state, &flyout.name);
    let description = create_string(state, &flyout.description);
    state.push(name);
    state.push(description);
    state.push(Val::Num(flyout.slots.len() as f64));
    state.push(Val::Bool(flyout.is_known));
}

fn push_empty_flyout_info(state: &mut LuaState) {
    state.push(Val::Nil);
    state.push(Val::Nil);
    state.push(Val::Num(0.0));
    state.push(Val::Bool(false));
}

pub(crate) fn get_flyout_slot_info(state: &mut LuaState) -> LuaResult<u32> {
    let flyout_id = u32::from_stack(state, 1)?;
    let slot_index = u32::from_stack(state, 2)? as usize;
    let Some(slot) = spell_flyout_slot(state, flyout_id, slot_index)? else {
        push_empty_flyout_slot(state);
        return Ok(5);
    };

    push_flyout_slot_info(state, slot);
    Ok(5)
}

fn spell_flyout_slot(
    state: &mut LuaState,
    flyout_id: u32,
    slot_index: usize,
) -> LuaResult<Option<SpellFlyoutSlot>> {
    let index = slot_index.saturating_sub(1);
    Ok(borrow_state(state)?
        .spell_flyouts
        .get(&flyout_id)
        .and_then(|flyout| flyout.slots.get(index))
        .cloned())
}

fn push_flyout_slot_info(state: &mut LuaState, slot: SpellFlyoutSlot) {
    let spell_name = create_string(state, slot.spell_name.as_deref().unwrap_or_default());
    state.push(Val::Num(slot.spell_id as f64));
    state.push(Val::Num(slot.override_spell_id as f64));
    state.push(Val::Bool(slot.is_known));
    state.push(spell_name);
    state.push(Val::Num(slot.spec_id.unwrap_or_default() as f64));
}

fn push_empty_flyout_slot(state: &mut LuaState) {
    state.push(Val::Nil);
    state.push(Val::Nil);
    state.push(Val::Bool(false));
    state.push(Val::Nil);
    state.push(Val::Num(0.0));
}

fn spellbook_item_info(state: &mut LuaState, slot: i32) -> Option<Val> {
    let (skill_line_index, entry, skill_line) = spellbook_data::player_slot(state, slot)?;
    let (name, _, icon_id) =
        spellbook_data::spell_metadata(entry.spell_id).unwrap_or(("Unknown", "", 136243));
    let name_val = create_string_static(state, name);
    let sub_name_val = create_string_static(state, "");

    let info = create_table_with_capacity(state, SPELLBOOK_ITEM_INFO_HASH_FIELDS);
    table_set_static(state, info, "actionID", Val::Num(entry.spell_id as f64));
    table_set_static(state, info, "spellID", Val::Num(entry.spell_id as f64));
    table_set_static(state, info, "itemType", Val::Num(1.0));
    table_set_static(state, info, "name", name_val);
    table_set_static(state, info, "subName", sub_name_val);
    table_set_static(state, info, "iconID", Val::Num(icon_id as f64));
    table_set_static(state, info, "isPassive", Val::Bool(entry.is_passive));
    table_set_static(
        state,
        info,
        "isOffSpec",
        Val::Bool(skill_line.off_spec_id.is_some()),
    );
    table_set_static(
        state,
        info,
        "skillLineIndex",
        Val::Num(skill_line_index as f64),
    );
    Some(info)
}

#[cfg(all(test, feature = "client-retail"))]
mod tests {
    use super::c_spell_book_get_spell_book_item_auto_cast;
    use crate::lua_api::WowLuaEnv;
    use rilua::{LuaApiMut, Val};

    #[test]
    fn autocast_internal_output_has_two_booleans() {
        let env = WowLuaEnv::new().expect("Lua environment should initialize");
        let mut lua = env.rilua_mut();
        let state = lua.state_mut();
        let saved_base = state.base;
        let saved_top = state.top;
        state.base = saved_top;
        state.push(Val::Num(1.0));
        state.push(Val::Num(0.0));

        // Publisher VERIFIED; handler-to-publisher edge UNKNOWN (R88j.1/.2 addendum).
        // This checks only the simulator's internal output, not the public return.
        let count = c_spell_book_get_spell_book_item_auto_cast(state)
            .expect("internal autocast output should complete");
        assert_eq!(count, 2);
        assert!(matches!(state.stack_get(state.top - 2), Val::Bool(_)));
        assert!(matches!(state.stack_get(state.top - 1), Val::Bool(_)));

        state.top = saved_top;
        state.base = saved_base;
    }
}
