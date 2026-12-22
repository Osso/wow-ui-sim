use super::super::LoadTiming;
use super::super::addon::AddonContext;
use super::super::error::LoadError;
use super::super::lua_file::load_lua_file_named;
use crate::lua_api::LoaderEnv;
use std::path::Path;

pub(super) fn load_lua_file(
    env: &LoaderEnv<'_>,
    path: &Path,
    ctx: &AddonContext,
    timing: &mut LoadTiming,
) -> Result<(), LoadError> {
    let relative = path
        .strip_prefix(ctx.addon_root)
        .expect("Lua fixture in addon root");
    let chunk_name = sim_addon_source::addon_chunk_name(ctx.name, &relative.to_string_lossy());
    load_lua_file_named(env, path, &chunk_name, ctx, timing)
}
