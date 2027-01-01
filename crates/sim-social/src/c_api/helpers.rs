pub(crate) use sim_base::c_api::helpers::argument_table;
pub(crate) use sim_base::c_api::helpers::bad_argument;
pub(crate) use sim_base::c_api::helpers::checked;
#[cfg(any(
    all(not(feature = "client-wrath"), ptr_forever_api),
    any(feature = "retail-12-1-0", feature = "client-wowforever"),
    modern_retail_api
))]
pub(crate) use sim_base::c_api::helpers::ensure_enum_table;
pub(crate) use sim_base::c_api::helpers::ensure_namespace;
#[cfg(any(
    all(feature = "aura-instance-enumeration", modern_retail_api),
    all(not(feature = "client-wrath"), ptr_forever_api),
    any(feature = "retail-12-1-0", feature = "client-wowforever")
))]
pub(crate) use sim_base::c_api::helpers::ensure_paired_table_field;
pub(crate) use sim_base::c_api::helpers::ensure_secure_namespace;
pub(crate) use sim_base::c_api::helpers::global_val;
pub(crate) use sim_base::c_api::helpers::lua_text_bytes;
pub(crate) use sim_base::c_api::helpers::mark_namespace_keys_removed;
pub(crate) use sim_base::c_api::helpers::parse_numeric_string;
pub(crate) use sim_base::c_api::helpers::push_false;
pub(crate) use sim_base::c_api::helpers::push_nil;
#[cfg(not(feature = "client-wrath"))]
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_base::c_api::helpers::read_input;
pub(crate) use sim_base::c_api::helpers::read_untainted_signed32_argument;
pub(crate) use sim_base::c_api::helpers::read_untainted_value;
pub(crate) use sim_base::c_api::helpers::register_methods;
pub(super) use sim_base::c_api::helpers::require_untainted_value;
pub(crate) use sim_base::c_api::helpers::set_global_val;
#[cfg(any(
    all(not(feature = "client-wrath"), ptr_forever_api),
    any(feature = "retail-12-1-0", feature = "client-wowforever"),
    modern_retail_api
))]
pub(crate) use sim_base::c_api::helpers::set_namespace_member;
pub(crate) use sim_base::c_api::helpers::set_table_array;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_base::c_api::helpers::usage_number;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_base::c_api::helpers::usage_text;
pub(crate) use sim_base::c_api::helpers::validate_supplied_relation_id;
pub mod json_records;
pub(crate) use json_records::allocate_lua_value_from_json;
