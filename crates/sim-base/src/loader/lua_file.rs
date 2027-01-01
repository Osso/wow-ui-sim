use super::error::LoadError;
use rilua::LuaApiMut;

/// Compile Lua source code using rilua's compiler (pure Rust).
///
/// This compiles source or cached bytecode and returns a rilua Function handle.
pub fn compile_with_rilua<L: LuaApiMut>(
    lua: &mut L,
    bytes: &[u8],
    chunk_name: &str,
) -> Result<rilua::Function, LoadError> {
    // Strip UTF-8 BOM if present
    let bytes = if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        &bytes[3..]
    } else {
        bytes
    };
    lua.load_bytes(bytes, chunk_name)
        .map_err(|error| LoadError::Lua(crate::lua_errors::format_lua_error(error)))
}
