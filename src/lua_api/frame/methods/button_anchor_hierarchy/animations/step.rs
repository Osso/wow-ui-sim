pub(crate) use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::animations::step::advance_animation_groups_state;
pub(crate) fn advance_animation_groups(
    env: &crate::lua_api::env::WowLuaEnv,
    elapsed: f64,
) -> crate::Result<()> {
    use rilua::LuaApiMut;
    advance_animation_groups_state(env.rilua_mut().state_mut(), elapsed)
}
