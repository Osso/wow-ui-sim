//! Native W11 publication (cleanroom-answer-3, Retail 70688 / Forever 70707):
//! the global `Kiosk` table, one common inactive gate returning 0 values from
//! every gated method, `GetKioskLoginInfo` ungated, and exact per-build member
//! sets. Host-supplied session inputs remain simulator scenario state.
//!
//! INFERRED (R88fd (native evidence pending)): host-supplied kiosk session inputs.

use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, table_get};
use crate::lua_bridge::{TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val, runtime_error};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct KioskSession {
    pub enabled: bool,
    pub competitive: bool,
    pub login_info: Option<KioskLoginInfo>,
    #[cfg(feature = "client-wowforever")]
    blizzcon: blizzcon::Session,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct KioskLoginInfo {
    pub account_name: String,
    pub password: String,
    pub realm_address: String,
}

#[cfg(feature = "client-wowforever")]
mod blizzcon;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "Kiosk")?;
    table_set_rust_fn_static(state, namespace, "IsEnabled", is_enabled)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "IsCompetitiveModeEnabled",
        is_competitive_mode_enabled,
    )?;
    table_set_rust_fn_static(state, namespace, "GetKioskLoginInfo", get_kiosk_login_info)?;
    register_gated(state, namespace)?;
    #[cfg(feature = "client-wowforever")]
    blizzcon::register(state, namespace)?;
    Ok(())
}

fn register_gated(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    for name in [
        "StartSession",
        "IsExpired",
        "EnableGodMode",
        "IsInLobby",
        "RequestHousingReset",
        "IsHousingResetPending",
        "ShutdownSession",
        #[cfg(feature = "client-retail")]
        "GetCharacterTemplateSetIndex",
    ] {
        table_set_rust_fn_static(state, namespace, name, inactive_zero)?;
    }
    #[cfg(feature = "client-wowforever")]
    for name in [
        "GetCharacterTemplateSetID",
        "GetSessionDuration",
        "GetSecondsRemaining",
        "IsSessionTimed",
        "ShouldDeleteAllCharacters",
    ] {
        table_set_rust_fn_static(state, namespace, name, inactive_zero)?;
    }
    Ok(())
}

/// Gated methods return 0 values while the kiosk is inactive
/// (cleanroom-answer-3, VERIFIED). Active-branch return counts and effects are
/// UNKNOWN, so active calls report an unresolved native outcome without
/// clearing the supplied session state.
fn inactive_zero(state: &mut LuaState) -> LuaResult<u32> {
    if borrow_state(state)?.kiosk_session.enabled {
        return Err(runtime_error(
            "native-unknown: kiosk gated method active outcome is unestablished",
        ));
    }
    Ok(0)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    let builder = builder.set_function("SetKioskSession", set_kiosk_session)?;
    #[cfg(feature = "client-wowforever")]
    let builder = blizzcon::register_admin(builder)?;
    Ok(builder)
}

fn is_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.kiosk_session.enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn is_competitive_mode_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.kiosk_session.competitive;
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn get_kiosk_login_info(state: &mut LuaState) -> LuaResult<u32> {
    let info = borrow_state(state)?.kiosk_session.login_info.clone();
    let Some(info) = info else {
        return Ok(0);
    };
    for value in [&info.account_name, &info.password, &info.realm_address] {
        let value = Val::Str(state.gc.intern_string(value.as_bytes()));
        state.push(value);
    }
    Ok(3)
}

fn set_kiosk_session(state: &mut LuaState) -> LuaResult<u32> {
    let session = read_kiosk_session(state, stack_val(state, 1))?;
    borrow_state_mut(state)?.kiosk_session = session;
    Ok(0)
}

fn read_kiosk_session(state: &mut LuaState, value: Val) -> LuaResult<KioskSession> {
    let Val::Table(table) = value else {
        return Err(runtime_error(
            "A_Admin.SetKioskSession: expected a session table",
        ));
    };
    Ok(KioskSession {
        enabled: read_boolean(state, table, "enabled")?,
        competitive: read_boolean(state, table, "competitive")?,
        login_info: read_login_info(state, table)?,
        #[cfg(feature = "client-wowforever")]
        blizzcon: Default::default(),
    })
}

fn read_boolean(state: &mut LuaState, table: GcRef<Table>, key: &str) -> LuaResult<bool> {
    match table_get(state, Val::Table(table), key) {
        Val::Bool(value) => Ok(value),
        _ => Err(runtime_error(format!(
            "A_Admin.SetKioskSession: {key} must be a boolean"
        ))),
    }
}

fn read_login_info(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<Option<KioskLoginInfo>> {
    let account_name = read_optional_string(state, table, "accountName")?;
    let password = read_optional_string(state, table, "password")?;
    let realm_address = read_optional_string(state, table, "realmAddress")?;
    match (account_name, password, realm_address) {
        (None, None, None) => Ok(None),
        (Some(account_name), Some(password), Some(realm_address)) => Ok(Some(KioskLoginInfo {
            account_name,
            password,
            realm_address,
        })),
        _ => Err(runtime_error(
            "A_Admin.SetKioskSession: login fields must be supplied together",
        )),
    }
}

fn read_optional_string(
    state: &mut LuaState,
    table: GcRef<Table>,
    key: &str,
) -> LuaResult<Option<String>> {
    let value = table_get(state, Val::Table(table), key);
    match value {
        Val::Nil => Ok(None),
        Val::Str(reference) => state
            .gc
            .string_arena
            .get(reference)
            .and_then(|value| std::str::from_utf8(value.data()).ok())
            .map(str::to_owned)
            .map(Some)
            .ok_or_else(|| runtime_error(format!("A_Admin.SetKioskSession: invalid {key}"))),
        _ => Err(runtime_error(format!(
            "A_Admin.SetKioskSession: {key} must be a string or nil"
        ))),
    }
}
