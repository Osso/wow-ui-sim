//! Local-player tabard DTOs from existing guild-logo colors and supplied numeric metadata.
//!
//! Filename-to-fileID/style conversion is not inferred. Until the host supplies
//! both numeric fields, the documented optional query result is unavailable.

#[cfg(modern_retail_api)]
pub(crate) mod preferred_play;

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod rename;

use crate::c_api::{ensure_namespace, global_val};
use crate::client_profile::{ACTIVE, ClientProfile};
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_api::methods::table_get;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, create_string, create_table,
    table_set_static, val_to_string,
};
use crate::lua_api::state_types::GuildLogo;
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GuildRequest {
    Demote(String),
    SetLeader(String),
    Disband,
    SetNote {
        guid: String,
        note: String,
        is_public: bool,
    },
    RemoveMember(String),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    RefreshRewards,
}

#[derive(Debug, Default)]
pub struct GuildRequestInputs {
    pub action_disabled: bool,
    pub transport_available: bool,
    pub submitted: Vec<GuildRequest>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuildTabardMetadata {
    pub emblem_file_id: u32,
    pub emblem_style: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GuildRenameStatus {
    pub is_name_change_enabled: bool,
    pub is_player_guild_master: bool,
    pub refund_eligible_end_time: f64,
    pub next_rename_time: f64,
    pub rename_price: f64,
    pub refund_amount: f64,
    pub current_guild_money: f64,
    pub result: f64,
    pub old_guild_name: String,
    pub reserved_name: String,
    pub reserved_name_expiration_time: f64,
}

mod recipes;
#[cfg(classic_client_api)]
mod roster_commands;

pub type GuildRecipeQuery = (i32, i32, Option<i32>);

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if ACTIVE == ClientProfile::Wrath {
        return Ok(());
    }
    let namespace = ensure_namespace(state, "C_GuildInfo")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetGuildTabardInfo",
        get_guild_tabard_info,
    )?;
    register_capability_queries(state, namespace)?;
    if ACTIVE.shares_retail_12_api() {
        register_rename_methods(state, namespace)?;
        table_set_rust_fn_static(
            state,
            namespace,
            "GetPreferredPlaySettingsFeatures",
            get_preferred_play_settings_features,
        )?;
        register_news_filters(state, namespace)?;
        register_membership_query(state, namespace)?;
    }
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    table_set_rust_fn_static(state, namespace, "GetGuildRankOrder", get_guild_rank_order)?;
    #[cfg(modern_retail_api)]
    register_preferred_play_methods(state, namespace)?;
    let retail_1215 = ACTIVE.uses_retail_model() && cfg!(feature = "retail-12-1-5");
    if retail_1215 || ACTIVE == ClientProfile::WowForever {
        register_retail_1215_methods(state, namespace)?;
    }
    #[cfg(classic_client_api)]
    roster_commands::register(state, namespace)?;
    Ok(())
}

#[cfg(modern_retail_api)]
fn register_preferred_play_methods(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    if !matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever) {
        return Ok(());
    }
    preferred_play::register(state, namespace)?;
    let account = ensure_namespace(state, "C_AccountServices")?;
    table_set_rust_fn_static(
        state,
        account,
        "GetPreferredPlaySettingsFeatures",
        get_preferred_play_settings_features,
    )
}

/// Classic `CommunitiesCalendar.lua:8` and `CommunitiesFrame.lua:996` call them too.
fn register_capability_queries(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        namespace,
        "AreGuildEventsEnabled",
        are_guild_events_enabled,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "IsGuildReputationEnabled",
        is_guild_reputation_enabled,
    )
}

fn register_rename_methods(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        namespace,
        "RequestRenameStatus",
        request_rename_status,
    )?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    rename::register(state, namespace)?;
    Ok(())
}

fn register_retail_1215_methods(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    recipes::register(state)?;
    table_set_rust_fn_static(state, namespace, "Demote", demote)?;
    table_set_rust_fn_static(state, namespace, "SetLeader", set_leader)?;
    table_set_rust_fn_static(state, namespace, "Disband", disband)?;
    table_set_rust_fn_static(state, namespace, "SetNote", set_note)?;
    table_set_rust_fn_static(state, namespace, "RemoveFromGuild", remove_from_guild)
}

fn get_preferred_play_settings_features(state: &mut LuaState) -> LuaResult<u32> {
    let (can_change_locale, can_change_datacenter_locality) = {
        let sim = borrow_state(state)?;
        (
            sim.guild_can_change_locale,
            sim.guild_can_change_datacenter_locality,
        )
    };
    state.push(Val::Bool(can_change_locale));
    state.push(Val::Bool(can_change_datacenter_locality));
    Ok(2)
}

fn is_guild_reputation_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.guild_reputation_enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn are_guild_events_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.guild_events_enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

// INFERRED R88fq (native evidence pending): supply guild preference-editing capabilities.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn admin_set_guild_preferred_play_settings_features(
    state: &mut LuaState,
) -> LuaResult<u32> {
    let can_change_locale = bool::from_stack(state, 1)?;
    let can_change_datacenter_locality = bool::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    sim.guild_can_change_locale = can_change_locale;
    sim.guild_can_change_datacenter_locality = can_change_datacenter_locality;
    Ok(0)
}

// INFERRED R88fq (native evidence pending): supply guild-reputation feature availability.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn admin_set_guild_reputation_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.guild_reputation_enabled = enabled;
    Ok(0)
}

// INFERRED R88fq (native evidence pending): supply guild-calendar feature availability.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn admin_set_guild_events_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.guild_events_enabled = enabled;
    Ok(0)
}

fn read_guild_name(state: &LuaState, usage: &str) -> LuaResult<String> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    match value {
        Val::Str(_) => val_to_string(state, value).ok_or_else(|| runtime_error(usage)),
        Val::Num(_) => Ok(value.to_string()),
        _ => Err(runtime_error(usage)),
    }
}

fn request_allowed(state: &mut LuaState) -> LuaResult<bool> {
    if crate::lua_api::globals::real::protected_globals::refuse_tainted_caller(state)? {
        return Ok(false);
    }
    Ok(!borrow_state(state)?.guild_request_inputs.action_disabled)
}

fn demote(state: &mut LuaState) -> LuaResult<u32> {
    let name = read_guild_name(state, "Usage: C_GuildInfo.Demote(name)")?;
    if !request_allowed(state)? {
        return Ok(0);
    }
    if name.len() > 48 {
        return Err(runtime_error("Name too long"));
    }
    let mut sim = borrow_state_mut(state)?;
    let target = sim
        .world
        .guild_members
        .iter()
        .find(|member| member.name.to_lowercase() == name.to_lowercase())
        .map(|member| member.name.clone());
    if sim.guild_request_inputs.transport_available {
        if let Some(target) = target {
            sim.guild_request_inputs
                .submitted
                .push(GuildRequest::Demote(target));
        }
    }
    Ok(0)
}

fn set_leader(state: &mut LuaState) -> LuaResult<u32> {
    let name = read_guild_name(state, "Usage: C_GuildInfo.SetLeader(name)")?;
    if !request_allowed(state)? {
        return Ok(0);
    }
    let mut sim = borrow_state_mut(state)?;
    if sim.world.guild_id == 0
        || sim.world.guild_player_rank != 0
        || sim.world.guild_ranks.is_empty()
    {
        return Ok(0);
    }
    if name.len() > 305 {
        return Err(runtime_error("Name too long"));
    }
    if sim.guild_request_inputs.transport_available {
        sim.guild_request_inputs
            .submitted
            .push(GuildRequest::SetLeader(name));
    }
    Ok(0)
}

fn disband(state: &mut LuaState) -> LuaResult<u32> {
    if !request_allowed(state)? {
        return Ok(0);
    }
    let mut sim = borrow_state_mut(state)?;
    if sim.guild_request_inputs.transport_available {
        sim.guild_request_inputs
            .submitted
            .push(GuildRequest::Disband);
    }
    Ok(0)
}

fn get_guild_tabard_info(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?;
    if unit
        .as_deref()
        .is_some_and(|unit| !matches!(unit, "player" | "self"))
    {
        state.push(Val::Nil);
        return Ok(1);
    }
    let logo = borrow_state(state)?.world.guild_logo.clone();
    let Some(metadata) = logo.tabard_metadata else {
        state.push(Val::Nil);
        return Ok(1);
    };
    push_tabard_info(state, &logo, metadata)?;
    Ok(1)
}

fn push_tabard_info(
    state: &mut LuaState,
    logo: &GuildLogo,
    metadata: GuildTabardMetadata,
) -> LuaResult<()> {
    let row = create_table(state);
    state.push(row); // Keep the DTO rooted across the ColorMixin calls.
    for (field, value) in [
        ("emblemFileID", metadata.emblem_file_id),
        ("emblemStyle", metadata.emblem_style),
    ] {
        table_set_static(state, row, field, Val::Num(f64::from(value)));
    }
    for (field, rgb) in [
        ("backgroundColor", logo.background),
        ("borderColor", logo.border),
        ("emblemColor", logo.emblem),
    ] {
        let factory = global_val(state, "CreateColor");
        let color = call_function_state(
            state,
            factory,
            &[
                Val::Num(rgb.0),
                Val::Num(rgb.1),
                Val::Num(rgb.2),
                Val::Num(1.0),
            ],
        )?;
        table_set_static(state, row, field, color);
    }
    Ok(())
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn admin_set_guild_rename_status(state: &mut LuaState) -> LuaResult<u32> {
    let status = read_guild_rename_status(state)?;
    let mut sim = borrow_state_mut(state)?;
    sim.guild_rename_status = Some(status);
    sim.guild_rename_checked_name = None;
    Ok(0)
}

fn request_rename_status(state: &mut LuaState) -> LuaResult<u32> {
    let status = borrow_state(state)?.guild_rename_status.clone();
    if let Some(status) = status {
        borrow_state_mut(state)?
            .pending_guild_rename_status
            .push_back(status);
        crate::lua_api::timer_layout::defer_rust_event(
            state,
            dispatch_guild_rename_status,
            "Guild rename status response event",
        )?;
    }
    state.push(Val::Bool(true));
    Ok(1)
}

// UNKNOWN (R88fa, Retail 12.1.5.70688 and Forever 1.60.1.70707):
// rename-status reply delivery and throttling are not proved.
fn dispatch_guild_rename_status(state: &mut LuaState) -> LuaResult<u32> {
    let status = borrow_state_mut(state)?
        .pending_guild_rename_status
        .pop_front();
    let Some(status) = status else {
        return Ok(0);
    };
    let status = push_guild_rename_status(state, &status);
    state.push(status);
    let result = crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "GUILD_RENAME_STATUS_UPDATE",
        &[status],
    );
    state.pop();
    result?;
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn read_guild_rename_status(state: &mut LuaState) -> LuaResult<GuildRenameStatus> {
    let table = stack_val(state, 1);
    if !matches!(table, Val::Table(_)) {
        return Err(runtime_error(
            "A_Admin.SetGuildRenameStatus requires a GuildRenameStatus table",
        ));
    }
    Ok(GuildRenameStatus {
        is_name_change_enabled: read_status_bool(state, table, "isNameChangeEnabled")?,
        is_player_guild_master: read_status_bool(state, table, "isPlayerGuildMaster")?,
        refund_eligible_end_time: read_status_number(state, table, "refundEligibleEndTime")?,
        next_rename_time: read_status_number(state, table, "nextRenameTime")?,
        rename_price: read_status_number(state, table, "renamePrice")?,
        refund_amount: read_status_number(state, table, "refundAmount")?,
        current_guild_money: read_status_number(state, table, "currentGuildMoney")?,
        result: read_status_number(state, table, "result")?,
        old_guild_name: read_status_string(state, table, "oldGuildName")?,
        reserved_name: read_status_string(state, table, "reservedName")?,
        reserved_name_expiration_time: read_status_number(
            state,
            table,
            "reservedNameExpirationTime",
        )?,
    })
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn read_status_bool(state: &mut LuaState, table: Val, key: &str) -> LuaResult<bool> {
    match table_get(state, table, key) {
        Val::Bool(value) => Ok(value),
        _ => Err(runtime_error(format!(
            "A_Admin.SetGuildRenameStatus requires boolean {key}"
        ))),
    }
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn read_status_number(state: &mut LuaState, table: Val, key: &str) -> LuaResult<f64> {
    match table_get(state, table, key) {
        Val::Num(value) => Ok(value),
        _ => Err(runtime_error(format!(
            "A_Admin.SetGuildRenameStatus requires numeric {key}"
        ))),
    }
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn read_status_string(state: &mut LuaState, table: Val, key: &str) -> LuaResult<String> {
    let value = table_get(state, table, key);
    val_to_string(state, value).ok_or_else(|| {
        runtime_error(format!(
            "A_Admin.SetGuildRenameStatus requires string {key}"
        ))
    })
}

fn push_guild_rename_status(state: &mut LuaState, status: &GuildRenameStatus) -> Val {
    let table = create_table(state);
    state.push(table);
    let old_name = create_string(state, &status.old_guild_name);
    let reserved_name = create_string(state, &status.reserved_name);
    table_set_static(state, table, "oldGuildName", old_name);
    table_set_static(state, table, "reservedName", reserved_name);
    for (key, value) in guild_rename_scalar_fields(status) {
        table_set_static(state, table, key, value);
    }
    state.pop();
    table
}

fn guild_rename_scalar_fields(status: &GuildRenameStatus) -> [(&'static str, Val); 9] {
    [
        (
            "isNameChangeEnabled",
            Val::Bool(status.is_name_change_enabled),
        ),
        (
            "isPlayerGuildMaster",
            Val::Bool(status.is_player_guild_master),
        ),
        (
            "refundEligibleEndTime",
            Val::Num(status.refund_eligible_end_time),
        ),
        ("nextRenameTime", Val::Num(status.next_rename_time)),
        ("renamePrice", Val::Num(status.rename_price)),
        ("refundAmount", Val::Num(status.refund_amount)),
        ("currentGuildMoney", Val::Num(status.current_guild_money)),
        ("result", Val::Num(status.result)),
        (
            "reservedNameExpirationTime",
            Val::Num(status.reserved_name_expiration_time),
        ),
    ]
}

pub(crate) fn admin_set_tabard_metadata(state: &mut LuaState) -> LuaResult<u32> {
    let metadata = read_tabard_metadata_args(state)?;
    borrow_state_mut(state)?.world.guild_logo.tabard_metadata = metadata;
    Ok(0)
}

fn read_tabard_metadata_args(state: &mut LuaState) -> LuaResult<Option<GuildTabardMetadata>> {
    let file_id = Option::<f64>::from_stack(state, 1)?;
    let style = Option::<f64>::from_stack(state, 2)?;
    match (file_id, style) {
        (None, None) => Ok(None),
        (Some(file_id), Some(style)) => Ok(Some(GuildTabardMetadata {
            emblem_file_id: parse_tabard_integer(file_id, "emblemFileID")?,
            emblem_style: parse_tabard_integer(style, "emblemStyle")?,
        })),
        _ => Err(runtime_error(
            "A_Admin.SetGuildTabardMetadata: supply emblemFileID and emblemStyle together",
        )),
    }
}

fn parse_tabard_integer(value: f64, field: &str) -> LuaResult<u32> {
    let max = f64::from(u32::MAX);
    if value.fract() == 0.0 && (0.0..=max).contains(&value) {
        return Ok(value as u32);
    }
    Err(runtime_error(format!(
        "A_Admin.SetGuildTabardMetadata: {field} must be a nonnegative u32 integer"
    )))
}

// INFERRED request delivery, not a remote roster mutation.
// GuildInfoDocumentation.lua Retail 266–275, 356–367; Forever 290–299, 389–400.
fn submit_member_request(
    state: &mut LuaState,
    guid: &str,
    request: GuildRequest,
) -> LuaResult<u32> {
    if !request_allowed(state)? {
        return Ok(0);
    }
    let mut sim = borrow_state_mut(state)?;
    let known = sim
        .world
        .guild_members
        .iter()
        .any(|member| member.guid.as_deref() == Some(guid));
    if known && sim.guild_request_inputs.transport_available {
        sim.guild_request_inputs.submitted.push(request);
    }
    Ok(0)
}

fn set_note(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let note = String::from_stack(state, 2)?;
    let is_public = bool::from_stack(state, 3)?;
    let request = GuildRequest::SetNote {
        guid: guid.clone(),
        note,
        is_public,
    };
    submit_member_request(state, &guid, request)
}

fn remove_from_guild(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    submit_member_request(state, &guid, GuildRequest::RemoveMember(guid.clone()))
}

// GuildNews.xml uses the ordered, one-based filter IDs through 9.
pub(crate) const NEWS_FILTER_COUNT: usize = 9;

fn register_news_filters(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    LuaApiMut::register_function(state, "GetGuildNewsFilters", query_news_filters)?;
    LuaApiMut::register_function(state, "SetGuildNewsFilter", update_news_filter)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "IsEncounterGuildNewsEnabled",
        encounter_news_enabled,
    )
}

fn query_news_filters(state: &mut LuaState) -> LuaResult<u32> {
    let filters = borrow_state(state)?.guild_news_filters;
    for selected in filters {
        state.push(Val::Bool(selected));
    }
    Ok(NEWS_FILTER_COUNT as u32)
}

fn update_news_filter(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)? as usize;
    let selected = f64::from_stack(state, 2)? != 0.0;
    if !(1..=NEWS_FILTER_COUNT).contains(&id) {
        return Err(runtime_error("SetGuildNewsFilter: invalid filter ID"));
    }
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let setting = &mut sim.guild_news_filters[id - 1];
        let changed = *setting != selected;
        *setting = selected;
        changed
    };
    if changed {
        crate::lua_api::script_helpers::fire_named_event_state(state, "GUILD_NEWS_UPDATE", &[]);
    }
    Ok(0)
}

fn encounter_news_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.guild_encounter_news_enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

pub(crate) fn admin_set_encounter_news_enabled(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.guild_encounter_news_enabled = bool::from_stack(state, 1)?;
    Ok(0)
}

// GuildInfoDocumentation.lua:236 (Forever), :212 (Retail).
fn member_exists_by_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let exists = borrow_state(state)?
        .world
        .guild_members
        .iter()
        .any(|member| member.name.eq_ignore_ascii_case(&name));
    state.push(Val::Bool(exists));
    Ok(1)
}

fn register_membership_query(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "MemberExistsByName", member_exists_by_name)
}

// GuildInfoDocumentation.lua:77. INFERRED: roster order is one-based; unknown GUID has no rank.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_guild_rank_order(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let rank = borrow_state(state)?
        .world
        .guild_members
        .iter()
        .find(|member| member.guid.as_deref() == Some(guid.as_str()))
        .map_or(0, |member| member.rank_index);
    state.push(Val::Num(f64::from(rank)));
    Ok(1)
}
