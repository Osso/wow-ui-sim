#[cfg(modern_retail_api)]
pub(crate) use sim_base::c_api::luaobject::allocate_object;
#[cfg(modern_retail_api)]
pub(crate) use sim_base::c_api::luaobject::prepare_type;
pub(crate) use sim_system::c_api::luaobject::register_runtime;
