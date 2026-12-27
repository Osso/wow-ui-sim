//! The texture result of the icon functions: a path on Wrath, a file ID on the later clients.
//!
//! Stock Wrath files compare the result with `Texture:GetTexture` and with each other
//! (PaperDollFrame.lua:2408, Minimap.lua:410), so every function gives the same spelling.

use crate::lua_api::methods::create_string;
use rilua::Val;
use rilua::vm::state::LuaState;

const HAS_PATHS: bool = cfg!(feature = "client-wrath");

/// Pushes the texture result of a file. Wrath gives nil for a file without a known path.
pub(crate) fn push_texture(state: &mut LuaState, file_id: u32) {
    let value = texture_value(state, file_id);
    state.push(value);
}

pub(crate) fn texture_value(state: &mut LuaState, file_id: u32) -> Val {
    if !HAS_PATHS {
        return Val::Num(f64::from(file_id));
    }
    file_path(file_id).map_or(Val::Nil, |path| create_string(state, &path))
}

/// The path of a file without extension.
pub(crate) fn file_path(file_id: u32) -> Option<String> {
    crate::manifest_interface_data::get_texture_path(file_id).map(interface_path)
}

/// The texture result of a stored texture: a path, a path without the `Interface` folder,
/// the digits of a file ID, or the bare name of an icon. The later clients keep the stored text.
pub(crate) fn stored_path(stored: &str) -> String {
    if !HAS_PATHS || stored.is_empty() {
        return stored.to_string();
    }
    match stored.parse() {
        Ok(file_id) => file_path(file_id).unwrap_or_default(),
        Err(_) if !stored.contains(['/', '\\']) => format!("Interface\\Icons\\{stored}"),
        Err(_) => interface_path(stored),
    }
}

/// The file list names the icon folder `ICONS`; Wrath files write `Interface\\Icons`.
fn interface_path(path: &str) -> String {
    let path = path.replace('/', "\\");
    let inner = match path.split_at_checked("Interface\\".len()) {
        Some((folder, inner)) if folder.eq_ignore_ascii_case("Interface\\") => inner,
        _ => &path,
    };
    match inner.strip_prefix("ICONS\\") {
        Some(name) if HAS_PATHS => format!("Interface\\Icons\\{name}"),
        _ => format!("Interface\\{inner}"),
    }
}
