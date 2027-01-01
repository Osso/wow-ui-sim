#[cfg(any(feature = "client-wrath", modern_retail_api))]
pub(crate) use sim_base::c_api::helpers::checked;
pub(crate) use sim_base::c_api::helpers::ensure_namespace;
pub(crate) use sim_base::c_api::helpers::global_val;
#[cfg(feature = "retail-12-1-0")]
pub(crate) use sim_base::c_api::helpers::mark_namespace_keys_removed;
#[cfg(any(feature = "client-wrath", modern_retail_api))]
pub(crate) use sim_base::c_api::helpers::push_false;
#[cfg(not(feature = "client-wrath"))]
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_base::c_api::helpers::read_input;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_base::c_api::helpers::register_methods;
pub(crate) use sim_base::c_api::helpers::register_namespace_function_with_flags;
pub(crate) use sim_base::c_api::helpers::register_namespace_value_with_flags;
pub(crate) use sim_base::c_api::helpers::register_namespace_values_with_flags;
pub(crate) use sim_base::c_api::helpers::set_global_val;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_base::c_api::helpers::set_table_array;
#[cfg(not(feature = "client-wrath"))]
#[cfg(modern_retail_api)]
pub(crate) use sim_base::c_api::helpers::usage_number;
#[cfg(not(feature = "client-wrath"))]
#[cfg(modern_retail_api)]
pub(crate) use sim_base::c_api::helpers::usage_text;
