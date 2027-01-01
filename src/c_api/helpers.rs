use super::number_argument::{NumberKind, read_number};
use crate::lua_bridge::{FromStack, table_set_rust_fn, table_set_rust_fn_unpaired};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};
use std::ffi::{CStr, CString};

pub(crate) fn parse_numeric_string(bytes: &[u8]) -> Option<f64> {
    let text = CString::new(bytes).ok()?;
    let mut end = std::ptr::null_mut();
    // strtod reads the terminated CString and returns a pointer within it.
    let number = unsafe { libc::strtod(text.as_ptr(), &mut end) };
    if end == text.as_ptr().cast_mut() {
        return None;
    }
    let remaining = unsafe { CStr::from_ptr(end) }.to_bytes();
    remaining
        .iter()
        .all(u8::is_ascii_whitespace)
        .then_some(number)
}

/// A number, or a string that Lua converts to one; else the usage text of an old global.
#[cfg(not(feature = "client-wrath"))]
pub(crate) fn usage_number(state: &LuaState, index: i32, usage: &str) -> LuaResult<f64> {
    let value = match crate::lua_bridge::stack_val(state, index) {
        Val::Num(value) => Some(value),
        Val::Str(text) => {
            let text = state.gc.string_arena.get(text);
            text.and_then(|text| parse_numeric_string(text.data()))
        }
        _ => None,
    };
    value.ok_or_else(|| rilua::runtime_error(usage))
}

/// The text of a string or a number; else the usage text of an old global.
#[cfg(not(feature = "client-wrath"))]
pub(crate) fn usage_text(state: &LuaState, index: i32, usage: &str) -> LuaResult<String> {
    let text = lua_text_bytes(state, crate::lua_bridge::stack_val(state, index));
    let text = text.ok_or_else(|| rilua::runtime_error(usage))?;
    Ok(String::from_utf8_lossy(&text).into_owned())
}

/// The table of the caller at `index`, cleared, or a new table.
pub(crate) fn argument_table(state: &mut LuaState, index: i32) -> LuaResult<Val> {
    let Val::Table(table_ref) = crate::lua_bridge::stack_val(state, index) else {
        return Ok(crate::lua_api::methods::create_table(state));
    };
    let mut keys = Vec::new();
    if let Some(table) = state.gc.tables.get(table_ref) {
        let mut key = Val::Nil;
        while let Some((next_key, _)) = table.next(key, &state.gc.string_arena)? {
            keys.push(next_key);
            key = next_key;
        }
    }
    if let Some(table) = state.gc.tables.get_mut(table_ref) {
        for key in keys {
            table.raw_set(key, Val::Nil, &state.gc.string_arena)?;
        }
    }
    Ok(Val::Table(table_ref))
}

/// Fields of one record of a DB2 CSV export. A quoted field keeps its quotes.
#[cfg(any(
    feature = "retail-12-1-0",
    feature = "client-wowforever",
    feature = "client-mists",
    vanilla_client_api
))]
pub(crate) fn csv_fields(line: &str) -> Vec<&str> {
    let bytes = line.as_bytes();
    let mut fields = Vec::new();
    let mut start = 0;
    let mut quoted = false;
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'"' if quoted && bytes.get(index + 1) == Some(&b'"') => index += 1,
            b'"' => quoted = !quoted,
            b',' if !quoted => {
                fields.push(&line[start..index]);
                start = index + 1;
            }
            _ => {}
        }
        index += 1;
    }
    fields.push(&line[start..]);
    fields
}

pub(crate) fn bad_argument(index: i32, function: &str, reason: &str) -> rilua::LuaError {
    rilua::runtime_error(format!("bad argument #{index} to '{function}' ({reason})"))
}

pub(crate) fn read_untainted_value(
    state: &LuaState,
    index: i32,
    function: &str,
    usage: &str,
) -> LuaResult<(Val, bool)> {
    require_untainted_value(state, index, usage)
        .map_err(|reason| bad_argument(index, function, &reason))
}

pub(super) fn require_untainted_value(
    state: &LuaState,
    index: i32,
    usage: &str,
) -> Result<(Val, bool), String> {
    let original = crate::lua_bridge::stack_val(state, index);
    if original.is_nil() {
        return Err(usage.to_owned());
    }
    let marked = rilua::table_security::is_secret_value(state, original);
    let value = rilua::table_security::unwrap_secret(state, original).map_err(|_| {
        format!(
            "{usage}. Secret values are only allowed during untainted execution for this argument."
        )
    })?;
    Ok((value, marked))
}

/// Read one required, untainted signed 32-bit number.
pub(crate) fn read_untainted_signed32_argument(
    state: &LuaState,
    index: i32,
    function: &str,
    usage: &str,
) -> LuaResult<i32> {
    read_number(state, index, function, NumberKind::Int32, usage)
        .map(|number| number.trunc() as i32)
}

/// Return only the detail so Lua callers can resolve the call site on failure.
#[cfg(not(feature = "client-wrath"))]
pub(crate) fn read_untainted_signed32(
    state: &LuaState,
    index: i32,
    usage: &str,
) -> Result<i32, String> {
    super::number_argument::number_or_reason(state, index, NumberKind::Int32, usage)
        .map(|number| number.trunc() as i32)
}

/// The conversion of a number that is a `spellIdentifier` or an `itemInfo`: truncation, without a
/// range test. Each number that does not fit is `i32::MIN`, which is no record. VERIFIED on
/// Retail, PTR and Forever, for spells also on Mists (clean room answer 347, part 3).
pub(crate) fn truncate_to_int32(number: f64) -> i32 {
    let whole = number.trunc();
    if (f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&whole) {
        whole as i32
    } else {
        i32::MIN
    }
}

/// Bytes of a Lua string, or of a number converted with Lua's `%.14g` rule.
pub(crate) fn lua_text_bytes(state: &LuaState, value: Val) -> Option<Vec<u8>> {
    match value {
        Val::Str(reference) => state
            .gc
            .string_arena
            .get(reference)
            .map(|string| string.data().to_vec()),
        // Val's formatter uses the VM's Lua numeric-text representation.
        Val::Num(_) => Some(value.to_string().into_bytes()),
        _ => None,
    }
}

/// Required Lua string, or a number converted with Lua's `%.14g` rule.
#[cfg(any(feature = "retail-12-0-0", classic_client_api))]
pub(crate) fn read_untainted_string_argument(
    state: &LuaState,
    index: i32,
    function: &str,
    usage: &str,
) -> LuaResult<Vec<u8>> {
    let (value, _) = read_untainted_value(state, index, function, usage)?;
    lua_text_bytes(state, value).ok_or_else(|| bad_argument(index, function, usage))
}

/// Read a required numeric enum whose low byte must not exceed `max`
/// (Mists R88ah/R88ai). Overflow has its own text; other failures use `usage`.
#[cfg(classic_client_api)]
pub(crate) fn read_low_byte_enum_argument(
    state: &LuaState,
    index: i32,
    function: &str,
    usage: &str,
    max: u8,
) -> LuaResult<u8> {
    let (value, marked) = read_untainted_value(state, index, function, usage)?;
    let number = match value {
        Val::Num(number) => Some(number),
        Val::Str(reference) if !marked => state
            .gc
            .string_arena
            .get(reference)
            .and_then(|string| parse_numeric_string(string.data())),
        _ => None,
    };
    let number = number.ok_or_else(|| bad_argument(index, function, usage))?;
    let within_i32_range = (f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&number);
    if !number.is_finite() || !within_i32_range {
        let error = format!("integer overflow attempting to store {number:.6}");
        return Err(bad_argument(index, function, &error));
    }
    let low_byte = (number.trunc() as i32) as u8;
    if low_byte > max {
        return Err(bad_argument(index, function, usage));
    }
    Ok(low_byte)
}

pub(crate) fn read_untainted_truthy_argument(
    state: &LuaState,
    index: i32,
    function: &str,
    usage: &str,
) -> LuaResult<bool> {
    let (value, _) = require_untainted_value(state, index, usage)
        .map_err(|reason| bad_argument(index, function, &reason))?;
    if matches!(value, Val::Nil) {
        return Err(bad_argument(index, function, usage));
    }
    Ok(!matches!(value, Val::Bool(false)))
}

/// Reject nonnumeric inputs; unrepresented numeric identities cannot match supplied rows.
pub(crate) fn validate_supplied_relation_id(
    value: Val,
    error_message: &'static str,
) -> LuaResult<Option<i32>> {
    let Val::Num(number) = value else {
        return Err(rilua::runtime_error(error_message));
    };
    let in_range = (f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&number);
    let represented = number.is_finite() && number.fract() == 0.0 && in_range;
    Ok(represented.then(|| number as i32))
}

pub(crate) fn set_global_val(state: &mut LuaState, name: &str, value: Val) {
    let key = state.gc.intern_string(name.as_bytes());
    let global = state.global;
    if let Some(table) = state.gc.tables.get_mut(global) {
        let _ = table.raw_set(Val::Str(key), value, &state.gc.string_arena);
    }
    state.gc.barrier_back(global);
}

/// Copy the methods of the Lua mixin `mixin_name` onto `target`, as
/// `Mixin(target, mixin)` does. Does nothing until the mixin global is loaded;
/// the data fields still satisfy direct field reads.
pub(crate) fn copy_mixin(state: &mut LuaState, target: Val, mixin_name: &str) {
    let Val::Table(target_ref) = target else {
        return;
    };
    let Val::Table(mixin_ref) = global_val(state, mixin_name) else {
        return;
    };
    let entries = match state.gc.tables.get(mixin_ref) {
        Some(table) => table.hash_entries(),
        None => return,
    };
    for (key, value) in entries {
        if let Some(target) = state.gc.tables.get_mut(target_ref) {
            let _ = target.raw_set(key, value, &state.gc.string_arena);
        }
    }
    state.gc.barrier_back(target_ref);
}

/// A `vector2` result with the methods of `Vector2DMixin`, as the API documentation declares
/// it. The own `GetXY` serves runs without the Lua file of the mixin; the mixin replaces it.
pub(crate) fn new_vector2(state: &mut LuaState, x: f64, y: f64) -> LuaResult<Val> {
    let vector = crate::lua_api::methods::create_table(state);
    crate::lua_api::methods::table_set_static(state, vector, "x", Val::Num(x));
    crate::lua_api::methods::table_set_static(state, vector, "y", Val::Num(y));
    if let Val::Table(vector_ref) = vector {
        crate::lua_bridge::table_set_rust_fn_static(state, vector_ref, "GetXY", vector2_get_xy)?;
    }
    copy_mixin(state, vector, "Vector2DMixin");
    Ok(vector)
}

fn vector2_get_xy(state: &mut LuaState) -> LuaResult<u32> {
    let vector = crate::lua_bridge::stack_val(state, 1);
    for key in ["x", "y"] {
        let value = crate::lua_api::methods::table_get_static(state, vector, key);
        state.push(value);
    }
    Ok(2)
}

pub(crate) fn global_val(state: &mut LuaState, name: &str) -> Val {
    let key = state.gc.intern_string(name.as_bytes());
    state
        .gc
        .tables
        .get(state.global)
        .map(|table| table.get_str(key, &state.gc.string_arena))
        .unwrap_or(Val::Nil)
}

pub(crate) fn ensure_global_table(state: &mut LuaState, name: &str) -> Val {
    match global_val(state, name) {
        table @ Val::Table(_) => table,
        _ => {
            let table = crate::lua_api::methods::create_table(state);
            set_global_val(state, name, table);
            table
        }
    }
}

pub(crate) fn ensure_enum_table(state: &mut LuaState) -> Val {
    let (ordinary, _) = ensure_namespace_pair(state, "Enum")
        .expect("secure environment must exist before Enum registration");
    Val::Table(ordinary)
}

pub(crate) fn ensure_namespace(
    state: &mut LuaState,
    name: &'static str,
) -> LuaResult<GcRef<Table>> {
    ensure_namespace_pair(state, name).map(|(ordinary, _)| ordinary)
}

pub(crate) fn ensure_secure_namespace(state: &mut LuaState, name: &str) -> LuaResult<GcRef<Table>> {
    let secure_parent = crate::lua_api::globals::security::secure_env_table(state)?;
    Ok(ensure_table_at_parent(state, secure_parent, name))
}

pub(crate) fn register_namespace_function_with_flags(
    state: &mut LuaState,
    namespace: &str,
    member: &str,
    function: rilua::RustFn,
    flags: u8,
) -> LuaResult<()> {
    let (ordinary, secure) = ensure_namespace_tables_for_flags(state, namespace, flags)?;
    match (ordinary, secure) {
        (Some(ordinary), Some(secure)) => {
            table_set_rust_fn_unpaired(state, ordinary, member, function)?;
            // Flag-3 native C publication constructs a separate closure per namespace.
            if flags == 3 {
                table_set_rust_fn_unpaired(state, secure, member, function)?;
            } else {
                let value = crate::lua_api::methods::table_get(state, Val::Table(ordinary), member);
                crate::lua_api::methods::table_set(state, Val::Table(secure), member, value);
            }
        }
        (Some(ordinary), None) => {
            table_set_rust_fn_unpaired(state, ordinary, member, function)?;
        }
        (None, Some(secure)) => {
            table_set_rust_fn_unpaired(state, secure, member, function)?;
        }
        (None, None) => {}
    }
    Ok(())
}

fn ensure_namespace_tables_for_flags(
    state: &mut LuaState,
    namespace: &str,
    flags: u8,
) -> LuaResult<(Option<GcRef<Table>>, Option<GcRef<Table>>)> {
    let (publish_global, publish_secure) =
        crate::lua_api::globals::security::native_registration_destinations(flags);
    let publish_secure = publish_secure && crate::client_profile::is_active_retail_12_1_5();
    let global_parent = state.global;
    let ordinary = publish_global.then(|| ensure_table_at_parent(state, global_parent, namespace));
    let secure_parent = if publish_secure {
        match crate::lua_api::methods::registry_get(state, "__secureenv") {
            Val::Table(parent) => Some(parent),
            _ => None,
        }
    } else {
        None
    };
    let secure = secure_parent.map(|parent| ensure_table_at_parent(state, parent, namespace));

    if let (Some(ordinary), Some(secure)) = (ordinary, secure) {
        crate::lua_bridge::set_namespace_peer(state, ordinary, secure)?;
    }
    Ok((ordinary, secure))
}

/// Register one existing namespace value with its per-member native flags.
pub(crate) fn register_namespace_value_with_flags(
    state: &mut LuaState,
    namespace: &str,
    member: &str,
    value: Val,
    flags: u8,
) -> LuaResult<()> {
    register_namespace_values_with_flags(state, namespace, member, value, value, flags)
}

/// Register separate values in the ordinary and secure namespace tables.
pub(crate) fn register_namespace_values_with_flags(
    state: &mut LuaState,
    namespace: &str,
    member: &str,
    ordinary_value: Val,
    secure_value: Val,
    flags: u8,
) -> LuaResult<()> {
    let (ordinary, secure) = ensure_namespace_tables_for_flags(state, namespace, flags)?;
    if let Some(ordinary) = ordinary {
        crate::lua_api::methods::table_set(state, Val::Table(ordinary), member, ordinary_value);
    }
    if let Some(secure) = secure {
        crate::lua_api::methods::table_set(state, Val::Table(secure), member, secure_value);
    }
    Ok(())
}

/// Preserve an unclassified namespace entry on both sides of the current allowlist.
pub(crate) fn register_unknown_namespace_function(
    state: &mut LuaState,
    namespace: &str,
    member: &str,
    function: rilua::RustFn,
) -> LuaResult<()> {
    let (ordinary, _) = ensure_namespace_pair(state, namespace)?;
    table_set_rust_fn(state, ordinary, member, function)
}

pub(crate) fn ensure_namespace_pair(
    state: &mut LuaState,
    name: &str,
) -> LuaResult<(GcRef<Table>, GcRef<Table>)> {
    let ordinary = ensure_table_at_parent(state, state.global, name);
    if !crate::client_profile::is_active_retail_12_1_5() {
        return Ok((ordinary, ordinary));
    }

    let secure_parent = crate::lua_api::globals::security::secure_env_table(state)?;
    let secure = ensure_table_at_parent(state, secure_parent, name);
    crate::lua_bridge::set_namespace_peer(state, ordinary, secure)?;
    Ok((ordinary, secure))
}

pub(crate) fn ensure_namespace_table_field(
    state: &mut LuaState,
    ordinary_parent: GcRef<Table>,
    name: &str,
) -> LuaResult<GcRef<Table>> {
    let ordinary = ensure_table_at_parent(state, ordinary_parent, name);
    if !crate::client_profile::is_active_retail_12_1_5() {
        return Ok(ordinary);
    }

    let secure_parent = crate::lua_bridge::namespace_peer(state, ordinary_parent)?
        .ok_or_else(|| rilua::runtime_error("secure namespace parent was not registered"))?;
    let secure = ensure_table_at_parent(state, secure_parent, name);
    crate::lua_bridge::set_namespace_peer(state, ordinary, secure)?;
    Ok(ordinary)
}

pub(crate) fn ensure_paired_table_field(
    state: &mut LuaState,
    ordinary_parent: Val,
    name: &str,
) -> LuaResult<Val> {
    let Val::Table(parent_ref) = ordinary_parent else {
        return Err(rilua::runtime_error("namespace parent must be a table"));
    };
    ensure_namespace_table_field(state, parent_ref, name).map(Val::Table)
}

pub(crate) fn set_namespace_member(
    state: &mut LuaState,
    namespace: Val,
    name: &str,
    value: Val,
) -> LuaResult<()> {
    let Val::Table(namespace_ref) = namespace else {
        return Err(rilua::runtime_error("namespace must be a table"));
    };
    let key = Val::Str(state.gc.intern_string(name.as_bytes()));
    crate::lua_bridge::table_set_namespace_member(state, namespace_ref, key, value)
}

fn ensure_table_at_parent(state: &mut LuaState, parent: GcRef<Table>, name: &str) -> GcRef<Table> {
    let key_ref = state.gc.intern_string(name.as_bytes());
    let current = state
        .gc
        .tables
        .get(parent)
        .map(|table| table.get_str(key_ref, &state.gc.string_arena))
        .unwrap_or(Val::Nil);
    if let Val::Table(table_ref) = current {
        return table_ref;
    }

    let table_ref = state.gc.alloc_table(Table::new());
    if let Some(table) = state.gc.tables.get_mut(parent) {
        let _ = table.raw_set(
            Val::Str(key_ref),
            Val::Table(table_ref),
            &state.gc.string_arena,
        );
    }
    state.gc.barrier_back(parent);
    table_ref
}

#[cfg(test)]
mod tests {
    #[cfg(feature = "client-retail")]
    use super::ensure_namespace_pair;
    use super::{register_namespace_function_with_flags, register_namespace_value_with_flags};
    use crate::lua_api::WowLuaEnv;
    use crate::lua_api::methods::{registry_get, table_get_static};
    use rilua::vm::state::LuaState;
    use rilua::{LuaApiMut, LuaResult, Val};

    const NAMESPACE_FLAGS_PROBE: &str = r#"
        local function has(parent, namespace)
            local table = rawget(parent, namespace)
            return type(table) == "table" and type(rawget(table, "probe")) == "function"
        end
        local public = rawget(_G, "flagnamespaceboth")
        local secure = rawget(__secureenv, "flagnamespaceboth")
        return {
            has(_G, "flagnamespaceordinary"), has(__secureenv, "flagnamespaceordinary"),
            has(_G, "flagnamespacesecure"), has(__secureenv, "flagnamespacesecure"),
            has(_G, "flagnamespaceboth"), has(__secureenv, "flagnamespaceboth"),
            public ~= secure,
            has(_G, "flagnamespacebothseven"), has(__secureenv, "flagnamespacebothseven"),
            has(_G, "flagnamespaceneither"), has(__secureenv, "flagnamespaceneither"),
        }
        "#;
    #[cfg(feature = "client-retail")]
    const PEER_FLAGS_PROBE: &str = r#"
        local public = rawget(_G, "existingpairedflagnamespace")
        local secure = rawget(__secureenv, "existingpairedflagnamespace")
        return {
            type(rawget(public, "ordinaryonly")) == "function",
            rawget(secure, "ordinaryonly") == nil,
            rawget(public, "secureonly") == nil,
            type(rawget(secure, "secureonly")) == "function",
        }
        "#;
    #[cfg(feature = "client-retail")]
    const C_TIMER_NATIVE_PUBLICATION_PROBE: &str = r#"
        local public = rawget(_G, "C_Timer")
        local secure = rawget(__secureenv, "C_Timer")
        local names = { "After", "NewTicker", "NewTimer" }
        for _, name in ipairs(names) do
            local ordinary = rawget(public, name)
            local protected = rawget(secure, name)
            if type(ordinary) ~= "function" or type(protected) ~= "function"
                or rawequal(ordinary, protected) then
                return false
            end
        end
        return true
        "#;
    #[cfg(feature = "client-retail")]
    const C_TIMER_FLAG3_PROBE: &str = r#"
        local public = rawget(_G, "C_Timer")
        local secure = rawget(__secureenv, "C_Timer")
        local publicAfter, secureAfter = rawget(public, "After"), rawget(secure, "After")
        local publicTicker, secureTicker = rawget(public, "NewTicker"), rawget(secure, "NewTicker")
        local publicTimer, secureTimer = rawget(public, "NewTimer"), rawget(secure, "NewTimer")
        return not rawequal(publicAfter, secureAfter),
            publicAfter() == true and secureAfter() == true,
            not rawequal(publicTicker, secureTicker),
            publicTicker() == true and secureTicker() == true,
            not rawequal(publicTimer, secureTimer),
            publicTimer() == true and secureTimer() == true
        "#;

    fn flag_probe(state: &mut LuaState) -> LuaResult<u32> {
        state.push(Val::Bool(true));
        Ok(1)
    }

    fn register_namespace_flag_probes(env: &WowLuaEnv) {
        let mut lua = env.rilua_mut();
        for (namespace, flags) in [
            ("flagnamespaceordinary", 1),
            ("flagnamespacesecure", 2),
            ("flagnamespaceboth", 3),
            ("flagnamespacebothseven", 7),
            ("flagnamespaceneither", 4),
        ] {
            register_namespace_function_with_flags(
                lua.state_mut(),
                namespace,
                "probe",
                flag_probe,
                flags,
            )
            .expect("register flagged namespace member");
        }
    }

    fn namespace_flags_probe(env: &WowLuaEnv) -> Vec<bool> {
        env.eval(NAMESPACE_FLAGS_PROBE)
            .expect("namespace flag destination probe")
    }

    #[cfg(feature = "client-retail")]
    #[test]
    fn namespace_flags_select_tables_and_members() {
        let env = WowLuaEnv::new().expect("lua env");
        register_namespace_flag_probes(&env);
        let result = namespace_flags_probe(&env);
        assert_eq!(
            result,
            vec![
                true, false, false, true, true, true, true, true, true, false, false
            ]
        );
    }

    #[cfg(not(feature = "client-retail"))]
    #[test]
    fn non_retail_namespace_flags_do_not_create_secure_namespaces() {
        let env = WowLuaEnv::new().expect("lua env");
        register_namespace_flag_probes(&env);
        let result = namespace_flags_probe(&env);
        assert_eq!(
            result,
            vec![
                true, false, false, false, true, false, true, true, false, false, false
            ]
        );
    }

    #[cfg(feature = "client-retail")]
    fn register_peer_namespace_probes(env: &WowLuaEnv) {
        let mut lua = env.rilua_mut();
        let state = lua.state_mut();
        let _ = ensure_namespace_pair(state, "existingpairedflagnamespace")
            .expect("create paired namespace");
        register_namespace_function_with_flags(
            state,
            "existingpairedflagnamespace",
            "ordinaryonly",
            flag_probe,
            1,
        )
        .expect("register ordinary-only member");
        register_namespace_function_with_flags(
            state,
            "existingpairedflagnamespace",
            "secureonly",
            flag_probe,
            2,
        )
        .expect("register secure-only member");
    }

    #[cfg(feature = "client-retail")]
    fn peer_namespace_flags_probe(env: &WowLuaEnv) -> Vec<bool> {
        env.eval(PEER_FLAGS_PROBE)
            .expect("paired namespace flag probe")
    }

    #[cfg(feature = "client-retail")]
    #[test]
    fn flag_destinations_do_not_mirror_into_an_existing_namespace_peer() {
        let env = WowLuaEnv::new().expect("lua env");
        register_peer_namespace_probes(&env);
        let result = peer_namespace_flags_probe(&env);
        assert_eq!(result, vec![true, true, true, true]);
    }

    #[cfg(feature = "client-retail")]
    fn register_c_timer_flag3_probes(env: &WowLuaEnv) {
        let mut lua = env.rilua_mut();
        let state = lua.state_mut();
        for member in ["After", "NewTicker", "NewTimer"] {
            register_namespace_function_with_flags(state, "C_Timer", member, flag_probe, 3)
                .expect("register dual-published C_Timer member");
        }
    }

    #[cfg(feature = "client-retail")]
    fn c_timer_flag3_probe(env: &WowLuaEnv) -> (bool, bool, bool, bool, bool, bool) {
        env.eval(C_TIMER_FLAG3_PROBE)
            .expect("C_Timer flag-3 handler probe")
    }

    #[cfg(feature = "client-retail")]
    #[test]
    fn retail_c_timer_dual_publication_constructs_distinct_rust_handlers() {
        let env = WowLuaEnv::new().expect("lua env");
        register_c_timer_flag3_probes(&env);
        let result = c_timer_flag3_probe(&env);
        assert_eq!(result, (true, true, true, true, true, true));
    }

    #[cfg(feature = "client-retail")]
    #[test]
    fn retail_c_timer_apis_publish_to_ordinary_and_secure_environments() {
        let env = WowLuaEnv::new().expect("lua env");
        let published: bool = env
            .eval(C_TIMER_NATIVE_PUBLICATION_PROBE)
            .expect("query native C_Timer publications");
        assert!(published, "Retail C_Timer APIs must use flag-3 publication");
    }

    fn register_namespace_values_without_secure_env(lua: &mut rilua::Lua) {
        register_namespace_function_with_flags(
            lua.state_mut(),
            "secureonlywithoutenv",
            "probe",
            flag_probe,
            2,
        )
        .expect("register secure-only namespace member");
        register_namespace_function_with_flags(
            lua.state_mut(),
            "bothwithoutenv",
            "probe",
            flag_probe,
            3,
        )
        .expect("register dual namespace member");
        register_namespace_value_with_flags(
            lua.state_mut(),
            "bothwithoutenv",
            "value",
            Val::Bool(true),
            3,
        )
        .expect("register dual namespace value without secure environment");
    }

    #[test]
    fn namespace_secure_publication_requires_an_existing_secure_table() {
        let mut lua = rilua::Lua::new().expect("lua state");
        register_namespace_values_without_secure_env(&mut lua);

        assert!(matches!(
            LuaApiMut::get_global_val(&mut lua, "secureonlywithoutenv"),
            Val::Nil
        ));
        let ordinary = LuaApiMut::get_global_val(&mut lua, "bothwithoutenv");
        assert!(matches!(ordinary, Val::Table(_)));
        assert!(matches!(
            table_get_static(lua.state_mut(), ordinary, "probe"),
            Val::Function(_)
        ));
        assert_eq!(
            table_get_static(lua.state_mut(), ordinary, "value"),
            Val::Bool(true)
        );
        assert!(!matches!(
            registry_get(lua.state_mut(), "__secureenv"),
            Val::Table(_)
        ));
    }
}

fn hidden_removed_map(state: &mut LuaState) -> Val {
    use crate::lua_api::methods::{create_table, table_get_static, table_set_static};
    let global = Val::Table(state.global);
    let existing = table_get_static(state, global, "__wow_namespace_removed_keys");
    if matches!(existing, Val::Table(_)) {
        return existing;
    }
    let map = create_table(state);
    table_set_static(state, global, "__wow_namespace_removed_keys", map);
    map
}

fn table_key_get(state: &LuaState, table_ref: GcRef<Table>, key: GcRef<Table>) -> Val {
    state
        .gc
        .tables
        .get(table_ref)
        .map(|table| table.get(Val::Table(key), &state.gc.string_arena))
        .unwrap_or(Val::Nil)
}

fn table_key_set(state: &mut LuaState, table_ref: GcRef<Table>, key: GcRef<Table>, value: Val) {
    if let Some(table) = state.gc.tables.get_mut(table_ref) {
        let _ = table.raw_set(Val::Table(key), value, &state.gc.string_arena);
    }
    state.gc.barrier_back(table_ref);
}

/// Keep ordinary namespace lookup from fabricating retired members.
pub(crate) fn mark_namespace_keys_removed(
    state: &mut LuaState,
    namespace: GcRef<Table>,
    names: &[&str],
) {
    use crate::lua_api::methods::{create_table, table_set};
    let map = hidden_removed_map(state);
    let Val::Table(map_ref) = map else { return };
    let existing = table_key_get(state, map_ref, namespace);
    let removed = if matches!(existing, Val::Table(_)) {
        existing
    } else {
        create_table(state)
    };
    for name in names {
        table_set(state, removed, name, Val::Bool(true));
    }
    table_key_set(state, map_ref, namespace, removed);
}

pub(crate) fn set_table_array(state: &mut LuaState, table: Val, index: i64, value: Val) {
    let Val::Table(table_ref) = table else { return };
    if let Some(table) = state.gc.tables.get_mut(table_ref) {
        let _ = table.raw_set(Val::Num(index as f64), value, &state.gc.string_arena);
    }
    state.gc.barrier_back(table_ref);
}

pub(crate) fn parse_replacement(state: &LuaState, value: Val, api: &str) -> LuaResult<String> {
    if value == Val::Nil {
        return Ok("*".to_owned());
    }
    crate::lua_api::methods::val_to_string(state, value)
        .filter(|text| !text.contains('\0'))
        .ok_or_else(|| {
            rilua::runtime_error(format!(
                "{api}: argument 3 requires a UTF-8 NUL-free string or nil"
            ))
        })
}

mod json_records;
pub(crate) use json_records::allocate_lua_value_from_json;

/// Decode the JSON document of a host observation setter.
#[cfg(not(feature = "client-wrath"))]
pub(crate) fn read_input<T: serde::de::DeserializeOwned>(state: &mut LuaState) -> LuaResult<T> {
    let json = <String as crate::lua_bridge::FromStack>::from_stack(state, 1)?;
    serde_json::from_str(&json)
        .map_err(|error| rilua::runtime_error(format!("invalid scenario observation: {error}")))
}

/// A call whose client state is absent: it reads the arguments `A` and gives no values.
pub(crate) fn checked<A: FromStack>(state: &mut LuaState) -> LuaResult<u32> {
    A::from_stack(state, 1)?;
    Ok(0)
}

/// As `checked`, with the result false.
pub(crate) fn push_false<A: FromStack>(state: &mut LuaState) -> LuaResult<u32> {
    A::from_stack(state, 1)?;
    state.push(Val::Bool(false));
    Ok(1)
}

/// As `checked`, with the result nil.
pub(crate) fn push_nil<A: FromStack>(state: &mut LuaState) -> LuaResult<u32> {
    A::from_stack(state, 1)?;
    state.push(Val::Nil);
    Ok(1)
}

pub(crate) fn register_methods(
    state: &mut LuaState,
    namespace: &'static str,
    methods: &[(&'static str, rilua::RustFn)],
) -> LuaResult<()> {
    let ns = ensure_namespace(state, namespace)?;
    for &(name, handler) in methods {
        crate::lua_bridge::table_set_rust_fn_static(state, ns, name, handler)?;
    }
    Ok(())
}
