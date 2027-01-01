pub(crate) use sim_base::c_api::helpers::bad_argument;
#[cfg(modern_retail_api)]
pub(crate) use sim_base::c_api::helpers::checked;
pub(crate) use sim_base::c_api::helpers::ensure_enum_table;
pub(crate) use sim_base::c_api::helpers::ensure_global_table;
pub(crate) use sim_base::c_api::helpers::ensure_namespace;
pub(crate) use sim_base::c_api::helpers::ensure_namespace_table_field;
#[cfg(feature = "aura-instance-enumeration")]
pub(crate) use sim_base::c_api::helpers::ensure_paired_table_field;
#[cfg(all(modern_retail_api, not(feature = "client-wrath")))]
pub(crate) use sim_base::c_api::helpers::ensure_secure_namespace;
pub(crate) use sim_base::c_api::helpers::global_val;
#[cfg(any(
    all(feature = "maw-power-model", feature = "maw-power-rarity-info"),
    feature = "aura-instance-enumeration",
    feature = "retail-12-1-5",
    not(modern_retail_api)
))]
pub(crate) use sim_base::c_api::helpers::mark_namespace_keys_removed;
pub(crate) use sim_base::c_api::helpers::parse_numeric_string;
pub(crate) use sim_base::c_api::helpers::parse_replacement;
#[cfg(modern_retail_api)]
pub(crate) use sim_base::c_api::helpers::push_false;
#[cfg(modern_retail_api)]
pub(crate) use sim_base::c_api::helpers::push_nil;
#[cfg(not(feature = "client-wrath"))]
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_base::c_api::helpers::read_input;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_base::c_api::helpers::read_untainted_signed32;
pub(crate) use sim_base::c_api::helpers::read_untainted_signed32_argument;
pub(crate) use sim_base::c_api::helpers::read_untainted_string_argument;
pub(crate) use sim_base::c_api::helpers::read_untainted_truthy_argument;
pub(crate) use sim_base::c_api::helpers::register_methods;
pub(crate) use sim_base::c_api::helpers::set_namespace_member;
pub(crate) use sim_base::c_api::helpers::set_table_array;
pub(crate) use sim_base::c_api::helpers::truncate_to_int32;
#[cfg(not(feature = "client-wrath"))]
#[cfg(modern_retail_api)]
pub(crate) use sim_base::c_api::helpers::usage_number;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_base::c_api::helpers::usage_text;
#[cfg(all(feature = "client-wowforever", feature = "maw-power-model"))]
pub(crate) use sim_base::c_api::helpers::validate_supplied_relation_id;
