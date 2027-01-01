//! `C_CharacterServices` probe surface backed by `SimState.character_services`.
//!
//! Wrath has no service display, assignment or live-region copy.

use crate::c_api::c_login::character_roster::needs_control_popup;
use crate::c_api::helpers::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, table_set};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[cfg(not(feature = "client-wrath"))]
mod assignments;
#[cfg(not(feature = "client-wrath"))]
mod display_inputs;
pub mod display_model;
#[cfg(not(feature = "client-wrath"))]
mod display_queries;

/// Host-supplied state queried by `C_CharacterServices`.
#[derive(Debug, Default, Clone)]
pub struct CharacterServicesState {
    /// Active character-upgrade boost type id, or `None` when no boost
    /// purchase is pending. Retail values include 5 for the level-60 boost.
    pub active_upgrade_boost_type: Option<i32>,
    /// Active class-trial boost type id, or `None` when no trial is running.
    pub active_class_trial_boost_type: Option<i32>,
    /// True when the queued-upgrade GUID's type bits are nonzero.
    pub queued_upgrade_guid_type_nonzero: bool,
    /// R54 local session request, independent of active purchase/trial services.
    pub automatic_boost_type: Option<i32>,
    /// Independent optional GUID; ordinary valid GUID strings are retained.
    pub automatic_boost_character_guid: Option<String>,
    /// Host-provided trial-boost availability for Retail.
    pub trial_boost_enabled: bool,
    /// Host-supplied live-region character-copy eligibility.
    pub live_character_copy_enabled: bool,
    /// Host-supplied live-region list discovery eligibility.
    pub live_character_list_enabled: bool,
    /// Host-supplied live-region account-data copy eligibility.
    pub live_account_copy_enabled: bool,
    /// Host-supplied live-region key-bindings copy eligibility.
    pub live_key_bindings_copy_enabled: bool,
    /// Supplied offline character-service presentation.
    pub display_inputs: display_model::ServiceDisplayInputs,
}

impl CharacterServicesState {
    /// Explicit host notification for the verified realm-disconnect clear.
    /// The simulator has no native network callback wiring or Lua endpoint here.
    /// Logout and direct-screen boot are not realm-disconnect notifications.
    pub fn on_realm_disconnect(&mut self) {
        self.automatic_boost_type = None;
    }
}

pub(crate) fn register_c_character_services_surface(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_CharacterServices")?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetActiveCharacterUpgradeBoostType",
        get_active_character_upgrade_boost_type,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetActiveClassTrialBoostType",
        get_active_class_trial_boost_type,
    )?;
    #[cfg(not(feature = "client-wrath"))]
    display_queries::register(state, table_ref)?;
    register_automatic_boost_surface(state, table_ref)?;
    register_live_copy_surface(state, table_ref)?;
    #[cfg(not(feature = "client-wrath"))]
    assignments::register(state, table_ref)?;
    if ACTIVE != ClientProfile::Wrath {
        register_name_and_token_queries(state, table_ref)?;
    }
    register_public_surface(state)?;
    let screen_kind = borrow_state(state)?.screen_kind;
    update_queued_upgrade_registration(state, screen_kind)
}

fn register_live_copy_surface(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    if ACTIVE == ClientProfile::Wrath {
        return Ok(());
    }
    let copies: [(&str, rilua::RustFn); 3] = [
        (
            "IsLiveRegionCharacterListEnabled",
            live_character_list_enabled,
        ),
        (
            "IsLiveRegionCharacterCopyEnabled",
            live_character_copy_enabled,
        ),
        ("IsLiveRegionAccountCopyEnabled", live_account_copy_enabled),
    ];
    for (name, function) in copies {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    if !ACTIVE.shares_retail_12_api() {
        return Ok(());
    }
    let modern: [(&str, rilua::RustFn); 2] = [
        (
            "IsRealmlessRealmSelectionEnabled",
            realmless_selection_enabled,
        ),
        (
            "IsLiveRegionKeyBindingsCopyEnabled",
            live_key_bindings_copy_enabled,
        ),
    ];
    for (name, function) in modern {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

/// A constant of the client: true on Forever (VERIFIED, clean-room 548). Retail and PTR have realms
/// (INFERRED: false).
fn realmless_selection_enabled(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(ACTIVE == ClientProfile::WowForever));
    Ok(1)
}

fn live_character_list_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?
        .character_services
        .live_character_list_enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn live_character_copy_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?
        .character_services
        .live_character_copy_enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn live_account_copy_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?
        .character_services
        .live_account_copy_enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn live_key_bindings_copy_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?
        .character_services
        .live_key_bindings_copy_enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn register_name_and_token_queries(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    for (name, function) in [
        ("CapitalizeCharName", capitalize_char_name as rilua::RustFn),
        // The model has no paid transfer and no boost token.
        (
            "ArePaidCharacterTransfersBetweenBnetAccountsEnabled",
            no_service,
        ),
        ("HasRequiredBoostForUnrevoke", no_service),
    ] {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

/// INFERRED from the rule for character names: the first letter is a capital, the others are
/// small. A realm after the hyphen stays as it is.
fn capitalize_char_name(state: &mut LuaState) -> LuaResult<u32> {
    let text = String::from_stack(state, 1)?;
    let (name, realm) = text.split_at(text.find('-').unwrap_or(text.len()));
    let mut letters = name.chars();
    let first = letters.next().into_iter().flat_map(char::to_uppercase);
    let rest = letters.flat_map(char::to_lowercase);
    let name: String = first.chain(rest).chain(realm.chars()).collect();
    let name = create_string(state, &name);
    state.push(name);
    Ok(1)
}

fn no_service(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

fn register_public_surface(state: &mut LuaState) -> LuaResult<()> {
    if ACTIVE == ClientProfile::Wrath {
        return Ok(());
    }
    let namespace = ensure_namespace(state, "C_CharacterServicesPublic")?;
    table_set_rust_fn_static(state, namespace, "ShouldSeeControlPopup", control_popup)
}

/// VERIFIED (answer 345, part 7a): Mists always stores false. INFERRED on Era and Anniversary.

fn control_popup(state: &mut LuaState) -> LuaResult<u32> {
    let limit = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => Some(80),
        ClientProfile::WowForever => Some(60),
        _ => None,
    };
    let shown = {
        let sim = borrow_state(state)?;
        limit.is_some_and(|limit| needs_control_popup(&sim, limit))
    };
    state.push(Val::Bool(shown));
    Ok(1)
}

pub(crate) fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    if ACTIVE != ClientProfile::Wrath {
        builder.set_function(
            "SetLiveRegionCharacterListEnabled",
            supply_live_character_list,
        )
    } else {
        Ok(builder)
    }
}

#[cfg(feature = "retail-12-1-5")]
fn query_trial_boost(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.character_services.trial_boost_enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

#[cfg(feature = "retail-12-1-5")]
pub(crate) fn register_trial_boost_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    builder.set_function("SetTrialBoostEnabled", supply_trial_boost)
}

#[cfg(not(feature = "client-wrath"))]
pub(crate) fn register_display_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    display_inputs::register_admin(builder)
}

#[cfg(feature = "retail-12-1-5")]
fn supply_trial_boost(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .character_services
        .trial_boost_enabled = enabled;
    Ok(0)
}

fn supply_live_character_list(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .character_services
        .live_character_list_enabled = enabled;
    Ok(0)
}

// INFERRED PTR publication: R54 Retail VERIFIED (answers4584), selected PTR
// CharacterSelect.lua2153,2160-61,2182-83; generated declarations are absent.
// The nil Set* calls use the existing R54 writer cases, with unchanged wrappers.
fn register_automatic_boost_surface(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    if crate::client_profile::ACTIVE.has_classic_glue()
        || matches!(
            crate::client_profile::ACTIVE,
            crate::client_profile::ClientProfile::Retail
                | crate::client_profile::ClientProfile::Ptr
                | crate::client_profile::ClientProfile::WowForever
        )
    {
        // Normal initial registration precedes the existing protected wrappers.
        for (name, function) in [
            ("GetAutomaticBoost", get_automatic_boost as rilua::RustFn),
            (
                "GetAutomaticBoostCharacter",
                get_automatic_boost_character as rilua::RustFn,
            ),
            ("SetAutomaticBoost", set_automatic_boost as rilua::RustFn),
            (
                "SetAutomaticBoostCharacter",
                set_automatic_boost_character as rilua::RustFn,
            ),
        ] {
            table_set_rust_fn_static(state, table_ref, name, function)?;
        }
    }
    Ok(())
}

pub(crate) fn update_queued_upgrade_registration(
    state: &mut LuaState,
    screen_kind: crate::screen::ScreenKind,
) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_CharacterServices")?;
    let should_register_queued_upgrade = screen_kind.is_glue()
        && (ACTIVE.has_classic_glue()
            || matches!(
                ACTIVE,
                ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
            ));
    if should_register_queued_upgrade {
        table_set_rust_fn_static(state, namespace, "HasQueuedUpgrade", has_queued_upgrade)?;
    } else {
        table_set(state, Val::Table(namespace), "HasQueuedUpgrade", Val::Nil);
    }

    update_trial_boost_registration(state, namespace, screen_kind.is_glue())
}

/// `IsTrialBoostEnabled` exists in the glue environment only (clean room answer 377).
/// No stock Wrath file calls it.
fn update_trial_boost_registration(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
    is_glue: bool,
) -> LuaResult<()> {
    if is_glue && ACTIVE != ClientProfile::Wrath {
        table_set_rust_fn_static(state, namespace, "IsTrialBoostEnabled", query_trial_boost)
    } else {
        table_set(
            state,
            Val::Table(namespace),
            "IsTrialBoostEnabled",
            Val::Nil,
        );
        Ok(())
    }
}

#[cfg(not(feature = "retail-12-1-5"))]
fn query_trial_boost(state: &mut LuaState) -> LuaResult<u32> {
    // The nonzero path also needs service-table data that the simulator does not model.
    let status_byte = borrow_state(state)?.name_reservation_feature_status;
    if status_byte != 0 {
        return Err(rilua::runtime_error(
            "C_CharacterServices.IsTrialBoostEnabled is unmodelled for nonzero feature status",
        ));
    }

    state.push(Val::Bool(false));
    Ok(1)
}

fn get_active_character_upgrade_boost_type(state: &mut LuaState) -> LuaResult<u32> {
    let boost_type = borrow_state(state)?
        .character_services
        .active_upgrade_boost_type;
    match boost_type {
        Some(t) => state.push(Val::Num(t as f64)),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn get_active_class_trial_boost_type(state: &mut LuaState) -> LuaResult<u32> {
    let trial_type = borrow_state(state)?
        .character_services
        .active_class_trial_boost_type;
    match trial_type {
        Some(t) => state.push(Val::Num(t as f64)),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

// R54: independent local session values, not a server purchase record.
fn get_automatic_boost(state: &mut LuaState) -> LuaResult<u32> {
    let boost = borrow_state(state)?.character_services.automatic_boost_type;
    if let Some(boost) = boost {
        state.push(Val::Num(f64::from(boost)));
        Ok(1)
    } else {
        // Absence returning no values is INFERRED; consumers use assignment nil.
        Ok(0)
    }
}

fn get_automatic_boost_character(state: &mut LuaState) -> LuaResult<u32> {
    let guid = borrow_state(state)?
        .character_services
        .automatic_boost_character_guid
        .clone();
    let result = guid
        .as_deref()
        .map(|guid| create_string(state, guid))
        .unwrap_or(Val::Nil);
    state.push(result);
    Ok(1)
}

fn set_automatic_boost(state: &mut LuaState) -> LuaResult<u32> {
    // Existing shared readers cover ordinary int32/nil. Broader native writer
    // conversions and errors are UNKNOWN and are not asserted by conformance tests.
    let boost = Option::<i32>::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .character_services
        .automatic_boost_type = boost;
    Ok(0)
}

fn set_automatic_boost_character(state: &mut LuaState) -> LuaResult<u32> {
    // Full native GUID grammar/format failure behavior is not modeled here.
    let guid = Option::<String>::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .character_services
        .automatic_boost_character_guid = guid;
    Ok(0)
}
fn has_queued_upgrade(state: &mut LuaState) -> LuaResult<u32> {
    let queued = borrow_state(state)?
        .character_services
        .queued_upgrade_guid_type_nonzero;
    state.push(Val::Bool(queued));
    Ok(1)
}
