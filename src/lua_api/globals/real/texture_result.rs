#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub(crate) use sim_base::lua_api::globals::real::texture_result::push_texture;
pub(crate) use sim_base::lua_api::globals::real::texture_result::stored_path;
