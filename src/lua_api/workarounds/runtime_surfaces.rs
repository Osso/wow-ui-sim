use super::*;

pub(crate) fn patch_shared_xml_anim_mixins(
    env: &crate::lua_api::LoaderEnv<'_>,
) -> Result<(), crate::Error> {
    temporary::shared_xml_anim_mixins::patch(env)
}
