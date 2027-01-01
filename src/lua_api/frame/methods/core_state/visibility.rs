pub(crate) use sim_frames::lua_api::frame::methods::core_state::visibility::apply_xml_node_visibility;
pub(crate) use sim_frames::lua_api::frame::methods::core_state::visibility::change_shown;
#[cfg(test)]
use sim_frames::lua_api::frame::methods::core_state::visibility::read_show_hide_state;
pub(crate) use sim_frames::lua_api::frame::methods::core_state::visibility::show_or_hide;
#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;
    use rilua::LuaApiMut;

    use super::read_show_hide_state;

    #[test]
    fn read_show_hide_state_skips_parent_lookup_for_noop_visibility_calls() {
        let env = WowLuaEnv::new().expect("Failed to create Lua environment");
        env.exec(
            r#"
            Parent = CreateFrame("Frame", "Parent", UIParent)
            Child = CreateFrame("Frame", "Child", Parent)
            Parent:Show()
            Child:Show()
            "#,
        )
        .expect("failed to create test frames");

        let child_id = env
            .state()
            .borrow()
            .widgets
            .get_id_by_name("Child")
            .expect("child should exist");

        let mut lua = env.rilua_mut();
        let (needs_change, parent_id) = read_show_hide_state(lua.state_mut(), child_id, true)
            .expect("state query should succeed");

        assert!(
            !needs_change,
            "shown child should not need another Show/SetShown(true)"
        );
        assert!(
            parent_id.is_none(),
            "no-op visibility checks should not request parent visibility traversal"
        );
    }
}
