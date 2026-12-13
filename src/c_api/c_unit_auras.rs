//! Aura instance enumeration backed by the existing public/private aura stores.

#[cfg(feature = "aura-containers")]
use crate::lua_api::game_data::AuraIcon;
#[cfg(any(feature = "aura-instance-enumeration", feature = "aura-containers"))]
use crate::lua_api::game_data::AuraInfo;
use crate::lua_api::globals::auras::GroupBuffAlert as GroupBuffVisualAlert;
#[cfg(feature = "aura-instance-enumeration")]
use crate::lua_api::globals::auras::collect_filtered_unit_auras;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, create_table_with_fields,
    table_get, table_set, table_set_num,
};
#[cfg(feature = "aura-instance-enumeration")]
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
#[cfg(feature = "aura-instance-enumeration")]
use std::cmp::Ordering;

#[cfg(feature = "aura-instance-cancel")]
mod cancellation;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let public = super::ensure_namespace(state, "C_UnitAuras")?;
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(state, public, "ClearBlockedAuras", clear_blocked_auras)?;
    }
    register_caster_guid(state, public)?;
    if crate::client_profile::ACTIVE.registers_group_buff_settings() {
        register_group_buff_settings(state, public)?;
    }
    #[cfg(feature = "aura-instance-enumeration")]
    table_set_rust_fn_static(
        state,
        public,
        "GetUnitAuraInstanceIDs",
        get_unit_aura_instance_ids,
    )?;
    #[cfg(feature = "aura-instance-cancel")]
    cancellation::register(state, public)?;
    if cfg!(feature = "client-retail") || cfg!(feature = "client-wowforever") {
        register_private_data(state)?;
    }
    #[cfg(feature = "aura-containers")]
    register_private_enumeration(state)?;
    Ok(())
}

// Forever declares the same caster query without enabling a Retail epoch.
fn register_caster_guid(
    state: &mut LuaState,
    public: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    if cfg!(feature = "retail-12-1-5") || cfg!(feature = "client-wowforever") {
        table_set_rust_fn_static(state, public, "GetAuraCasterGUID", get_aura_caster_guid)?;
    } else if cfg!(feature = "retail-12-1-0") {
        let removed = create_table(state);
        table_set(state, removed, "GetAuraCasterGUID", Val::Bool(true));
        table_set(state, Val::Table(public), "__wow_removed_keys", removed);
    }
    Ok(())
}

fn register_private_data(state: &mut LuaState) -> LuaResult<()> {
    let public = super::ensure_namespace(state, "C_UnitAurasPrivate")?;
    register_private_data_methods(state, public)?;
    let secure = super::ensure_secure_namespace(state, "C_UnitAurasPrivate")?;
    register_private_data_methods(state, secure)
}

fn register_private_data_methods(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        namespace,
        "GetAllPrivateAuras",
        get_all_private_auras,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetAuraDataByAuraInstanceIDPrivate",
        get_private_aura_data,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetPrivateAuraCasterGUID",
        get_private_aura_caster_guid,
    )
}

fn private_entry_table(
    state: &mut LuaState,
    unit: &str,
    entry: &crate::c_api::private_aura_data::PrivateAuraEntry,
) -> Val {
    let table = crate::lua_api::globals::auras::build_aura_table(state, &entry.aura, unit);
    table_set(
        state,
        table,
        "canActivePlayerDispel",
        Val::Bool(entry.can_active_player_dispel),
    );
    table_set(
        state,
        table,
        "hideOnPartyFrames",
        Val::Bool(entry.hide_on_party_frames),
    );
    table
}

fn get_all_private_auras(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let entries = borrow_state(state)?
        .private_aura_data
        .private_auras_by_unit
        .get(&unit)
        .cloned()
        .unwrap_or_default();
    let Val::Table(list) = create_table(state) else {
        unreachable!("new Lua table must be a table")
    };
    for (index, entry) in entries.iter().enumerate() {
        let table = private_entry_table(state, &unit, entry);
        table_set_num(state, list, (index + 1) as f64, table);
    }
    state.push(Val::Table(list));
    Ok(1)
}

fn get_private_aura_data(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let instance_id = i32::from_stack(state, 2)?;
    let entry = borrow_state(state)?
        .private_aura_data
        .aura_data_by_unit
        .get(&unit)
        .and_then(|entries| entries.get(&instance_id))
        .cloned();
    let value = entry.map_or(Val::Nil, |entry| private_entry_table(state, &unit, &entry));
    state.push(value);
    Ok(1)
}

fn get_private_aura_caster_guid(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let instance_id = i32::from_stack(state, 2)?;
    let guid = borrow_state(state)?
        .private_aura_data
        .aura_data_by_unit
        .get(&unit)
        .and_then(|entries| entries.get(&instance_id))
        .and_then(|entry| entry.source_guid.clone());
    let value = guid.map_or(Val::Nil, |guid| create_string(state, &guid));
    state.push(value);
    Ok(1)
}

fn register_group_buff_settings(
    state: &mut LuaState,
    public: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        public,
        "GetGroupBuffVisualAlerts",
        get_group_buff_visual_alerts,
    )?;
    table_set_rust_fn_static(
        state,
        public,
        "SetGroupBuffVisualAlerts",
        set_group_buff_visual_alerts,
    )?;
    table_set_rust_fn_static(state, public, "GetHiddenGroupBuffs", get_hidden_group_buffs)?;
    table_set_rust_fn_static(state, public, "SetHiddenGroupBuffs", set_hidden_group_buffs)
}

fn get_group_buff_visual_alerts(state: &mut LuaState) -> LuaResult<u32> {
    let (alerts, keyed) =
        if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
            let sim = borrow_state(state)?;
            (
                sim.forever_startup.group_buff_alerts.clone(),
                sim.group_buff_settings.keyed_visual_alerts.clone(),
            )
        } else {
            let sim = borrow_state(state)?;
            (
                sim.group_buff_settings.visual_alerts.clone(),
                sim.group_buff_settings.keyed_visual_alerts.clone(),
            )
        };
    let result = push_alert_rows_merged(state, &alerts, &keyed);
    state.push(result);
    Ok(1)
}

fn set_group_buff_visual_alerts(state: &mut LuaState) -> LuaResult<u32> {
    let (alerts, keyed) = read_alert_rows(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    sim.group_buff_settings.visual_alerts = alerts.clone();
    sim.group_buff_settings.keyed_visual_alerts = keyed.clone();
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        sim.forever_startup.group_buff_alerts = alerts.clone();
    }
    drop(sim);
    let payload = push_alert_rows_merged(state, &alerts, &keyed);
    dispatch_event_now(state, "GROUP_BUFF_VISUAL_ALERTS_CHANGED", &[payload])?;
    Ok(0)
}

fn get_hidden_group_buffs(state: &mut LuaState) -> LuaResult<u32> {
    let (ids, keyed) = {
        let sim = borrow_state(state)?;
        (
            sim.group_buff_settings.hidden_spell_ids.clone(),
            sim.group_buff_settings.keyed_hidden_spell_ids.clone(),
        )
    };
    let result = push_spell_ids_merged(state, &ids, &keyed);
    state.push(result);
    Ok(1)
}

fn set_hidden_group_buffs(state: &mut LuaState) -> LuaResult<u32> {
    let (ids, keyed) = read_spell_ids(state, 1)?;
    {
        let mut sim = borrow_state_mut(state)?;
        sim.group_buff_settings.hidden_spell_ids = ids.clone();
        sim.group_buff_settings.keyed_hidden_spell_ids = keyed.clone();
    }
    let payload = push_spell_ids_merged(state, &ids, &keyed);
    dispatch_event_now(state, "HIDDEN_GROUP_BUFFS_CHANGED", &[payload])?;
    Ok(0)
}

fn push_alert_rows_merged(
    state: &mut LuaState,
    alerts: &[GroupBuffVisualAlert],
    keyed: &[(i32, GroupBuffVisualAlert, bool)],
) -> Val {
    let rows = state.gc.alloc_table(rilua::vm::table::Table::new());
    let mut index = 1.0;
    for alert in alerts {
        let row = create_table_with_fields(
            state,
            &[
                ("spellID", Val::Num(f64::from(alert.spell_id))),
                ("visualValue", Val::Num(f64::from(alert.visual_value))),
            ],
        );
        table_set_num(state, rows, index, row);
        index += 1.0;
    }
    for &(key, ref alert, was_bool) in keyed {
        if was_bool {
            table_set_num(state, rows, f64::from(key), Val::Bool(true));
        } else if alert.spell_id == key {
            let row = create_table_with_fields(
                state,
                &[
                    ("spellID", Val::Num(f64::from(alert.spell_id))),
                    ("visualValue", Val::Num(f64::from(alert.visual_value))),
                ],
            );
            table_set_num(state, rows, f64::from(key), row);
        } else {
            table_set_num(state, rows, f64::from(key), Val::Bool(true));
        }
    }
    Val::Table(rows)
}

fn push_spell_ids_merged(state: &mut LuaState, ids: &[i32], keyed: &[i32]) -> Val {
    let rows = state.gc.alloc_table(rilua::vm::table::Table::new());
    for (index, spell_id) in ids.iter().enumerate() {
        table_set_num(
            state,
            rows,
            index as f64 + 1.0,
            Val::Num(f64::from(*spell_id)),
        );
    }
    for &spell_id in keyed {
        table_set_num(state, rows, f64::from(spell_id), Val::Bool(true));
    }
    Val::Table(rows)
}

fn read_alert_rows(
    state: &mut LuaState,
    index: i32,
) -> LuaResult<(
    Vec<GroupBuffVisualAlert>,
    Vec<(i32, GroupBuffVisualAlert, bool)>,
)> {
    let table = table_arg(state, index)?;
    let mut alerts = Vec::new();
    for row_index in 1.. {
        let row = array_value(state, table, row_index);
        let Val::Table(_) = row else { break };
        alerts.push(GroupBuffVisualAlert {
            spell_id: number_field(state, row, "spellID")? as i32,
            visual_value: number_field(state, row, "visualValue")? as i32,
        });
    }
    // The PTR CooldownManagerLayout delegates forward keyed entries
    // (`{[spellID] = true | row}`); the array reader alone dropped
    // them (test_patch_12_1_group_buff_bridges). Keep keyed spell
    // IDs that are not already array rows. rilua keeps small
    // integer keys in the array part, so scan both parts here.
    let mut keyed: Vec<(i32, GroupBuffVisualAlert, bool)> = Vec::new();
    for (key, value) in numeric_entries_of(state, table) {
        let spell_id = key;
        // Keys inside the consumed array prefix are row positions,
        // not keyed spell IDs (a keyed {[1]=…} is the same slot).
        if spell_id <= alerts.len() as i32 {
            continue;
        }
        if alerts.iter().any(|alert| alert.spell_id == spell_id) {
            continue;
        }
        let (keyed_row, was_bool) = match value {
            Val::Bool(true) => (
                GroupBuffVisualAlert {
                    spell_id,
                    visual_value: 0,
                },
                true,
            ),
            Val::Table(_) => (
                GroupBuffVisualAlert {
                    spell_id: number_field(state, value, "spellID")? as i32,
                    visual_value: number_field(state, value, "visualValue")? as i32,
                },
                false,
            ),
            _ => continue,
        };
        keyed.push((spell_id, keyed_row, was_bool));
    }
    keyed.sort_by_key(|&(spell_id, _, _)| spell_id);
    Ok((alerts, keyed))
}

/// Every numeric-keyed entry: array part (1-based ordinary slots)
/// plus hash part (sparse large keys). Callers filter out the
/// ordinary array rows they already consumed.
fn numeric_entries_of(
    state: &LuaState,
    table: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> Vec<(i32, Val)> {
    let Some(items) = state.gc.tables.get(table) else {
        return Vec::new();
    };
    let mut entries: Vec<(i32, Val)> = items
        .array_slice()
        .iter()
        .enumerate()
        .filter_map(|(index, value)| (!value.is_nil()).then_some((index as i32 + 1, *value)))
        .collect();
    for (key, value) in items.hash_entries() {
        let Val::Num(key_num) = key else { continue };
        let spell_id = key_num as i32;
        if spell_id as f64 != key_num || spell_id < 1 {
            continue;
        }
        entries.push((spell_id, value));
    }
    entries
}

fn read_spell_ids(state: &mut LuaState, index: i32) -> LuaResult<(Vec<i32>, Vec<i32>)> {
    let table = table_arg(state, index)?;
    let mut ids = Vec::new();
    for row_index in 1.. {
        let value = array_value(state, table, row_index);
        let Val::Num(spell_id) = value else { break };
        ids.push(spell_id as i32);
    }
    let mut keyed = Vec::new();
    for (spell_id, value) in numeric_entries_of(state, table) {
        if spell_id <= ids.len() as i32 {
            continue;
        }
        if value != Val::Bool(true) {
            continue;
        }
        if ids.contains(&spell_id) {
            continue;
        }
        keyed.push(spell_id);
    }
    keyed.sort_unstable();
    Ok((ids, keyed))
}

fn table_arg(
    state: &LuaState,
    index: i32,
) -> LuaResult<rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>> {
    match crate::lua_bridge::stack_val(state, index) {
        Val::Table(table) => Ok(table),
        _ => Err(runtime_error("expected table")),
    }
}

fn array_value(
    state: &LuaState,
    table: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
    index: i32,
) -> Val {
    state
        .gc
        .tables
        .get(table)
        .map_or(Val::Nil, |items| items.get_int(i64::from(index)))
}

fn number_field(state: &mut LuaState, row: Val, name: &str) -> LuaResult<f64> {
    match table_get(state, row, name) {
        Val::Num(value) => Ok(value),
        _ => Err(runtime_error(
            "group buff setting row has a missing numeric field",
        )),
    }
}

/// Clear the selected unit's entries in the live AddBlockedAura/enumeration model.
fn clear_blocked_auras(state: &mut LuaState) -> LuaResult<u32> {
    // BEST GUESS, non-native: reject nil/omitted unit before mutation.
    // Pending Retail native evidence; the nil-policy selector is independent.
    let unit = String::from_stack(state, 1)?;
    let namespace = super::global_val(state, "C_UnitAuras");
    let blocked = table_get(state, namespace, "_blockedAuras");
    let Val::Table(blocked_table) = blocked else {
        return Ok(0);
    };
    let prefix = format!("{unit}:");
    let entries = state
        .gc
        .tables
        .get(blocked_table)
        .ok_or_else(|| runtime_error("C_UnitAuras blocked-aura table is unavailable"))?
        .hash_entries();
    let keys: Vec<String> = entries
        .into_iter()
        .filter_map(|(key, _)| crate::lua_api::methods::val_to_string(state, key))
        .filter(|key| key.starts_with(&prefix))
        .collect();
    for key in keys {
        table_set(state, blocked, &key, Val::Nil);
    }
    Ok(0)
}

#[cfg(feature = "aura-containers")]
fn register_private_enumeration(state: &mut LuaState) -> LuaResult<()> {
    let private = super::ensure_namespace(state, "C_UnitAurasPrivate")?;
    table_set_rust_fn_static(
        state,
        private,
        "GetAllPrivateAuraInstanceIDs",
        get_private_aura_instance_ids,
    )?;
    table_set_rust_fn_static(
        state,
        private,
        "IsPrivateAuraFilteredOutByInstanceID",
        is_private_aura_filtered_out_by_instance_id,
    )
}

/// Private-aura counterpart of `C_UnitAuras.IsAuraFilteredOutByInstanceID`,
/// evaluated against the private aura store. INFERRED: absent instances are
/// filtered, matching the public query.
#[cfg(feature = "aura-containers")]
fn is_private_aura_filtered_out_by_instance_id(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let instance_id = i32::from_stack(state, 2)?;
    let filter = String::from_stack(state, 3)?;
    let context = crate::c_api::aura_filter::AuraFilterContext::for_unit(state, &unit);
    let is_filtered = private_aura_info(state, &unit, instance_id).is_none_or(|aura| {
        !crate::lua_api::globals::auras::aura_matches_filter_string(&aura, &filter, &context)
    });
    state.push(Val::Bool(is_filtered));
    Ok(1)
}

/// Read one private AuraData record as the public aura model.
#[cfg(feature = "aura-containers")]
fn private_aura_info(state: &mut LuaState, unit: &str, instance_id: i32) -> Option<AuraInfo> {
    if cfg!(feature = "client-retail") || cfg!(feature = "client-wowforever") {
        return borrow_state(state)
            .ok()?
            .private_aura_data
            .aura_data_by_unit
            .get(unit)
            .and_then(|entries| entries.get(&instance_id))
            .map(|entry| entry.aura.clone());
    }
    let namespace = super::global_val(state, "C_UnitAurasPrivate");
    let private_state = table_get(state, namespace, "_state");
    let by_unit = table_get(state, private_state, "auraDataByUnit");
    let Val::Table(records) = table_get(state, by_unit, unit) else {
        return None;
    };
    let record = state
        .gc
        .tables
        .get(records)?
        .get_int(i64::from(instance_id));
    if !matches!(record, Val::Table(_)) {
        return None;
    }
    Some(aura_info_from_record(state, record, instance_id))
}

#[cfg(feature = "aura-containers")]
fn aura_info_from_record(state: &mut LuaState, record: Val, instance_id: i32) -> AuraInfo {
    AuraInfo {
        name: record_string(state, record, "name").unwrap_or_default(),
        spell_id: record_number(state, record, "spellId") as i32,
        icon: record_aura_icon(state, record),
        duration: record_number(state, record, "duration"),
        expiration_time: record_number(state, record, "expirationTime"),
        applications: record_number(state, record, "applications") as i32,
        source_unit: record_string(state, record, "sourceUnit").unwrap_or_default(),
        is_helpful: record_bool(state, record, "isHelpful"),
        is_raid: record_bool(state, record, "isRaid"),
        is_nameplate_only: record_bool(state, record, "isNameplateOnly"),
        is_stealable: record_bool(state, record, "isStealable"),
        can_apply_aura: record_bool(state, record, "canApplyAura"),
        is_from_player_or_player_pet: record_bool(state, record, "isFromPlayerOrPlayerPet"),
        dispel_type: record_string(state, record, "dispelName"),
        aura_instance_id: instance_id,
    }
}

#[cfg(feature = "aura-containers")]
fn record_number(state: &mut LuaState, record: Val, key: &str) -> f64 {
    match table_get(state, record, key) {
        Val::Num(number) => number,
        _ => 0.0,
    }
}

#[cfg(feature = "aura-containers")]
fn record_aura_icon(state: &mut LuaState, record: Val) -> AuraIcon {
    match table_get(state, record, "icon") {
        Val::Num(file_id) => AuraIcon::FileId(file_id as i32),
        Val::Str(_) => AuraIcon::Path(record_string(state, record, "icon").unwrap_or_default()),
        _ => AuraIcon::FileId(0),
    }
}

#[cfg(feature = "aura-containers")]
fn record_bool(state: &mut LuaState, record: Val, key: &str) -> bool {
    matches!(table_get(state, record, key), Val::Bool(true))
}

#[cfg(feature = "aura-containers")]
fn record_string(state: &mut LuaState, record: Val, key: &str) -> Option<String> {
    let value = table_get(state, record, key);
    crate::lua_api::methods::val_to_string(state, value)
}

#[cfg(feature = "aura-instance-enumeration")]
pub(crate) fn register_sound_trigger_enum(state: &mut LuaState, enums: Val) {
    if !cfg!(any(
        feature = "retail-12-1-0",
        feature = "client-wowforever"
    )) {
        return;
    }
    let values = super::ensure_paired_table_field(state, enums, "UnitAuraSoundTrigger")
        .expect("Enum group must have a secure registration peer");
    for (name, value) in [("Added", 0), ("ApplicationsIncreased", 1), ("Removed", 2)] {
        super::set_namespace_member(state, values, name, Val::Num(value as f64))
            .expect("Enum group must have a secure registration peer");
    }
    let metadata = super::ensure_paired_table_field(state, enums, "UnitAuraSoundTriggerMeta")
        .expect("Enum metadata must have a secure registration peer");
    for (name, value) in [("MinValue", 0), ("MaxValue", 2), ("NumValues", 3)] {
        super::set_namespace_member(state, metadata, name, Val::Num(value as f64))
            .expect("Enum metadata must have a secure registration peer");
    }
}

fn get_aura_caster_guid(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let (instance_id, secret_selector) = read_caster_instance(state)?;
    let exists =
        crate::lua_api::globals::group_queries::unit_exists_in_state(&*borrow_state(state)?, &unit);
    let aura = if exists {
        crate::lua_api::globals::auras::find_aura_by_instance_id(state, &unit, instance_id)
    } else {
        None
    };
    let sim = borrow_state(state)?;
    let guid = aura.and_then(|aura| {
        crate::lua_api::globals::unit_misc::existing_guid_for_unit(&sim, &aura.source_unit)
    });
    drop(sim);
    // Approved selector policy: identity follows a numeric-secret selector.
    // The separate unit-aura output-restriction layer remains held.
    let result = match guid {
        Some(guid) if secret_selector => {
            rilua::table_security::wrap_host_secret_string(state, &guid)
        }
        Some(guid) => crate::lua_api::methods::create_string(state, &guid),
        None => Val::Nil,
    };
    state.push(result);
    Ok(1)
}

fn read_caster_instance(state: &LuaState) -> LuaResult<(i32, bool)> {
    let value = crate::lua_bridge::stack_val(state, 2);
    let secret_selector = cfg!(any(feature = "profile-retail", feature = "client-ptr"))
        && rilua::table_security::secret_payload_kind(state, value)
            == Some(rilua::table_security::SecretPayloadKind::Number);
    let instance_id = if secret_selector {
        rilua::table_security::inspect_host_secret_number(state, value, |number| Ok(number as i32))?
    } else {
        f64::from_stack(state, 2)? as i32
    };
    Ok((instance_id, secret_selector))
}

#[cfg(feature = "aura-instance-enumeration")]
fn get_unit_aura_instance_ids(state: &mut LuaState) -> LuaResult<u32> {
    super::unit_aura_access::require_unit_aura_access(state, "C_UnitAuras.GetUnitAuraInstanceIDs")?;
    let unit = String::from_stack(state, 1)?;
    let filter = String::from_stack(state, 2)?;
    let limit = Option::<i32>::from_stack(state, 3)?;
    let sort_rule = Option::<i32>::from_stack(state, 4)?.unwrap_or(0);
    let direction = Option::<i32>::from_stack(state, 5)?.unwrap_or(0);
    validate_query_options(limit, sort_rule, direction)?;
    let mut auras = collect_filtered_unit_auras(state, &unit, &filter);
    sort_auras(state, &mut auras, sort_rule)?;
    if direction == 1 {
        auras.reverse();
    }
    if let Some(limit) = limit {
        auras.truncate(limit as usize);
    }
    push_instance_ids(state, auras.into_iter().map(|aura| aura.aura_instance_id));
    Ok(1)
}

#[cfg(feature = "aura-instance-enumeration")]
fn validate_query_options(limit: Option<i32>, rule: i32, direction: i32) -> LuaResult<()> {
    if limit.is_some_and(|limit| limit < 0) {
        return Err(runtime_error(
            "GetUnitAuraInstanceIDs: maxCount must be non-negative",
        ));
    }
    if !(0..=6).contains(&rule) || !(0..=1).contains(&direction) {
        return Err(runtime_error(
            "GetUnitAuraInstanceIDs: invalid aura sort rule or direction",
        ));
    }
    Ok(())
}

#[cfg(feature = "aura-instance-enumeration")]
fn sort_auras(state: &LuaState, auras: &mut [AuraInfo], rule: i32) -> LuaResult<()> {
    if rule == 0 {
        return Ok(());
    }
    let sim = borrow_state(state)?;
    auras.sort_by(|left, right| compare_auras(&sim, left, right, rule));
    Ok(())
}

// UnitAuraSortRule values from UnitAuraSharedDocumentation.lua.
#[cfg(feature = "aura-instance-enumeration")]
fn compare_auras(sim: &SimState, left: &AuraInfo, right: &AuraInfo, rule: i32) -> Ordering {
    match rule {
        1 => compare_prioritized_auras(left, right, Ordering::Equal),
        2 => compare_defensive_auras(sim, left, right),
        3 => {
            let expiration = expiration_with_permanent_last(left)
                .total_cmp(&expiration_with_permanent_last(right));
            compare_prioritized_auras(left, right, expiration)
        }
        4 => left.expiration_time.total_cmp(&right.expiration_time),
        5 => compare_prioritized_auras(left, right, left.name.cmp(&right.name)),
        6 => left.name.cmp(&right.name),
        _ => unreachable!("sort options validated before comparison"),
    }
}

#[cfg(feature = "aura-instance-enumeration")]
fn compare_prioritized_auras(left: &AuraInfo, right: &AuraInfo, secondary: Ordering) -> Ordering {
    player_priority(left)
        .cmp(&player_priority(right))
        .then(secondary)
        .then_with(|| left.aura_instance_id.cmp(&right.aura_instance_id))
}

#[cfg(feature = "aura-instance-enumeration")]
fn compare_defensive_auras(sim: &SimState, left: &AuraInfo, right: &AuraInfo) -> Ordering {
    is_other_player_source(sim, right)
        .cmp(&is_other_player_source(sim, left))
        .then_with(|| right.expiration_time.total_cmp(&left.expiration_time))
        .then_with(|| left.aura_instance_id.cmp(&right.aura_instance_id))
}

#[cfg(feature = "aura-instance-enumeration")]
fn player_priority(aura: &AuraInfo) -> (bool, bool) {
    (!aura.is_from_player_or_player_pet, !aura.can_apply_aura)
}

#[cfg(feature = "aura-instance-enumeration")]
fn expiration_with_permanent_last(aura: &AuraInfo) -> f64 {
    if aura.expiration_time == 0.0 {
        f64::INFINITY
    } else {
        aura.expiration_time
    }
}

#[cfg(feature = "aura-instance-enumeration")]
fn is_other_player_source(sim: &SimState, aura: &AuraInfo) -> bool {
    if aura.is_from_player_or_player_pet {
        return false;
    }
    if let Some(index) = crate::lua_api::globals::unit_api::parse_party_index(&aura.source_unit) {
        return sim.party_members.get(index).is_some();
    }
    aura.source_unit == "target"
        && sim
            .current_target
            .as_ref()
            .is_some_and(|target| target.is_player)
}

#[cfg(feature = "aura-containers")]
fn get_private_aura_instance_ids(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    if cfg!(feature = "client-retail") || cfg!(feature = "client-wowforever") {
        let ids = borrow_state(state)?
            .private_aura_data
            .private_auras_by_unit
            .get(&unit)
            .into_iter()
            .flatten()
            .map(|entry| entry.aura.aura_instance_id)
            .collect::<Vec<_>>();
        push_instance_ids(state, ids);
        return Ok(1);
    }
    let namespace = super::global_val(state, "C_UnitAurasPrivate");
    let private_state = table_get(state, namespace, "_state");
    let by_unit = table_get(state, private_state, "privateAurasByUnit");
    let list = table_get(state, by_unit, &unit);
    let entries = match list {
        Val::Table(list) => state
            .gc
            .tables
            .get(list)
            .map(|list| {
                (1..=list.len(&state.gc.string_arena))
                    .map(|index| list.get_int(index as i64))
                    .collect()
            })
            .unwrap_or_default(),
        _ => Vec::new(),
    };
    let ids = entries
        .into_iter()
        .map(|aura| private_instance_id(state, aura))
        .collect::<LuaResult<Vec<_>>>()?;
    push_instance_ids(state, ids);
    Ok(1)
}

#[cfg(feature = "aura-containers")]
fn private_instance_id(state: &mut LuaState, aura: Val) -> LuaResult<i32> {
    match table_get(state, aura, "auraInstanceID") {
        Val::Num(id) => Ok(id as i32),
        _ => Err(runtime_error(
            "private aura state is missing auraInstanceID",
        )),
    }
}

#[cfg(feature = "aura-instance-enumeration")]
fn push_instance_ids(state: &mut LuaState, ids: impl IntoIterator<Item = i32>) {
    let table = create_table(state);
    if let Val::Table(table_ref) = table {
        for (index, id) in ids.into_iter().enumerate() {
            table_set_num(state, table_ref, (index + 1) as f64, Val::Num(id as f64));
        }
    }
    state.push(table);
}
