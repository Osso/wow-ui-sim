//! Native W11 publication (cleanroom-answer-3, Retail 70688 / Forever 70707):
//! the global `Kiosk` table, one common inactive gate returning 0 values from
//! every gated method, `GetKioskLoginInfo` ungated, and exact per-build member
//! sets. Host-supplied session inputs remain simulator scenario state.
//!
//! INFERRED (R88fd (native evidence pending)): host-supplied kiosk session inputs.
//! Active-branch Forever behavior follows cleanroom-answer (2026-12-16);
//! Retail has no native reconstruction, so the same branch is INFERRED there.

use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, table_get};
use crate::lua_bridge::{TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::closure::RustFn;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val, runtime_error};

const LOBBY_MODE: u8 = 0;
const ACTIVE_MODE: u8 = 1;
const EXPIRED_MODE: u8 = 2;
const THRESHOLD1: f32 = 300.0;
const THRESHOLD2: f32 = 60.0;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct KioskSession {
    pub enabled: bool,
    pub competitive: bool,
    pub login_info: Option<KioskLoginInfo>,
    mode: u8,
    elapsed_time: f32,
    duration: f32,
    threshold1: f32,
    threshold1_active: bool,
    threshold2: f32,
    threshold2_active: bool,
    housing_reset_pending: bool,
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
    let methods: [(&str, RustFn); 7] = [
        ("StartSession", start_session),
        ("IsExpired", is_expired),
        // INFERRED best guess: active EnableGodMode sends a packet, arity UNKNOWN.
        ("EnableGodMode", zero_result),
        ("IsInLobby", is_in_lobby),
        ("RequestHousingReset", zero_result),
        ("IsHousingResetPending", is_housing_reset_pending),
        ("ShutdownSession", shutdown_session),
    ];
    for (name, func) in methods {
        table_set_rust_fn_static(state, namespace, name, func)?;
    }
    register_profile_gated(state, namespace)
}

fn register_profile_gated(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    #[cfg(feature = "client-retail")]
    table_set_rust_fn_static(
        state,
        namespace,
        "GetCharacterTemplateSetIndex",
        zero_result,
    )?;
    #[cfg(feature = "client-wowforever")]
    for name in [
        "GetCharacterTemplateSetID",
        "GetSessionDuration",
        "GetSecondsRemaining",
        "IsSessionTimed",
        "ShouldDeleteAllCharacters",
    ] {
        table_set_rust_fn_static(state, namespace, name, zero_result)?;
    }
    Ok(())
}

fn zero_result(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn start_session(state: &mut LuaState) -> LuaResult<u32> {
    let Some(duration) = parse_start_duration(state) else {
        return Ok(0);
    };
    let mut sim = borrow_state_mut(state)?;
    let session = &mut sim.kiosk_session;
    if !session.enabled {
        return Ok(0);
    }
    // VERIFIED (Forever): condition passed; Retail shares this branch INFERRED.
    session.elapsed_time = 0.0;
    session.threshold1 = THRESHOLD1;
    session.threshold2 = THRESHOLD2;
    session.mode = ACTIVE_MODE;
    session.duration = duration;
    session.threshold1_active = duration > THRESHOLD1;
    session.threshold2_active = duration > THRESHOLD2;
    Ok(0)
}

fn parse_start_duration(state: &LuaState) -> Option<f32> {
    #[cfg(feature = "client-wowforever")]
    {
        match stack_val(state, 1) {
            Val::Num(value) if value.is_finite() && value >= 0.0 => Some(value as f32),
            _ => None,
        }
    }
    #[cfg(not(feature = "client-wowforever"))]
    {
        let _ = state;
        Some(0.0)
    }
}

fn shutdown_session(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let session = &mut sim.kiosk_session;
    if !session.enabled {
        return Ok(0);
    }
    session.elapsed_time = 0.0;
    session.mode = LOBBY_MODE;
    session.threshold1 = THRESHOLD1;
    session.threshold1_active = false;
    session.threshold2 = THRESHOLD2;
    session.threshold2_active = false;
    // VERIFIED: ShutdownSession does not write `enabled` or `pending`.
    Ok(0)
}

fn is_expired(state: &mut LuaState) -> LuaResult<u32> {
    let expired = active_session_field(state, |session| session.mode == EXPIRED_MODE)?;
    let Some(expired) = expired else {
        return Ok(0);
    };
    state.push(Val::Bool(expired));
    Ok(1)
}

fn is_in_lobby(state: &mut LuaState) -> LuaResult<u32> {
    let in_lobby = active_session_field(state, |session| session.mode == LOBBY_MODE)?;
    let Some(in_lobby) = in_lobby else {
        return Ok(0);
    };
    state.push(Val::Bool(in_lobby));
    Ok(1)
}

fn is_housing_reset_pending(state: &mut LuaState) -> LuaResult<u32> {
    let pending = active_session_field(state, |session| session.housing_reset_pending)?;
    let Some(pending) = pending else {
        return Ok(0);
    };
    state.push(Val::Bool(pending));
    Ok(1)
}

fn active_session_field<T>(
    state: &LuaState,
    read: impl FnOnce(&KioskSession) -> T,
) -> LuaResult<Option<T>> {
    let sim = borrow_state(state)?;
    Ok(sim.kiosk_session.enabled.then(|| read(&sim.kiosk_session)))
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
        ..Default::default()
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
