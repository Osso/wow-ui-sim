use super::*;

pub(super) fn patch_damage_meter_initial_scrollbox_extent(env: &crate::lua_api::LoaderEnv<'_>) {
    temporary::damage_meter_scrollbox::patch(env);
}

pub(crate) fn patch_shared_xml_anim_mixins(
    env: &crate::lua_api::LoaderEnv<'_>,
) -> Result<(), crate::Error> {
    temporary::shared_xml_anim_mixins::patch(env)
}
