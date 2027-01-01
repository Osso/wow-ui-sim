#[cfg(any(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    feature = "garrison-host-inputs",
    modern_retail_api
))]
pub(crate) use sim_base::c_api::helpers::json_records::allocate_lua_value_from_json;
