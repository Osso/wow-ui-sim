//! Marks a stock layout frame dirty for the Rust size-change bridge.

use rilua::LuaApiMut;

const LAYOUT_DIRTY_BRIDGE_LUA: &str = r#"
-- Paired with the Rust size-change bridge; retain the existing OnUpdate contract.
function __wow_mark_layout_frame_dirty(frame)
  if frame and frame.IsLayoutFrame and frame:IsLayoutFrame() then
    -- Blizzard's BaseLayoutMixin:MarkDirty installs its own OnUpdate; keep an
    -- already installed custom OnUpdate script in place.
    local currentOnUpdate = frame.GetScript and frame:GetScript("OnUpdate") or nil
    frame:MarkDirty()
    if currentOnUpdate and frame.GetScript and frame:GetScript("OnUpdate") ~= currentOnUpdate then
      frame:SetScript("OnUpdate", currentOnUpdate)
    end
    return true
  end
  return false
end
"#;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    let bootstrap = lua.load_bytes(LAYOUT_DIRTY_BRIDGE_LUA.as_bytes(), "@layout-dirty-bridge")?;
    lua.call_function(&bootstrap, &[])?;
    Ok(())
}
