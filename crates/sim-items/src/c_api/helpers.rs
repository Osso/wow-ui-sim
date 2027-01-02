pub(crate) use sim_base::c_api::helpers::bad_argument;
pub(crate) use sim_base::c_api::helpers::checked;
pub(crate) use sim_base::c_api::helpers::ensure_namespace;
#[cfg(feature = "aura-containers")]
pub(crate) use sim_base::c_api::helpers::ensure_namespace_table_field;
#[cfg(feature = "client-ptr")]
pub(crate) use sim_base::c_api::helpers::ensure_secure_namespace;
pub(crate) use sim_base::c_api::helpers::global_val;
#[cfg(all(feature = "aura-containers", not(modern_retail_api)))]
pub(crate) use sim_base::c_api::helpers::mark_namespace_keys_removed;
pub(crate) use sim_base::c_api::helpers::new_vector2;
pub(crate) use sim_base::c_api::helpers::parse_numeric_string;
pub(crate) use sim_base::c_api::helpers::push_false;
#[cfg(not(feature = "client-wrath"))]
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_base::c_api::helpers::read_input;
pub(crate) use sim_base::c_api::helpers::read_untainted_signed32_argument;
#[cfg(any(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    not(feature = "client-wrath")
))]
pub(crate) use sim_base::c_api::helpers::register_methods;
pub(crate) use sim_base::c_api::helpers::register_namespace_function_with_flags;
pub(crate) use sim_base::c_api::helpers::set_global_val;
#[cfg(feature = "aura-containers")]
pub(crate) use sim_base::c_api::helpers::set_namespace_member;
pub(crate) use sim_base::c_api::helpers::set_table_array;
pub(crate) use sim_base::c_api::helpers::validate_supplied_relation_id;
pub mod json_records;
pub(crate) use json_records::allocate_lua_value_from_json;
