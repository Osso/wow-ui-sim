use crate::lua_bridge::table_set_rust_fn;
use rilua::LuaResult;
#[cfg(classic_client_api)]
use rilua::Val;
use rilua::vm::state::LuaState;
pub(crate) use sim_base::c_api::helpers::bad_argument;
pub(crate) use sim_base::c_api::helpers::checked;
pub(crate) use sim_base::c_api::helpers::ensure_enum_table;
pub(crate) use sim_base::c_api::helpers::ensure_namespace;
pub(crate) use sim_base::c_api::helpers::ensure_namespace_pair;
pub(crate) use sim_base::c_api::helpers::ensure_namespace_table_field;
pub(crate) use sim_base::c_api::helpers::ensure_paired_table_field;
pub(crate) use sim_base::c_api::helpers::ensure_secure_namespace;
pub(crate) use sim_base::c_api::helpers::global_val;
pub(crate) use sim_base::c_api::helpers::lua_text_bytes;
#[cfg(not(feature = "timed-signal-maps"))]
pub(crate) use sim_base::c_api::helpers::mark_namespace_keys_removed;
pub(crate) use sim_base::c_api::helpers::parse_numeric_string;
#[cfg(any(modern_retail_api, not(feature = "client-wrath")))]
pub(crate) use sim_base::c_api::helpers::push_false;
#[cfg(modern_retail_api)]
pub(crate) use sim_base::c_api::helpers::push_nil;
#[cfg(not(feature = "client-wrath"))]
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_base::c_api::helpers::read_input;
pub(crate) use sim_base::c_api::helpers::read_untainted_signed32_argument;
#[cfg(all(community_api, not(feature = "client-wowforever")))]
pub(crate) use sim_base::c_api::helpers::read_untainted_string_argument;
pub(crate) use sim_base::c_api::helpers::read_untainted_truthy_argument;
#[cfg(any(classic_client_api, not(feature = "client-wrath")))]
pub(crate) use sim_base::c_api::helpers::read_untainted_value;
#[cfg(any(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    modern_retail_api,
    not(feature = "client-wrath")
))]
pub(crate) use sim_base::c_api::helpers::register_methods;
#[cfg(any(
    any(feature = "client-wowforever", classic_client_api),
    not(feature = "client-wrath")
))]
pub(crate) use sim_base::c_api::helpers::register_namespace_function_with_flags;
pub(super) use sim_base::c_api::helpers::require_untainted_value;
pub(crate) use sim_base::c_api::helpers::set_global_val;
pub(crate) use sim_base::c_api::helpers::set_namespace_member;
pub(crate) use sim_base::c_api::helpers::set_table_array;
#[cfg(not(feature = "client-wrath"))]
#[cfg(modern_retail_api)]
pub(crate) use sim_base::c_api::helpers::usage_number;
#[cfg(modern_retail_api)]
pub(crate) use sim_base::c_api::helpers::validate_supplied_relation_id;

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

/// Preserve an unclassified namespace entry on both sides of the current allowlist.
pub fn register_unknown_namespace_function(
    state: &mut LuaState,
    namespace: &str,
    member: &str,
    function: rilua::RustFn,
) -> LuaResult<()> {
    let (ordinary, _) = ensure_namespace_pair(state, namespace)?;
    table_set_rust_fn(state, ordinary, member, function)
}

pub mod json_records;
#[cfg(any(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    modern_retail_api,
    not(feature = "client-wrath")
))]
pub(crate) use json_records::allocate_lua_value_from_json;
