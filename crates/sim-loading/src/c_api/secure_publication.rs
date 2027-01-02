//! Secure publication of Retail and Forever, driven by the verified R88y registration table. Evidence: pr46-49-decomp-answers.md, sections R88y.y1.

use super::secure_publication_data::{
    CONTEXT_BOTH, CONTEXT_GAME, CONTEXT_GLUE, INFERRED_ROW_COUNT, SOURCE_ROW_COUNT, SOURCE_SHA256,
    UNRECOVERED_MEMBERS, VERIFIED_MEMBERS,
};
use super::{
    global_val, register_namespace_function_with_flags, register_namespace_value_with_flags,
    register_namespace_values_with_flags, set_global_val,
};
use crate::lua_api::globals::security::{
    SECURE_ENV_BASE_NAMES_KEY, native_registration_destinations, secure_env_table,
    set_secure_env_key_state,
};
use crate::lua_api::methods::{create_table, registry_get, registry_set, table_get, table_set};
use crate::screen::ScreenKind;
use rilua::vm::closure::{Closure, LuaClosure, RustClosure};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

// The flags are measurements of Retail and Forever. PTR publishes ordinary functions only.
pub const PTR_FLAG: u8 = 1;

pub fn register_namespace_function_from_r88y(
    state: &mut LuaState,
    namespace: &str,
    member: &str,
    function: rilua::RustFn,
) -> LuaResult<()> {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Ptr {
        return register_namespace_function_with_flags(
            state, namespace, member, function, PTR_FLAG,
        );
    }
    if !crate::client_profile::has_secure_publication_table() {
        return Err(runtime_error(
            "secure publication is available only for Retail 12.1.5 and Forever",
        ));
    }
    let flag = verified_r88y_flag(namespace, member).ok_or_else(|| {
        runtime_error(format!(
            "R88y has no VERIFIED flag for {namespace}.{member}"
        ))
    })?;
    register_namespace_function_with_flags(state, namespace, member, function, flag)
}

const ORDINARY_SNAPSHOT_KEY: &str = "__wow_r88y_ordinary_snapshot";
const SECURE_SNAPSHOT_KEY: &str = "__wow_r88y_secure_snapshot";

pub fn publish_verified_secure_namespace_members(
    state: &mut LuaState,
    screen_kind: ScreenKind,
) -> LuaResult<usize> {
    if !crate::client_profile::has_secure_publication_table() {
        return Ok(0);
    }

    debug_assert_eq!(
        VERIFIED_MEMBERS.len() + INFERRED_ROW_COUNT,
        SOURCE_ROW_COUNT
    );
    let (ordinary_snapshots, secure_snapshots) = registry_snapshot_tables(state)?;
    let (unmodeled, context_counts) =
        publish_verified_manifest_rows(state, screen_kind, ordinary_snapshots, secure_snapshots)?;
    trace_r88y_manifest(context_counts);
    remove_public_private_auras(state)?;
    Ok(unmodeled)
}

/// Each member of this namespace has flag 2 (VERIFIED), so ordinary code gets no table.
fn remove_public_private_auras(state: &mut LuaState) -> LuaResult<()> {
    let (ordinary, _) = namespace_tables(state, "C_UnitAurasPrivate")?;
    if matches!(ordinary, Val::Table(_)) {
        set_global_val(state, "C_UnitAurasPrivate", Val::Nil);
    }
    Ok(())
}

fn registry_snapshot_tables(state: &mut LuaState) -> LuaResult<(Val, Val)> {
    Ok((
        registry_snapshot_table(state, ORDINARY_SNAPSHOT_KEY)?,
        registry_snapshot_table(state, SECURE_SNAPSHOT_KEY)?,
    ))
}

fn publish_verified_manifest_rows(
    state: &mut LuaState,
    screen_kind: ScreenKind,
    ordinary_snapshots: Val,
    secure_snapshots: Val,
) -> LuaResult<(usize, [usize; 3])> {
    let mut unmodeled = 0;
    let mut context_counts = [0usize; 3];
    for &(namespace, member, flag, context) in publication_members() {
        let context_is_active =
            count_registration_context(context, &mut context_counts, screen_kind)?;
        if !publish_and_snapshot_member(
            state,
            namespace,
            member,
            flag,
            context_is_active,
            ordinary_snapshots,
            secure_snapshots,
        )? {
            unmodeled += 1;
        }
    }
    Ok((unmodeled, context_counts))
}

fn count_registration_context(
    context: u8,
    counts: &mut [usize; 3],
    screen_kind: ScreenKind,
) -> LuaResult<bool> {
    match context {
        CONTEXT_GAME => {
            counts[0] += 1;
            Ok(screen_kind == ScreenKind::Game)
        }
        CONTEXT_GLUE => {
            counts[1] += 1;
            Ok(screen_kind.is_glue())
        }
        CONTEXT_BOTH => {
            counts[2] += 1;
            Ok(true)
        }
        _ => Err(runtime_error("unsupported R88y registration context")),
    }
}
fn publish_and_snapshot_member(
    state: &mut LuaState,
    namespace: &str,
    member: &str,
    flag: u8,
    context_is_active: bool,
    ordinary_snapshots: Val,
    secure_snapshots: Val,
) -> LuaResult<bool> {
    let (ordinary_history, secure_history, previous) = snapshot_member_history(
        state,
        ordinary_snapshots,
        secure_snapshots,
        namespace,
        member,
    )?;
    let implemented = if context_is_active {
        publish_verified_member(state, namespace, member, flag, previous.0, previous.1)?
    } else {
        preserve_inactive_member(state, namespace, member)?
    };
    snapshot_current_member(state, namespace, member, ordinary_history, secure_history)?;
    Ok(implemented)
}

fn snapshot_member_history(
    state: &mut LuaState,
    ordinary_snapshots: Val,
    secure_snapshots: Val,
    namespace: &str,
    member: &str,
) -> LuaResult<(Val, Val, (Val, Val))> {
    let ordinary = namespace_snapshot_table(state, ordinary_snapshots, namespace)?;
    let secure = namespace_snapshot_table(state, secure_snapshots, namespace)?;
    let previous = (
        table_get(state, ordinary, member),
        table_get(state, secure, member),
    );
    Ok((ordinary, secure, previous))
}

fn preserve_inactive_member(
    state: &mut LuaState,
    namespace: &str,
    member: &str,
) -> LuaResult<bool> {
    let (ordinary, secure) = namespace_tables(state, namespace)?;
    let ordinary_implemented = function_value(table_get(state, ordinary, member)).is_some();
    let secure_implemented = function_value(table_get(state, secure, member)).is_some();
    let preserve_fixed_base = is_fixed_base_copy(state, namespace, member)?;
    remove_namespace_member(state, namespace, member, true, !preserve_fixed_base)?;
    Ok(ordinary_implemented || secure_implemented)
}

fn snapshot_current_member(
    state: &mut LuaState,
    namespace: &str,
    member: &str,
    ordinary_history: Val,
    secure_history: Val,
) -> LuaResult<()> {
    let (ordinary, secure) = namespace_tables(state, namespace)?;
    let ordinary_value = table_get(state, ordinary, member);
    let secure_value = table_get(state, secure, member);
    store_snapshot(state, ordinary_history, member, ordinary_value);
    store_snapshot(state, secure_history, member, secure_value);
    Ok(())
}

fn trace_r88y_manifest(context_counts: [usize; 3]) {
    tracing::trace!(
        source_sha256 = SOURCE_SHA256,
        source_rows = SOURCE_ROW_COUNT,
        published_rows = publication_members().len(),
        inferred_rows = INFERRED_ROW_COUNT,
        verified_game_context_rows = context_counts[0],
        verified_glue_context_rows = context_counts[1],
        verified_both_context_rows = context_counts[2],
        "apply Retail secure-publication flags"
    );
}

fn registry_snapshot_table(state: &mut LuaState, key: &'static str) -> LuaResult<Val> {
    match registry_get(state, key) {
        table @ Val::Table(_) => Ok(table),
        Val::Nil => {
            let table = create_table(state);
            registry_set(state, key, table);
            Ok(table)
        }
        value => Err(runtime_error(format!(
            "R88y registry entry {key} is {}, not a table",
            value.type_name()
        ))),
    }
}

fn namespace_snapshot_table(
    state: &mut LuaState,
    snapshots: Val,
    namespace: &str,
) -> LuaResult<Val> {
    match table_get(state, snapshots, namespace) {
        table @ Val::Table(_) => Ok(table),
        Val::Nil => {
            let table = create_table(state);
            table_set(state, snapshots, namespace, table);
            Ok(table)
        }
        value => Err(runtime_error(format!(
            "R88y snapshot for {namespace} is {}, not a table",
            value.type_name()
        ))),
    }
}

fn store_snapshot(state: &mut LuaState, snapshot: Val, member: &str, value: Val) {
    let stored = function_value(value).unwrap_or(Val::Bool(false));
    table_set(state, snapshot, member, stored);
}

fn snapshot_changed(previous: Val, current: Val) -> bool {
    match previous {
        Val::Nil => false,
        Val::Bool(false) => matches!(current, Val::Function(_)),
        Val::Function(_) => previous != current,
        _ => true,
    }
}
fn publish_verified_member(
    state: &mut LuaState,
    namespace: &str,
    member: &str,
    flag: u8,
    previous_ordinary: Val,
    previous_secure: Val,
) -> LuaResult<bool> {
    let (ordinary_namespace, secure_namespace) = namespace_tables(state, namespace)?;
    let ordinary = table_get(state, ordinary_namespace, member);
    let secure = table_get(state, secure_namespace, member);
    let destinations = native_registration_destinations(flag);
    route_verified_member_by_destinations(
        state,
        namespace,
        member,
        flag,
        destinations,
        (ordinary, secure),
        (previous_ordinary, previous_secure),
    )
}

fn route_verified_member_by_destinations(
    state: &mut LuaState,
    namespace: &str,
    member: &str,
    flag: u8,
    destinations: (bool, bool),
    values: (Val, Val),
    previous: (Val, Val),
) -> LuaResult<bool> {
    let (ordinary, secure) = values;
    match destinations {
        (true, true) => publish_to_both(state, namespace, member, flag, values, previous),
        (true, false) => {
            let secure_base_copy = is_fixed_base_copy(state, namespace, member)?;
            publish_ordinary_only(
                state,
                namespace,
                member,
                flag,
                ordinary,
                secure,
                secure_base_copy,
            )
        }
        (false, true) => publish_secure_only(state, namespace, member, flag, ordinary, secure),
        (false, false) => {
            remove_namespace_member(state, namespace, member, true, true)?;
            remove_namespace_member(state, namespace, member, false, true)?;
            Ok(false)
        }
    }
}
fn publish_to_both(
    state: &mut LuaState,
    namespace: &str,
    member: &str,
    flag: u8,
    values: (Val, Val),
    previous: (Val, Val),
) -> LuaResult<bool> {
    let handlers = (function_value(values.0), function_value(values.1));
    match handlers {
        (Some(ordinary), Some(secure)) => update_existing_dual_handler(
            state,
            namespace,
            member,
            flag,
            (ordinary, secure),
            previous,
        ),
        (Some(ordinary), None) => publish_from_ordinary(state, namespace, member, flag, ordinary),
        (None, Some(secure)) => {
            publish_from_secure(state, namespace, member, flag, secure, previous.1)
        }
        (None, None) => remove_missing_dual_handler(state, namespace, member, previous),
    }
}

fn update_existing_dual_handler(
    state: &mut LuaState,
    namespace: &str,
    member: &str,
    flag: u8,
    handlers: (Val, Val),
    previous: (Val, Val),
) -> LuaResult<bool> {
    update_changed_dual_handler(
        state, namespace, member, flag, handlers.0, handlers.1, previous.0, previous.1,
    )?;
    Ok(true)
}

fn remove_missing_dual_handler(
    state: &mut LuaState,
    namespace: &str,
    member: &str,
    previous: (Val, Val),
) -> LuaResult<bool> {
    remove_stale_secure_handler(state, namespace, member, previous.0, previous.1)?;
    Ok(false)
}

fn publish_from_ordinary(
    state: &mut LuaState,
    namespace: &str,
    member: &str,
    flag: u8,
    ordinary: Val,
) -> LuaResult<bool> {
    let secure = separate_flag3_destination_function_object(state, ordinary, flag)?;
    set_member_in_both(state, namespace, member, ordinary, secure, flag)?;
    Ok(true)
}

fn publish_from_secure(
    state: &mut LuaState,
    namespace: &str,
    member: &str,
    flag: u8,
    secure: Val,
    previous_secure: Val,
) -> LuaResult<bool> {
    if matches!(previous_secure, Val::Function(_)) {
        // Public-table cleanup does not revoke a prior secure registration.
        return Ok(true);
    }
    let ordinary = separate_flag3_destination_function_object(state, secure, flag)?;
    set_member_in_both(state, namespace, member, ordinary, secure, flag)?;
    Ok(true)
}
fn update_changed_dual_handler(
    state: &mut LuaState,
    namespace: &str,
    member: &str,
    flag: u8,
    ordinary: Val,
    secure: Val,
    previous_ordinary: Val,
    previous_secure: Val,
) -> LuaResult<()> {
    let Some((ordinary_value, secure_value)) = changed_dual_destinations(
        state,
        flag,
        ordinary,
        secure,
        previous_ordinary,
        previous_secure,
    )?
    else {
        return Ok(());
    };
    if ordinary_value != ordinary || secure_value != secure {
        set_member_in_both(state, namespace, member, ordinary_value, secure_value, flag)?;
    }
    Ok(())
}

fn changed_dual_destinations(
    state: &mut LuaState,
    flag: u8,
    ordinary: Val,
    secure: Val,
    previous_ordinary: Val,
    previous_secure: Val,
) -> LuaResult<Option<(Val, Val)>> {
    let ordinary_changed = snapshot_changed(previous_ordinary, ordinary);
    let secure_changed = snapshot_changed(previous_secure, secure);
    match (ordinary_changed, secure_changed) {
        (true, false) => clone_ordinary_destination(state, ordinary, flag).map(Some),
        (false, true) => clone_secure_destination(state, secure, flag).map(Some),
        (true, true) | (false, false) if ordinary == secure => {
            clone_ordinary_destination(state, ordinary, flag).map(Some)
        }
        _ => Ok(None),
    }
}

fn clone_ordinary_destination(
    state: &mut LuaState,
    ordinary: Val,
    flag: u8,
) -> LuaResult<(Val, Val)> {
    let secure = separate_flag3_destination_function_object(state, ordinary, flag)?;
    Ok((ordinary, secure))
}

fn clone_secure_destination(state: &mut LuaState, secure: Val, flag: u8) -> LuaResult<(Val, Val)> {
    let ordinary = separate_flag3_destination_function_object(state, secure, flag)?;
    Ok((ordinary, secure))
}

fn remove_stale_secure_handler(
    state: &mut LuaState,
    namespace: &str,
    member: &str,
    previous_ordinary: Val,
    previous_secure: Val,
) -> LuaResult<()> {
    if matches!(previous_ordinary, Val::Function(_)) || matches!(previous_secure, Val::Function(_))
    {
        remove_namespace_member(state, namespace, member, true, true)?;
    }
    Ok(())
}

fn publish_ordinary_only(
    state: &mut LuaState,
    namespace: &str,
    member: &str,
    flag: u8,
    ordinary: Val,
    secure: Val,
    secure_base_copy: bool,
) -> LuaResult<bool> {
    if let Some(function) = function_value(ordinary) {
        set_member_in_destination(state, namespace, member, function, flag, false)?;
        remove_namespace_member(state, namespace, member, true, !secure_base_copy)?;
        return Ok(true);
    }
    if secure_base_copy && function_value(secure).is_some() {
        return Ok(true);
    }
    remove_namespace_member(state, namespace, member, true, true)?;
    Ok(false)
}

fn publish_secure_only(
    state: &mut LuaState,
    namespace: &str,
    member: &str,
    flag: u8,
    ordinary: Val,
    secure: Val,
) -> LuaResult<bool> {
    let value = function_value(secure).or_else(|| function_value(ordinary));
    let Some(value) = value else {
        remove_namespace_member(state, namespace, member, false, true)?;
        return Ok(false);
    };
    set_member_in_destination(state, namespace, member, value, flag, true)?;
    remove_namespace_member(state, namespace, member, false, true)?;
    Ok(true)
}

fn set_member_in_both(
    state: &mut LuaState,
    namespace: &str,
    member: &str,
    ordinary_value: Val,
    secure_value: Val,
    flag: u8,
) -> LuaResult<()> {
    if namespace == "_G" {
        set_global_val(state, member, ordinary_value);
        set_secure_env_key_state(state, member, secure_value)?;
        return Ok(());
    }
    validate_target_namespace(state, namespace, true, true)?;
    register_namespace_values_with_flags(
        state,
        namespace,
        member,
        ordinary_value,
        secure_value,
        flag,
    )
}

fn set_member_in_destination(
    state: &mut LuaState,
    namespace: &str,
    member: &str,
    value: Val,
    flag: u8,
    secure: bool,
) -> LuaResult<()> {
    if namespace == "_G" {
        if secure {
            set_secure_env_key_state(state, member, value)?;
        } else {
            set_global_val(state, member, value);
        }
        return Ok(());
    }
    validate_target_namespace(state, namespace, !secure, secure)?;
    register_namespace_value_with_flags(state, namespace, member, value, flag)
}

fn namespace_tables(state: &mut LuaState, namespace: &str) -> LuaResult<(Val, Val)> {
    let secure = Val::Table(secure_env_table(state)?);
    if namespace == "_G" {
        return Ok((Val::Table(state.global), secure));
    }
    Ok((
        global_val(state, namespace),
        table_get(state, secure, namespace),
    ))
}

fn function_value(value: Val) -> Option<Val> {
    matches!(value, Val::Function(_)).then_some(value)
}

fn separate_flag3_function_object(state: &mut LuaState, value: Val, flag: u8) -> LuaResult<Val> {
    if flag != 3 {
        return Ok(value);
    }
    let Val::Function(reference) = value else {
        return Ok(value);
    };
    // Build a new C closure instead of copying the existing function value.
    let duplicate = match state.gc.closures.get(reference) {
        Some(Closure::Rust(handler)) => RustClosure {
            func: handler.func,
            upvalues: handler.upvalues.clone(),
            name: handler.name.clone(),
            env: handler.env,
            leaf: handler.leaf,
        },
        _ => return Ok(value),
    };
    Ok(Val::Function(
        state.gc.alloc_closure(Closure::Rust(duplicate)),
    ))
}

fn flag3_destination_separation_enabled() -> bool {
    crate::client_profile::has_secure_publication_table()
}

pub(crate) fn separate_flag3_destination_function_object(
    state: &mut LuaState,
    value: Val,
    flag: u8,
) -> LuaResult<Val> {
    if flag != 3 || !flag3_destination_separation_enabled() {
        return Ok(value);
    }
    let value = separate_flag3_function_object(state, value, flag)?;
    let Val::Function(reference) = value else {
        return Ok(value);
    };
    let duplicate = match state.gc.closures.get(reference) {
        Some(Closure::Lua(function)) => LuaClosure {
            proto: function.proto.clone(),
            upvalues: function.upvalues.clone(),
            env: function.env.clone(),
        },
        _ => return Ok(value),
    };
    let taint = rilua::stdlib::taint::get_closure_taint(state, reference);
    let duplicate = state.gc.alloc_closure(Closure::Lua(duplicate));
    if let Some(taint) = taint.as_deref() {
        rilua::stdlib::taint::set_closure_taint(state, duplicate, Some(taint))?;
    }
    Ok(Val::Function(duplicate))
}

fn is_fixed_base_copy(state: &mut LuaState, namespace: &str, member: &str) -> LuaResult<bool> {
    let Val::Table(base_names) = registry_get(state, SECURE_ENV_BASE_NAMES_KEY) else {
        return Err(runtime_error("secure environment base-name set is missing"));
    };
    let name = if namespace == "_G" { member } else { namespace };
    Ok(matches!(
        table_get(state, Val::Table(base_names), name),
        Val::Bool(true)
    ))
}

fn validate_target_namespace(
    state: &mut LuaState,
    namespace: &str,
    publish_global: bool,
    publish_secure: bool,
) -> LuaResult<()> {
    let secure = Val::Table(secure_env_table(state)?);
    for (parent, target, label) in [
        (Val::Table(state.global), publish_global, "ordinary"),
        (secure, publish_secure, "secure"),
    ] {
        if !target {
            continue;
        }
        let value = table_get(state, parent, namespace);
        if !matches!(value, Val::Nil | Val::Table(_)) {
            return Err(runtime_error(format!(
                "R88y target {label} namespace {namespace} is {}",
                value.type_name()
            )));
        }
    }
    Ok(())
}
fn remove_namespace_member(
    state: &mut LuaState,
    namespace: &str,
    member: &str,
    secure: bool,
    remove: bool,
) -> LuaResult<()> {
    if !remove {
        return Ok(());
    }
    if namespace == "_G" {
        return remove_global_member(state, member, secure);
    }
    let parent = namespace_parent(state, secure)?;
    remove_namespace_function(state, parent, namespace, member);
    Ok(())
}

fn remove_global_member(state: &mut LuaState, member: &str, secure: bool) -> LuaResult<()> {
    if secure {
        set_secure_env_key_state(state, member, Val::Nil)?;
    } else {
        set_global_val(state, member, Val::Nil);
    }
    Ok(())
}

fn namespace_parent(state: &mut LuaState, secure: bool) -> LuaResult<Val> {
    if secure {
        Ok(Val::Table(secure_env_table(state)?))
    } else {
        Ok(Val::Table(state.global))
    }
}

fn remove_namespace_function(state: &mut LuaState, parent: Val, namespace: &str, member: &str) {
    let namespace = table_get(state, parent, namespace);
    let Val::Table(table) = namespace else { return };
    if matches!(
        table_get(state, Val::Table(table), member),
        Val::Function(_)
    ) {
        table_set(state, Val::Table(table), member, Val::Nil);
    }
}

/// Namespace, member, flag and context of each registration, in order.
pub type Member = (&'static str, &'static str, u8, u8);

/// The table of Retail with the globals that it lacks, and on Forever with the difference of
/// this client: shared members have the same flag (VERIFIED, clean room answer 706). INFERRED: the
/// 232 Retail names without a recovered Forever registration are there too. A name that Forever does
/// not have keeps flag 0, which removes it.
pub fn publication_members() -> &'static [Member] {
    #[cfg(feature = "client-wowforever")]
    use super::secure_publication_data::{FOREVER_DIFFERENCE, RETAIL_INFERRED_MEMBERS};
    use std::collections::BTreeMap;
    static MEMBERS: std::sync::OnceLock<Vec<Member>> = std::sync::OnceLock::new();
    MEMBERS.get_or_init(|| {
        // A later table wins.
        let tables = [
            VERIFIED_MEMBERS,
            UNRECOVERED_MEMBERS,
            #[cfg(feature = "client-wowforever")]
            RETAIL_INFERRED_MEMBERS,
            #[cfg(feature = "client-wowforever")]
            FOREVER_DIFFERENCE,
        ];
        let members: BTreeMap<_, _> = tables
            .into_iter()
            .flatten()
            .map(|&(namespace, member, flag, context)| ((namespace, member), (flag, context)))
            .collect();
        members
            .into_iter()
            .map(|((namespace, member), (flag, context))| (namespace, member, flag, context))
            .collect()
    })
}

pub fn verified_r88y_flag(namespace: &str, member: &str) -> Option<u8> {
    let members = publication_members();
    members
        .binary_search_by(|candidate| (candidate.0, candidate.1).cmp(&(namespace, member)))
        .ok()
        .map(|index| members[index].2)
        .filter(|&flag| flag != 0)
}
