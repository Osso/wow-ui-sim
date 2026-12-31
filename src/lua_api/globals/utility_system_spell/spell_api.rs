//! Spell-related globals: UnitHealth, UnitPower, UnitCastingInfo, CastSpellBy*.

use crate::lua_api::globals::group_queries::{unit_exists_in_state, visible_party_member};
use crate::lua_api::globals::real::texture_result::stored_path;
use crate::lua_api::globals::real::unit_secret_predicates::{
    finish_health_max, finish_power, finish_power_max, finish_secret_returns,
};
use crate::lua_api::globals::unit_stats::{is_secondary_power_type, secondary_power_max};
use crate::lua_api::methods::{borrow_state, create_string, val_to_string};
use crate::lua_api::state_types::SecondaryPowerState;
use crate::lua_bridge::stack_val;
use rilua::LuaApiMut;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table as RiluaTable;
use rilua::{LuaError, RuntimeError};
use rilua::{LuaResult, Val};
use sim_data_profile::spell_table::SpellFlag;

// ── Unit vitals ──────────────────────────────────────────────────────────────

#[derive(Clone)]
pub(super) struct UnitVitals {
    pub(super) health: i32,
    pub(super) health_max: i32,
    pub(super) power: i32,
    pub(super) power_max: i32,
    pub(super) power_type: i32,
    pub(super) power_type_name: String,
    present: bool,
}

fn names_player(state: &LuaState, unit: &str) -> bool {
    let sim = borrow_state(state).expect("sim state should exist");
    matches!(
        crate::lua_api::globals::unit_api::canonical_unit(&sim, unit),
        "player" | "self"
    )
}

pub(super) fn lookup_unit_vitals(state: &LuaState, unit: &str) -> UnitVitals {
    let sim = borrow_state(state).expect("sim state should exist");
    let unit = crate::lua_api::globals::unit_api::canonical_unit(&sim, unit);
    if unit == "pet"
        && let Some(vitals) = &sim.pet.vitals
    {
        return pet_vitals(vitals);
    }
    if matches!(unit, "player" | "self" | "pet" | "vehicle") {
        return player_vitals(&sim.player);
    }
    if let Some(member) = visible_party_member(&sim, unit) {
        return member_vitals(member);
    }
    if !unit_exists_in_state(&sim, unit) {
        return absent_vitals();
    }
    crate::lua_api::globals::targeting_verbs::resolve_unit_snapshot(&sim, unit)
        .as_ref()
        .map(target_vitals)
        .unwrap_or_else(absent_vitals)
}

/// Health and maximum health, as `UnitHealth` and `UnitHealthMax` give them, of a unit that exists.
pub(crate) fn unit_health_values(state: &LuaState, unit: &str) -> Option<(f64, f64)> {
    let vitals = lookup_unit_vitals(state, unit);
    vitals
        .present
        .then(|| (f64::from(vitals.health), f64::from(vitals.health_max)))
}

fn player_vitals(player: &crate::lua_api::state::PlayerState) -> UnitVitals {
    UnitVitals {
        health: player.health,
        health_max: player.health_max,
        power: player.power,
        power_max: player.power_max,
        power_type: player.power_type,
        power_type_name: power_type_name(player.power_type).to_string(),
        present: true,
    }
}

fn pet_vitals(pet: &crate::lua_api::state::PetVitals) -> UnitVitals {
    UnitVitals {
        health: pet.health,
        health_max: pet.health_max,
        power: pet.power,
        power_max: pet.power_max,
        power_type: pet.power_type,
        power_type_name: power_type_name(pet.power_type).to_string(),
        present: true,
    }
}

fn member_vitals(member: &crate::lua_api::game_data::PartyMember) -> UnitVitals {
    UnitVitals {
        health: member.health,
        health_max: member.health_max,
        power: member.power,
        power_max: member.power_max,
        power_type: member.power_type,
        power_type_name: member.power_type_name.clone(),
        present: true,
    }
}

fn target_vitals(target: &sim_input::TargetInfo) -> UnitVitals {
    UnitVitals {
        health: target.health,
        health_max: target.health_max,
        power: target.power,
        power_max: target.power_max,
        power_type: target.power_type,
        power_type_name: target.power_type_name.clone(),
        present: true,
    }
}

fn absent_vitals() -> UnitVitals {
    UnitVitals {
        health: 0,
        health_max: 0,
        power: 0,
        power_max: 0,
        power_type: 0,
        power_type_name: power_type_name(0).to_string(),
        present: false,
    }
}

fn requested_power_type(state: &LuaState) -> Option<i32> {
    match stack_val(state, 2) {
        Val::Num(n) => Some(n as i32),
        _ => None,
    }
}

pub(super) fn power_type_name(power_type: i32) -> &'static str {
    match power_type {
        0 => "MANA",
        1 => "RAGE",
        2 => "FOCUS",
        3 => "ENERGY",
        5 => "RUNES",
        6 => "RUNIC_POWER",
        7 => "SOUL_SHARDS",
        8 => "LUNAR_POWER",
        9 => "HOLY_POWER",
        11 => "MAELSTROM",
        13 => "INSANITY",
        17 => "FURY",
        18 => "PAIN",
        _ => "MANA",
    }
}

// ── Unit stat functions ──────────────────────────────────────────────────────

fn unit_health(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(feature = "retail-12-0-7")]
    let unit = crate::lua_api::unsupported_unit_inputs::authenticate_unit_arguments(state)?;
    #[cfg(not(feature = "retail-12-0-7"))]
    let unit = val_to_string(state, stack_val(state, 1)).unwrap_or_else(|| "player".to_string());
    #[cfg(feature = "retail-12-0-7")]
    if crate::lua_api::unsupported_unit_inputs::is_unsupported(state, &unit)? {
        state.push(Val::Num(0.0));
        return Ok(finish_secret_returns(state, 1));
    }
    let vitals = lookup_unit_vitals(state, &unit);
    state.push(Val::Num(vitals.health as f64));
    Ok(finish_secret_returns(state, 1))
}

fn unit_health_max(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(feature = "retail-12-0-7")]
    let unit = crate::lua_api::unsupported_unit_inputs::authenticate_unit_arguments(state)?;
    #[cfg(not(feature = "retail-12-0-7"))]
    let unit = val_to_string(state, stack_val(state, 1)).unwrap_or_else(|| "player".to_string());
    #[cfg(feature = "retail-12-0-7")]
    if crate::lua_api::unsupported_unit_inputs::is_unsupported(state, &unit)? {
        state.push(Val::Num(0.0));
        return Ok(1);
    }
    let vitals = lookup_unit_vitals(state, &unit);
    state.push(Val::Num(vitals.health_max as f64));
    finish_health_max(state, &unit, 1)
}

#[cfg(modern_retail_api)]
fn unit_health_missing(state: &mut LuaState) -> LuaResult<u32> {
    let unit = val_to_string(state, stack_val(state, 1)).unwrap_or_else(|| "player".to_string());
    let vitals = lookup_unit_vitals(state, &unit);
    // Prediction state is unmodeled; usePredicted shares the current-health view.
    let missing = vitals.health_max as f64 - vitals.health as f64;
    state.push(Val::Num(missing));
    Ok(finish_secret_returns(state, 1))
}

fn unit_health_percent(state: &mut LuaState) -> LuaResult<u32> {
    let unit = val_to_string(state, stack_val(state, 1)).unwrap_or_else(|| "player".to_string());
    let vitals = lookup_unit_vitals(state, &unit);
    let ratio = if vitals.health_max > 0 {
        vitals.health as f64 / vitals.health_max as f64
    } else {
        0.0
    };
    // Prediction remains unmodeled; use current health.
    let result = evaluate_unit_percent(state, ratio, 3)?;
    state.push(result);
    Ok(finish_secret_returns(state, 1))
}

fn unit_power(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(feature = "retail-12-0-7")]
    let unit = crate::lua_api::unsupported_unit_inputs::authenticate_unit_arguments(state)?;
    #[cfg(not(feature = "retail-12-0-7"))]
    let unit = val_to_string(state, stack_val(state, 1)).unwrap_or_else(|| "player".to_string());
    #[cfg(feature = "retail-12-0-7")]
    if crate::lua_api::unsupported_unit_inputs::is_unsupported(state, &unit)? {
        state.push(Val::Num(0.0));
        return Ok(1);
    }
    let vitals = lookup_unit_vitals(state, &unit);
    let power = requested_power_values(state, &unit, &vitals).current;
    state.push(Val::Num(power as f64));
    let power_type = requested_power_type(state);
    Ok(finish_power(state, &unit, power_type, 1))
}

/// The power type that the caller asks for, or the primary one; `None` if the unit has no such power.
/// Capability is inferred from modeled presence, not resource quantities.
/// Pet/vehicle primary vitals alias player, but secondary capabilities do not.
pub(crate) fn usable_power_type(
    state: &LuaState,
    unit: &str,
    requested: Option<i32>,
) -> Option<i32> {
    let vitals = lookup_unit_vitals(state, unit);
    let power_type = requested.unwrap_or(vitals.power_type);
    let has_power = power_type == vitals.power_type
        || names_player(state, unit) && lookup_secondary_player_power(state, power_type).is_some();
    (vitals.present && has_power).then_some(power_type)
}

#[cfg(modern_retail_api)]
fn unit_has_power_type(state: &mut LuaState) -> LuaResult<u32> {
    if !matches!(stack_val(state, 1), Val::Str(_)) {
        return Err(rilua::runtime_error(
            "UnitHasPowerType: unitToken must be a string",
        ));
    }
    let unit = val_to_string(state, stack_val(state, 1))
        .ok_or_else(|| rilua::runtime_error("UnitHasPowerType: unitToken must be a string"))?;
    let power_type = read_power_capability_type(state)?;
    let has_power = usable_power_type(state, &unit, Some(power_type)).is_some();
    state.push(Val::Bool(has_power));
    Ok(1)
}

#[cfg(modern_retail_api)]
fn read_power_capability_type(state: &LuaState) -> LuaResult<i32> {
    match stack_val(state, 2) {
        Val::Num(number)
            if number.is_finite()
                && number.fract() == 0.0
                && (i32::MIN as f64..=i32::MAX as f64).contains(&number) =>
        {
            Ok(number as i32)
        }
        _ => Err(rilua::runtime_error(
            "UnitHasPowerType: powerType must be a numeric integer in the i32 range",
        )),
    }
}

fn unit_power_max(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(feature = "retail-12-0-7")]
    let unit = crate::lua_api::unsupported_unit_inputs::authenticate_unit_arguments(state)?;
    #[cfg(not(feature = "retail-12-0-7"))]
    let unit = val_to_string(state, stack_val(state, 1)).unwrap_or_else(|| "player".to_string());
    #[cfg(feature = "retail-12-0-7")]
    if crate::lua_api::unsupported_unit_inputs::is_unsupported(state, &unit)? {
        state.push(Val::Num(0.0));
        return Ok(1);
    }
    let vitals = lookup_unit_vitals(state, &unit);
    let power_max = requested_power_values(state, &unit, &vitals).max;
    state.push(Val::Num(power_max as f64));
    let power_type = requested_power_type(state);
    finish_power_max(state, &unit, power_type, 1)
}

/// `UnitPercentHealthFromGUID(guid)`: health fraction (0..1) of the visible unit with
/// that GUID; nil when no unit token resolves to it. Original consumer:
/// Blizzard_GameTooltip GameTooltipUnitHealthBarMixin:UpdateUnitHealth.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn unit_percent_health_from_guid(state: &mut LuaState) -> LuaResult<u32> {
    let guid = val_to_string(state, stack_val(state, 1)).unwrap_or_default();
    let unit = guid_unit_token(state, &guid);
    let percent = unit
        .map(|unit| lookup_unit_vitals(state, &unit))
        .and_then(|vitals| {
            (vitals.present && vitals.health_max > 0)
                .then(|| f64::from(vitals.health) / f64::from(vitals.health_max))
        });
    state.push(percent.map_or(Val::Nil, Val::Num));
    Ok(finish_secret_returns(state, 1))
}

#[cfg(not(feature = "client-wrath"))]
pub(crate) fn guid_unit_token(state: &LuaState, guid: &str) -> Option<String> {
    let sim = borrow_state(state).ok()?;
    let fixed = ["player", "target", "focus", "mouseover"].map(String::from);
    let party = (1..=4).map(|index| format!("party{index}"));
    let raid = (1..=40).map(|index| format!("raid{index}"));
    fixed.into_iter().chain(party).chain(raid).find(|unit| {
        crate::lua_api::globals::unit_misc::existing_guid_for_unit(&sim, unit).as_deref()
            == Some(guid)
    })
}

#[cfg(modern_retail_api)]
fn unit_power_missing(state: &mut LuaState) -> LuaResult<u32> {
    let unit = val_to_string(state, stack_val(state, 1)).unwrap_or_else(|| "player".to_string());
    let vitals = lookup_unit_vitals(state, &unit);
    let power = requested_power_values(state, &unit, &vitals);
    // Unmodified resource scaling is unmodeled, as in UnitPower/UnitPowerMax.
    state.push(Val::Num(power.max as f64 - power.current as f64));
    let power_type = requested_power_type(state);
    Ok(finish_power(state, &unit, power_type, 1))
}

fn unit_power_percent(state: &mut LuaState) -> LuaResult<u32> {
    let unit = val_to_string(state, stack_val(state, 1)).unwrap_or_else(|| "player".to_string());
    let vitals = lookup_unit_vitals(state, &unit);
    let power = requested_power_values(state, &unit, &vitals);
    let ratio = if power.max > 0 {
        power.current as f64 / power.max as f64
    } else {
        0.0
    };
    // Unmodified resource scaling remains unmodeled.
    let result = evaluate_unit_percent(state, ratio, 4)?;
    state.push(result);
    let power_type = requested_power_type(state);
    Ok(finish_power(state, &unit, power_type, 1))
}

fn evaluate_unit_percent(state: &mut LuaState, ratio: f64, curve_index: i32) -> LuaResult<Val> {
    let percent = ratio * 100.0;
    if !cfg!(any(
        feature = "retail-12-0-0",
        feature = "client-wowforever"
    )) {
        return Ok(Val::Num(percent));
    }
    let curve = stack_val(state, curve_index);
    if matches!(curve, Val::Nil) {
        return Ok(Val::Num(percent));
    }
    // Forever's normalized input is inferred from Dino's id/5 thresholds and
    // Blizzard CurveConstants.ScaleTo100, not native-verified. Retail retains
    // its existing 0..100 input policy; uncurved results stay 0..100 everywhere.
    let input = if cfg!(feature = "client-wowforever") {
        ratio
    } else {
        percent
    };
    crate::c_api::c_curve_util::evaluate_curve_value(state, curve, input)
}

fn requested_power_values(
    state: &LuaState,
    unit: &str,
    vitals: &UnitVitals,
) -> SecondaryPowerState {
    if !vitals.present {
        return SecondaryPowerState { current: 0, max: 0 };
    }
    let Some(requested) = requested_power_type(state) else {
        return SecondaryPowerState {
            current: vitals.power,
            max: vitals.power_max,
        };
    };
    if requested == vitals.power_type {
        return SecondaryPowerState {
            current: vitals.power,
            max: vitals.power_max,
        };
    }
    if names_player(state, unit)
        && is_secondary_power_type(requested)
        && let Some(power) = lookup_secondary_player_power(state, requested)
    {
        return power;
    }
    if is_secondary_power_type(requested) {
        return SecondaryPowerState {
            current: 0,
            max: secondary_power_max(requested),
        };
    }
    SecondaryPowerState {
        current: vitals.power,
        max: vitals.power_max,
    }
}

fn lookup_secondary_player_power(state: &LuaState, power_type: i32) -> Option<SecondaryPowerState> {
    let sim = borrow_state(state).expect("sim state should exist");
    sim.player.secondary_powers.get(&power_type).copied()
}

fn unit_power_type(state: &mut LuaState) -> LuaResult<u32> {
    let unit = val_to_string(state, stack_val(state, 1)).unwrap_or_else(|| "player".to_string());
    let vitals = lookup_unit_vitals(state, &unit);
    let power_type_name_val = create_string(state, &vitals.power_type_name);
    state.push(Val::Num(vitals.power_type as f64));
    state.push(power_type_name_val);
    Ok(2)
}

fn unit_power_bar_id(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    let id = {
        let unit =
            val_to_string(state, stack_val(state, 1)).unwrap_or_else(|| "player".to_string());
        crate::lua_api::globals::real::unit_power_bars::assigned_id(
            state,
            &unit.to_ascii_lowercase(),
            None,
        )?
        .unwrap_or_default()
    };
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    let id = 0;
    state.push(Val::Num(f64::from(id)));
    Ok(1)
}

fn unit_get_incoming_heals(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(finish_secret_returns(state, 1))
}

fn unit_get_total_absorbs(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(finish_secret_returns(state, 1))
}

fn unit_get_total_heal_absorbs(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(finish_secret_returns(state, 1))
}

fn unit_get_detailed_heal_prediction(state: &mut LuaState) -> LuaResult<u32> {
    let unit = val_to_string(state, stack_val(state, 1)).unwrap_or_else(|| "player".to_string());
    let calculator = stack_val(state, 3);
    let vitals = lookup_unit_vitals(state, &unit);
    let predicted_values = heal_prediction_values_table(state, &vitals)?;
    set_calculator_field(state, calculator, "_predictedValues", predicted_values)?;
    set_calculator_field(
        state,
        calculator,
        "_hasSecretValues",
        Val::Bool(cfg!(unit_secrecy_api)),
    )?;
    Ok(0)
}

fn heal_prediction_values_table(state: &mut LuaState, vitals: &UnitVitals) -> LuaResult<Val> {
    let mut table = RiluaTable::new();
    set_table_number(state, &mut table, "health", vitals.health as f64)?;
    set_table_number(state, &mut table, "healthMax", vitals.health_max as f64)?;
    set_table_number(state, &mut table, "totalDamageAbsorbs", 0.0)?;
    set_table_number(state, &mut table, "totalHealAbsorbs", 0.0)?;
    set_table_number(state, &mut table, "totalIncomingHeals", 0.0)?;
    set_table_number(state, &mut table, "totalIncomingHealsFromHealer", 0.0)?;
    Ok(Val::Table(state.gc.alloc_table(table)))
}

fn set_table_number(
    state: &mut LuaState,
    table: &mut RiluaTable,
    field: &str,
    value: f64,
) -> LuaResult<()> {
    let key = Val::Str(state.gc.intern_string(field.as_bytes()));
    table.raw_set(key, Val::Num(value), &state.gc.string_arena)
}

fn set_calculator_field(
    state: &mut LuaState,
    calculator: Val,
    field: &str,
    value: Val,
) -> LuaResult<()> {
    if !crate::c_api::luaobject::is_type(state, calculator, "UnitHealPredictionCalculator") {
        return Err(LuaError::Runtime(RuntimeError {
            message: "UnitHealPredictionCalculator expected".into(),
            level: 0,
            traceback: Vec::new(),
        }));
    }
    let key = Val::Str(state.gc.intern_string(field.as_bytes()));
    state.settable(calculator, key, value)
}

// ── Cast info readers ────────────────────────────────────────────────────────
//
// CastSpellByID / CastSpellByName are registered from
// `src/lua_api/globals/combat_verbs.rs` — they drive `SimState.casting`.

#[derive(Clone, Copy)]
enum CastSlot {
    Casting,
    Channeling,
}

struct CastInfoSnapshot {
    spell_name: String,
    spell_subtext: &'static str,
    icon_path: String,
    start_time: f64,
    end_time: f64,
    cast_id: u32,
    spell_id: u32,
    num_empower_stages: u32,
    delay_time: f64,
}

fn unit_casting_info(state: &mut LuaState) -> LuaResult<u32> {
    push_unit_cast_info(state, CastSlot::Casting)
}

fn unit_channel_info(state: &mut LuaState) -> LuaResult<u32> {
    push_unit_cast_info(state, CastSlot::Channeling)
}

fn push_unit_cast_info(state: &mut LuaState, slot: CastSlot) -> LuaResult<u32> {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath
        && !matches!(stack_val(state, 1), Val::Str(_))
    {
        let usage = match slot {
            CastSlot::Casting => "Usage: UnitCastingInfo(\"unit\")",
            CastSlot::Channeling => "Usage: UnitChannelInfo(\"unit\")",
        };
        return Err(rilua::runtime_error(usage));
    }
    let unit = val_to_string(state, stack_val(state, 1)).unwrap_or_default();
    if crate::lua_api::globals::unit_api::resolve_mouseover(&*borrow_state(state)?, &unit)
        != "player"
    {
        return Ok(0);
    }
    let Some(cast_info) = extract_cast_info(state, slot)? else {
        return Ok(0);
    };
    let count = match slot {
        CastSlot::Casting => push_cast_info(state, &cast_info),
        CastSlot::Channeling => push_channel_info(state, &cast_info),
    };
    if own_cast_is_secret(cast_info.spell_id) {
        return Ok(finish_secret_returns(state, count));
    }
    Ok(count)
}

/// A cast of the player is public, except of a spell that the client flags always secret.
#[cfg(modern_retail_api)]
pub(crate) fn own_cast_is_secret(spell_id: u32) -> bool {
    use crate::c_api::c_secrets::{ALWAYS_SECRET, classify_cast_secrecy};
    classify_cast_secrecy(spell_id) == ALWAYS_SECRET
}

#[cfg(not(modern_retail_api))]
pub(crate) fn own_cast_is_secret(_spell_id: u32) -> bool {
    false
}

fn extract_cast_info(state: &mut LuaState, slot: CastSlot) -> LuaResult<Option<CastInfoSnapshot>> {
    let sim = borrow_state(state)?;
    let source = match slot {
        CastSlot::Casting => sim.casting.as_ref(),
        CastSlot::Channeling => sim.channeling.as_ref(),
    };
    let Some(cast) = source else {
        return Ok(None);
    };
    if hides_ended_cast(slot) && sim.clock_elapsed().as_secs_f64() >= cast.end_time() {
        return Ok(None);
    }
    let Some(spell_subtext) = read_cast_subtext(cast) else {
        return Ok(None);
    };
    Ok(Some(CastInfoSnapshot {
        spell_name: cast.spell_name.clone(),
        spell_subtext,
        icon_path: cast.icon_path.clone(),
        start_time: cast.start_time,
        end_time: cast.end_time(),
        cast_id: cast.cast_id,
        spell_id: cast.spell_id,
        num_empower_stages: cast.empower_stage_count() as u32,
        delay_time: cast.delay_time,
    }))
}

fn is_classic_channel(slot: CastSlot) -> bool {
    matches!(slot, CastSlot::Channeling) && !crate::client_profile::ACTIVE.shares_retail_12_api()
}

/// The query gives nothing after the end time, also before the end event. VERIFIED for
/// Mists channels (clean room request 106), INFERRED for Era and Anniversary channels.
fn hides_ended_cast(slot: CastSlot) -> bool {
    is_classic_channel(slot)
        || crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath
}

/// The rank text, which only the 3.3.5 tuple has.
fn read_cast_subtext(cast: &crate::lua_api::game_data::CastingState) -> Option<&'static str> {
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        return Some("");
    }
    crate::lua_api::spellcast_events::spell_name_and_rank(cast.spell_id).map(|(_, rank)| rank)
}

/// The text of the cast bar. The CHANNELING global is VERIFIED for one branch of the Mists
/// client (clean room request 106) and INFERRED for the other Classic clients. Display
/// overrides are not modeled.
fn display_text(state: &mut LuaState, cast_info: &CastInfoSnapshot, slot: CastSlot) -> Val {
    if is_classic_channel(slot) {
        return crate::c_api::global_val(state, "CHANNELING");
    }
    create_string(state, &cast_info.spell_name)
}

fn push_common_cast_fields(state: &mut LuaState, cast_info: &CastInfoSnapshot, slot: CastSlot) {
    let spell_name_val = create_string(state, &cast_info.spell_name);
    let spell_name_display_val = display_text(state, cast_info, slot);
    let icon_path_val = create_string(state, &stored_path(&cast_info.icon_path));
    state.push(spell_name_val);
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        let rank = create_string(state, cast_info.spell_subtext);
        state.push(rank);
    }
    state.push(spell_name_display_val);
    state.push(icon_path_val);
    state.push(Val::Num(cast_info.start_time * 1000.0));
    state.push(Val::Num(cast_info.end_time * 1000.0));
    let is_trade_skill = crate::spell_lookup::has_flag(cast_info.spell_id, SpellFlag::TradeSpell);
    state.push(Val::Bool(is_trade_skill));
}

fn push_cast_info(state: &mut LuaState, cast_info: &CastInfoSnapshot) -> u32 {
    push_common_cast_fields(state, cast_info, CastSlot::Casting);
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        state.push(Val::Num(cast_info.cast_id as f64));
        state.push(Val::Bool(false));
        return 9;
    }
    let guid = crate::lua_api::spellcast_events::cast_guid(cast_info.cast_id);
    let guid = create_string(state, &guid);
    state.push(guid);
    state.push(Val::Bool(false));
    state.push(Val::Num(cast_info.spell_id as f64));
    state.push(Val::Num(cast_info.cast_id as f64));
    state.push(Val::Num(cast_info.delay_time * 1000.0));
    11
}

fn push_channel_info(state: &mut LuaState, cast_info: &CastInfoSnapshot) -> u32 {
    push_common_cast_fields(state, cast_info, CastSlot::Channeling);
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        state.push(Val::Bool(false));
        return 8;
    }
    state.push(Val::Bool(false));
    state.push(Val::Num(cast_info.spell_id as f64));
    state.push(Val::Bool(cast_info.num_empower_stages > 0));
    state.push(Val::Num(cast_info.num_empower_stages as f64));
    state.push(Val::Num(cast_info.cast_id as f64));
    11
}

// ── Registration ─────────────────────────────────────────────────────────────

/// Forever UnitDocumentation.lua declares the Retail blocks byte-identically.
#[cfg(modern_retail_api)]
fn register_unit_capacity_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "UnitHealthMissing", unit_health_missing)?;
    LuaApiMut::register_function(lua, "UnitHasPowerType", unit_has_power_type)?;
    LuaApiMut::register_function(lua, "UnitPowerMissing", unit_power_missing)
}

pub(super) fn register_spell_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    #[cfg(modern_retail_api)]
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        register_unit_capacity_globals(lua)?;
    }
    #[cfg(feature = "player-cast-durations")]
    crate::lua_api::channeling::register_queries(lua)?;
    LuaApiMut::register_function(lua, "UnitHealth", unit_health)?;
    LuaApiMut::register_function(lua, "UnitHealthMax", unit_health_max)?;
    LuaApiMut::register_function(lua, "UnitHealthPercent", unit_health_percent)?;
    LuaApiMut::register_function(lua, "UnitPower", unit_power)?;
    LuaApiMut::register_function(lua, "UnitPowerMax", unit_power_max)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    LuaApiMut::register_function(
        lua,
        "UnitPercentHealthFromGUID",
        unit_percent_health_from_guid,
    )?;
    LuaApiMut::register_function(lua, "UnitPowerPercent", unit_power_percent)?;
    LuaApiMut::register_function(lua, "UnitPowerBarID", unit_power_bar_id)?;
    LuaApiMut::register_function(lua, "UnitPowerType", unit_power_type)?;
    LuaApiMut::register_function(lua, "UnitGetIncomingHeals", unit_get_incoming_heals)?;
    LuaApiMut::register_function(lua, "UnitGetTotalAbsorbs", unit_get_total_absorbs)?;
    LuaApiMut::register_function(lua, "UnitGetTotalHealAbsorbs", unit_get_total_heal_absorbs)?;
    LuaApiMut::register_function(
        lua,
        "UnitGetDetailedHealPrediction",
        unit_get_detailed_heal_prediction,
    )?;
    LuaApiMut::register_function(lua, "UnitCastingInfo", unit_casting_info)?;
    LuaApiMut::register_function(lua, "UnitChannelInfo", unit_channel_info)?;
    LuaApiMut::register_function(
        lua,
        "PlayerGetTimerunningSeasonID",
        crate::c_api::c_spec::player_get_timerunning_season_id,
    )?;
    LuaApiMut::register_function(
        lua,
        "PlayerIsTimerunning",
        crate::c_api::c_spec::player_is_timerunning,
    )?;
    Ok(())
}
