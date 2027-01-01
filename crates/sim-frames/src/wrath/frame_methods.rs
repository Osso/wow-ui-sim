use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// Wrath frame method that controlled depth-buffer interactions. No-op stub.
pub fn ignore_depth(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

/// Wrath PlayerModel method. No-op stub.
pub fn set_player_texture_height(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

/// Companion to `SetPlayerTextureHeight` — wrath Minimap calls
/// `Minimap:SetPlayerTextureWidth(40)` during init.
pub fn set_player_texture_width(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

/// Classic Browser frame method. The simulator has no embedded browser
/// engine, so navigation records no external side effect but must be callable
/// by HelpFrame and other Blizzard panels.
pub fn browser_navigate(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}
