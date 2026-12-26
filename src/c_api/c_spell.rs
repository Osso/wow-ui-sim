//! `C_Spell` probes backed by spell data and `SimState`.
//!
//! Migrates 10 entries off the namespace stub tables:
//!
//! - `GetSpellInfo(spellID)` → `SpellInfo` table from `spells::get_spell`, or nil.
//! - `GetSpellCooldown(spellID)` → `SpellCooldownInfo` table from
//!   `SimState.spell_cooldowns` (start/duration/isEnabled/isActive/modRate).
//! - `GetSpellDescription(spellID)` → localized spell description, or empty.
//! - `GetSpellSubtext(spellIdentifier)` → localized spell subtext, or no values.
//! - `GetSpellTexture(spellID)` → `(iconID, originalIconID, conditionalIconID)`.
//! - `GetSpellPowerCost(spellID)` → `SpellPowerCostInfo[]` table or nil.
//! - `GetSchoolString(mask)` → localized school name for a bitmask.
//! - `PickupSpell(spellID)` → sets cursor to a spell and fires `CURSOR_CHANGED`.
//! - `GetSpellLink(spellID)` → spell hyperlink string or nil.
//! - `GetSpellName(spellID)` → localized name, or no values on a catalog miss.
//! - `IsAutoAttackSpell(spellID)` → true for spell 6603.
//! - Retail 12.1.5 and PTR 70493 `IsRangedAutoAttackSpell` compares the shared ranged-ID input.
//! - Retail 12.1.5 `GetVisibilityInfo` publishes host-supplied rows or the verified miss result.
//! - `IsSpellHelpful(spellID)` → true for self-targeted spells.
//! - `IsSpellHarmful(spellID)` → true for known non-self-targeted spells.
//! - `GetMountFromSpell(spellID)` → scans `world.mounts` for matching spell
//!   id, returns mount_id or nil.
//! - `IsSelfBuff(spellID)` → true when `implicit_target == 1` (Self), else false.
//! - `IsSpellUsable(spellID)` → the shared rule of `action_usability`.
//! - `GetSpellTradeSkillLink(spellID)` → recipe link from
//!   `state.spell_trade_skill_links`, or nil.
//! - `GetSpellIDForSpellIdentifier(identifier)` → resolved spell id from
//!   `state.spell_id_aliases`. Numeric input passes through unchanged when
//!   no alias is registered; string input requires an entry.
//! - `IsCurrentSpell(spellID)` → matches `state.casting.spell_id`.
//! - `GetSpellLossOfControlCooldownInfo(spellID)` → LoC cooldown table from
//!   `state.spell_loss_of_control`, or nil.

pub(crate) mod autocast;
#[cfg(modern_retail_api)]
pub(crate) mod presentation;

use super::action_usability::{push_usability, spell_usability};
use super::helpers::ensure_namespace;
use crate::c_api::item_spell::{parse_prefixed_id, spell_link_for_id};
use crate::c_api::spell_affordability::{min_cost_points, total_cost_points};
use crate::lua_api::globals::combat_verbs::{known_rank_argument, known_rank_by_name};
use crate::lua_api::globals::spellbook_data;
use crate::lua_api::methods::{
    borrow_state, create_string, create_string_static, create_table, create_table_with_capacity,
    frame_ref, table_set_num, table_set_static, val_to_string,
};
use crate::lua_api::script_helpers::{
    call_error_handler_state, for_each_dispatch_script, get_event_listeners,
    get_scripts_for_dispatch, protected_lua_pcall_state, run_script_entry,
};
use crate::lua_api::state_types::CursorInfo;
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use crate::spell_lookup as spells;
use crate::spells::SPELL_DB;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

type SpellScriptFn = fn(&mut LuaState) -> LuaResult<u32>;

const SPELL_INFO_HASH_FIELDS: usize = 7;
const SPELL_COOLDOWN_HASH_FIELDS: usize = 5;
#[cfg(feature = "retail-12-1-5")]
const RANGED_AUTO_ATTACK_ATTRIBUTE_MASK: u32 = 16_777_216;
#[cfg(modern_retail_api)]
const SPELL_PASSIVE_ATTRIBUTE_MASK: u32 = 64;
#[cfg(modern_retail_api)]
const SPELL_PASSIVE_API: &str = "C_Spell.IsSpellPassive";
#[cfg(modern_retail_api)]
const SPELL_PASSIVE_USAGE: &str =
    "Usage: local isPassive = C_Spell.IsSpellPassive(spellIdentifier)";
const VISIBILITY_API: &str = "C_Spell.GetVisibilityInfo";
const VISIBILITY_USAGE: &str = "Usage: local hasCustom, alwaysShowMine, showForMySpec = C_Spell.GetVisibilityInfo(spellID, visibilityType)";
#[cfg(modern_retail_api)]
const RANGED_AUTO_ATTACK_API: &str = "C_Spell.IsRangedAutoAttackSpell";
#[cfg(modern_retail_api)]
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

#[cfg(modern_retail_api)]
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

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod range_check;

fn register_spell_range_and_load_queries(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    // Mists, Era and Anniversary SpellDocumentation.lua:656.
    #[cfg(spell_display_api)]
    table_set_rust_fn_static(state, ns, "RequestLoadSpellData", request_load_spell_data)?;
    // Retail SpellDocumentation.lua:879-892; Forever :948-961.
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(state, ns, "IsSpellInRange", is_spell_in_range)?;
        autocast::register(state, ns)?;
        #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
        range_check::register(state, ns)?;
    }
    Ok(())
}

fn register_ranged_attack_and_visibility(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    #[cfg(modern_retail_api)]
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        table_set_rust_fn_static(
            state,
            ns,
            "IsRangedAutoAttackSpell",
            is_ranged_auto_attack_spell,
        )?;
    }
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

    if ACTIVE == ClientProfile::Mists {
        register_legacy_spell_globals(state)?;
    }
    if matches!(
        ACTIVE,
        ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary
    ) {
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
    #[cfg(modern_retail_api)]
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
    #[cfg(modern_retail_api)]
    ("IsSpellPassive", is_spell_passive),
    ("IsSelfBuff", is_self_buff),
    ("IsAutoAttackSpell", is_auto_attack_spell),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("IsPressHoldReleaseSpell", is_press_hold_release_spell),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("IsPriorityAura", is_priority_aura),
    ("IsSpellHelpful", is_spell_helpful),
    ("IsSpellHarmful", is_spell_harmful),
    ("IsSpellUsable", is_spell_usable),
    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    (
        "TargetSpellChecksItemCondition",
        super::target_spell::checks_item_condition,
    ),
];

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[derive(Clone, Copy, Debug)]
pub struct SpellUiFlags {
    press_hold_release: bool,
    priority_aura: bool,
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn register_ui_flags_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    presentation::register_admin(builder)?
        .set_function("SetSpellUiFlags", set_spell_ui_flags)?
        .set_function(
            "SetSpellOverrideObservation",
            set_spell_override_observation,
        )
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_spell_ui_flags(state: &mut LuaState) -> LuaResult<u32> {
    let (Val::Num(id), Val::Bool(press_hold_release), Val::Bool(priority_aura)) = (
        stack_val(state, 1),
        stack_val(state, 2),
        stack_val(state, 3),
    ) else {
        return Err(rilua::runtime_error(
            "A_Admin.SetSpellUiFlags: expected spell ID and two booleans",
        ));
    };
    if !id.is_finite() || id.fract() != 0.0 || !(1.0..=f64::from(i32::MAX)).contains(&id) {
        return Err(rilua::runtime_error(
            "A_Admin.SetSpellUiFlags: spell ID must be a positive integer",
        ));
    }
    crate::lua_api::methods::borrow_state_mut(state)?
        .spell_ui_flags
        .insert(
            id as u32,
            SpellUiFlags {
                press_hold_release,
                priority_aura,
            },
        );
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn is_press_hold_release_spell(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_spell_identifier_value(state, stack_val(state, 1))?;
    let flag = {
        let sim = borrow_state(state)?;
        id.and_then(|id| sim.spell_ui_flags.get(&id))
            .is_some_and(|flags| flags.press_hold_release)
    };
    state.push(Val::Bool(flag));
    Ok(1)
}

/// Exact supplied result for one documented spell override query.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[derive(Hash, PartialEq, Eq)]
pub struct SpellOverrideRequest {
    spell_id: u32,
    spec_id: u32,
    only_known: bool,
    ignore_spell_id: u32,
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn read_override_request(state: &LuaState) -> LuaResult<SpellOverrideRequest> {
    let spell_id = read_public_spell_identifier_at(state, 1, "C_Spell.GetOverrideSpell")?
        .ok_or_else(|| rilua::runtime_error("GetOverrideSpell: unresolved spell identifier"))?;
    let spec_id = read_override_number(state, 2, 0)?;
    let spec_id = if spec_id == 0 {
        player_override_spec(state)?
    } else {
        spec_id
    };
    let only_known = match stack_val(state, 3) {
        Val::Nil => true,
        Val::Bool(value) => value,
        _ => {
            return Err(rilua::runtime_error(
                "GetOverrideSpell: onlyKnown must be boolean",
            ));
        }
    };
    Ok(SpellOverrideRequest {
        spell_id,
        spec_id,
        only_known,
        ignore_spell_id: read_override_number(state, 4, 0)?,
    })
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
fn player_override_spec(state: &LuaState) -> LuaResult<u32> {
    Ok(override_spec_for_player(&*borrow_state(state)?))
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn override_spec_for_player(sim: &crate::lua_api::SimState) -> u32 {
    crate::specializations::specs_for_class(sim.player.class_index as u32)
        .nth(sim.player.active_spec_index.max(1) as usize - 1)
        .map_or(0, |spec| spec.id)
}

/// The spell that replaces `spell_id` for the current player, or `spell_id` itself.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn effective_player_spell(sim: &crate::lua_api::SimState, spell_id: u32) -> u32 {
    let request = SpellOverrideRequest {
        spell_id,
        spec_id: override_spec_for_player(sim),
        only_known: true,
        ignore_spell_id: 0,
    };
    sim.spell_override_observations
        .get(&request)
        .copied()
        .unwrap_or(spell_id)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_override_spell(state: &mut LuaState) -> LuaResult<u32> {
    let request = read_override_request(state)?;
    let result = borrow_state(state)?
        .spell_override_observations
        .get(&request)
        .copied()
        .unwrap_or(request.spell_id);
    state.push(Val::Num(f64::from(result)));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_spell_override_observation(state: &mut LuaState) -> LuaResult<u32> {
    let request = read_override_request(state)?;
    let result = read_override_number(state, 5, 0)?;
    if request.spell_id == 0 || result == 0 {
        return Err(rilua::runtime_error(
            "A_Admin.SetSpellOverrideObservation: positive spell IDs required",
        ));
    }
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
    sim.spell_override_observations.insert(request, result);
    sim.usability_watch.mark_dirty();
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn is_priority_aura(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let flag = borrow_state(state)?
        .spell_ui_flags
        .get(&id)
        .is_some_and(|flags| flags.priority_aura);
    state.push(Val::Bool(flag));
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

fn register_legacy_spell_globals(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(state, state.global, "GetSpellInfo", legacy_get_spell_info)?;
    table_set_rust_fn_static(
        state,
        state.global,
        "GetSpellTexture",
        legacy_get_spell_texture,
    )?;
    Ok(())
}

fn legacy_get_spell_charges(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = read_spell_identifier(state)?;
    super::charge_state::push_legacy_charges(state, spell_id)
}

/// Supplied item records only: see the bounded PTR I4 shape contract.
/// Enabled/unmodified playback preserves the existing simulator cooldown policy;
/// native eligibility, category arbitration and secrecy remain unknown.
fn get_item_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = u32::from_stack(state, 1)?;
    let cooldown = borrow_state(state)?.item_cooldowns.get(&item_id).cloned();
    let Some(cooldown) = cooldown else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let info = create_table_with_capacity(state, SPELL_COOLDOWN_HASH_FIELDS);
    state.push(info);
    table_set_static(state, info, "startTime", Val::Num(cooldown.start));
    table_set_static(state, info, "duration", Val::Num(cooldown.duration));
    table_set_static(state, info, "isEnabled", Val::Bool(true));
    let active = cooldown.start != 0.0 && cooldown.duration != 0.0;
    table_set_static(state, info, "isActive", Val::Bool(active));
    table_set_static(state, info, "modRate", Val::Num(1.0));
    Ok(1)
}

fn get_spell_description(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = read_modeled_u32_spell_id(state)?;
    let description_text = {
        let sim = borrow_state(state)?;
        crate::spell_description_resolver::resolve_spell_description_or_empty(&sim, spell_id)
    };
    let description = create_string(state, &description_text);
    state.push(description);
    Ok(1)
}

/// Item-scaled spell text is unmodeled, so the item location selects the plain
/// description; unknown spells return nothing.
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
fn get_spell_description_for_item_location(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell_id) = numeric_spell_id(state, 1).filter(|id| spells::get_spell(*id).is_some())
    else {
        return Ok(0);
    };
    let description_text = {
        let sim = borrow_state(state)?;
        crate::spell_description_resolver::resolve_spell_description_or_empty(&sim, spell_id)
    };
    let description = create_string(state, &description_text);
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

/// `C_Spell.GetSpellInfo(spellID)` → `SpellInfo` table or nil.
///
/// Retail fields: `name, iconID, originalIconID, castTime, minRange, maxRange, spellID`.
/// VERIFIED (Retail, answer 248 section 4): a name finds a known spell only, by the lookup of
/// the macros, and then the override applies. An ID or a link does not use the names. Which
/// lookup PTR uses here is UNKNOWN.
fn read_spell_info_id(state: &mut LuaState) -> LuaResult<Option<u32>> {
    #[cfg(feature = "client-retail")]
    if let Some(text) = val_to_string(state, stack_val(state, 1)) {
        if let Some(spell_id) = parse_spell_id_text(&text) {
            return Ok(Some(spell_id));
        }
        let known = crate::lua_api::globals::combat_verbs::known_macro_spell(state, &text);
        let sim = borrow_state(state)?;
        return Ok(known.map(|spell_id| effective_player_spell(&sim, spell_id)));
    }
    read_modeled_numeric_spell_id(state)
}

fn get_spell_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell_id) = read_spell_info_id(state)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let Some(spell) = spells::get_spell(spell_id) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    push_spell_info(state, spell.name, spell.icon_file_data_id, spell_id);
    Ok(1)
}

fn push_spell_info(state: &mut LuaState, name: &str, icon_id: u32, spell_id: u32) {
    let info = create_table_with_capacity(state, SPELL_INFO_HASH_FIELDS);
    // Keep the DTO reachable while the identity wrapper allocates.
    state.push(info);
    let name = create_string(state, name);
    table_set_static(state, info, "name", name);
    for field in ["iconID", "originalIconID"] {
        table_set_static(state, info, field, Val::Num(f64::from(icon_id)));
    }
    let cast_time = crate::spell_cast_times::cast_time_ms(spell_id);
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
}

fn get_spell_texture(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell_id) = read_modeled_numeric_spell_id(state)? else {
        return Ok(0);
    };
    let Some(spell) = spells::get_spell(spell_id) else {
        return Ok(0);
    };
    let icon_id = Val::Num(f64::from(spell.icon_file_data_id));
    state.push(icon_id);
    state.push(icon_id);
    #[cfg(feature = "retail-12-1-0")]
    {
        state.push(Val::Nil);
        return Ok(3);
    }
    #[cfg(not(feature = "retail-12-1-0"))]
    Ok(2)
}

fn legacy_get_spell_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell_id_arg) = numeric_spell_id(state, 1) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let Some(spell) = spells::get_spell(spell_id_arg) else {
        state.push(Val::Nil);
        return Ok(1);
    };

    let name = create_string(state, spell.name);
    let sub_name = create_string(state, "");
    state.push(name);
    state.push(sub_name);
    state.push(Val::Num(spell.icon_file_data_id as f64));
    let cast_time = crate::spell_cast_times::cast_time_ms(spell_id_arg);
    state.push(Val::Num(f64::from(cast_time)));
    state.push(Val::Num(0.0));
    state.push(Val::Num(0.0));
    state.push(Val::Num(spell_id_arg as f64));
    state.push(Val::Num(spell.icon_file_data_id as f64));
    Ok(8)
}

/// Mists. A name without a known spell gives `nil, nil` (answer 276 E, INFERRED values).
fn legacy_get_spell_texture(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell_id) = legacy_spell_argument(state)? else {
        state.push(Val::Nil);
        state.push(Val::Nil);
        return Ok(2);
    };

    let icon_id = spells::get_spell(spell_id)
        .map(|spell| spell.icon_file_data_id)
        .unwrap_or(136243);
    let texture_path = create_string(state, "Interface\\ICONS\\INV_Misc_QuestionMark");
    state.push(texture_path);
    state.push(Val::Num(icon_id as f64));
    Ok(2)
}

/// The spell of `(slot, bookType)` or `(spellID)`. Mists also takes a name:
/// `Mists/Blizzard_TalentUI.lua:672` calls `IsPassiveSpell(spellName)`.
pub(super) fn legacy_spell_argument(state: &LuaState) -> LuaResult<Option<u32>> {
    let has_book_type = has_book_type_arg(state);
    if crate::client_profile::ACTIVE.has_only_known_spell_names()
        && !has_book_type
        && matches!(stack_val(state, 1), Val::Str(_))
    {
        return Ok(numeric_spell_id(state, 1));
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

fn spell_power_cost_table(
    state: &mut LuaState,
    cost: &crate::spell_power::SpellPowerCost,
    (min_cost, total_cost): (i32, i32),
) -> Val {
    let info = create_table(state);
    let name = create_string(state, crate::spell_power::power_type_name(cost.power_type));
    table_set_static(state, info, "name", name);
    for (field, value) in [
        ("type", f64::from(cost.power_type)),
        ("cost", f64::from(total_cost)),
        ("minCost", f64::from(min_cost)),
        ("costPercent", f64::from(cost.cost_pct)),
        ("costPerSec", f64::from(cost.cost_per_sec)),
        ("requiredAuraID", f64::from(cost.required_aura_id)),
    ] {
        table_set_static(state, info, field, Val::Num(value));
    }
    let needs_no_aura = Val::Bool(cost.required_aura_id == 0);
    table_set_static(state, info, "hasRequiredAura", needs_no_aura);
    info
}

/// The list of `GetSpellPowerCost` and `GetSpellBookItemPowerCost`, or nil without a cost.
pub(super) fn spell_power_costs_value(state: &mut LuaState, spell_id: u32) -> LuaResult<Val> {
    let Some(costs) = crate::spell_power::get_spell_power(spell_id) else {
        return Ok(Val::Nil);
    };
    let list = create_table(state);
    for (index, cost) in costs.iter().enumerate() {
        let points = {
            let sim = borrow_state(state)?;
            (min_cost_points(&sim, cost), total_cost_points(&sim, cost))
        };
        let info = spell_power_cost_table(state, cost, points);
        if let Val::Table(list) = list {
            table_set_num(state, list, (index + 1) as f64, info);
        }
    }
    Ok(list)
}

fn get_spell_power_cost(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = u32::from_stack(state, 1)?;
    let costs = spell_power_costs_value(state, spell_id)?;
    state.push(costs);
    Ok(1)
}

fn get_school_string(state: &mut LuaState) -> LuaResult<u32> {
    let school_mask = u32::from_stack(state, 1)?;
    let school = match school_mask {
        1 => "Physical",
        2 => "Holy",
        4 => "Fire",
        8 => "Nature",
        16 => "Frost",
        32 => "Shadow",
        64 => "Arcane",
        _ => "Physical",
    };
    let school_string = create_string(state, school);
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
            if let Err(error) = run_script_entry(state, handler, &args, protected_lua_pcall_state) {
                call_error_handler_state(state, &error);
            }
            Ok(())
        });
    }
}

fn pickup_spell(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell_id) = Option::<u32>::from_stack(state, 1)? else {
        return Ok(0);
    };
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
    let Some(spell_id) = read_modeled_numeric_spell_id(state)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    match spell_link_for_id(spell_id) {
        Some(link) => {
            let link_string = if rilua::table_security::is_secret_value(state, stack_val(state, 1))
            {
                rilua::table_security::wrap_host_secret_string(state, &link)
            } else {
                create_string(state, &link)
            };
            state.push(link_string);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn is_spell_in_range(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = numeric_spell_id(state, 1);
    let unit = Option::<String>::from_stack(state, 2)?.unwrap_or_else(|| "target".to_string());
    let result = {
        let sim = borrow_state(state)?;
        #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
        if let Some(id) = spell_id.filter(|id| sim.action_spell_ranges.contains_key(id)) {
            let result = range_check::observe(&sim, id, &unit);
            drop(sim);
            state.push(result.map_or(Val::Nil, Val::Bool));
            return Ok(1);
        }
        if !spell_id.is_some_and(|id| spells::get_spell(id).is_some())
            || !crate::lua_api::globals::group_queries::unit_exists_in_state(&sim, &unit)
        {
            None
        } else {
            Some(crate::c_api::item_spell::helpers::unit_is_reachable(
                &sim, &unit,
            ))
        }
    };
    state.push(result.map_or(Val::Nil, Val::Bool));
    Ok(1)
}

fn get_spell_name(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = read_modeled_u32_spell_id(state)?;
    // Retail SpellDocumentation.lua:477-490 and Forever :518-531 declare
    // MayReturnNothing for missing spells.
    let Some(name) = spells::get_spell_name(spell_id) else {
        return Ok(0);
    };
    let name_string = create_string_static(state, name);
    state.push(name_string);
    Ok(1)
}

fn get_spell_subtext(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = read_catalogue_spell_identifier(state, "C_Spell.GetSpellSubtext")?;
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
    let subtext = create_string_static(state, own_subtext(spell_id, spell));
    state.push(subtext);
    Ok(1)
}

#[cfg(not(classic_client_api))]
fn own_subtext(_spell_id: Option<u32>, spell: &'static crate::spells::SpellInfo) -> &'static str {
    spell.subtext
}

/// The shared spell rows are those of Retail. Only the class spells of Era and Anniversary have
/// rows of their client; the subtext of all other spells is empty.
#[cfg(classic_client_api)]
fn own_subtext(spell_id: Option<u32>, _spell: &'static crate::spells::SpellInfo) -> &'static str {
    spell_id
        .and_then(super::classic_class_trainer::spell_info)
        .map_or("", |spell| spell.subtext)
}

/// `C_Spell.GetSpellCooldown(spellID)` → `SpellCooldownInfo` table.
///
/// Retail fields: `startTime, duration, isEnabled, isActive, modRate`.
fn get_spell_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(spell_id) = known_rank_argument(state, 1) {
        return push_spell_cooldown_info(state, spell_id);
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
        None => u32::from_stack(state, 1)?,
    };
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
                    read_spell_identifier_value(state, Val::Num(number))
                })?;
            return super::charge_state::push_charge_info(state, spell_id);
        }
    }
    let spell_id = read_spell_identifier(state)?;
    super::charge_state::push_charge_info(state, spell_id)
}

/// Only explicitly opted-in endpoints inspect numeric-secret selectors.
/// The closure returns host-only identity, never a Lua selector or callback result.
fn inspect_modeled_spell_selector<T>(
    state: &LuaState,
    resolve: impl FnOnce(f64) -> LuaResult<T>,
) -> LuaResult<Option<T>> {
    let value = stack_val(state, 1);
    let enabled = cfg!(all(
        feature = "retail-12-0-5",
        any(feature = "profile-retail", feature = "client-ptr")
    ));
    if enabled
        && rilua::table_security::secret_payload_kind(state, value)
            == Some(rilua::table_security::SecretPayloadKind::Number)
    {
        return rilua::table_security::inspect_host_secret_number(state, value, resolve).map(Some);
    }
    Ok(None)
}

#[cfg(any(feature = "retail-12-0-0", spell_display_api))]
fn read_modeled_cooldown_identifier(state: &LuaState) -> LuaResult<Option<u32>> {
    if let Some(spell_id) = inspect_modeled_spell_selector(state, |number| {
        read_spell_identifier_value(state, Val::Num(number))
    })? {
        return Ok(spell_id);
    }
    read_spell_identifier(state)
}

/// R17 confirms duration queries parse number/string identifiers and reject other values.
#[cfg(any(feature = "retail-12-0-0", spell_display_api))]
fn read_duration_spell_identifier(state: &LuaState) -> LuaResult<Option<u32>> {
    if !uses_r17_duration_behavior() {
        return read_modeled_cooldown_identifier(state);
    }
    if let Some(spell_id) = inspect_modeled_spell_selector(state, |number| {
        read_spell_identifier_value(state, Val::Num(number))
    })? {
        return Ok(spell_id);
    }

    match stack_val(state, 1) {
        Val::Num(number) if number.is_finite() => {
            read_spell_identifier_value(state, Val::Num(number))
        }
        Val::Str(_) => {
            let value = stack_val(state, 1);
            if let Some(spell_id) = read_spell_identifier_value(state, value)? {
                return Ok(Some(spell_id));
            }
            let text = val_to_string(state, value)
                .ok_or_else(|| rilua::runtime_error("spellIdentifier must be a string"))?;
            let spell_id = text
                .parse::<i32>()
                .ok()
                .map(|number| number as u32)
                .or_else(|| parse_prefixed_id(&text, "spell"))
                .or_else(|| queried_spell_by_name(state, &text));
            Ok(spell_id)
        }
        _ => Err(rilua::runtime_error(
            "spellIdentifier must be a number or string",
        )),
    }
}

fn read_modeled_numeric_spell_id(state: &LuaState) -> LuaResult<Option<u32>> {
    if let Some(spell_id) = inspect_modeled_spell_selector(state, |number| {
        Ok(numeric_spell_id_value(state, Val::Num(number)))
    })? {
        return Ok(spell_id);
    }
    Ok(numeric_spell_id(state, 1))
}

fn read_modeled_u32_spell_id(state: &LuaState) -> LuaResult<u32> {
    if let Some(spell_id) = inspect_modeled_spell_selector(state, |number| {
        let id = number as u32;
        if f64::from(id) != number {
            return Err(rilua::runtime_error(
                "C_Spell: expected u32 spell identifier",
            ));
        }
        Ok(id)
    })? {
        return Ok(spell_id);
    }
    u32::from_stack(state, 1)
}

#[cfg(spell_display_api)]
fn get_spell_charge_duration(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = read_duration_spell_identifier(state)?;
    if uses_r17_duration_behavior()
        && let Some(spell_id) = spell_id
    {
        let known = {
            let sim = borrow_state(state)?;
            spells::get_spell(spell_id).is_some()
                || super::charge_state::read_charge_state(&sim, Some(spell_id)).is_some()
        };
        if !known {
            return Ok(0);
        }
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
    if uses_r17_duration_behavior() {
        let known = {
            let sim = borrow_state(state)?;
            spells::get_spell(spell_id).is_some() || sim.spell_cooldowns.contains_key(&spell_id)
        };
        if !known {
            return Ok(0);
        }
    }
    let (start, seconds) = {
        let sim = borrow_state(state)?;
        let now = sim.clock_elapsed().as_secs_f64();
        super::cooldown_duration::select_cooldown_duration_times(&sim, spell_id, now, ignore_gcd)
    };
    crate::lua_api::globals::lua_duration_object::push_timed_duration_object(state, start, seconds)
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
    let id = read_spell_existence_id(state)?;
    let exists = match id {
        Some(id) => has_spell_data(state, id)?,
        None => false,
    };
    state.push(Val::Bool(exists));
    Ok(1)
}

fn has_spell_data(state: &LuaState, id: u32) -> LuaResult<bool> {
    Ok(spells::get_spell_name(id).is_some() || is_supplied_pet_spell(&*borrow_state(state)?, id))
}

/// The vendor pet bar loads the data of each spell on it, so a spell that the
/// host put on the bar or in the pet book exists without a catalog row.
fn is_supplied_pet_spell(sim: &crate::lua_api::SimState, id: u32) -> bool {
    sim.pet.spells.iter().any(|spell| spell.spell_id == id)
        || sim.pet_actions.iter().any(|slot| slot.spell_id == Some(id))
}

fn read_spell_existence_id(state: &LuaState) -> LuaResult<Option<u32>> {
    let input = stack_val(state, 1);
    let resolved = read_public_spell_identifier_at(state, 1, "C_Spell.DoesSpellExist")?;
    // VERIFIED (R88h174, Forever): IDs and links bypass name-based override lookup.
    if let Val::Num(id) = input {
        return Ok(Some(id as u32));
    }
    let Some(text) = val_to_string(state, input) else {
        return Ok(resolved);
    };
    Ok(parse_spell_number_text(&text)
        .or_else(|| parse_prefixed_id(&text, "spell"))
        .or(resolved)
        .or_else(|| {
            if crate::client_profile::ACTIVE.has_only_known_spell_names() {
                return None;
            }
            resolve_spell_text(&text)
        }))
}

fn parse_spell_number_text(text: &str) -> Option<u32> {
    let number = super::helpers::parse_numeric_string(text.as_bytes())?;
    (number.is_finite() && number >= 0.0 && number <= u32::MAX as f64).then_some(number as u32)
}

pub(super) fn read_catalogue_spell_identifier(
    state: &LuaState,
    api: &str,
) -> LuaResult<Option<u32>> {
    let id = read_public_spell_identifier_at(state, 1, api)?;
    Ok(id.or_else(|| {
        let text = val_to_string(state, stack_val(state, 1))?;
        if !crate::client_profile::ACTIVE.queries_known_spell_names() {
            return resolve_spell_text(&text);
        }
        parse_spell_id_text(&text).or_else(|| queried_spell_by_name(state, &text))
    }))
}

fn parse_spell_id_text(text: &str) -> Option<u32> {
    text.parse::<u32>()
        .ok()
        .or_else(|| parse_prefixed_id(text, "spell"))
}

/// The spell of an ID, link or name text in all spell records.
fn resolve_spell_text(text: &str) -> Option<u32> {
    parse_spell_id_text(text)
        .or_else(|| spell_id_by_name(text, None))
        .or_else(|| {
            let (name, subtext) = text.strip_suffix(')')?.rsplit_once('(')?;
            spell_id_by_name(name.trim_end(), Some(subtext))
        })
}

/// `C_Spell.IsSpellDataCached(spellID)` -> `true` for non-zero spell IDs.
fn is_spell_data_cached(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = u32::from_stack(state, 1)?;
    state.push(Val::Bool(spell_id != 0));
    Ok(1)
}

#[cfg(modern_retail_api)]
pub(crate) fn has_passive_attribute(sim: &crate::lua_api::SimState, spell_id: u32) -> bool {
    sim.spell_passive_attribute_masks
        .get(&spell_id)
        .is_some_and(|attributes| attributes & SPELL_PASSIVE_ATTRIBUTE_MASK != 0)
}

/// VERIFIED (Forever SpellDocumentation.lua:965–977): accepts a SpellIdentifier and returns bool.
/// INFERRED (Forever): reuse Retail's host mask model; R88i.14 tests mask 64 on existing records.
/// UNKNOWN (R88i.14): native table and field identity; the host mask map is empty by default.
#[cfg(modern_retail_api)]
fn is_spell_passive(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = read_retail_spell_identifier(
        state,
        stack_val(state, 1),
        SPELL_PASSIVE_API,
        SPELL_PASSIVE_USAGE,
    )?;
    let is_passive = match spell_id {
        Some(spell_id) if spell_id != 0 && spell_record_exists(spell_id) => {
            has_passive_attribute(&*borrow_state(state)?, spell_id)
        }
        _ => false,
    };
    state.push(Val::Bool(is_passive));
    Ok(1)
}

#[cfg(modern_retail_api)]
fn spell_record_exists(spell_id: u32) -> bool {
    // Forever's selected records come from the profile-aware runtime catalog.
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        spells::get_spell(spell_id).is_some()
    } else {
        SPELL_DB.contains_key(&spell_id)
    }
}

#[cfg(modern_retail_api)]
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

#[cfg(modern_retail_api)]
pub(crate) fn read_retail_spell_identifier(
    state: &LuaState,
    value: Val,
    api: &str,
    usage: &str,
) -> LuaResult<Option<u32>> {
    if value == Val::Nil {
        return Err(super::helpers::bad_argument(1, api, usage));
    }
    match value {
        Val::Num(number) => parse_retail_spell_number(number, api, usage),
        Val::Str(reference) => {
            if let Some(spell_id) = read_spell_identifier_value(state, value)? {
                return Ok(Some(spell_id));
            }
            let text = state
                .gc
                .string_arena
                .get(reference)
                .and_then(|string| super::helpers::parse_numeric_string(string.data()));
            text.map_or(Ok(None), |number| {
                parse_retail_spell_number(number, api, usage)
            })
        }
        _ => Err(super::helpers::bad_argument(1, api, usage)),
    }
}

#[cfg(modern_retail_api)]
fn parse_retail_spell_number(number: f64, api: &str, usage: &str) -> LuaResult<Option<u32>> {
    if !number.is_finite() || number < f64::from(i32::MIN) || number > f64::from(i32::MAX) {
        return Err(super::helpers::bad_argument(1, api, usage));
    }
    Ok(u32::try_from(number.trunc() as i32).ok())
}

#[cfg(feature = "retail-12-1-5")]
pub(crate) fn record_ranged_auto_attack_spell(sim: &mut crate::lua_api::SimState, spell_id: u32) {
    let metadata_selects_ranged_id = SPELL_DB
        .get(&spell_id)
        .and_then(|spell| spell.attributes_9)
        .is_some_and(|attributes| attributes & RANGED_AUTO_ATTACK_ATTRIBUTE_MASK != 0);
    if metadata_selects_ranged_id {
        sim.ranged_auto_attack_spell_id = spell_id;
    }
}

#[cfg(feature = "retail-12-1-5")]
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
    let spell_id = u32::from_stack(state, 1)?;
    // implicit_target == 1 is TARGET_UNIT_CASTER (self-only cast target).
    let is_self = spells::get_spell(spell_id)
        .map(|s| s.implicit_target == 1)
        .unwrap_or(false);
    state.push(Val::Bool(is_self));
    Ok(1)
}

fn is_auto_attack_spell(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = u32::from_stack(state, 1)?;
    state.push(Val::Bool(spell_id == 6603));
    Ok(1)
}

fn spell_is_helpful(spell_id: u32) -> bool {
    spells::get_spell(spell_id)
        .map(|spell| spell.implicit_target == 1)
        .unwrap_or(false)
}

fn is_spell_helpful(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = u32::from_stack(state, 1)?;
    state.push(Val::Bool(spell_is_helpful(spell_id)));
    Ok(1)
}

fn is_spell_harmful(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = u32::from_stack(state, 1)?;
    let harmful = spells::get_spell(spell_id)
        .map(|_| !spell_is_helpful(spell_id))
        .unwrap_or(false);
    state.push(Val::Bool(harmful));
    Ok(1)
}

/// `C_Spell.IsSpellUsable(spellID)` → `(isUsable, insufficientPower)`.
fn is_spell_usable(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = read_usability_id(state)?;
    let usability = spell_usability(&*borrow_state(state)?, spell_id);
    Ok(push_usability(state, usability))
}

fn read_usability_id(state: &LuaState) -> LuaResult<u32> {
    if let Some(spell_id) = known_rank_argument(state, 1) {
        return Ok(spell_id);
    }
    let value = stack_val(state, 1);
    let enabled = cfg!(all(
        feature = "retail-12-0-5",
        any(feature = "profile-retail", feature = "client-ptr")
    ));
    if enabled
        && rilua::table_security::secret_payload_kind(state, value)
            == Some(rilua::table_security::SecretPayloadKind::Number)
    {
        return rilua::table_security::inspect_host_secret_number(state, value, |number| {
            let id = number as u32;
            if number.is_finite() && f64::from(id) == number {
                Ok(id)
            } else {
                Err(rilua::runtime_error(
                    "expected finite integral u32 secret spell selector",
                ))
            }
        });
    }
    u32::from_stack(state, 1)
}

pub(crate) fn numeric_spell_id(state: &LuaState, index: i32) -> Option<u32> {
    numeric_spell_id_value(state, stack_val(state, index))
}

pub(super) fn numeric_spell_id_value(state: &LuaState, value: Val) -> Option<u32> {
    match value {
        Val::Num(n) if n.is_finite() && n >= 0.0 => Some(n as u32),
        Val::Str(_) => {
            let input = val_to_string(state, value)?;
            input
                .parse::<u32>()
                .ok()
                .or_else(|| queried_spell_by_name(state, &input))
        }
        _ => None,
    }
}

/// The spell that a query by name asks for. Wrath, Mists, Era, Anniversary and Forever read
/// the spells of the player only and find nothing for another name (VERIFIED for Mists,
/// answer 275; INFERRED for the others). Retail and PTR read all spell records here. For
/// Retail, answers 243 and 248 prove the known-spell rule only for macros, `CastSpellByName`
/// and `C_Spell.GetSpellInfo` (`read_spell_info_id`); for the other queries it is UNKNOWN.
fn queried_spell_by_name(state: &LuaState, name: &str) -> Option<u32> {
    if crate::client_profile::ACTIVE.queries_known_spell_names() {
        return known_rank_by_name(state, name);
    }
    spell_id_by_name(name, None)
}

pub(crate) fn spell_id_by_name(name: &str, subtext: Option<&str>) -> Option<u32> {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        if let Some(id) = crate::forever_spell_runtime::spell_id_by_name(name, subtext) {
            return Some(id);
        }
    }
    SPELL_DB.entries().find_map(|(id, spell)| {
        (spell.name.eq_ignore_ascii_case(name)
            && subtext.is_none_or(|text| spell.subtext.eq_ignore_ascii_case(text)))
        .then_some(*id)
    })
}

/// `C_Spell.GetSpellTradeSkillLink(spellID)` → trade-skill recipe link, or
/// nil. `SpellFlyoutPopupButtonMixin:OnClick` uses this in the chat-link
/// modifier branch to insert a recipe link instead of the spell link when
/// the flyout entry corresponds to a profession recipe.
fn get_spell_trade_skill_link(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell_id) = numeric_spell_id(state, 1) else {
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

/// `C_Spell.GetSpellIDForSpellIdentifier(identifier)` → spell id or nil.
///
/// `SpellFlyoutPopupButtonMixin:OnClick` uses this to resolve overrides
/// before calling `CastSpellByID`. Numeric input falls back to the same id
/// when no alias is registered (matches retail's identity behavior for
/// non-overridden spells). A name without an alias is searched in the
/// spellbook, not in all spell records.
fn get_spell_id_for_spell_identifier(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = match read_spell_identifier(state)? {
        Some(id) => Some(id),
        None => effective_spell_for_name(state)?,
    };
    state.push(spell_id.map_or(Val::Nil, |id| Val::Num(id as f64)));
    Ok(1)
}

/// VERIFIED (clean room answer 117): names are those of the spellbook, then overrides apply.
/// INFERRED: the result is the ID of the override.
fn effective_spell_for_name(state: &LuaState) -> LuaResult<Option<u32>> {
    let name = stack_val(state, 1);
    if !matches!(name, Val::Str(_)) {
        return Ok(None);
    }
    let known = val_to_string(state, name).and_then(|name| {
        known_rank_by_name(state, &name).or_else(|| {
            crate::lua_api::globals::combat_verbs::resolve_spell_id_by_name(state, &name)
        })
    });
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    let known = {
        let sim = borrow_state(state)?;
        known.map(|id| effective_player_spell(&sim, id))
    };
    Ok(known)
}

/// Retail SpellDocumentation.lua:938,1044; Forever :1012,1118.
/// The simulator catalog is its loaded spell data; publish the documented
/// synchronous result rather than calling the consumer's listener directly.
#[cfg(spell_display_api)]
fn request_load_spell_data(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = read_public_spell_identifier_at(state, 1, "C_Spell.RequestLoadSpellData")?
    else {
        return Ok(0);
    };
    // Include the complete profile spell-name catalog, not only the compact
    // combat spell records: profession recipe loaders also request these IDs.
    let success = has_spell_data(state, id)?;
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "SPELL_DATA_LOAD_RESULT",
        &[Val::Num(f64::from(id)), Val::Bool(success)],
    )?;
    Ok(0)
}

fn read_spell_identifier(state: &LuaState) -> LuaResult<Option<u32>> {
    read_spell_identifier_at(state, 1)
}

/// Strict public boundary shared by cooldown associations and spell classifications.
pub(crate) fn read_public_spell_identifier_at(
    state: &LuaState,
    arg_index: i32,
    api_name: &str,
) -> LuaResult<Option<u32>> {
    let value = stack_val(state, arg_index);
    // INFERRED conservative rejection, not native AllowedWhenTainted permissions.
    // Never unwrap secrets, inspect private payloads, or change caller taint.
    if rilua::table_security::is_secret_value(state, value) {
        return Err(rilua::runtime_error(format!(
            "{api_name}: secret spell identifier access is not modeled"
        )));
    }
    // INFERRED strict public representations; validate before alias resolution.
    match value {
        Val::Num(number)
            if number.is_finite()
                && number.fract() == 0.0
                && number >= 0.0
                && number <= u32::MAX as f64 => {}
        Val::Str(_) if val_to_string(state, value).is_some() => {}
        _ => {
            return Err(rilua::runtime_error(format!(
                "{api_name}: argument {arg_index} must be a public UTF-8 string or finite integral u32 number"
            )));
        }
    }
    read_spell_identifier_at(state, arg_index)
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

/// `C_Spell.IsCurrentSpell(spellID)` → `true` when the active cast matches.
///
/// Mirrors the global `IsCurrentSpell` probe so flyout / stance / possess
/// `UpdateState` paths stay aligned regardless of which surface they reach
/// for. Nil cast slot returns false.
fn is_current_spell(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell_id) = numeric_spell_id(state, 1) else {
        state.push(Val::Bool(false));
        return Ok(1);
    };
    let match_cast = borrow_state(state)?
        .casting
        .as_ref()
        .is_some_and(|c| c.spell_id == spell_id);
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
    )
}

pub(crate) fn push_spell_loss_of_control_snapshot(
    state: &mut LuaState,
    spell_id: u32,
) -> LuaResult<u32> {
    let (info, restricted) = {
        let sim = borrow_state(state)?;
        let info = sim.spell_loss_of_control.get(&spell_id).cloned();
        (info, super::charge_state::cooldowns_are_restricted(&sim))
    };
    let Some(info) = info else {
        state.push(Val::Nil);
        return Ok(1);
    };
    super::loss_of_control::push_loss_of_control_info(state, &info, restricted)
}

#[cfg(all(test, feature = "retail-12-1-5"))]
mod ranged_auto_attack_tests {
    use super::{clear_ranged_auto_attack_spell, record_ranged_auto_attack_spell};
    use crate::lua_api::state::SimState;

    #[test]
    fn ranged_metadata_writer_and_equal_id_removal_follow_verified_rules() {
        let mut sim = SimState::default();
        assert_eq!(sim.ranged_auto_attack_spell_id, 0);

        record_ranged_auto_attack_spell(&mut sim, 116);
        assert_eq!(sim.ranged_auto_attack_spell_id, 0);

        record_ranged_auto_attack_spell(&mut sim, 235450);
        assert_eq!(sim.ranged_auto_attack_spell_id, 235450);
        clear_ranged_auto_attack_spell(&mut sim, 11426);
        assert_eq!(sim.ranged_auto_attack_spell_id, 235450);

        record_ranged_auto_attack_spell(&mut sim, 11426);
        assert_eq!(sim.ranged_auto_attack_spell_id, 11426);
        clear_ranged_auto_attack_spell(&mut sim, 235450);
        assert_eq!(sim.ranged_auto_attack_spell_id, 11426);
        clear_ranged_auto_attack_spell(&mut sim, 11426);
        assert_eq!(sim.ranged_auto_attack_spell_id, 0);
    }
}
