//! `C_UnitAuras` probe surface backed by `SimState.player.buffs`.
//!
//! Every method walks the live aura list rather than a hard-coded
//! fixture, so admin-added buffs pushed via `admin_buffs::add_buff`
//! are findable by all three keys the Blizzard UI uses:
//!
//! - **index** (`GetAuraDataByIndex`, `GetBuffDataByIndex`,
//!   `GetDebuffDataByIndex`)
//! - **aura instance id** (`GetAuraDataByAuraInstanceID`)
//! - **spell name** (`GetAuraDataBySpellName`)
//!
//! Slot ids round-trip through `aura_instance_id` so the
//! `GetAuraSlots` → `GetAuraDataBySlot` handshake stays consistent
//! with the per-aura data returned by index / name queries.
//!
//! Registered after `stubs::register_all` so the `stub_nil`
//! registrations for the same methods are overwritten.
//!
//! NOTE: `GetAuraSlots` MUST NOT return an empty table as its first
//! value — `AuraUtil.ForEachAura` drives a `repeat ... until
//! token == nil` loop and treats any truthy first return as "more
//! slots available", spinning forever (see
//! docs/wiki/investigations/partyframe-tree.md).

#[cfg(feature = "aura-instance-enumeration")]
use crate::c_api::aura_filter::{
    AuraFilterContext, FilterTerm, FilterToken, aura_matches_terms, is_harmful_filter,
    parse_filter_terms,
};
use crate::c_api::unit_aura_access::{
    finish_aura_data, finish_spell_keyed_aura_data, require_unit_aura_access,
};
use crate::lua_api::game_data::{AuraIcon, AuraInfo};
#[cfg(not(feature = "retail-12-0-5"))]
use crate::lua_api::globals::font_strings_collection::colors::{
    debuff_type_color, make_rilua_color_table,
};
use crate::lua_api::globals::real::texture_result::texture_value;
use crate::lua_api::methods::{
    borrow_state, call_function_state, create_string, create_table, create_table_with_capacity,
    registry_get, registry_set, table_get, table_set, table_set_num,
};
use crate::lua_bridge::FromStack;
use crate::lua_bridge::stack_val;
use rilua::vm::closure::{Closure, RustClosure};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};

const AURA_DATA_HASH_FIELDS: usize = 23;
const AURA_FILTER_COUNT: usize = 4;
pub(crate) const BLOCKED_AURAS_REGISTRY_KEY: &str = "__wow_C_UnitAuras_blockedAuras";
const PROVIDER_SWITCHED_REGISTRY_KEY: &str = "__wow_C_UnitAuras_providerSwitched";

#[derive(Clone, Debug, Default)]
pub struct GroupBuffSettings {
    pub visual_alerts: Vec<GroupBuffAlert>,
    pub hidden_spell_ids: Vec<i32>,
}

#[derive(Clone, Debug)]
pub struct GroupBuffAlert {
    pub spell_id: i32,
    pub visual_value: i32,
}

pub fn register_all(state: &mut LuaState) {
    let ns = ensure_c_unit_auras(state);
    ensure_runtime_aura_state(state);
    install_c_unit_auras_methods(state, ns);
    install_legacy_aura_globals(state);
    install_aura_util_methods(state);
}

fn ensure_c_unit_auras(state: &mut LuaState) -> Val {
    ensure_global_table(state, "C_UnitAuras")
}

fn ensure_global_table(state: &mut LuaState, name: &str) -> Val {
    let global = Val::Table(state.global);
    match table_get(state, global, name) {
        ns @ Val::Table(_) => ns,
        _ => {
            let ns = create_table(state);
            table_set(state, global, name, ns);
            ns
        }
    }
}

fn install(state: &mut LuaState, ns: Val, name: &'static str, func: RustFn) {
    let closure = Closure::Rust(RustClosure::new(func, name));
    let closure_ref = state.gc.alloc_closure(closure);
    table_set(state, ns, name, Val::Function(closure_ref));
}

fn install_methods(state: &mut LuaState, ns: Val, methods: &[(&'static str, RustFn)]) {
    for (name, func) in methods {
        install(state, ns, name, *func);
    }
}

fn install_c_unit_auras_methods(state: &mut LuaState, ns: Val) {
    install_methods(
        state,
        ns,
        &[
            (
                "GetAuraDataByAuraInstanceID",
                get_aura_data_by_aura_instance_id,
            ),
            ("GetAuraDataBySpellName", get_aura_data_by_spell_name),
            ("GetUnitAuras", get_unit_auras),
            ("AddBlockedAura", add_blocked_aura),
            ("SwitchAuraDataProvider", switch_aura_data_provider),
            ("ResetAuraDataProvider", reset_aura_data_provider),
        ],
    );
    #[cfg(not(feature = "retail-12-0-5"))]
    install_methods(
        state,
        ns,
        &[
            ("GetAuraSlots", get_aura_slots),
            ("GetAuraDispelTypeColor", get_aura_dispel_type_color),
            ("GetAuraDataBySlot", get_aura_data_by_slot),
            ("GetAuraDataByIndex", get_aura_data_by_index),
            ("GetBuffDataByIndex", get_buff_data_by_index),
            ("GetDebuffDataByIndex", get_debuff_data_by_index),
        ],
    );
    // Retail 12.0.5 and Forever use the SpellIdentifier query in
    // c_unit_aura_spell_queries.rs (byte-identical UnitAuraDocumentation block).
    #[cfg(not(feature = "unit-aura-queries"))]
    install(
        state,
        ns,
        "GetPlayerAuraBySpellID",
        get_player_aura_by_spell_id,
    );
}

fn install_legacy_aura_globals(state: &mut LuaState) {
    let legacy_globals: &[(&'static str, RustFn)] = &[
        ("GetPlayerAuraBySpellID", get_player_aura_by_spell_id),
        ("UnitBuff", unit_buff),
        ("UnitDebuff", unit_debuff),
        ("UnitAura", unit_aura),
    ];
    install_methods(state, Val::Table(state.global), legacy_globals);
}

fn install_aura_util_methods(state: &mut LuaState) {
    let aura_util = ensure_global_table(state, "AuraUtil");
    ensure_aura_filters(state, aura_util);
    install_methods(
        state,
        aura_util,
        &[
            ("CreateFilterString", aura_util_create_filter_string),
            ("IsValidFilterString", aura_util_is_valid_filter_string),
            ("UnpackAuraData", aura_util_unpack_aura_data),
            ("ForEachAura", aura_util_for_each_aura),
            ("FindAura", aura_util_find_aura),
            ("FindAuraByName", aura_util_find_aura_by_name),
            (
                "GetAuraDataByAuraInstanceID",
                aura_util_get_aura_data_by_aura_instance_id,
            ),
            ("GetUnitAuras", get_unit_auras),
        ],
    );
}

fn aura_util_is_valid_filter_string(state: &mut LuaState) -> LuaResult<u32> {
    let filter = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let valid = !filter.is_empty()
        && filter.split('|').all(|token| {
            matches!(
                token.to_ascii_uppercase().as_str(),
                "HELPFUL" | "HARMFUL" | "RAID" | "INCLUDE_NAME_PLATE_ONLY" | "PLAYER"
            )
        });
    state.push(Val::Bool(valid));
    Ok(1)
}

fn ensure_aura_filters(state: &mut LuaState, aura_util: Val) {
    if matches!(table_get(state, aura_util, "AuraFilters"), Val::Table(_)) {
        return;
    }

    let filters = create_table_with_capacity(state, AURA_FILTER_COUNT);
    let helpful = create_string(state, "HELPFUL");
    let harmful = create_string(state, "HARMFUL");
    let raid = create_string(state, "RAID");
    let include_nameplate_only = create_string(state, "INCLUDE_NAME_PLATE_ONLY");
    table_set(state, filters, "Helpful", helpful);
    table_set(state, filters, "Harmful", harmful);
    table_set(state, filters, "Raid", raid);
    table_set(
        state,
        filters,
        "IncludeNameplateOnly",
        include_nameplate_only,
    );
    table_set(state, aura_util, "AuraFilters", filters);
}

fn ensure_runtime_aura_state(state: &mut LuaState) {
    if !matches!(
        registry_get(state, BLOCKED_AURAS_REGISTRY_KEY),
        Val::Table(_)
    ) {
        let blocked = create_table(state);
        registry_set(state, BLOCKED_AURAS_REGISTRY_KEY, blocked);
    }
    if matches!(
        registry_get(state, PROVIDER_SWITCHED_REGISTRY_KEY),
        Val::Nil
    ) {
        registry_set(state, PROVIDER_SWITCHED_REGISTRY_KEY, Val::Bool(false));
    }
}

// ── Filter handling ──────────────────────────────────────────────────────────

#[derive(Clone, Copy)]
pub(crate) enum AuraFilter {
    Helpful,
    Harmful,
    ExternalDefensive,
    /// Torghast anima powers. The sim has no MAW auras, so this variant
    /// matches nothing — preventing Blizzard_MawBuffs from showing outside
    /// Torghast when the player has any ordinary buff.
    Maw,
}

pub(crate) fn filter_from_str(filter: &str) -> AuraFilter {
    let upper = filter.to_uppercase();
    if upper.contains("MAW") {
        AuraFilter::Maw
    } else if upper.contains("EXTERNAL_DEFENSIVE") {
        AuraFilter::ExternalDefensive
    } else if upper.contains("HARMFUL") {
        AuraFilter::Harmful
    } else {
        AuraFilter::Helpful
    }
}

/// Collection polarity for parsed filter components, honoring negation.
#[cfg(feature = "aura-instance-enumeration")]
fn filter_from_terms(terms: &[FilterTerm]) -> AuraFilter {
    let has = |token: FilterToken| {
        terms
            .iter()
            .any(|term| term.token == token && !term.negated)
    };
    if has(FilterToken::Maw) {
        AuraFilter::Maw
    } else if has(FilterToken::ExternalDefensive) {
        AuraFilter::ExternalDefensive
    } else if is_harmful_filter(terms) {
        AuraFilter::Harmful
    } else {
        AuraFilter::Helpful
    }
}

fn aura_matches_filter(aura: &AuraInfo, filter: AuraFilter) -> bool {
    match filter {
        AuraFilter::Helpful => aura.is_helpful,
        AuraFilter::Harmful => !aura.is_helpful,
        AuraFilter::ExternalDefensive => false,
        AuraFilter::Maw => false,
    }
}

#[cfg(any(feature = "retail-12-0-5", feature = "aura-containers"))]
pub(crate) fn aura_matches_filter_string(
    aura: &AuraInfo,
    filter: &str,
    context: &AuraFilterContext,
) -> bool {
    aura_matches_terms(aura, &parse_filter_terms(filter), context)
}

pub(crate) fn target_fixture_auras() -> Vec<AuraInfo> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if ACTIVE == ClientProfile::WowForever {
        return forever_target_auras();
    }
    vec![
        target_fixture_aura("Weakened Armor", 113746, 136039, 15.0, 1, None, 1),
        target_fixture_aura("Expose Weakness", 53338, 132090, 12.0, 2, Some("Magic"), 2),
    ]
}

fn forever_target_auras() -> Vec<AuraInfo> {
    let debuffs = crate::lua_api::game_data::forever_target_debuffs();
    let aura = |(debuff, instance)| {
        let (name, spell_id, icon, duration, dispel_type) = debuff;
        target_fixture_aura(name, spell_id, icon, duration, 1, dispel_type, instance)
    };
    debuffs.into_iter().zip(1..).map(aura).collect()
}

fn target_fixture_aura(
    name: &str,
    spell_id: i32,
    icon: i32,
    duration: f64,
    applications: i32,
    dispel_type: Option<&str>,
    aura_instance_id: i32,
) -> AuraInfo {
    AuraInfo {
        name: name.to_string(),
        spell_id,
        icon: crate::lua_api::game_data::AuraIcon::FileId(icon),
        duration,
        expiration_time: duration,
        applications,
        source_unit: "target".to_string(),
        is_helpful: false,
        is_raid: false,
        is_nameplate_only: false,
        is_stealable: false,
        can_apply_aura: false,
        is_from_player_or_player_pet: false,
        dispel_type: dispel_type.map(str::to_string),
        aura_instance_id,
    }
}

fn collect_unit_auras(state: &mut LuaState, unit: &str, filter: AuraFilter) -> Vec<AuraInfo> {
    let Ok(sim) = borrow_state(state) else {
        return Vec::new();
    };
    let token = super::unit_misc::normalize_unit_token(unit);
    let unit = super::unit_api::resolve_mouseover(&sim, token.as_ref());
    if !super::group_queries::unit_exists_in_state(&sim, unit) {
        return Vec::new();
    }
    let auras = collect_existing_unit_auras(&sim, unit, filter);
    #[cfg(feature = "retail-12-0-7")]
    let auras = classify_vehicle_auras(auras, &sim.player_controlled_vehicle_sources);
    auras
}

fn collect_existing_unit_auras(
    sim: &crate::lua_api::state::SimState,
    unit: &str,
    filter: AuraFilter,
) -> Vec<AuraInfo> {
    use super::unit_api::{parse_party_index, parse_raid_index};
    let party_index = parse_party_index(unit);
    let is_roster_token = party_index.is_some() || parse_raid_index(unit).is_some();
    if unit == "player" || (is_roster_token && roster_token_is_player(sim, unit)) {
        return matching_auras(&sim.player.buffs, filter);
    }
    if let Some(index) = party_index {
        return party_member_auras(sim, index, filter);
    }
    if unit == "target" {
        return target_unit_auras(sim, filter);
    }
    Vec::new()
}

fn roster_token_is_player(sim: &crate::lua_api::state::SimState, unit: &str) -> bool {
    use super::unit_misc::existing_guid_for_unit;
    let Some(guid) = existing_guid_for_unit(sim, unit) else {
        return false;
    };
    existing_guid_for_unit(sim, "player").as_deref() == Some(guid.as_str())
}

fn matching_auras(auras: &[AuraInfo], filter: AuraFilter) -> Vec<AuraInfo> {
    auras
        .iter()
        .filter(|aura| aura_matches_filter(aura, filter))
        .cloned()
        .collect()
}

/// Party members store helpful and harmful auras in separate lists.
fn party_member_auras(
    sim: &crate::lua_api::state::SimState,
    index: usize,
    filter: AuraFilter,
) -> Vec<AuraInfo> {
    let Some(member) = sim.party_members.get(index) else {
        return Vec::new();
    };
    match filter {
        AuraFilter::Helpful => member.buffs.clone(),
        AuraFilter::Harmful => member.debuffs.clone(),
        AuraFilter::ExternalDefensive | AuraFilter::Maw => Vec::new(),
    }
}

/// The `target` token names the selected unit, so its auras follow that unit's
/// own state: the player's lists when the player is targeted, a grouped
/// member's stored lists for a member target, and the stored target aura state
/// (the hostile-target projection) otherwise.
fn target_unit_auras(sim: &crate::lua_api::state::SimState, filter: AuraFilter) -> Vec<AuraInfo> {
    let Some(target) = sim.current_target.as_ref() else {
        return Vec::new();
    };
    if target.guid == crate::lua_api::state::SEEDED_LOCAL_CHARACTER_GUID {
        return matching_auras(&sim.player.buffs, filter);
    }
    if let Some(index) = party_index_for_guid(sim, &target.guid) {
        return party_member_auras(sim, index, filter);
    }
    matching_auras(&sim.target_auras, filter)
}

fn party_index_for_guid(sim: &crate::lua_api::state::SimState, guid: &str) -> Option<usize> {
    (0..sim.party_members.len())
        .find(|&index| crate::lua_api::globals::unit_misc::party_guid_for_index(index) == guid)
}

/// INFERRED token identity and live ownership timing; never mutates stored AuraInfo.
#[cfg(feature = "retail-12-0-7")]
fn classify_vehicle_auras(
    auras: Vec<AuraInfo>,
    controlled_sources: &std::collections::HashSet<String>,
) -> Vec<AuraInfo> {
    auras
        .into_iter()
        .map(|mut aura| {
            let controlled_vehicle = controlled_sources.contains(&aura.source_unit);
            aura.is_from_player_or_player_pet |= controlled_vehicle;
            aura
        })
        .collect()
}

fn blocked_aura_key(unit: &str, aura_instance_id: i32) -> String {
    format!("{unit}:{aura_instance_id}")
}

fn is_blocked_aura(state: &mut LuaState, unit: &str, aura_instance_id: i32) -> bool {
    let blocked = registry_get(state, BLOCKED_AURAS_REGISTRY_KEY);
    matches!(
        table_get(state, blocked, &blocked_aura_key(unit, aura_instance_id)),
        Val::Bool(true)
    )
}

/// Every helpful and harmful aura on `unit`, including display-blocked ones.
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub(crate) fn collect_all_unit_auras(state: &mut LuaState, unit: &str) -> Vec<AuraInfo> {
    all_unit_auras(state, unit)
}

pub(crate) fn collect_visible_unit_auras(
    state: &mut LuaState,
    unit: &str,
    filter: AuraFilter,
) -> Vec<AuraInfo> {
    collect_unit_auras(state, unit, filter)
        .into_iter()
        .filter(|a| !is_blocked_aura(state, unit, a.aura_instance_id))
        .collect()
}

#[cfg(feature = "aura-instance-enumeration")]
pub(crate) fn collect_filtered_unit_auras(
    state: &mut LuaState,
    unit: &str,
    filter: &str,
) -> Vec<AuraInfo> {
    let terms = parse_filter_terms(filter);
    let context = AuraFilterContext::for_unit(state, unit);
    collect_visible_unit_auras(state, unit, filter_from_terms(&terms))
        .into_iter()
        .filter(|aura| aura_matches_terms(aura, &terms, &context))
        .collect()
}

fn provider_switched(state: &mut LuaState) -> bool {
    matches!(
        registry_get(state, PROVIDER_SWITCHED_REGISTRY_KEY),
        Val::Bool(true)
    )
}

// ── GetAuraSlots ─────────────────────────────────────────────────────────────
//
// Signature:
//   (continuationToken, slot1, slot2, ...) = GetAuraSlots(unit, filter, batchSize, token)
//
// Slot IDs map 1:1 to `aura_instance_id` so `GetAuraDataBySlot(slot)`
// is equivalent to `GetAuraDataByAuraInstanceID(slot)`.
#[cfg(not(feature = "retail-12-0-5"))]
fn get_aura_slots(state: &mut LuaState) -> LuaResult<u32> {
    let unit: String = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let filter_str: String = Option::<String>::from_stack(state, 2)?.unwrap_or_default();
    let token = Option::<f64>::from_stack(state, 4)?;

    // Second call after we already produced our slots — terminate.
    if token.is_some() {
        return Ok(0);
    }

    let auras = collect_visible_unit_auras(state, &unit, filter_from_str(&filter_str));

    // continuationToken = nil (done after this batch)
    state.push(Val::Nil);
    for aura in &auras {
        state.push(Val::Num(aura.aura_instance_id as f64));
    }
    Ok(auras.len() as u32 + 1)
}

// ── GetAuraDataBySlot ────────────────────────────────────────────────────────
#[cfg(not(feature = "retail-12-0-5"))]
fn get_aura_data_by_slot(state: &mut LuaState) -> LuaResult<u32> {
    let unit: String = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let slot = Option::<f64>::from_stack(state, 2)?.unwrap_or_default() as i32;
    push_aura_by_instance_id(state, &unit, slot)?;
    Ok(1)
}

// ── GetAuraDataByIndex ───────────────────────────────────────────────────────
//
// `(unit, index, filter)` — filter decides whether the index addresses a buff
// or a debuff list. 1-based index into the filtered list.
#[cfg(not(feature = "retail-12-0-5"))]
fn get_aura_data_by_index(state: &mut LuaState) -> LuaResult<u32> {
    let unit: String = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let index = Option::<f64>::from_stack(state, 2)?.unwrap_or_default() as i32;
    let filter_str = Option::<String>::from_stack(state, 3)?.unwrap_or_default();
    push_aura_at_filtered_index(state, &unit, filter_from_str(&filter_str), index)?;
    Ok(1)
}

fn get_unit_auras(state: &mut LuaState) -> LuaResult<u32> {
    require_unit_aura_access(state, "C_UnitAuras.GetUnitAuras")?;
    let unit: String = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let filter_str = Option::<String>::from_stack(state, 2)?.unwrap_or_default();
    let auras = collect_visible_unit_auras(state, &unit, filter_from_str(&filter_str));
    let table = create_table(state);

    if let Val::Table(table_ref) = table {
        for (index, aura) in auras.into_iter().enumerate() {
            let aura_table = build_aura_table(state, &aura, &unit);
            let aura_table = finish_aura_data(state, aura_table)?;
            table_set_num(state, table_ref, (index + 1) as f64, aura_table);
        }
    }

    state.push(table);
    Ok(1)
}

fn get_aura_data_by_aura_instance_id(state: &mut LuaState) -> LuaResult<u32> {
    require_unit_aura_access(state, "C_UnitAuras.GetAuraDataByAuraInstanceID")?;
    let unit: String = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let aura_id = Option::<f64>::from_stack(state, 2)?.unwrap_or_default() as i32;
    push_aura_by_instance_id(state, &unit, aura_id)?;
    Ok(1)
}

fn get_aura_data_by_spell_name(state: &mut LuaState) -> LuaResult<u32> {
    let unit: String = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let name = Option::<String>::from_stack(state, 2)?.unwrap_or_default();
    if crate::c_api::unit_aura_access::auras_restricted(state)?
        && !rilua::api::state_is_secure(state)
    {
        let spell_id = crate::c_api::c_spell::read_spell_identifier_at(state, 2)?
            .ok_or_else(|| rilua::runtime_error("spell-name resolution is not modeled"))?;
        if crate::c_api::unit_aura_access::reject_spell_keyed_lookup(state, spell_id)? {
            return Ok(0);
        }
    }
    let found = collect_unit_auras(state, &unit, AuraFilter::Helpful)
        .into_iter()
        .chain(collect_unit_auras(state, &unit, AuraFilter::Harmful))
        .find(|a| a.name == name);
    push_spell_keyed_aura(state, found.as_ref(), &unit)?;
    Ok(1)
}

#[cfg(not(feature = "retail-12-0-5"))]
fn get_buff_data_by_index(state: &mut LuaState) -> LuaResult<u32> {
    let unit: String = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let index = Option::<f64>::from_stack(state, 2)?.unwrap_or_default() as i32;
    push_aura_at_filtered_index(state, &unit, AuraFilter::Helpful, index)?;
    Ok(1)
}

#[cfg(not(feature = "retail-12-0-5"))]
fn get_debuff_data_by_index(state: &mut LuaState) -> LuaResult<u32> {
    let unit: String = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let index = Option::<f64>::from_stack(state, 2)?.unwrap_or_default() as i32;
    push_aura_at_filtered_index(state, &unit, AuraFilter::Harmful, index)?;
    Ok(1)
}

#[cfg(not(feature = "retail-12-0-5"))]
fn get_aura_dispel_type_color(state: &mut LuaState) -> LuaResult<u32> {
    let unit: String = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let aura_id = Option::<f64>::from_stack(state, 2)?.unwrap_or_default() as i32;
    let color = find_aura_by_instance_id(state, &unit, aura_id)
        .and_then(|aura| aura.dispel_type)
        .and_then(|dispel_type| debuff_type_color(&dispel_type))
        .unwrap_or((1.0, 1.0, 1.0, 0.0));
    let color = make_rilua_color_table(state, color.0, color.1, color.2, color.3)?;
    state.push(color);
    Ok(1)
}

fn get_player_aura_by_spell_id(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = Option::<f64>::from_stack(state, 1)?.unwrap_or_default() as i32;
    let found = collect_unit_auras(state, "player", AuraFilter::Helpful)
        .into_iter()
        .find(|a| a.spell_id == spell_id);
    push_spell_keyed_aura(state, found.as_ref(), "player")?;
    Ok(1)
}

fn push_spell_keyed_aura(
    state: &mut LuaState,
    aura: Option<&AuraInfo>,
    unit: &str,
) -> LuaResult<()> {
    let result = match aura {
        Some(aura) => {
            let table = build_aura_table(state, aura, unit);
            finish_spell_keyed_aura_data(state, aura.spell_id, table)?
        }
        None => Val::Nil,
    };
    state.push(result);
    Ok(())
}

// ── Aura lookup helpers ──────────────────────────────────────────────────────

/// Unblocked lookup over existing stores/fixtures, returning the established DTO.
#[cfg(feature = "unit-aura-queries")]
pub(crate) fn push_aura_by_spell_id(
    state: &mut LuaState,
    unit: &str,
    spell_id: u32,
    include_harmful: bool,
) -> LuaResult<()> {
    let matches_spell = |aura: &AuraInfo| i64::from(aura.spell_id) == i64::from(spell_id);
    let mut found = collect_unit_auras(state, unit, AuraFilter::Helpful)
        .into_iter()
        .find(matches_spell);
    if found.is_none() && include_harmful {
        found = collect_unit_auras(state, unit, AuraFilter::Harmful)
            .into_iter()
            .find(matches_spell);
    }
    push_spell_keyed_aura(state, found.as_ref(), unit)
}

pub(crate) fn push_aura_by_instance_id(
    state: &mut LuaState,
    unit: &str,
    aura_instance_id: i32,
) -> LuaResult<()> {
    let found = find_aura_by_instance_id(state, unit, aura_instance_id);
    push_aura_data(state, found.as_ref(), unit)
}

fn push_aura_data(state: &mut LuaState, aura: Option<&AuraInfo>, unit: &str) -> LuaResult<()> {
    let result = match aura {
        Some(aura) => {
            let table = build_aura_table(state, aura, unit);
            finish_aura_data(state, table)?
        }
        None => Val::Nil,
    };
    state.push(result);
    Ok(())
}

pub(crate) fn find_aura_by_instance_id(
    state: &mut LuaState,
    unit: &str,
    aura_instance_id: i32,
) -> Option<AuraInfo> {
    collect_unit_auras(state, unit, AuraFilter::Helpful)
        .into_iter()
        .chain(collect_unit_auras(state, unit, AuraFilter::Harmful))
        .find(|a| a.aura_instance_id == aura_instance_id)
}

pub(crate) fn push_aura_at_filtered_index(
    state: &mut LuaState,
    unit: &str,
    filter: AuraFilter,
    index: i32,
) -> LuaResult<()> {
    let auras = collect_visible_unit_auras(state, unit, filter);
    push_aura_at_index(state, &auras, unit, index)
}

fn push_aura_at_index(
    state: &mut LuaState,
    auras: &[AuraInfo],
    unit: &str,
    index: i32,
) -> LuaResult<()> {
    let aura = index
        .checked_sub(1)
        .and_then(|i| usize::try_from(i).ok())
        .and_then(|i| auras.get(i));
    push_aura_data(state, aura, unit)
}

fn add_blocked_aura(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let aura_instance_id = Option::<f64>::from_stack(state, 2)?.unwrap_or_default() as i32;
    ensure_runtime_aura_state(state);
    let blocked = registry_get(state, BLOCKED_AURAS_REGISTRY_KEY);
    table_set(
        state,
        blocked,
        &blocked_aura_key(&unit, aura_instance_id),
        Val::Bool(true),
    );
    Ok(0)
}

fn switch_aura_data_provider(state: &mut LuaState) -> LuaResult<u32> {
    ensure_runtime_aura_state(state);
    registry_set(state, PROVIDER_SWITCHED_REGISTRY_KEY, Val::Bool(true));
    Ok(0)
}

fn reset_aura_data_provider(state: &mut LuaState) -> LuaResult<u32> {
    ensure_runtime_aura_state(state);
    registry_set(state, PROVIDER_SWITCHED_REGISTRY_KEY, Val::Bool(false));
    Ok(0)
}

fn legacy_aura_usage(name: &str) -> rilua::LuaError {
    rilua::runtime_error(format!("Usage: {name}(\"unit\", index [, \"filter\"])"))
}

fn read_wrath_aura_arguments(
    state: &LuaState,
    name: &str,
) -> LuaResult<(String, f64, Vec<String>)> {
    let unit = String::from_stack(state, 1).map_err(|_| legacy_aura_usage(name))?;
    let index = match stack_val(state, 2) {
        Val::Num(index) => index,
        Val::Str(_) => String::from_stack(state, 2)
            .map_err(|_| legacy_aura_usage(name))?
            .trim()
            .parse::<f64>()
            .map_err(|_| legacy_aura_usage(name))?,
        _ => return Err(legacy_aura_usage(name)),
    };
    let filter = Option::<String>::from_stack(state, 3)
        .map_err(|_| legacy_aura_usage(name))?
        .unwrap_or_default();
    let filters = filter
        .split([' ', '|'])
        .map(str::to_ascii_uppercase)
        .collect();
    Ok((unit, index, filters))
}

fn matches_wrath_supplied_aura_flags(aura: &AuraInfo, filters: &[String]) -> bool {
    // INFERRED: map qualifiers to the model's explicit classifications.
    // CANCELABLE/NOT_CANCELABLE have no backing facts; matching remains a gap.
    let player_matches =
        !filters.iter().any(|filter| filter == "PLAYER") || aura.is_from_player_or_player_pet;
    let raid_matches = !filters.iter().any(|filter| filter == "RAID") || aura.is_raid;
    player_matches && raid_matches
}

fn query_wrath_legacy_aura(
    state: &mut LuaState,
    forced_filter: Option<AuraFilter>,
    name: &str,
) -> LuaResult<u32> {
    let (unit, index, filters) = read_wrath_aura_arguments(state, name)?;
    let harmful = filters.iter().any(|filter| filter == "HARMFUL");
    let default_filter = if harmful {
        AuraFilter::Harmful
    } else {
        AuraFilter::Helpful
    };
    let filter = forced_filter.unwrap_or(default_filter);
    let aura = if index >= 1.0 {
        collect_visible_unit_auras(state, &unit, filter)
            .into_iter()
            .filter(|aura| matches_wrath_supplied_aura_flags(aura, &filters))
            .nth(index as usize - 1)
    } else {
        None
    };
    Ok(push_legacy_aura_result(state, aura.as_ref(), &unit))
}

fn unit_buff(state: &mut LuaState) -> LuaResult<u32> {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        return query_wrath_legacy_aura(state, Some(AuraFilter::Helpful), "UnitBuff");
    }
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let index = Option::<f64>::from_stack(state, 2)?.unwrap_or_default() as i32;
    let aura = collect_visible_unit_auras(state, &unit, AuraFilter::Helpful)
        .into_iter()
        .nth(index.saturating_sub(1) as usize);
    Ok(push_legacy_aura_result(state, aura.as_ref(), &unit))
}

fn unit_debuff(state: &mut LuaState) -> LuaResult<u32> {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        return query_wrath_legacy_aura(state, Some(AuraFilter::Harmful), "UnitDebuff");
    }
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let index = Option::<f64>::from_stack(state, 2)?.unwrap_or_default() as i32;
    let aura = collect_visible_unit_auras(state, &unit, AuraFilter::Harmful)
        .into_iter()
        .nth(index.saturating_sub(1) as usize);
    Ok(push_legacy_aura_result(state, aura.as_ref(), &unit))
}

fn unit_aura(state: &mut LuaState) -> LuaResult<u32> {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        return query_wrath_legacy_aura(state, None, "UnitAura");
    }
    // INFERRED AllowedWhenUntainted for this undeclared legacy global.
    #[cfg(feature = "retail-12-0-7")]
    let unit = crate::lua_api::unsupported_unit_inputs::authenticate_unit_arguments(state)?;
    #[cfg(not(feature = "retail-12-0-7"))]
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let index = Option::<f64>::from_stack(state, 2)?.unwrap_or_default() as i32;
    let filter_str = Option::<String>::from_stack(state, 3)?.unwrap_or_default();
    #[cfg(feature = "retail-12-0-7")]
    if crate::lua_api::unsupported_unit_inputs::is_unsupported(state, &unit)? {
        state.push(Val::Nil);
        return Ok(1);
    }
    let aura = collect_visible_unit_auras(state, &unit, filter_from_str(&filter_str))
        .into_iter()
        .nth(index.saturating_sub(1) as usize);
    Ok(push_legacy_aura_result(state, aura.as_ref(), &unit))
}

fn aura_util_create_filter_string(state: &mut LuaState) -> LuaResult<u32> {
    let args = state.top.saturating_sub(state.base);
    let mut filters = Vec::new();

    for index in 1..=args {
        let Val::Str(value_ref) = stack_val(state, index as i32) else {
            continue;
        };
        let Some(value) = state.gc.string_arena.get(value_ref) else {
            continue;
        };
        if !value.data().is_empty() {
            filters.push(value.data().to_vec());
        }
    }

    let joined = filters.join(b"|".as_slice());
    let lua_string = state.gc.intern_string(&joined);
    state.push(Val::Str(lua_string));
    Ok(1)
}

fn aura_util_unpack_aura_data(state: &mut LuaState) -> LuaResult<u32> {
    Ok(push_legacy_aura_tuple(state, stack_val(state, 1)))
}

fn aura_util_for_each_aura(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let filter_str = Option::<String>::from_stack(state, 2)?.unwrap_or_default();
    let max_count = Option::<f64>::from_stack(state, 3)?.map(|n| n.max(0.0) as usize);
    let callback = Val::from_stack(state, 4)?;
    let Val::Function(_) = callback else {
        return Ok(0);
    };

    for (seen, aura) in collect_visible_unit_auras(state, &unit, filter_from_str(&filter_str))
        .into_iter()
        .enumerate()
    {
        if max_count.is_some_and(|limit| seen >= limit) {
            break;
        }
        let aura_table = build_aura_table(state, &aura, &unit);
        let result = call_function_state(state, callback, &[aura_table])?;
        if is_truthy(result) {
            break;
        }
    }

    Ok(0)
}

fn aura_util_find_aura(state: &mut LuaState) -> LuaResult<u32> {
    let predicate = Val::from_stack(state, 1)?;
    let unit = Option::<String>::from_stack(state, 2)?.unwrap_or_default();
    let filter_str = Option::<String>::from_stack(state, 3)?.unwrap_or_default();
    let max_count = Option::<f64>::from_stack(state, 4)?.map(|n| n.max(0.0) as usize);
    let Val::Function(_) = predicate else {
        state.push(Val::Nil);
        return Ok(1);
    };

    for (seen, aura) in collect_visible_unit_auras(state, &unit, filter_from_str(&filter_str))
        .into_iter()
        .enumerate()
    {
        if max_count.is_some_and(|limit| seen >= limit) {
            break;
        }
        let aura_table = build_aura_table(state, &aura, &unit);
        // The predicate can drop the aura and collect garbage: the Lua stack keeps it.
        let saved_top = state.top;
        state.push(aura_table);
        if is_truthy(call_function_state(state, predicate, &[aura_table])?) {
            return Ok(1);
        }
        state.top = saved_top;
    }

    state.push(Val::Nil);
    Ok(1)
}

fn aura_util_find_aura_by_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let unit = Option::<String>::from_stack(state, 2)?.unwrap_or_default();
    let filter_str = Option::<String>::from_stack(state, 3)?.unwrap_or_default();
    let found = collect_visible_unit_auras(state, &unit, filter_from_str(&filter_str))
        .into_iter()
        .find(|aura| aura.name == name);
    match found {
        Some(aura) => {
            let table = build_aura_table(state, &aura, &unit);
            state.push(table);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn aura_util_get_aura_data_by_aura_instance_id(state: &mut LuaState) -> LuaResult<u32> {
    if provider_switched(state) {
        state.push(Val::Nil);
        return Ok(1);
    }
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let aura_id = Option::<f64>::from_stack(state, 2)?.unwrap_or_default() as i32;
    push_aura_by_instance_id(state, &unit, aura_id)?;
    Ok(1)
}

fn push_legacy_aura_result(state: &mut LuaState, aura: Option<&AuraInfo>, unit: &str) -> u32 {
    match aura {
        Some(aura) => {
            let aura_table = build_aura_table(state, aura, unit);
            if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
                write_wrath_legacy_aura_fields(state, aura_table, aura, unit);
            }
            push_legacy_aura_tuple(state, aura_table)
        }
        None if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath => 0,
        None => {
            state.push(Val::Nil);
            1
        }
    }
}

fn write_wrath_legacy_aura_fields(state: &mut LuaState, table: Val, aura: &AuraInfo, unit: &str) {
    let party_fallback = super::unit_api::parse_party_index(unit).is_some();
    let icon = match &aura.icon {
        AuraIcon::Path(path) => create_string(state, path),
        AuraIcon::FileId(file_id) => texture_value(state, *file_id as u32),
    };
    // INFERRED: an aura absent from the shared catalog has unspecified rank metadata.
    let rank_text =
        crate::spells::get_spell(aura.spell_id as u32).map_or("", |spell| spell.subtext);
    let rank = create_string(state, rank_text);
    let count = if party_fallback { 1 } else { aura.applications };
    table_set(state, table, "icon", icon);
    table_set(state, table, "rank", rank);
    table_set(state, table, "applications", Val::Num(count as f64));
    write_wrath_legacy_aura_timing(state, table, aura, party_fallback);
    write_wrath_legacy_aura_origin(state, table, aura, party_fallback);
}

fn write_wrath_legacy_aura_timing(
    state: &mut LuaState,
    table: Val,
    aura: &AuraInfo,
    party_fallback: bool,
) {
    let duration = if party_fallback || aura.duration <= 0.0 {
        0.0
    } else {
        aura.duration
    };
    let expiration = if duration > 0.0 {
        aura.expiration_time
    } else {
        0.0
    };
    table_set(state, table, "duration", Val::Num(duration));
    table_set(state, table, "expirationTime", Val::Num(expiration));
}

fn write_wrath_legacy_aura_origin(
    state: &mut LuaState,
    table: Val,
    aura: &AuraInfo,
    party_fallback: bool,
) {
    // Keep the source projection written by `write_aura_identity` (R88h269:
    // resolved from the aura's recorded source, so a pet source stays "pet"
    // on the player). An empty stored source still reports nil (unmodeled
    // caster), matching the Wrath tuple contract.
    let source = if party_fallback || aura.source_unit.is_empty() {
        Val::Nil
    } else {
        table_get(state, table, "sourceUnit")
    };
    let stealable = if !party_fallback && aura.is_stealable {
        Val::Num(1.0)
    } else {
        Val::Nil
    };
    table_set(state, table, "sourceUnit", source);
    table_set(state, table, "isStealable", stealable);
}

fn push_legacy_aura_tuple(state: &mut LuaState, aura: Val) -> u32 {
    let Val::Table(_) = aura else {
        state.push(Val::Nil);
        return 1;
    };

    let name = table_get(state, aura, "name");
    let icon = table_get(state, aura, "icon");
    let applications = table_get(state, aura, "applications");
    let dispel_name = table_get(state, aura, "dispelName");
    let duration = table_get(state, aura, "duration");
    let expiration_time = table_get(state, aura, "expirationTime");
    let source_unit = table_get(state, aura, "sourceUnit");
    let is_stealable = table_get(state, aura, "isStealable");
    let spell_id = table_get(state, aura, "spellId");

    state.push(name);
    #[cfg(feature = "client-wrath")]
    {
        let rank = table_get(state, aura, "rank");
        state.push(rank);
    }
    state.push(icon);
    state.push(applications);
    state.push(dispel_name);
    state.push(duration);
    state.push(expiration_time);
    state.push(source_unit);
    state.push(is_stealable);
    #[cfg(feature = "client-wrath")]
    crate::lua_api::workarounds::wrath_startup_defaults::push_unmodeled_aura_consolidation(state);
    #[cfg(not(feature = "client-wrath"))]
    state.push(Val::Nil);
    state.push(spell_id);
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        11
    } else {
        10
    }
}

fn is_truthy(value: Val) -> bool {
    !matches!(value, Val::Nil | Val::Bool(false))
}

// ── UNIT_AURA payload ────────────────────────────────────────────────────────

/// Whether the pinned documentation for `profile` declares the
/// `UnitAuraUpdateInfo` payload on `UNIT_AURA`.
///
/// Retail, PTR and Forever declare it at
/// `Blizzard_APIDocumentationGenerated/UnitConstantsDocumentation.lua:56-64`;
/// Mists, Era and Anniversary declare it at `:32-40` of the same file. Wrath
/// publishes no generated documentation for this event, so it keeps the
/// existing `isFullUpdate`-only payload.
fn declares_unit_aura_update_info(profile: crate::client_profile::ClientProfile) -> bool {
    use crate::client_profile::ClientProfile;
    matches!(
        profile,
        ClientProfile::Retail
            | ClientProfile::Ptr
            | ClientProfile::WowForever
            | ClientProfile::Mists
            | ClientProfile::Era
            | ClientProfile::Anniversary
    )
}

/// Native `UnitAuraUpdateInfo` for a full update of `unit`.
///
/// `isFullUpdate` is non-nilable; the change lists are nilable, so a full
/// update lists every current aura in `addedAuras` and omits the other lists.
pub(crate) fn full_update_info(state: &mut LuaState, unit: &str) -> Val {
    let info = create_table(state);
    table_set(state, info, "isFullUpdate", Val::Bool(true));
    if !declares_unit_aura_update_info(crate::client_profile::ACTIVE) {
        return info;
    }
    let auras = all_unit_auras(state, unit);
    let added = create_table(state);
    if let Val::Table(added_ref) = added {
        for (index, aura) in auras.iter().enumerate() {
            let aura_data = build_aura_table(state, aura, unit);
            table_set_num(state, added_ref, (index + 1) as f64, aura_data);
        }
    }
    table_set(state, info, "addedAuras", added);
    info
}

/// Native `UnitAuraUpdateInfo` for an incremental removal.
pub(crate) fn removal_info(state: &mut LuaState, instance_ids: &[i32]) -> Val {
    let info = create_table(state);
    table_set(state, info, "isFullUpdate", Val::Bool(false));
    if !declares_unit_aura_update_info(crate::client_profile::ACTIVE) {
        return info;
    }
    let removed = create_table(state);
    if let Val::Table(removed_ref) = removed {
        for (index, instance_id) in instance_ids.iter().enumerate() {
            table_set_num(
                state,
                removed_ref,
                (index + 1) as f64,
                Val::Num(f64::from(*instance_id)),
            );
        }
    }
    table_set(state, info, "removedAuraInstanceIDs", removed);
    info
}

/// R88h156: removal before HUD refresh is modeled; native timing is UNKNOWN.
#[cfg(feature = "client-wowforever")]
pub(crate) fn expire_player_auras(state: &mut LuaState) -> LuaResult<()> {
    let removed = super::real::shapeshift::change_form(state, |sim| {
        let now = sim.clock_elapsed().as_secs_f64();
        let auras = &mut sim.player.buffs;
        auras.retain(|aura| aura.expiration_time <= 0.0 || aura.expiration_time > now);
        sim.follow_form_buffs();
    })?
    .removed;
    if !removed.is_empty() {
        let unit = create_string(state, "player");
        state.push(unit);
        let result = publish_aura_expiry(state, unit, &removed);
        state.pop();
        result?;
    }
    Ok(())
}

#[cfg(feature = "client-wowforever")]
fn publish_aura_expiry(state: &mut LuaState, unit: Val, removed: &[i32]) -> LuaResult<()> {
    let payload = crate::c_api::unit_aura_access::removal_payload(state, removed)?;
    super::state_backed_queries::dispatch_event_now(state, "UNIT_AURA", &[unit, payload])
}

/// Every helpful and harmful aura on `unit`, including display-blocked ones.
fn all_unit_auras(state: &mut LuaState, unit: &str) -> Vec<AuraInfo> {
    let mut auras = collect_unit_auras(state, unit, AuraFilter::Helpful);
    for aura in collect_unit_auras(state, unit, AuraFilter::Harmful) {
        if !auras
            .iter()
            .any(|seen| seen.aura_instance_id == aura.aura_instance_id)
        {
            auras.push(aura);
        }
    }
    auras
}

// ── Aura table builder ───────────────────────────────────────────────────────

pub(crate) fn build_aura_table(state: &mut LuaState, aura: &AuraInfo, unit: &str) -> Val {
    let t = create_table_with_capacity(state, AURA_DATA_HASH_FIELDS);
    write_aura_identity(state, t, aura, unit);
    write_aura_flags(state, t, aura);
    t
}

fn write_aura_identity(state: &mut LuaState, t: Val, aura: &AuraInfo, unit: &str) {
    let name = create_string(state, &aura.name);
    // R88h269 VERIFIED (70707): sourceUnit resolves from the aura's recorded
    // source, not the recipient: a local-pet source stays "pet" on the player,
    // a player source stays "player". An empty stored token is unmodeled;
    // on the player unit it keeps the established "player" projection.
    let source_unit = if aura.source_unit.is_empty() && unit == "player" {
        "player"
    } else {
        aura.source_unit.as_str()
    };
    let source = create_string(state, source_unit);
    let empty_points = create_table(state);
    // Retail contract: dispelName is nilable — absent for non-dispellable auras.
    let dispel = aura.dispel_type.as_deref().map(|d| create_string(state, d));

    table_set(state, t, "name", name);
    write_aura_icon(state, t, &aura.icon);
    table_set(state, t, "applications", Val::Num(aura.applications as f64));
    table_set(state, t, "charges", Val::Num(aura.applications as f64));
    table_set(state, t, "stackCount", Val::Num(aura.applications as f64));
    if let Some(dispel) = dispel {
        table_set(state, t, "dispelName", dispel);
    }
    write_aura_identity_metadata(state, t, aura, source, empty_points);
}

fn write_aura_identity_metadata(
    state: &mut LuaState,
    table: Val,
    aura: &AuraInfo,
    source: Val,
    points: Val,
) {
    table_set(state, table, "duration", Val::Num(aura.duration));
    table_set(
        state,
        table,
        "expirationTime",
        Val::Num(aura.expiration_time),
    );
    table_set(state, table, "sourceUnit", source);
    table_set(state, table, "spellId", Val::Num(aura.spell_id as f64));
    table_set(state, table, "timeMod", Val::Num(1.0));
    table_set(state, table, "points", points);
    table_set(
        state,
        table,
        "auraInstanceID",
        Val::Num(aura.aura_instance_id as f64),
    );
}

fn write_aura_icon(state: &mut LuaState, table: Val, icon: &AuraIcon) {
    let value = match icon {
        AuraIcon::FileId(file_id) => Val::Num(*file_id as f64),
        AuraIcon::Path(path) => create_string(state, path),
    };
    table_set(state, table, "icon", value);
}

fn write_aura_flags(state: &mut LuaState, t: Val, aura: &AuraInfo) {
    table_set(state, t, "isStealable", Val::Bool(aura.is_stealable));
    table_set(state, t, "nameplateShowPersonal", Val::Bool(false));
    table_set(state, t, "canApplyAura", Val::Bool(aura.can_apply_aura));
    table_set(state, t, "isBossAura", Val::Bool(false));
    table_set(
        state,
        t,
        "isFromPlayerOrPlayerPet",
        Val::Bool(aura.is_from_player_or_player_pet),
    );
    table_set(state, t, "nameplateShowAll", Val::Bool(false));
    table_set(state, t, "isHelpful", Val::Bool(aura.is_helpful));
    table_set(state, t, "isHarmful", Val::Bool(!aura.is_helpful));
    table_set(
        state,
        t,
        "isNameplateOnly",
        Val::Bool(aura.is_nameplate_only),
    );
    table_set(state, t, "isRaid", Val::Bool(aura.is_raid));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain_helpful_aura() -> AuraInfo {
        AuraInfo {
            name: "Plain Buff".to_string(),
            spell_id: 99021,
            icon: crate::lua_api::game_data::AuraIcon::FileId(134973),
            duration: 30.0,
            expiration_time: 30.0,
            applications: 1,
            source_unit: "player".to_string(),
            is_helpful: true,
            is_raid: true,
            is_nameplate_only: false,
            is_stealable: false,
            can_apply_aura: false,
            is_from_player_or_player_pet: true,
            dispel_type: None,
            aura_instance_id: 1,
        }
    }

    #[test]
    fn external_defensive_filter_does_not_match_plain_buffs() {
        let aura = plain_helpful_aura();

        assert!(aura_matches_filter(&aura, filter_from_str("HELPFUL")));
        assert!(!aura_matches_filter(
            &aura,
            filter_from_str("HELPFUL|EXTERNAL_DEFENSIVE")
        ));
    }

    fn named_aura(name: &str, is_helpful: bool, aura_instance_id: i32) -> AuraInfo {
        AuraInfo {
            name: name.to_string(),
            is_helpful,
            aura_instance_id,
            ..plain_helpful_aura()
        }
    }

    fn selected_target(guid: &str) -> sim_input::TargetInfo {
        sim_input::TargetInfo {
            unit_id: "target".to_string(),
            name: "Selected unit".to_string(),
            class_index: 1,
            level: 80,
            health: 100,
            health_max: 100,
            power: 0,
            power_max: 0,
            power_type: 1,
            power_type_name: "MANA".to_string(),
            is_player: false,
            is_enemy: true,
            has_vehicle_ui: false,
            guid: guid.to_string(),
            classification: "normal".to_string(),
            creature_type: "Humanoid".to_string(),
            reaction: 1,
            interaction: Default::default(),
        }
    }

    fn aura_names(auras: Vec<AuraInfo>) -> Vec<String> {
        auras.into_iter().map(|aura| aura.name).collect()
    }

    #[test]
    fn target_auras_follow_the_selected_unit() {
        let mut sim = crate::lua_api::state::SimState::default();
        sim.player.buffs = vec![named_aura("Player Buff", true, 1)];
        sim.player.buffs.push(named_aura("Player Debuff", false, 2));
        sim.target_auras = vec![named_aura("Target Debuff", false, 3)];

        assert!(target_unit_auras(&sim, AuraFilter::Helpful).is_empty());

        sim.current_target = Some(selected_target(
            crate::lua_api::state::SEEDED_LOCAL_CHARACTER_GUID,
        ));
        assert_eq!(
            aura_names(target_unit_auras(&sim, AuraFilter::Helpful)),
            vec!["Player Buff"]
        );
        assert_eq!(
            aura_names(target_unit_auras(&sim, AuraFilter::Harmful)),
            vec!["Player Debuff"]
        );
        sim.current_target = Some(selected_target("Creature-0-0-0-0-448-000001"));
        assert!(target_unit_auras(&sim, AuraFilter::Helpful).is_empty());
        assert_eq!(
            aura_names(target_unit_auras(&sim, AuraFilter::Harmful)),
            vec!["Target Debuff"]
        );
    }
}
