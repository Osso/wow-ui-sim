//! `C_Spell` probes backed by spell data and `SimState`.
//!
//! Migrates 10 entries off the namespace stub tables:
//!
//! - `GetSpellInfo(spellID)` → `SpellInfo` table from `spells::get_spell`, or nil.
//! - `GetSpellCooldown(spellID)` → `SpellCooldownInfo` table from
//!   `SimState.spell_cooldowns` (start/duration/isEnabled/isActive/modRate).
//! - `GetSpellDescription(spellID)` → localized spell description, or empty. No value after a
//!   failed token on Retail, PTR and Forever.
//! - `GetSpellSubtext(spellIdentifier)` → localized spell subtext, or no values.
//! - `GetSpellTexture(spellID)` → `(iconID, originalIconID, conditionalIconID)`.
//! - `GetSpellPowerCost(spellID)` → `SpellPowerCostInfo[]` table or nil.
//! - `GetSchoolString(mask)` → localized school name for a bitmask.
//! - `PickupSpell(spellID)` → sets cursor to a spell and fires `CURSOR_CHANGED`.
//! - `GetSpellLink(spellID)` → spell hyperlink string or nil.
//! - `GetSpellName(spellID)` → localized name, or no values on a catalog miss.
//! - `IsAutoAttackSpell(spellID)` → true for spell 6603.
//! - `IsRangedAutoAttackSpell(spellID)` → compares the stored ranged attack of the player.
//! - Retail 12.1.5 `GetVisibilityInfo` publishes host-supplied rows or the verified miss result.
//! - `IsSpellHelpful(spellID)`, `IsSpellHarmful(spellID)` → the class of the spell (`docs/specs/spell-class.md`).
//! - `GetMountFromSpell(spellID)` → scans `world.mounts` for matching spell
//!   id, returns mount_id or nil.
//! - `IsSelfBuff(spellID)` → true when `implicit_target == 1` (Self), else false.
//! - `IsSpellUsable(spellID)` → the shared rule of `action_usability`.
//! - `GetSpellTradeSkillLink(spellID)` → recipe link from
//!   `state.spell_trade_skill_links`, or nil.
//! - `GetSpellIDForSpellIdentifier(identifier)` → [`resolve_spell_identifier`].
//! - `IsCurrentSpell(spellID)` → matches `state.casting.spell_id`.
//! - `GetSpellLossOfControlCooldownInfo(spellID)` → LoC cooldown table from
//!   `state.spell_loss_of_control`, or nil.

pub(crate) mod autocast;
#[cfg(modern_retail_api)]
pub(crate) mod presentation;

use super::action_spell_range::{default_unit, queried_range};
use super::action_usability::{push_usability, spell_usability};
use super::helpers::ensure_namespace;
#[cfg(modern_retail_api)]
use super::spell_overrides::{OverrideQuery, resolve};
use super::spell_overrides::{is_replacement, replacement};
use crate::c_api::item_spell::{parse_prefixed_id, spell_link_for_id};
use crate::c_api::spell_affordability::{
    cost_applies, has_required_aura, min_cost_points, points_per_second, total_cost_points,
};
use crate::global_strings::get_global_string;
use crate::lua_api::globals::combat_verbs::{known_rank_by_name, targeting_cursor};
use crate::lua_api::globals::spellbook_data;
use crate::lua_api::methods::{
    borrow_state, create_string, create_string_bytes, create_string_static, create_table,
    create_table_with_capacity, frame_ref, table_set_num, table_set_static, val_to_string,
};
use crate::lua_api::script_helpers::{
    ScriptRun, for_each_dispatch_script, get_event_listeners, get_scripts_for_dispatch,
    run_script_entry_reporting,
};
use crate::lua_api::state_types::CursorInfo;
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use crate::spell_cast_times::player_cast_time_ms;
use crate::spell_description_resolver::{client_buffer, resolve_complete_description};
use crate::spell_lookup as spells;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};
use sim_data_profile::spell_table::{self, SpellFlag};

type SpellScriptFn = fn(&mut LuaState) -> LuaResult<u32>;

const SPELL_INFO_HASH_FIELDS: usize = 7;
const SPELL_COOLDOWN_HASH_FIELDS: usize = 5;
const SPELL_PASSIVE_ATTRIBUTE_MASK: u32 = 64;
#[cfg(not(feature = "client-wrath"))]
const SPELL_PASSIVE_API: &str = "C_Spell.IsSpellPassive";
#[cfg(not(feature = "client-wrath"))]
const SPELL_PASSIVE_USAGE: &str =
    "Usage: local isPassive = C_Spell.IsSpellPassive(spellIdentifier)";
const VISIBILITY_API: &str = "C_Spell.GetVisibilityInfo";
const SELF_BUFF_USAGE: &str = "Usage: local hasSelfEffectsOnly = C_Spell.IsSelfBuff(spellID)";
const PRIORITY_AURA_USAGE: &str = "Usage: local isHighPriority = C_Spell.IsPriorityAura(spellID)";
const VISIBILITY_USAGE: &str = "Usage: local hasCustom, alwaysShowMine, showForMySpec = C_Spell.GetVisibilityInfo(spellID, visibilityType)";
#[cfg(not(feature = "client-wrath"))]
const RANGED_AUTO_ATTACK_API: &str = "C_Spell.IsRangedAutoAttackSpell";
#[cfg(not(feature = "client-wrath"))]
const RANGED_AUTO_ATTACK_USAGE: &str =
    "Usage: local isRangedAutoAttack = C_Spell.IsRangedAutoAttackSpell(spellIdentifier)";
const MAX_VISIBILITY_TYPE: u8 = 2;

pub(crate) fn uses_r17_duration_behavior() -> bool {
    use crate::client_profile::ClientProfile;

    match crate::client_profile::ACTIVE {
        ClientProfile::WowForever => true,
        ClientProfile::Retail | ClientProfile::Ptr => cfg!(feature = "retail-12-1-5"),
        _ => false,
    }
}

fn item_cooldown_api_enabled() -> bool {
    // Declared: Forever70707 SpellDocumentation:122-136, PTR70493:139-153.
    // INFERRED: Forever reuses the existing PTR supplied-state behavior, not native policy.
    matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    )
}

pub(crate) mod auto_repeat;

pub(crate) fn register_c_spell_surface(state: &mut LuaState) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_Spell")?;
    register_optional_spell_queries(state, ns)?;
    register_spell_methods(state, ns, SPELL_QUERY_METHODS)?;
    register_spell_methods(state, ns, SPELL_BOOLEAN_METHODS)?;
    register_ranged_attack_and_visibility(state, ns)?;
    #[cfg(feature = "spell-classification-queries")]
    super::c_spell_classification::register(state)?;
    register_legacy_spell_queries(state)
}

fn register_optional_spell_queries(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    register_spell_range_and_load_queries(state, ns)?;
    if item_cooldown_api_enabled() {
        table_set_rust_fn_static(state, ns, "GetItemCooldown", get_item_cooldown)?;
    }
    // SpellDocumentation.lua:341 of Mists, Era and Anniversary.
    if crate::client_profile::ACTIVE.ships_api_documentation() {
        table_set_rust_fn_static(state, ns, "GetSpellSubtext", get_spell_subtext)?;
    }
    // Forever SpellDocumentation.lua:467.
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    table_set_rust_fn_static(
        state,
        ns,
        "GetSpellLossOfControlCooldownDuration",
        get_spell_loss_of_control_duration,
    )?;
    Ok(())
}

#[cfg(not(feature = "client-wrath"))]
pub(crate) mod range_check;

fn register_spell_range_and_load_queries(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    // Mists, Era and Anniversary SpellDocumentation.lua:656.
    #[cfg(spell_display_api)]
    table_set_rust_fn_static(state, ns, "RequestLoadSpellData", request_load_spell_data)?;
    // Retail SpellDocumentation.lua:879-892; Forever :948-961; Mists, Era and Anniversary :601-614.
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        table_set_rust_fn_static(state, ns, "IsSpellInRange", is_spell_in_range)?;
    }
    #[cfg(not(feature = "client-wrath"))]
    range_check::register(state, ns)?;
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        autocast::register(state, ns)?;
    }
    Ok(())
}

fn register_ranged_attack_and_visibility(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    #[cfg(not(feature = "client-wrath"))]
    table_set_rust_fn_static(
        state,
        ns,
        "IsRangedAutoAttackSpell",
        is_ranged_auto_attack_spell,
    )?;
    #[cfg(ptr_forever_api)]
    table_set_rust_fn_static(
        state,
        ns,
        "PlaceTargetingSpellAtCursor",
        crate::lua_api::globals::combat_verbs::targeting_cursor::place_at_cursor,
    )?;
    // The supplied visibility query compiles independently; publication
    // retains the historical epoch for Retail/PTR and the matching Forever pin.
    use crate::client_profile::{ACTIVE, ClientProfile};
    let publishes_visibility = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => cfg!(feature = "retail-12-1-5"),
        ClientProfile::WowForever => true,
        _ => false,
    };
    if publishes_visibility {
        // PTR 70493 :657–673 and Forever 70707 :640–656 in their generated
        // SpellDocumentation.lua declare this query. Sharing inputs is INFERRED.
        table_set_rust_fn_static(state, ns, "GetVisibilityInfo", get_visibility_info)?;
    }
    Ok(())
}

fn register_legacy_spell_queries(state: &mut LuaState) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};

    // Era and Anniversary read it from their own book: `real/classic_spellbook.rs`.
    if ACTIVE == ClientProfile::Mists {
        table_set_rust_fn_static(
            state,
            state.global,
            "GetSpellTexture",
            legacy_get_spell_texture,
        )?;
    }
    if matches!(
        ACTIVE,
        ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary
    ) {
        table_set_rust_fn_static(state, state.global, "GetSpellInfo", legacy_get_spell_info)?;
        table_set_rust_fn_static(
            state,
            state.global,
            "GetSpellCharges",
            legacy_get_spell_charges,
        )?;
        // Blizzard_ObjectAPI/Classic/Spell.lua:47 of the three clients calls the global.
        table_set_rust_fn_static(
            state,
            state.global,
            "GetSpellDescription",
            get_spell_description,
        )?;
    }
    if ACTIVE == ClientProfile::Wrath {
        crate::lua_api::globals::real::wrath_spell_slots::register_queries(state)?;
    }
    Ok(())
}

const SPELL_QUERY_METHODS: &[(&str, SpellScriptFn)] = &[
    #[cfg(feature = "base-spell-relationships")]
    ("GetBaseSpell", super::spell_base::get_base_spell),
    ("GetSpellDescription", get_spell_description),
    #[cfg(modern_retail_api)]
    (
        "GetItemModifiedAppearancesApplied",
        presentation::get_modified_appearances,
    ),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("GetOverrideSpell", get_override_spell),
    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    (
        "GetSpellDescriptionForItemLocation",
        get_spell_description_for_item_location,
    ),
    // Forever SpellDocumentation.lua:154.
    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    (
        "GetLastCategoryCooldownSource",
        get_last_category_cooldown_source,
    ),
    ("GetSpellQueueWindow", get_spell_queue_window),
    ("GetSpellInfo", get_spell_info),
    ("GetSpellLevelLearned", get_spell_level_learned),
    ("GetSpellTexture", get_spell_texture),
    ("GetSpellPowerCost", get_spell_power_cost),
    ("GetSchoolString", get_school_string),
    ("PickupSpell", pickup_spell),
    ("GetSpellLink", get_spell_link),
    ("GetSpellName", get_spell_name),
    ("GetSpellCooldown", get_spell_cooldown),
    ("GetSpellCharges", get_spell_charges),
    #[cfg(any(feature = "retail-12-0-0", spell_display_api))]
    (
        "GetSpellCastCount",
        super::c_spell_counts::get_spell_cast_count,
    ),
    #[cfg(spell_display_api)]
    (
        "GetSpellDisplayCount",
        super::c_spell_counts::get_spell_display_count,
    ),
    // Forever 70707 SpellDocumentation.lua:501; Mists, Era and Anniversary line 270.
    #[cfg(spell_display_api)]
    (
        "GetSpellMaxCumulativeAuraApplications",
        super::c_spell_counts::get_spell_max_cumulative_aura_applications,
    ),
    // Forever SpellDocumentation.lua:274,327; registered in Game (R17).
    #[cfg(spell_display_api)]
    ("GetSpellChargeDuration", get_spell_charge_duration),
    #[cfg(any(feature = "retail-12-0-0", spell_display_api))]
    ("GetSpellCooldownDuration", get_spell_cooldown_duration),
    ("GetMountFromSpell", get_mount_from_spell),
    ("GetSpellTradeSkillLink", get_spell_trade_skill_link),
    (
        "GetSpellIDForSpellIdentifier",
        get_spell_id_for_spell_identifier,
    ),
    ("IsCurrentSpell", is_current_spell),
    (
        "GetSpellLossOfControlCooldownInfo",
        get_spell_loss_of_control_cooldown_info,
    ),
];

const SPELL_BOOLEAN_METHODS: &[(&str, SpellScriptFn)] = &[
    #[cfg(not(feature = "client-wrath"))]
    ("IsAutoRepeatSpell", auto_repeat::is_auto_repeat_spell),
    #[cfg(modern_retail_api)]
    (
        "CancelAutoRepeatSpell",
        auto_repeat::cancel_auto_repeat_spell,
    ),
    #[cfg(modern_retail_api)]
    ("IsActiveSpell", presentation::is_active_spell),
    ("DoesSpellExist", does_spell_exist),
    ("IsSpellDataCached", is_spell_data_cached),
    #[cfg(not(feature = "client-wrath"))]
    ("IsSpellPassive", is_spell_passive),
    ("IsSelfBuff", is_self_buff),
    ("IsAutoAttackSpell", is_auto_attack_spell),
    #[cfg(not(feature = "client-wrath"))]
    ("IsPressHoldReleaseSpell", is_press_hold_release_spell),
    ("IsPriorityAura", is_priority_aura),
    ("IsSpellHelpful", is_spell_helpful),
    ("IsSpellHarmful", is_spell_harmful),
    ("IsSpellUsable", is_spell_usable),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("IsSpellDisabled", is_spell_disabled),
    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    (
        "TargetSpellChecksItemCondition",
        super::target_spell::checks_item_condition,
    ),
];

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn register_ui_flags_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    presentation::register_admin(builder)?
        .set_function("SetPressHoldReleaseSpell", set_press_hold_release_spell)?
        .set_function("SetSpellOverride", set_spell_override)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_press_hold_release_spell(state: &mut LuaState) -> LuaResult<u32> {
    let (Val::Num(id), Val::Bool(is_press_hold_release)) =
        (stack_val(state, 1), stack_val(state, 2))
    else {
        return Err(rilua::runtime_error(
            "A_Admin.SetPressHoldReleaseSpell: expected spell ID and a boolean",
        ));
    };
    if !id.is_finite() || id.fract() != 0.0 || !(1.0..=f64::from(i32::MAX)).contains(&id) {
        return Err(rilua::runtime_error(
            "A_Admin.SetPressHoldReleaseSpell: spell ID must be a positive integer",
        ));
    }
    crate::lua_api::methods::borrow_state_mut(state)?
        .press_hold_release_spells
        .insert(id as u32, is_press_hold_release);
    Ok(0)
}

#[cfg(not(feature = "client-wrath"))]
fn is_press_hold_release_spell(state: &mut LuaState) -> LuaResult<u32> {
    let id = resolve_spell_argument(state, 1);
    let flag = {
        let sim = borrow_state(state)?;
        id.and_then(|id| sim.press_hold_release_spells.get(&id).copied())
            .unwrap_or(false)
    };
    state.push(Val::Bool(flag));
    Ok(1)
}

#[cfg(modern_retail_api)]
struct SpellOverrideRequest {
    spell_id: u32,
    query: OverrideQuery,
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn read_override_request(state: &LuaState) -> LuaResult<SpellOverrideRequest> {
    let spell_id = read_strict_spell_argument(state, "C_Spell.GetOverrideSpell")?
        .ok_or_else(|| rilua::runtime_error("GetOverrideSpell: unresolved spell identifier"))?;
    let spec_id = read_override_number(state, 2, 0)?;
    let only_known = match stack_val(state, 3) {
        Val::Nil => true,
        Val::Bool(value) => value,
        _ => {
            return Err(rilua::runtime_error(
                "GetOverrideSpell: onlyKnown must be boolean",
            ));
        }
    };
    let query = OverrideQuery {
        is_active_spec: spec_id == 0 || spec_id == player_spec(&*borrow_state(state)?),
        only_known,
        ignored: read_override_number(state, 4, 0)?,
    };
    Ok(SpellOverrideRequest { spell_id, query })
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn read_override_number(state: &LuaState, index: i32, default: u32) -> LuaResult<u32> {
    match stack_val(state, index) {
        Val::Nil => Ok(default),
        Val::Num(number)
            if number.is_finite()
                && number.fract() == 0.0
                && (0.0..=f64::from(u32::MAX)).contains(&number) =>
        {
            Ok(number as u32)
        }
        _ => Err(rilua::runtime_error(format!(
            "GetOverrideSpell: argument {index} must be a nonnegative integer"
        ))),
    }
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn player_spec(sim: &crate::lua_api::SimState) -> u32 {
    crate::specializations::specs_for_class(sim.player.class_index as u32)
        .nth(sim.player.active_spec_index.max(1) as usize - 1)
        .map_or(0, |spec| spec.id)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_override_spell(state: &mut LuaState) -> LuaResult<u32> {
    let request = read_override_request(state)?;
    let result = resolve(&*borrow_state(state)?, request.spell_id, &request.query);
    state.push(Val::Num(f64::from(result)));
    Ok(1)
}

/// `A_Admin.SetSpellOverride(spellID, overrideSpellID)`; nil removes it.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_spell_override(state: &mut LuaState) -> LuaResult<u32> {
    let base = read_override_number(state, 1, 0)?;
    let replacement = read_override_number(state, 2, 0)?;
    if base == 0 || base == replacement {
        return Err(rilua::runtime_error(
            "A_Admin.SetSpellOverride: two different positive spell IDs required",
        ));
    }
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
    if replacement == 0 {
        sim.supplied_spell_overrides.remove(&base);
    } else {
        sim.supplied_spell_overrides.insert(base, replacement);
    }
    sim.usability_watch.mark_dirty();
    Ok(0)
}

/// VERIFIED on Retail, PTR, Forever and Mists (clean room answer 496, Q1): a bit of the spell record, not a
/// list of the client and not a flag of the aura. INFERRED on the other clients.
fn is_priority_aura(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_plain_spell_id(state, "IsPriorityAura", PRIORITY_AURA_USAGE)?;
    state.push(Val::Bool(id.is_some_and(crate::priority_auras::contains)));
    Ok(1)
}

fn register_spell_methods(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
    methods: &[(&'static str, SpellScriptFn)],
) -> LuaResult<()> {
    for &(name, func) in methods {
        table_set_rust_fn_static(state, table_ref, name, func)?;
    }
    Ok(())
}

fn legacy_get_spell_charges(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = resolve_spell_argument(state, 1);
    super::charge_state::push_legacy_charges(state, spell_id)
}

/// Nil for an item without a stored or running cooldown: see the bounded PTR I4 shape contract.
/// Native eligibility and secrecy remain unknown.
fn get_item_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = u32::from_stack(state, 1)?;
    let cooldown = {
        let sim = borrow_state(state)?;
        let is_stored = sim.item_cooldowns.contains_key(&item_id);
        super::item_spell::item_cast::running_item_cooldown(&sim, item_id)
            .or(is_stored.then_some((0.0, 0.0)))
    };
    let Some((start, duration)) = cooldown else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let info = create_table_with_capacity(state, SPELL_COOLDOWN_HASH_FIELDS);
    state.push(info);
    table_set_static(state, info, "startTime", Val::Num(start));
    table_set_static(state, info, "duration", Val::Num(duration));
    table_set_static(state, info, "isEnabled", Val::Bool(true));
    let active = start != 0.0 && duration != 0.0;
    table_set_static(state, info, "isActive", Val::Bool(active));
    table_set_static(state, info, "modRate", Val::Num(1.0));
    Ok(1)
}

fn get_spell_description(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = read_modeled_u32_spell_id(state)?;
    if !has_spell_data(state, spell_id)? {
        return Ok(0);
    }
    let text = resolve_complete_description(&*borrow_state(state)?, spell_id);
    let Some(text) = text else {
        return Ok(0);
    };
    let description =
        create_string_bytes(state, client_buffer::cut(&text, client_buffer::API_BYTES));
    state.push(description);
    Ok(1)
}

/// Item-scaled spell text is unmodeled, so the item location selects the plain
/// description; unknown spells return nothing. The buffer size of the client is
/// UNKNOWN here, so the text is not cut.
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
fn get_spell_description_for_item_location(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell_id) = resolve_spell_argument(state, 1).filter(|&id| spells::spell_exists(id))
    else {
        return Ok(0);
    };
    let text = resolve_complete_description(&*borrow_state(state)?, spell_id);
    let Some(text) = text else {
        return Ok(0);
    };
    let description = create_string(state, &text);
    state.push(description);
    Ok(1)
}

/// Most recent cooldown start among spells in `spellCategory`, with the item
/// that triggered it when one did.
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
fn get_last_category_cooldown_source(state: &mut LuaState) -> LuaResult<u32> {
    let category = i32::from_stack(state, 1)?;
    let source = {
        let sim = borrow_state(state)?;
        sim.spell_cooldowns
            .iter()
            .filter(|(spell_id, _)| sim.spell_cooldown_categories.get(spell_id) == Some(&category))
            .max_by(|(_, left), (_, right)| left.start.total_cmp(&right.start))
            .map(|(spell_id, _)| {
                let item_id = sim.spell_cooldown_item_sources.get(spell_id).copied();
                (*spell_id, item_id)
            })
    };
    let Some((spell_id, item_id)) = source else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(spell_id)));
    state.push(item_id.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(2)
}

/// The time before the end of a cooldown in which a cast waits for it, in milliseconds.
pub(crate) fn spell_queue_window_ms(sim: &crate::lua_api::SimState) -> Option<f64> {
    sim.cvars.get("SpellQueueWindow")?.parse().ok()
}

fn get_spell_queue_window(state: &mut LuaState) -> LuaResult<u32> {
    let queue_window = spell_queue_window_ms(&*borrow_state(state)?);
    state.push(queue_window.map_or(Val::Nil, Val::Num));
    Ok(1)
}

/// Shared legacy-global / `C_Spell` model for `GetSpellLevelLearned`.
///
/// INFERRED: host learned-level metadata is authoritative. Without metadata, Mists
/// reads the class table (no book, known-spell or level check; 0 without a row) and
/// the other clients keep the known/unknown defaults (one/zero).
pub(crate) fn spell_level_learned(sim: &crate::lua_api::SimState, spell_id: u32) -> f64 {
    if let Some(level) = sim.spell_learn_levels.get(&spell_id) {
        return f64::from(*level);
    }
    #[cfg(feature = "retail-12-1-5")]
    if sim.player.class_index != 2
        && spellbook_data::find_catalogue_slot(spellbook_data::player_catalogue(sim), spell_id)
            .is_some()
        && let Some(level) = spellbook_data::learned_level(spell_id)
    {
        return f64::from(level);
    }
    #[cfg(feature = "client-mists")]
    return crate::class_spellbook::spell(spell_id).map_or(0.0, |spell| f64::from(spell.level));
    #[cfg(not(feature = "client-mists"))]
    {
        if sim.known_spells.contains(&spell_id) {
            1.0
        } else {
            0.0
        }
    }
}

/// `C_Spell.GetSpellLevelLearned(spellIdentifier)` → level learned.
fn get_spell_level_learned(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = read_modeled_numeric_spell_id(state)?;
    let level = match spell_id {
        Some(id) => borrow_state(state)
            .map(|sim| spell_level_learned(&sim, id))
            .unwrap_or(0.0),
        None => 0.0,
    };
    state.push(Val::Num(level));
    Ok(1)
}

/// `C_Spell.GetSpellInfo(spellID)` → `SpellInfo` table, or no value for a spell that the client
/// does not have. A name can be empty and an icon can be missing (clean-room answers 294, 295).
///
/// Retail fields: `name, iconID, originalIconID, castTime, minRange, maxRange, spellID`.
fn get_spell_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell_id) = read_modeled_numeric_spell_id(state)? else {
        return Ok(0);
    };
    let Some(name) = spells::get_spell_name(spell_id) else {
        return Ok(0);
    };
    push_spell_info(state, name, spell_id)?;
    Ok(1)
}

/// The client has no default icon: a spell without one gives nil (clean-room answer 295).
fn icon_value(spell_id: u32) -> Val {
    spells::get_spell_icon(spell_id).map_or(Val::Nil, |icon| Val::Num(f64::from(icon)))
}

/// The icon of the spell that replaces `spell_id` now (VERIFIED for `C_Spell.GetSpellTexture`,
/// answer 547; `SpellDocumentation.lua` says the same of `SpellInfo.iconID`).
fn shown_icon(state: &LuaState, spell_id: u32) -> LuaResult<Val> {
    Ok(icon_value(replacement(&*borrow_state(state)?, spell_id)))
}

fn push_spell_info(state: &mut LuaState, name: &str, spell_id: u32) -> LuaResult<()> {
    let info = create_table_with_capacity(state, SPELL_INFO_HASH_FIELDS);
    // Keep the DTO reachable while the identity wrapper allocates.
    state.push(info);
    let name = create_string(state, name);
    table_set_static(state, info, "name", name);
    let icon = shown_icon(state, spell_id)?;
    table_set_static(state, info, "iconID", icon);
    table_set_static(state, info, "originalIconID", icon_value(spell_id));
    let cast_time = player_cast_time_ms(&*borrow_state(state)?, spell_id);
    table_set_static(state, info, "castTime", Val::Num(f64::from(cast_time)));
    for field in ["minRange", "maxRange"] {
        table_set_static(state, info, field, Val::Num(0.0));
    }
    // Explicit simulator policy: presentation is public; resolved identity is not.
    let identity = if rilua::table_security::is_secret_value(state, stack_val(state, 1)) {
        rilua::table_security::wrap_host_secret_number(state, f64::from(spell_id))
    } else {
        Val::Num(f64::from(spell_id))
    };
    table_set_static(state, info, "spellID", identity);
    Ok(())
}

fn get_spell_texture(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell_id) = read_modeled_numeric_spell_id(state)? else {
        return Ok(0);
    };
    if !spells::spell_exists(spell_id) {
        return Ok(0);
    }
    let icon_id = shown_icon(state, spell_id)?;
    state.push(icon_id);
    state.push(icon_value(spell_id));
    #[cfg(feature = "retail-12-1-0")]
    {
        state.push(Val::Nil);
        return Ok(3);
    }
    #[cfg(not(feature = "retail-12-1-0"))]
    Ok(2)
}

fn legacy_get_spell_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell_id_arg) = resolve_spell_argument(state, 1) else {
        return Ok(0);
    };
    let Some(name) = spells::get_spell_name(spell_id_arg) else {
        return Ok(0);
    };

    let name = create_string(state, name);
    let sub_name = create_string(state, "");
    state.push(name);
    state.push(sub_name);
    state.push(icon_value(spell_id_arg));
    let cast_time = player_cast_time_ms(&*borrow_state(state)?, spell_id_arg);
    state.push(Val::Num(f64::from(cast_time)));
    state.push(Val::Num(0.0));
    state.push(Val::Num(0.0));
    state.push(Val::Num(spell_id_arg as f64));
    state.push(icon_value(spell_id_arg));
    Ok(8)
}

/// The icon and the original icon. VERIFIED for Mists: always two values, each nil without an
/// icon (clean-room answer 295); INFERRED for the other clients.
fn legacy_get_spell_texture(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell_id) = legacy_spell_argument(state)? else {
        state.push(Val::Nil);
        state.push(Val::Nil);
        return Ok(2);
    };

    let icon = icon_value(spell_id);
    state.push(icon);
    state.push(icon);
    Ok(2)
}

/// The spell of `(slot, bookType)`, `(spellID)` or a name:
/// `Mists/Blizzard_TalentUI.lua:672` calls `IsPassiveSpell(spellName)`.
pub(super) fn legacy_spell_argument(state: &LuaState) -> LuaResult<Option<u32>> {
    let has_book_type = has_book_type_arg(state);
    if !has_book_type && matches!(stack_val(state, 1), Val::Str(_)) {
        return Ok(resolve_spell_argument(state, 1));
    }
    let number = i32::from_stack(state, 1)?;
    if has_book_type {
        let slot = spellbook_data::player_slot(state, number);
        return Ok(slot.map(|(_, entry, _)| entry.spell_id));
    }
    Ok(u32::try_from(number).ok())
}

fn has_book_type_arg(state: &LuaState) -> bool {
    !matches!(stack_val(state, 2), Val::Nil)
}

/// An entry of `GetSpellPowerCost`.
struct PowerCostEntry {
    cost: &'static crate::spell_power::SpellPowerCost,
    min_cost: i32,
    total_cost: i32,
    per_second: i32,
    has_required_aura: bool,
}

/// VERIFIED on Retail and Mists (clean room answer 321, C3): all costs of the table are entries. The
/// amounts of a cost whose aura the player does not have are 0. INFERRED for the amount per second.
fn power_cost_entry(
    sim: &crate::lua_api::SimState,
    cost: &'static crate::spell_power::SpellPowerCost,
) -> PowerCostEntry {
    let applies = cost_applies(sim, cost);
    let amount = |points: i32| if applies { points } else { 0 };
    PowerCostEntry {
        cost,
        min_cost: amount(min_cost_points(sim, cost)),
        total_cost: amount(total_cost_points(sim, cost)),
        per_second: amount(points_per_second(sim, cost)),
        has_required_aura: has_required_aura(sim, cost),
    }
}

fn power_cost_entry_table(state: &mut LuaState, entry: &PowerCostEntry) -> Val {
    let cost = entry.cost;
    let info = create_table(state);
    let token = crate::spell_power::power_type_token(cost.power_type).unwrap_or_default();
    let name = create_string(state, token);
    table_set_static(state, info, "name", name);
    for (field, value) in [
        ("type", f64::from(cost.power_type)),
        ("cost", f64::from(entry.total_cost)),
        ("minCost", f64::from(entry.min_cost)),
        ("costPercent", f64::from(cost.cost_pct)),
        ("costPerSec", f64::from(entry.per_second)),
        ("requiredAuraID", f64::from(cost.required_aura_id)),
    ] {
        table_set_static(state, info, field, Val::Num(value));
    }
    let has_aura = Val::Bool(entry.has_required_aura);
    table_set_static(state, info, "hasRequiredAura", has_aura);
    info
}

/// VERIFIED on Retail and Forever (clean room answer 326, C): no health cost (type -2) and no type from
/// 30 on. INFERRED on PTR. For the other clients the rule is UNKNOWN, so they list each cost.
fn is_listed_cost(cost: &crate::spell_power::SpellPowerCost) -> bool {
    !crate::client_profile::ACTIVE.shares_retail_12_api() || (0..30).contains(&cost.power_type)
}

/// The list of `GetSpellPowerCost` and `GetSpellBookItemPowerCost`, or nil without a cost. INFERRED:
/// also nil if the client lists none of the costs.
pub(super) fn spell_power_costs_value(state: &mut LuaState, spell_id: u32) -> LuaResult<Val> {
    let Some(costs) = crate::spell_power::get_spell_power(spell_id) else {
        return Ok(Val::Nil);
    };
    let mut listed = costs.iter().filter(|cost| is_listed_cost(cost)).peekable();
    if listed.peek().is_none() {
        return Ok(Val::Nil);
    }
    let list = create_table(state);
    for (index, cost) in listed.enumerate() {
        let entry = power_cost_entry(&*borrow_state(state)?, cost);
        let info = power_cost_entry_table(state, &entry);
        if let Val::Table(list) = list {
            table_set_num(state, list, (index + 1) as f64, info);
        }
    }
    Ok(list)
}

fn get_spell_power_cost(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = read_spell_number_or_name(state)?;
    let costs = spell_power_costs_value(state, spell_id)?;
    state.push(costs);
    Ok(1)
}

/// The global string of a school mask. VERIFIED: the names and masks are the table of the stock
/// Wrath combat log. INFERRED for `COSMIC`, which that client does not have.
fn school_string_name(mask: u32) -> &'static str {
    match mask {
        1 => "STRING_SCHOOL_PHYSICAL",
        2 => "STRING_SCHOOL_HOLY",
        4 => "STRING_SCHOOL_FIRE",
        8 => "STRING_SCHOOL_NATURE",
        16 => "STRING_SCHOOL_FROST",
        32 => "STRING_SCHOOL_SHADOW",
        64 => "STRING_SCHOOL_ARCANE",
        3 => "STRING_SCHOOL_HOLYSTRIKE",
        5 => "STRING_SCHOOL_FLAMESTRIKE",
        6 => "STRING_SCHOOL_HOLYFIRE",
        9 => "STRING_SCHOOL_STORMSTRIKE",
        10 => "STRING_SCHOOL_HOLYSTORM",
        12 => "STRING_SCHOOL_FIRESTORM",
        17 => "STRING_SCHOOL_FROSTSTRIKE",
        18 => "STRING_SCHOOL_HOLYFROST",
        20 => "STRING_SCHOOL_FROSTFIRE",
        24 => "STRING_SCHOOL_FROSTSTORM",
        28 => "STRING_SCHOOL_ELEMENTAL",
        33 => "STRING_SCHOOL_SHADOWSTRIKE",
        34 => "STRING_SCHOOL_SHADOWLIGHT",
        36 => "STRING_SCHOOL_SHADOWFLAME",
        40 => "STRING_SCHOOL_SHADOWSTORM",
        48 => "STRING_SCHOOL_SHADOWFROST",
        65 => "STRING_SCHOOL_SPELLSTRIKE",
        66 => "STRING_SCHOOL_DIVINE",
        68 => "STRING_SCHOOL_SPELLFIRE",
        72 => "STRING_SCHOOL_SPELLSTORM",
        80 => "STRING_SCHOOL_SPELLFROST",
        96 => "STRING_SCHOOL_SPELLSHADOW",
        106 => "STRING_SCHOOL_COSMIC",
        124 => "STRING_SCHOOL_CHROMATIC",
        126 => "STRING_SCHOOL_MAGIC",
        127 => "STRING_SCHOOL_CHAOS",
        _ => "STRING_SCHOOL_UNKNOWN",
    }
}

fn get_school_string(state: &mut LuaState) -> LuaResult<u32> {
    let school_mask = u32::from_stack(state, 1)?;
    let name = get_global_string(school_string_name(school_mask)).unwrap_or_default();
    let school_string = create_string(state, name);
    state.push(school_string);
    Ok(1)
}

pub(crate) fn fire_cursor_changed(state: &mut LuaState) {
    for widget_id in get_event_listeners(state, "CURSOR_CHANGED") {
        let Ok(frame) = frame_ref(state, widget_id) else {
            continue;
        };
        let handlers = get_scripts_for_dispatch(state, widget_id, "OnEvent");
        let args = [frame, create_string(state, "CURSOR_CHANGED")];
        let _ = for_each_dispatch_script(state, &handlers, &args, |state, handler| {
            let _ = run_script_entry_reporting(state, ScriptRun::STORED, handler, &args);
            Ok(())
        });
    }
}

fn pickup_spell(state: &mut LuaState) -> LuaResult<u32> {
    if stack_val(state, 1) == Val::Nil {
        return Ok(0);
    }
    let spell_id = read_spell_number_or_name(state)?;
    if spell_id == 0 {
        return Ok(0);
    }
    crate::lua_api::globals::real::cursor_model::place(state, CursorInfo::Spell { spell_id })?;
    if !crate::lua_api::globals::real::cursor_model::modeled() {
        fire_cursor_changed(state);
    }
    Ok(0)
}

fn get_spell_link(state: &mut LuaState) -> LuaResult<u32> {
    if cfg!(feature = "retail-12-0-5")
        && rilua::table_security::is_secret_value(state, stack_val(state, 2))
    {
        return Err(rilua::runtime_error(
            "C_Spell.GetSpellLink: argument 2 rejects secret values under NeverSecret policy",
        ));
    }
    let Some(link) = read_modeled_numeric_spell_id(state)?.and_then(spell_link_for_id) else {
        return Ok(0);
    };
    let link_string = if rilua::table_security::is_secret_value(state, stack_val(state, 1)) {
        rilua::table_security::wrap_host_secret_string(state, &link)
    } else {
        create_string(state, &link)
    };
    state.push(link_string);
    Ok(1)
}

fn is_spell_in_range(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = resolve_spell_argument(state, 1);
    let unit = Option::<String>::from_stack(state, 2)?;
    let result = known_spell_range(state, spell_id, unit)?;
    state.push(result.map_or(Val::Nil, Val::Bool));
    Ok(1)
}

/// `C_Spell.IsSpellInRange` and, after the item gives its spell, `C_SpellBook.IsSpellBookItemInRange`
/// (VERIFIED on Retail, PTR and Forever, clean room answer 328, D). `None` for a spell that the player
/// and the pet do not know, also with a valid unit (VERIFIED on Retail and Mists, answer 299, section
/// 5). The order: the replacement of the spell, the known gate, then the unit and the range.
pub(crate) fn known_spell_range(
    state: &mut LuaState,
    spell_id: Option<u32>,
    unit: Option<String>,
) -> LuaResult<Option<bool>> {
    let spell_id = {
        let sim = borrow_state(state)?;
        spell_id.map(|id| replacement(&sim, id)).filter(|&id| {
            super::c_spell_book::is_known_or_in_book(&sim, id) || is_replacement(&sim, id)
        })
    };
    let Some(id) = spell_id else {
        return Ok(None);
    };
    let unit = match unit {
        Some(unit) => unit,
        None => default_unit(state, id)?.to_owned(),
    };
    Ok(queried_range(&*borrow_state(state)?, id, &unit))
}

fn get_spell_name(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = read_modeled_u32_spell_id(state)?;
    // Retail SpellDocumentation.lua:477-490 and Forever :518-531 declare
    // MayReturnNothing for missing spells.
    // VERIFIED (clean-room answer 294): an empty name gives no value either.
    let Some(name) = spells::get_spell_name(spell_id).filter(|name| !name.is_empty()) else {
        return Ok(0);
    };
    let name_string = create_string_static(state, name);
    state.push(name_string);
    Ok(1)
}

fn get_spell_subtext(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = read_strict_spell_argument(state, "C_Spell.GetSpellSubtext")?;
    let sim = borrow_state(state)?;
    let pet_spell = spell_id.and_then(|id| sim.pet.spell(id)).cloned();
    drop(sim);
    if let Some(pet_spell) = pet_spell {
        let subtext = create_string(state, &pet_spell.subtext);
        state.push(subtext);
        return Ok(1);
    }
    let Some(spell) = spell_id.and_then(spells::get_spell) else {
        return Ok(0);
    };
    let subtext = create_string_static(state, spell.subtext);
    state.push(subtext);
    Ok(1)
}

/// `C_Spell.GetSpellCooldown(spellID)` → `SpellCooldownInfo` table.
///
/// Retail fields: `startTime, duration, isEnabled, isActive, modRate`. No value for a spell that
/// the client does not have.
fn get_spell_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    let is_text = matches!(stack_val(state, 1), Val::Str(_));
    if is_text && resolve_spell_argument(state, 1).is_none() {
        return Ok(0);
    }
    let spell_id = match inspect_modeled_spell_selector(state, |number| {
        // Match the existing typed u32 reader without interpolating private input.
        let integer = number as i64;
        if integer as f64 != number {
            return Err(rilua::runtime_error(
                "expected integral secret spell selector",
            ));
        }
        u32::try_from(integer)
            .map_err(|_| rilua::runtime_error("secret spell selector out of u32 range"))
    })? {
        Some(spell_id) => spell_id,
        None => read_spell_number_or_name(state)?,
    };
    push_present_spell_cooldown(state, spell_id)
}

/// The cooldown row of a spell of the client, else no value.
pub(crate) fn push_present_spell_cooldown(state: &mut LuaState, spell_id: u32) -> LuaResult<u32> {
    if !has_cooldown_data(state, spell_id)? {
        return Ok(0);
    }
    push_spell_cooldown_info(state, spell_id)
}

fn read_spell_cooldown_snapshot(
    state: &mut LuaState,
    spell_id: u32,
) -> LuaResult<super::spell_cooldown_output::SpellCooldownSnapshot> {
    let sim = borrow_state(state)?;
    let now = sim.clock_elapsed().as_secs_f64();
    Ok(super::spell_cooldown_output::snapshot(&sim, spell_id, now))
}

pub(crate) fn push_spell_cooldown_info(state: &mut LuaState, spell_id: u32) -> LuaResult<u32> {
    let super::spell_cooldown_output::SpellCooldownSnapshot {
        start,
        duration,
        restricted,
        recovery_remaining,
        is_on_gcd,
    } = read_spell_cooldown_snapshot(state, spell_id)?;
    let info = create_table_with_capacity(state, SPELL_COOLDOWN_HASH_FIELDS);
    // Root the public DTO before keys or secret numeric wrappers allocate.
    state.push(info);
    for (name, number) in [
        ("startTime", start),
        ("duration", duration),
        ("modRate", 1.0),
    ] {
        let value = if restricted {
            rilua::table_security::wrap_host_secret_number(state, number)
        } else {
            Val::Num(number)
        };
        table_set_static(state, info, name, value);
    }
    table_set_static(state, info, "isEnabled", Val::Bool(true));
    table_set_static(state, info, "isActive", Val::Bool(duration > 0.0));
    if let Some(remaining) = recovery_remaining {
        let value = if restricted {
            rilua::table_security::wrap_host_secret_number(state, remaining)
        } else {
            Val::Num(remaining)
        };
        table_set_static(state, info, "timeUntilEndOfStartRecovery", value);
    }
    if let Some(is_on_gcd) = is_on_gcd {
        table_set_static(state, info, "isOnGCD", Val::Bool(is_on_gcd));
    }
    Ok(1)
}

fn get_spell_charges(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(all(
        feature = "retail-12-0-5",
        any(feature = "profile-retail", feature = "client-ptr")
    ))]
    {
        let value = stack_val(state, 1);
        if rilua::table_security::secret_payload_kind(state, value)
            == Some(rilua::table_security::SecretPayloadKind::Number)
        {
            // Trusted host-only lookup; never publish the inspected selector to Lua.
            let spell_id =
                rilua::table_security::inspect_host_secret_number(state, value, |number| {
                    Ok(resolve_spell_identifier(state, Val::Num(number)))
                })?;
            return super::charge_state::push_charge_info(state, spell_id);
        }
    }
    let spell_id = resolve_spell_argument(state, 1);
    super::charge_state::push_charge_info(state, spell_id)
}

/// Only explicitly opted-in endpoints inspect numeric-secret selectors.
/// The closure returns host-only identity, never a Lua selector or callback result.
fn inspect_modeled_spell_selector<T>(
    state: &LuaState,
    resolve: impl FnOnce(f64) -> LuaResult<T>,
) -> LuaResult<Option<T>> {
    let value = stack_val(state, 1);
    if is_modeled_secret_number(state, value) {
        return rilua::table_security::inspect_host_secret_number(state, value, resolve).map(Some);
    }
    Ok(None)
}

fn is_modeled_secret_number(state: &LuaState, value: Val) -> bool {
    cfg!(all(
        feature = "retail-12-0-5",
        any(feature = "profile-retail", feature = "client-ptr")
    )) && rilua::table_security::secret_payload_kind(state, value)
        == Some(rilua::table_security::SecretPayloadKind::Number)
}

/// R17 confirms duration queries parse number/string identifiers and reject other values.
#[cfg(any(feature = "retail-12-0-0", spell_display_api))]
fn read_duration_spell_identifier(state: &LuaState) -> LuaResult<Option<u32>> {
    let is_number_or_text = match stack_val(state, 1) {
        Val::Num(_) | Val::Str(_) => true,
        value => is_modeled_secret_number(state, value),
    };
    if uses_r17_duration_behavior() && !is_number_or_text {
        return Err(rilua::runtime_error(
            "spellIdentifier must be a number or string",
        ));
    }
    read_modeled_numeric_spell_id(state)
}

fn read_modeled_numeric_spell_id(state: &LuaState) -> LuaResult<Option<u32>> {
    if let Some(spell_id) = inspect_modeled_spell_selector(state, |number| {
        Ok(resolve_spell_identifier(state, Val::Num(number)))
    })? {
        return Ok(spell_id);
    }
    Ok(resolve_spell_argument(state, 1))
}

fn read_modeled_u32_spell_id(state: &LuaState) -> LuaResult<u32> {
    let selected = inspect_modeled_spell_selector(state, |number| {
        Ok(resolve_spell_identifier(state, Val::Num(number)))
    })?;
    match selected {
        Some(spell_id) => Ok(spell_id.unwrap_or(0)),
        None => read_spell_number_or_name(state),
    }
}

/// No value for a spell without charges, known or not (clean room answer 299).
#[cfg(spell_display_api)]
fn get_spell_charge_duration(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = read_duration_spell_identifier(state)?;
    let charges = super::charge_state::read_charge_state(&*borrow_state(state)?, spell_id);
    if charges.is_none() {
        return Ok(0);
    }
    super::charge_state::push_charge_duration(state, spell_id)
}

#[cfg(any(feature = "retail-12-0-0", spell_display_api))]
fn get_spell_cooldown_duration(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell_id) = read_duration_spell_identifier(state)? else {
        return Ok(0);
    };
    let ignore_gcd = if uses_r17_duration_behavior() {
        match stack_val(state, 2) {
            Val::Nil => false,
            Val::Bool(value) => value,
            _ => return Err(rilua::runtime_error("ignoreGCD must be a boolean or nil")),
        }
    } else {
        super::cooldown_duration::read_ignore_gcd(state, 2)
    };
    if !has_cooldown_data(state, spell_id)? {
        return Ok(0);
    }
    let (start, seconds) = {
        let sim = borrow_state(state)?;
        let now = sim.clock_elapsed().as_secs_f64();
        super::cooldown_duration::select_cooldown_duration_times(&sim, spell_id, now, ignore_gcd)
    };
    crate::lua_api::globals::lua_duration_object::push_timed_duration_object(
        state, start, seconds,
    )?;
    super::charge_state::finish_cooldown_duration(state, Some(spell_id))
}

/// `C_Spell.GetMountFromSpell(spellID)` → mountID or nil.
///
/// Scans `world.mounts` for a matching spell_id. Returns the mount_id or nil.
fn get_mount_from_spell(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = u32::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let mount_id = sim
        .world
        .mounts
        .iter()
        .find(|m| m.spell_id == spell_id)
        .map(|m| m.mount_id);
    drop(sim);
    match mount_id {
        Some(id) => state.push(Val::Num(id as f64)),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

/// VERIFIED: Retail SpellDocumentation.lua:22 and Forever :46 declare SpellIdentifier.
fn does_spell_exist(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_strict_spell_argument(state, "C_Spell.DoesSpellExist")?;
    let exists = match id {
        Some(id) => has_spell_data(state, id)?,
        None => false,
    };
    state.push(Val::Bool(exists));
    Ok(1)
}

fn has_spell_data(state: &LuaState, id: u32) -> LuaResult<bool> {
    Ok(spells::spell_exists(id) || is_supplied_pet_spell(&*borrow_state(state)?, id))
}

/// The gate of the cooldown queries: the client has the spell, or the host gave it a cooldown.
/// Whether the player knows the spell does not matter (VERIFIED on Retail and Mists, clean room
/// answer 299).
fn has_cooldown_data(state: &LuaState, id: u32) -> LuaResult<bool> {
    Ok(has_spell_data(state, id)? || borrow_state(state)?.spell_cooldowns.contains_key(&id))
}

/// The vendor pet bar loads the data of each spell on it, so a spell that the
/// host put on the bar or in the pet book exists without a catalog row.
fn is_supplied_pet_spell(sim: &crate::lua_api::SimState, id: u32) -> bool {
    sim.pet.spells.iter().any(|spell| spell.spell_id == id)
        || sim.pet_actions.iter().any(|slot| slot.spell_id == Some(id))
}

/// `C_Spell.IsSpellDataCached(spellID)`: whether the spell exists. The simulator has the data of
/// all spells of the client in memory from the start, a valid state of the client. A real client
/// can also give false until a request (clean-room answers 296 and 297).
fn is_spell_data_cached(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = read_spell_number_or_name(state)?;
    let cached = has_spell_data(state, spell_id)?;
    state.push(Val::Bool(cached));
    Ok(1)
}

/// The passive attribute: that of a host mask, else that of the client table.
pub(crate) fn has_passive_attribute(sim: &crate::lua_api::SimState, spell_id: u32) -> bool {
    match sim.spell_passive_attribute_masks.get(&spell_id) {
        Some(attributes) => attributes & SPELL_PASSIVE_ATTRIBUTE_MASK != 0,
        None => spells::has_flag(spell_id, SpellFlag::Passive),
    }
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
const SPELL_DISABLED_API: &str = "C_Spell.IsSpellDisabled";
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
const SPELL_DISABLED_USAGE: &str =
    "Usage: local disabled = C_Spell.IsSpellDisabled(spellIdentifier)";

/// INFERRED: a spell is disabled by the server, and the simulated server disables none.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn is_spell_disabled(state: &mut LuaState) -> LuaResult<u32> {
    let identifier = stack_val(state, 1);
    read_retail_spell_identifier(state, identifier, SPELL_DISABLED_API, SPELL_DISABLED_USAGE)?;
    state.push(Val::Bool(false));
    Ok(1)
}

/// VERIFIED on Retail, PTR, Forever and Mists (clean room answer 324, C): the bit 0x40 of
/// `Attributes_0` of `SpellMisc`, without a condition on the spells of the player, and false for a
/// missing spell. INFERRED on Era and Anniversary.
#[cfg(not(feature = "client-wrath"))]
fn is_spell_passive(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = read_retail_spell_identifier(
        state,
        stack_val(state, 1),
        SPELL_PASSIVE_API,
        SPELL_PASSIVE_USAGE,
    )?;
    let is_passive = match spell_id {
        Some(spell_id) if spells::spell_exists(spell_id) => {
            has_passive_attribute(&*borrow_state(state)?, spell_id)
        }
        _ => false,
    };
    state.push(Val::Bool(is_passive));
    Ok(1)
}

/// VERIFIED on Retail, PTR, Forever and Mists (clean room answer 324, D): the one stored ID, also 0.
#[cfg(not(feature = "client-wrath"))]
fn is_ranged_auto_attack_spell(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = read_retail_spell_identifier(
        state,
        stack_val(state, 1),
        RANGED_AUTO_ATTACK_API,
        RANGED_AUTO_ATTACK_USAGE,
    )?;
    let matches_shared_id = match spell_id {
        Some(spell_id) => borrow_state(state)?.ranged_auto_attack_spell_id == spell_id,
        None => false,
    };
    state.push(Val::Bool(matches_shared_id));
    Ok(1)
}

#[cfg(not(feature = "client-wrath"))]
pub(crate) fn read_retail_spell_identifier(
    state: &LuaState,
    value: Val,
    api: &str,
    usage: &str,
) -> LuaResult<Option<u32>> {
    match value {
        Val::Num(_) | Val::Str(_) => Ok(resolve_spell_identifier(state, value)),
        _ => Err(super::helpers::bad_argument(1, api, usage)),
    }
}

/// The client stores the last added spell with this attribute.
pub(crate) fn record_ranged_auto_attack_spell(sim: &mut crate::lua_api::SimState, spell_id: u32) {
    if spells::has_flag(spell_id, SpellFlag::RangedAutoAttack) {
        sim.ranged_auto_attack_spell_id = spell_id;
    }
}

pub(crate) fn clear_ranged_auto_attack_spell(sim: &mut crate::lua_api::SimState, spell_id: u32) {
    if sim.ranged_auto_attack_spell_id == spell_id {
        sim.ranged_auto_attack_spell_id = 0;
    }
}

pub(crate) fn spell_context_is_null(sim: &crate::lua_api::SimState) -> bool {
    // INFERRED: the shared context resolves to the active player by default.
    sim.spell_cast_context_is_null.unwrap_or(false)
}

fn get_visibility_info(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = super::helpers::read_untainted_signed32_argument(
        state,
        1,
        VISIBILITY_API,
        VISIBILITY_USAGE,
    )?;
    let visibility_type = read_visibility_type(state)?;
    let result = {
        let sim = borrow_state(state)?;
        visibility_result(&sim, spell_id, visibility_type)
    };
    let Some((has_custom, always_show_mine, show_for_my_spec)) = result else {
        return Ok(0);
    };
    state.push(Val::Bool(has_custom));
    state.push(Val::Bool(always_show_mine));
    state.push(Val::Bool(show_for_my_spec));
    Ok(3)
}

fn visibility_result(
    sim: &crate::lua_api::SimState,
    spell_id: i32,
    visibility_type: u8,
) -> Option<(bool, bool, bool)> {
    if spell_context_is_null(sim) {
        None
    } else {
        let lookup_id = u32::try_from(spell_id).ok();
        Some(
            lookup_id
                .and_then(|id| {
                    sim.spell_visibility_results
                        .as_ref()
                        .and_then(|results| results.get(&(id, visibility_type)).copied())
                })
                .unwrap_or((false, false, false)),
        )
    }
}

fn read_visibility_type(state: &LuaState) -> LuaResult<u8> {
    let value = stack_val(state, 2);
    if value == Val::Nil {
        return Err(super::helpers::bad_argument(
            2,
            VISIBILITY_API,
            VISIBILITY_USAGE,
        ));
    }
    if rilua::table_security::is_secret_value(state, value) {
        let reason = format!(
            "{VISIBILITY_USAGE}. Secret values are only allowed during untainted execution for this argument."
        );
        return Err(super::helpers::bad_argument(2, VISIBILITY_API, &reason));
    }
    let number = match value {
        Val::Num(number) => Some(number),
        Val::Str(reference) => state
            .gc
            .string_arena
            .get(reference)
            .and_then(|string| super::helpers::parse_numeric_string(string.data())),
        _ => None,
    }
    .unwrap_or(0.0);
    if !number.is_finite() || number < f64::from(i32::MIN) || number > f64::from(i32::MAX) {
        let reason = format!("integer overflow attempting to store {number}");
        return Err(super::helpers::bad_argument(2, VISIBILITY_API, &reason));
    }
    let visibility_type = (number.trunc() as i32) as u8;
    if visibility_type > MAX_VISIBILITY_TYPE {
        return Err(super::helpers::bad_argument(
            2,
            VISIBILITY_API,
            VISIBILITY_USAGE,
        ));
    }
    Ok(visibility_type)
}

/// `C_Spell.IsSelfBuff(spellID)` → `bool`.
///
/// Returns true when `implicit_target == 1` (TARGET_UNIT_CASTER / Self).
fn is_self_buff(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = read_plain_spell_id(state, "IsSelfBuff", SELF_BUFF_USAGE)?;
    // implicit_target == 1 is TARGET_UNIT_CASTER (self-only cast target).
    let is_self = spell_id
        .and_then(spells::get_spell)
        .map(|s| s.implicit_target == 1)
        .unwrap_or(false);
    state.push(Val::Bool(is_self));
    Ok(1)
}

fn is_auto_attack_spell(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = read_spell_number_or_name(state)?;
    state.push(Val::Bool(spell_id == 6603));
    Ok(1)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpellTargeting {
    Helpful,
    Harmful,
}

/// The class of a spell; `None` is neither. The supplied class wins over the spell table. The rule is
/// VERIFIED on Retail, PTR, Forever and Mists (clean room answer 324, A); `tools/gen_spell_table.py`
/// applies it.
pub(crate) fn spell_targeting(
    sim: &crate::lua_api::SimState,
    spell_id: u32,
) -> Option<SpellTargeting> {
    let supplied = sim.supplied_spell_targeting.get(&spell_id).copied();
    supplied.or_else(|| table_targeting(spell_id, SpellFlag::Harmful, SpellFlag::Helpful))
}

/// The class for `IsHarmfulAction`, which has its own rule on Retail, PTR and Forever (answer 324, B4).
pub(crate) fn action_targeting(
    sim: &crate::lua_api::SimState,
    spell_id: u32,
) -> Option<SpellTargeting> {
    let supplied = sim.supplied_spell_targeting.get(&spell_id).copied();
    supplied.or_else(|| {
        table_targeting(
            spell_id,
            SpellFlag::HarmfulAction,
            SpellFlag::FriendlyAction,
        )
    })
}

fn table_targeting(
    spell_id: u32,
    harmful: SpellFlag,
    helpful: SpellFlag,
) -> Option<SpellTargeting> {
    let row = spell_table::client_table().row(spell_id)?;
    if row.has(harmful) {
        return Some(SpellTargeting::Harmful);
    }
    row.has(helpful).then_some(SpellTargeting::Helpful)
}

fn push_targeting_match(state: &mut LuaState, expected: SpellTargeting) -> LuaResult<u32> {
    let spell_id = read_spell_number_or_name(state)?;
    let targeting = spell_targeting(&*borrow_state(state)?, spell_id);
    state.push(Val::Bool(targeting == Some(expected)));
    Ok(1)
}

fn is_spell_helpful(state: &mut LuaState) -> LuaResult<u32> {
    push_targeting_match(state, SpellTargeting::Helpful)
}

fn is_spell_harmful(state: &mut LuaState) -> LuaResult<u32> {
    push_targeting_match(state, SpellTargeting::Harmful)
}

/// `C_Spell.IsSpellUsable(spellID)` → `(isUsable, insufficientPower)`.
fn is_spell_usable(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = read_modeled_u32_spell_id(state)?;
    let usability = spell_usability(&*borrow_state(state)?, spell_id);
    Ok(push_usability(state, usability))
}

/// [`resolve_spell_identifier`] for a Lua argument.
pub(crate) fn resolve_spell_argument(state: &LuaState, index: i32) -> Option<u32> {
    resolve_spell_identifier(state, stack_val(state, index))
}

/// The one reader of each `spellIdentifier` of `C_Spell` and of
/// `C_SpellBook.FindSpellBookSlotForSpell`. VERIFIED (Retail and PTR, answer 285 parts 4 and 5):
/// a number or a link is the ID as given. Another text names a known spell, and then the
/// override applies. INFERRED for the other clients, which have their own name lookup.
pub(crate) fn resolve_spell_identifier(state: &LuaState, value: Val) -> Option<u32> {
    let text = match value {
        Val::Num(number) => return spell_id_of_number(number),
        Val::Str(_) => val_to_string(state, value)?,
        _ => return None,
    };
    if let Some(number) = super::helpers::parse_numeric_string(text.as_bytes()) {
        return spell_id_of_number(number);
    }
    parse_prefixed_id(&text, "spell").or_else(|| effective_spell_by_name(state, &text))
}

fn spell_id_of_number(number: f64) -> Option<u32> {
    u32::try_from(super::helpers::truncate_to_int32(number)).ok()
}

/// The reader of the functions that document a plain `spellID`: a number outside int32 and a text
/// that is no number are errors (clean room answer 347, part 3). `None` is a negative ID.
pub(super) fn read_plain_spell_id(
    state: &LuaState,
    function: &str,
    usage: &str,
) -> LuaResult<Option<u32>> {
    let id = super::helpers::read_untainted_signed32_argument(state, 1, function, usage)?;
    Ok(u32::try_from(id).ok())
}

fn effective_spell_by_name(state: &LuaState, name: &str) -> Option<u32> {
    let known = known_rank_by_name(state, name)?;
    Some(replacement(&*borrow_state(state).ok()?, known))
}

/// A spell ID, or 0 for a name or a number without a spell. A value that is no number and no
/// text is an error.
pub(super) fn read_spell_number_or_name(state: &LuaState) -> LuaResult<u32> {
    if matches!(stack_val(state, 1), Val::Num(_) | Val::Str(_)) {
        return Ok(resolve_spell_argument(state, 1).unwrap_or(0));
    }
    u32::from_stack(state, 1)
}

/// `C_Spell.GetSpellTradeSkillLink(spellID)` → trade-skill recipe link, or
/// nil. `SpellFlyoutPopupButtonMixin:OnClick` uses this in the chat-link
/// modifier branch to insert a recipe link instead of the spell link when
/// the flyout entry corresponds to a profession recipe.
fn get_spell_trade_skill_link(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell_id) = resolve_spell_argument(state, 1) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let link_text = borrow_state(state)?
        .spell_trade_skill_links
        .get(&spell_id)
        .cloned();
    match link_text {
        Some(link) => {
            let link_string = create_string(state, &link);
            state.push(link_string);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn alias_key_from_input(state: &LuaState, value: Val) -> Option<String> {
    match value {
        Val::Num(n) if n.is_finite() => Some((n as u32).to_string()),
        Val::Str(_) => val_to_string(state, value).map(|s| s.to_lowercase()),
        _ => None,
    }
}

/// `C_Spell.GetSpellIDForSpellIdentifier(identifier)` → spell ID or nil.
///
/// `SpellFlyoutPopupButtonMixin:OnClick` calls it before `CastSpellByID`.
fn get_spell_id_for_spell_identifier(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = resolve_spell_argument(state, 1);
    state.push(spell_id.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

/// Retail SpellDocumentation.lua:938,1044; Forever :1012,1118.
/// The simulator catalog is its loaded spell data; publish the documented
/// synchronous result rather than calling the consumer's listener directly.
#[cfg(spell_display_api)]
fn request_load_spell_data(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = read_strict_spell_argument(state, "C_Spell.RequestLoadSpellData")? else {
        return Ok(0);
    };
    let success = has_spell_data(state, id)?;
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "SPELL_DATA_LOAD_RESULT",
        &[Val::Num(f64::from(id)), Val::Bool(success)],
    )?;
    Ok(0)
}

/// [`resolve_spell_argument`] for the functions that accept only a public identifier.
pub(crate) fn read_strict_spell_argument(state: &LuaState, api: &str) -> LuaResult<Option<u32>> {
    reject_secret_identifier(state, 1, api)?;
    match stack_val(state, 1) {
        Val::Num(_) => {}
        value @ Val::Str(_) if val_to_string(state, value).is_some() => {}
        _ => {
            return Err(rilua::runtime_error(format!(
                "{api}: argument 1 must be a public number or UTF-8 string"
            )));
        }
    }
    Ok(resolve_spell_argument(state, 1))
}

/// Strict public boundary of the functions outside `C_Spell`, which read the host aliases.
pub(crate) fn read_public_spell_identifier_at(
    state: &LuaState,
    arg_index: i32,
    api_name: &str,
) -> LuaResult<Option<u32>> {
    require_public_identifier(state, arg_index, api_name)?;
    read_spell_identifier_at(state, arg_index)
}

/// INFERRED conservative rejection, not native AllowedWhenTainted permissions.
/// Never unwrap secrets, inspect private payloads, or change caller taint.
fn reject_secret_identifier(state: &LuaState, arg_index: i32, api_name: &str) -> LuaResult<()> {
    if rilua::table_security::is_secret_value(state, stack_val(state, arg_index)) {
        return Err(rilua::runtime_error(format!(
            "{api_name}: secret spell identifier access is not modeled"
        )));
    }
    Ok(())
}

fn require_public_identifier(state: &LuaState, arg_index: i32, api_name: &str) -> LuaResult<()> {
    reject_secret_identifier(state, arg_index, api_name)?;
    let value = stack_val(state, arg_index);
    // INFERRED strict public representations; validate before alias resolution.
    match value {
        Val::Num(number)
            if number.is_finite()
                && number.fract() == 0.0
                && number >= 0.0
                && number <= u32::MAX as f64 =>
        {
            Ok(())
        }
        Val::Str(_) if val_to_string(state, value).is_some() => Ok(()),
        _ => Err(rilua::runtime_error(format!(
            "{api_name}: argument {arg_index} must be a public UTF-8 string or finite integral u32 number"
        ))),
    }
}

/// Shared alias-first resolution; callers own argument and secret validation.
pub(crate) fn read_spell_identifier_at(state: &LuaState, arg_index: i32) -> LuaResult<Option<u32>> {
    read_spell_identifier_value(state, stack_val(state, arg_index))
}

/// Alias-first resolution of a value; callers own authentication and validation.
pub(crate) fn read_spell_identifier_value(state: &LuaState, raw: Val) -> LuaResult<Option<u32>> {
    let Some(key) = alias_key_from_input(state, raw) else {
        return Ok(None);
    };
    let numeric_id = match raw {
        Val::Num(number) => Some(number as u32),
        _ => None,
    };
    let alias = borrow_state(state)?.spell_id_aliases.get(&key).copied();
    Ok(alias.or(numeric_id))
}

/// `C_Spell.IsCurrentSpell(spellID)` → `true` for the active cast and the one that waits for its unit.
///
/// Mirrors the global `IsCurrentSpell` probe so flyout / stance / possess
/// `UpdateState` paths stay aligned regardless of which surface they reach
/// for. Nil cast slot returns false.
fn is_current_spell(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell_id) = resolve_spell_argument(state, 1) else {
        state.push(Val::Bool(false));
        return Ok(1);
    };
    let match_cast = targeting_cursor::is_current_spell(&*borrow_state(state)?, spell_id);
    state.push(Val::Bool(match_cast));
    Ok(1)
}

/// `C_Spell.GetSpellLossOfControlCooldownInfo(spellID)` → LoC cooldown table
/// or nil. `ActionButton_UpdateCooldown` only renders the LoC overlay when
/// the table's `isActive` is true; absence (nil) falls back to the inert
/// `defaultLossOfControlInfo` baseline. Returning nil here mirrors that path
/// for spells with no registered loss-of-control entry.
fn get_spell_loss_of_control_cooldown_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell_id) = read_modeled_numeric_spell_id(state)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    push_spell_loss_of_control_snapshot(state, spell_id)
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn get_spell_loss_of_control_duration(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell_id) = read_modeled_numeric_spell_id(state)? else {
        return Ok(0);
    };
    push_spell_loss_of_control_duration(state, spell_id)
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub(crate) fn push_spell_loss_of_control_duration(
    state: &mut LuaState,
    spell_id: u32,
) -> LuaResult<u32> {
    let info = borrow_state(state)?
        .spell_loss_of_control
        .get(&spell_id)
        .cloned();
    // INFERRED: host is_active determines presence; wall-clock expiry does not rewrite it.
    let Some(info) = info.filter(|info| info.is_active) else {
        return Ok(0);
    };
    crate::lua_api::globals::lua_duration_object::push_timed_duration_object_with_rate(
        state,
        info.start_time,
        info.duration,
        f64::from(info.mod_rate),
    )?;
    super::charge_state::finish_cooldown_duration(state, Some(spell_id))
}

pub(crate) fn push_spell_loss_of_control_snapshot(
    state: &mut LuaState,
    spell_id: u32,
) -> LuaResult<u32> {
    let (info, restricted) = {
        let sim = borrow_state(state)?;
        let info = sim.spell_loss_of_control.get(&spell_id).cloned();
        (
            info,
            super::charge_state::cooldown_is_secret(&sim, Some(spell_id)),
        )
    };
    let Some(info) = info else {
        state.push(Val::Nil);
        return Ok(1);
    };
    super::loss_of_control::push_loss_of_control_info(state, &info, restricted)
}

#[cfg(all(test, any(feature = "retail-12-1-5", feature = "client-mists")))]
mod ranged_auto_attack_tests {
    use super::{clear_ranged_auto_attack_spell, record_ranged_auto_attack_spell};
    use crate::lua_api::state::SimState;

    /// Auto Shot (75) and Shoot (5019) have the attribute.
    #[test]
    fn ranged_metadata_writer_and_equal_id_removal_follow_verified_rules() {
        let mut sim = SimState::default();
        assert_eq!(sim.ranged_auto_attack_spell_id, 0);

        record_ranged_auto_attack_spell(&mut sim, 116);
        assert_eq!(sim.ranged_auto_attack_spell_id, 0);

        record_ranged_auto_attack_spell(&mut sim, 75);
        assert_eq!(sim.ranged_auto_attack_spell_id, 75);
        clear_ranged_auto_attack_spell(&mut sim, 5019);
        assert_eq!(sim.ranged_auto_attack_spell_id, 75);

        record_ranged_auto_attack_spell(&mut sim, 5019);
        assert_eq!(sim.ranged_auto_attack_spell_id, 5019);
        clear_ranged_auto_attack_spell(&mut sim, 75);
        assert_eq!(sim.ranged_auto_attack_spell_id, 5019);
        clear_ranged_auto_attack_spell(&mut sim, 5019);
        assert_eq!(sim.ranged_auto_attack_spell_id, 0);
    }
}
