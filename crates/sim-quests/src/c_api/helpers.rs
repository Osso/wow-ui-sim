#[cfg(any(modern_retail_api, scenario_api))]
pub(crate) use sim_base::c_api::helpers::argument_table;
pub(crate) use sim_base::c_api::helpers::bad_argument;
#[cfg(modern_retail_api)]
pub(crate) use sim_base::c_api::helpers::checked;
#[cfg(any(
    feature = "retail-12-1-0",
    feature = "client-wowforever",
    feature = "client-mists",
    vanilla_client_api
))]
#[cfg(any(
    feature = "retail-12-1-0",
    feature = "client-wowforever",
    feature = "client-mists"
))]
pub(crate) use sim_base::c_api::helpers::csv_fields;
pub(crate) use sim_base::c_api::helpers::ensure_namespace;
pub(crate) use sim_base::c_api::helpers::global_val;
pub(crate) use sim_base::c_api::helpers::new_vector2;
pub(crate) use sim_base::c_api::helpers::parse_numeric_string;
#[cfg(modern_retail_api)]
pub(crate) use sim_base::c_api::helpers::push_false;
#[cfg(modern_retail_api)]
pub(crate) use sim_base::c_api::helpers::push_nil;
#[cfg(not(feature = "client-wrath"))]
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_base::c_api::helpers::read_input;
pub(crate) use sim_base::c_api::helpers::read_untainted_signed32_argument;
#[cfg(any(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    feature = "garrison-host-inputs",
    modern_retail_api
))]
pub(crate) use sim_base::c_api::helpers::register_methods;
pub(crate) use sim_base::c_api::helpers::set_table_array;
#[cfg(not(feature = "client-wrath"))]
#[cfg(modern_retail_api)]
pub(crate) use sim_base::c_api::helpers::usage_number;
pub(crate) use sim_base::c_api::helpers::validate_supplied_relation_id;
pub mod json_records;
#[cfg(any(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    feature = "garrison-host-inputs",
    modern_retail_api
))]
pub(crate) use json_records::allocate_lua_value_from_json;
