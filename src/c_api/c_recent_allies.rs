//! Explicit Recent Allies inputs and independent, stack-rooted query snapshots.

use super::{ensure_namespace, helpers::set_table_array};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set_static,
};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Disabled and empty by default: inferred simulator policy, not native evidence.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecentAlliesInput {
    pub enabled: bool,
    /// Supplied feature state for the independent support predicate.
    pub support_feature_enabled: bool,
    /// Supplied result of the native support-exclusion predicate.
    pub support_excluded: bool,
    pub entries: Vec<RecentAllyData>,
    pub data_ready: bool,
    /// Host-provided expirations for future pin requests.
    pub pin_expirations: std::collections::HashMap<String, i64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RecentAllyData {
    pub state_data: RecentAllyStateData,
    pub character_data: RecentAllyCharacterData,
    pub interaction_data: RecentAllyInteractionData,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RecentAllyStateData {
    pub is_online: bool,
    pub is_dnd: bool,
    pub is_afk: bool,
    pub is_converted_legacy_friend: bool,
    pub pin_expiration_date: Option<i64>,
    pub friend_request_sent_this_session: bool,
    pub current_location: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RecentAllyCharacterData {
    pub guid: String,
    pub name: String,
    pub full_name: String,
    pub realm_name: String,
    pub level: i32,
    pub class_id: i32,
    pub race_id: i32,
    pub sex: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RecentAllyInteractionData {
    pub interactions: Vec<RecentAllyInteraction>,
    pub note: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RecentAllyInteraction {
    /// Numeric value of the documented RolodexType enum; no inferred variants.
    pub interaction_type: i32,
    pub description: String,
    pub timestamp: i64,
    pub context_data: RecentAllyInteractionContextData,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RecentAllyInteractionContextData {
    pub item_id: Option<i64>,
    pub location_name: Option<String>,
    pub activity_difficulty_id: Option<i32>,
    pub activity_difficulty_level: Option<i32>,
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_RecentAllies")?;
    if cfg!(feature = "retail-12-1-0")
        || crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever
    {
        table_set_rust_fn_static(state, namespace, "SearchRecentAllies", search_recent_allies)?;
    }
    table_set_rust_fn_static(state, namespace, "GetRecentAllies", get_recent_allies)?;
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
    ) {
        table_set_rust_fn_static(state, namespace, "IsSystemEnabled", is_system_enabled)?;
    }
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Retail {
        table_set_rust_fn_static(state, namespace, "IsSystemSupported", is_system_supported)?;
    }
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
    ) {
        register_ally_commands(state, namespace)?;
    }
    Ok(())
}

// INFERRED: supplied allies form the server cache. Retail RecentAlliesDocumentation.lua:11,37,53,69,85,101,111,161,185;
// Forever RecentAlliesDocumentation.lua:11,37,53,84,100,116,126,176,200.
fn register_ally_commands(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    for (name, function) in [
        (
            "IsRecentAllyByGUID",
            is_recent_ally_by_guid as rilua::RustFn,
        ),
        ("IsRecentAllyByFullName", is_recent_ally_by_full_name),
        ("GetRecentAllyByGUID", get_recent_ally_by_guid),
        ("GetRecentAllyByFullName", get_recent_ally_by_full_name),
        ("CanSetRecentAllyNote", is_recent_ally_by_guid),
        ("SetRecentAllyNote", set_recent_ally_note),
        ("IsRecentAllyPinned", is_recent_ally_pinned),
        ("SetRecentAllyPinned", set_recent_ally_pinned),
        ("IsRecentAllyDataReady", is_recent_ally_data_ready),
        ("TryRequestRecentAlliesData", request_recent_allies_data),
    ] {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

fn get_recent_ally_by_guid(state: &mut LuaState) -> LuaResult<u32> {
    push_recent_ally(state, |character| &character.guid)
}

fn get_recent_ally_by_full_name(state: &mut LuaState) -> LuaResult<u32> {
    push_recent_ally(state, |character| &character.full_name)
}

fn lookup_ally(
    state: &LuaState,
    identity: fn(&RecentAllyCharacterData) -> &str,
) -> LuaResult<Option<RecentAllyData>> {
    let value = String::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    if !sim.recent_allies.enabled {
        return Ok(None);
    }
    Ok(sim
        .recent_allies
        .entries
        .iter()
        .find(|ally| identity(&ally.character_data) == value)
        .cloned())
}

fn push_recent_ally(
    state: &mut LuaState,
    identity: fn(&RecentAllyCharacterData) -> &str,
) -> LuaResult<u32> {
    if let Some(ally) = lookup_ally(state, identity)? {
        push_ally_table(state, &ally);
    } else {
        state.push(Val::Nil);
    }
    Ok(1)
}

fn is_recent_ally_pinned(state: &mut LuaState) -> LuaResult<u32> {
    let pinned = lookup_ally(state, |character| &character.guid)?
        .is_some_and(|ally| ally.state_data.pin_expiration_date.is_some());
    state.push(Val::Bool(pinned));
    Ok(1)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(crate) fn supply_pin_expiration(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let expiration = i64::from_stack(state, 2)?;
    borrow_state_mut(state)?
        .recent_allies
        .pin_expirations
        .insert(guid, expiration);
    Ok(0)
}

fn set_recent_ally_pinned(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let pinned = bool::from_stack(state, 2)?;
    if update_pin(&mut borrow_state_mut(state)?.recent_allies, &guid, pinned) {
        let guid = create_string(state, &guid);
        crate::lua_api::script_helpers::fire_named_event_state(
            state,
            "RECENT_ALLY_DATA_UPDATED",
            &[guid],
        );
    }
    Ok(0)
}

fn update_pin(input: &mut RecentAlliesInput, guid: &str, pinned: bool) -> bool {
    if !input.enabled {
        return false;
    }
    let Some(ally) = input
        .entries
        .iter_mut()
        .find(|ally| ally.character_data.guid == guid)
    else {
        return false;
    };
    let expiry = if pinned {
        let Some(expiry) = input.pin_expirations.get(guid).copied() else {
            return false;
        };
        Some(expiry)
    } else {
        None
    };
    let changed = ally.state_data.pin_expiration_date != expiry;
    ally.state_data.pin_expiration_date = expiry;
    changed
}

fn set_recent_ally_note(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let note = String::from_stack(state, 2)?;
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        if !sim.recent_allies.enabled {
            return Ok(0);
        }
        let Some(ally) = sim
            .recent_allies
            .entries
            .iter_mut()
            .find(|ally| ally.character_data.guid == guid)
        else {
            return Ok(0);
        };
        let note = (!note.is_empty()).then_some(note);
        let changed = ally.interaction_data.note != note;
        ally.interaction_data.note = note;
        changed
    };
    if changed {
        let guid = create_string(state, &guid);
        crate::lua_api::script_helpers::fire_named_event_state(
            state,
            "RECENT_ALLY_DATA_UPDATED",
            &[guid],
        );
    }
    Ok(0)
}

fn is_recent_ally_data_ready(state: &mut LuaState) -> LuaResult<u32> {
    let ready = {
        let sim = borrow_state(state)?;
        sim.recent_allies.enabled && sim.recent_allies.data_ready
    };
    state.push(Val::Bool(ready));
    Ok(1)
}

fn request_recent_allies_data(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        if !sim.recent_allies.enabled || sim.recent_allies.data_ready {
            return Ok(0);
        }
        sim.recent_allies.data_ready = true;
    }
    crate::lua_api::script_helpers::fire_named_event_state(state, "RECENT_ALLIES_DATA_READY", &[]);
    Ok(0)
}

fn is_recent_ally_by_guid(state: &mut LuaState) -> LuaResult<u32> {
    query_recent_ally_identity(state, |character| &character.guid)
}

fn is_recent_ally_by_full_name(state: &mut LuaState) -> LuaResult<u32> {
    query_recent_ally_identity(state, |character| &character.full_name)
}

fn query_recent_ally_identity(
    state: &mut LuaState,
    identity: fn(&RecentAllyCharacterData) -> &str,
) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let value = String::from_stack(state, 1)?;
    let found = {
        let sim = borrow_state(state)?;
        sim.recent_allies.enabled
            && sim
                .recent_allies
                .entries
                .iter()
                .any(|ally| identity(&ally.character_data) == value)
    };
    state.push(Val::Bool(found));
    Ok(1)
}

fn is_system_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.recent_allies.enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn is_system_supported(state: &mut LuaState) -> LuaResult<u32> {
    let supported = {
        let sim = borrow_state(state)?;
        sim.recent_allies.support_feature_enabled && !sim.recent_allies.support_excluded
    };
    state.push(Val::Bool(supported));
    Ok(1)
}

fn get_recent_allies(state: &mut LuaState) -> LuaResult<u32> {
    let entries = {
        let sim = borrow_state(state)?;
        if !sim.recent_allies.enabled
            && crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::WowForever
        {
            return Ok(0);
        }
        // Forever declares a non-nil array, even for this simulator disabled state.
        if sim.recent_allies.enabled {
            sim.recent_allies.entries.clone()
        } else {
            Vec::new()
        }
    };
    push_ally_sequence(state, &entries);
    Ok(1)
}

/// `RecentAlliesSearchInfo`: checked status flags are alternatives (the social
/// view ORs its filter options); text, status, and interests must all match.
/// Disabled Recent Allies yields an empty list for the non-nilable result.
fn search_recent_allies(state: &mut LuaState) -> LuaResult<u32> {
    let search = AllySearch::read(state, crate::lua_bridge::stack_val(state, 1));
    let entries: Vec<RecentAllyData> = {
        let sim = borrow_state(state)?;
        let allies = &sim.recent_allies;
        if allies.enabled {
            allies
                .entries
                .iter()
                .filter(|ally| search.matches(ally))
                .cloned()
                .collect()
        } else {
            Vec::new()
        }
    };
    push_ally_sequence(state, &entries);
    Ok(1)
}

struct AllySearch {
    text: String,
    statuses: [bool; 4],
    has_interests: bool,
}

impl AllySearch {
    fn read(state: &mut LuaState, info: Val) -> Self {
        use crate::lua_api::methods::{table_get, val_to_string};
        if !matches!(info, Val::Table(_)) {
            return Self {
                text: String::new(),
                statuses: [false; 4],
                has_interests: false,
            };
        }
        let mut flag = |key| matches!(table_get(state, info, key), Val::Bool(true));
        let statuses = [
            flag("isOnline"),
            flag("isOffline"),
            flag("isDND"),
            flag("isAFK"),
        ];
        let interests = table_get(state, info, "interests");
        let has_interests = match interests {
            Val::Table(table) => state
                .gc
                .tables
                .get(table)
                .is_some_and(|table| !matches!(table.get_int(1), Val::Nil)),
            _ => false,
        };
        let text = table_get(state, info, "searchText");
        Self {
            text: val_to_string(state, text)
                .unwrap_or_default()
                .to_lowercase(),
            statuses,
            has_interests,
        }
    }

    fn matches(&self, ally: &RecentAllyData) -> bool {
        // INFERRED: ally interests are not modeled, so no ally carries a
        // requested interest.
        !self.has_interests && self.matches_text(ally) && self.matches_status(&ally.state_data)
    }

    fn matches_text(&self, ally: &RecentAllyData) -> bool {
        let character = &ally.character_data;
        let note = ally.interaction_data.note.as_deref().unwrap_or("");
        self.text.is_empty()
            || [character.name.as_str(), character.full_name.as_str(), note]
                .iter()
                .any(|field| field.to_lowercase().contains(&self.text))
    }

    fn matches_status(&self, status: &RecentAllyStateData) -> bool {
        let holds = [
            status.is_online,
            !status.is_online,
            status.is_dnd,
            status.is_afk,
        ];
        !self.statuses.contains(&true)
            || self
                .statuses
                .iter()
                .zip(holds)
                .any(|(requested, holds)| *requested && holds)
    }
}

fn push_ally_sequence(state: &mut LuaState, entries: &[RecentAllyData]) {
    let sequence = push_snapshot_table(state);
    for (index, ally) in entries.iter().enumerate() {
        let row = push_ally_table(state, ally);
        set_table_array(state, sequence, (index + 1) as i64, row);
        state.top -= 1;
    }
}

/// Builders leave one table on the VM stack, rooted across all child allocations.
fn push_snapshot_table(state: &mut LuaState) -> Val {
    let table = create_table(state);
    state.push(table);
    table
}

/// Transfer the child's stack root to its already-rooted parent.
fn attach_snapshot_field(state: &mut LuaState, parent: Val, key: &'static str, child: Val) {
    table_set_static(state, parent, key, child);
    state.top -= 1;
}

fn push_ally_table(state: &mut LuaState, ally: &RecentAllyData) -> Val {
    let row = push_snapshot_table(state);
    let status = push_state_table(state, &ally.state_data);
    attach_snapshot_field(state, row, "stateData", status);
    let character = push_character_table(state, &ally.character_data);
    attach_snapshot_field(state, row, "characterData", character);
    let interactions = push_interaction_data_table(state, &ally.interaction_data);
    attach_snapshot_field(state, row, "interactionData", interactions);
    row
}

fn push_state_table(state: &mut LuaState, input: &RecentAllyStateData) -> Val {
    let row = push_snapshot_table(state);
    for (key, value) in [
        ("isOnline", input.is_online),
        ("isDND", input.is_dnd),
        ("isAFK", input.is_afk),
        ("isConvertedLegacyFriend", input.is_converted_legacy_friend),
        (
            "friendRequestSentThisSession",
            input.friend_request_sent_this_session,
        ),
    ] {
        table_set_static(state, row, key, Val::Bool(value));
    }
    set_optional_number(state, row, "pinExpirationDate", input.pin_expiration_date);
    set_optional_string(
        state,
        row,
        "currentLocation",
        input.current_location.as_deref(),
    );
    row
}

fn push_character_table(state: &mut LuaState, input: &RecentAllyCharacterData) -> Val {
    let row = push_snapshot_table(state);
    for (key, value) in [
        ("guid", input.guid.as_str()),
        ("name", input.name.as_str()),
        ("fullName", input.full_name.as_str()),
        ("realmName", input.realm_name.as_str()),
    ] {
        set_optional_string(state, row, key, Some(value));
    }
    for (key, value) in [
        ("level", input.level),
        ("classID", input.class_id),
        ("raceID", input.race_id),
        ("sex", input.sex),
    ] {
        table_set_static(state, row, key, Val::Num(value as f64));
    }
    row
}

fn push_interaction_data_table(state: &mut LuaState, input: &RecentAllyInteractionData) -> Val {
    let row = push_snapshot_table(state);
    set_optional_string(state, row, "note", input.note.as_deref());
    let sequence = push_snapshot_table(state);
    for (index, interaction) in input.interactions.iter().enumerate() {
        let child = push_interaction_table(state, interaction);
        set_table_array(state, sequence, (index + 1) as i64, child);
        state.top -= 1;
    }
    attach_snapshot_field(state, row, "interactions", sequence);
    row
}

fn push_interaction_table(state: &mut LuaState, input: &RecentAllyInteraction) -> Val {
    let row = push_snapshot_table(state);
    table_set_static(state, row, "type", Val::Num(input.interaction_type as f64));
    table_set_static(state, row, "timestamp", Val::Num(input.timestamp as f64));
    set_optional_string(state, row, "description", Some(&input.description));
    let context = push_context_table(state, &input.context_data);
    attach_snapshot_field(state, row, "contextData", context);
    row
}

fn push_context_table(state: &mut LuaState, input: &RecentAllyInteractionContextData) -> Val {
    let row = push_snapshot_table(state);
    for (key, value) in [
        ("itemID", input.item_id),
        (
            "activityDifficultyID",
            input.activity_difficulty_id.map(i64::from),
        ),
        (
            "activityDifficultyLevel",
            input.activity_difficulty_level.map(i64::from),
        ),
    ] {
        set_optional_number(state, row, key, value);
    }
    set_optional_string(state, row, "locationName", input.location_name.as_deref());
    row
}

fn set_optional_number(state: &mut LuaState, row: Val, key: &'static str, value: Option<i64>) {
    if let Some(value) = value {
        table_set_static(state, row, key, Val::Num(value as f64));
    }
}

fn set_optional_string(state: &mut LuaState, row: Val, key: &'static str, value: Option<&str>) {
    if let Some(value) = value {
        let text = create_string(state, value);
        // table_set_static roots the value while interning the field name.
        table_set_static(state, row, key, text);
    }
}
