//! Unmodeled legacy store availability and missing StoreFrame escape lifecycle.
//! The store visibility notification is now owned by c_api::store_public_eligibility.

#[cfg(not(any(feature = "client-ptr", feature = "client-wowforever")))]
pub(crate) fn apply_availability_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    // Preserve the pre-existing legacy scenario, not a native availability claim.
    lua.exec(
        r#"
        if rawget(C_StorePublic, "IsEnabled") == nil then
            function C_StorePublic.IsEnabled()
                return true
            end
        end
    "#,
    )?;
    Ok(())
}

// Pre-existing non-Retail escape guard. Retire when the StoreFrame lifecycle is modeled.
const STORE_FRAME_ESCAPE_DEFAULTS_LUA: &str = r#"
if type(StoreFrame_EscapePressed) == "function" and not rawget(_G, "__wow_store_frame_escape_wrapped") then
    local originalEscapePressed = StoreFrame_EscapePressed
    StoreFrame_EscapePressed = function(...)
        if StoreFrame == nil then
            return false
        end
        return originalEscapePressed(...)
    end
    rawset(_G, "__wow_store_frame_escape_wrapped", true)
end
"#;

pub(crate) fn patch_escape(env: &crate::lua_api::WowLuaEnv) {
    let _ = env.exec(STORE_FRAME_ESCAPE_DEFAULTS_LUA);
}
