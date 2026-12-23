//! Temporary `C_Map.GetMapArtHelpTextPosition` default.
//!
//! Retail and Forever use profile-specific generated UiMap records in
//! `c_api::c_map`. Keep the historical default for other profiles except Wrath.

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Wrath
            | crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        return Ok(());
    }
    lua.exec(
        r#"
        if rawget(C_Map, "GetMapArtHelpTextPosition") == nil then
            function C_Map.GetMapArtHelpTextPosition(uiMapID)
                if type(uiMapID) ~= "number" then
                    error("bad argument #1 to 'GetMapArtHelpTextPosition' (number expected)", 2)
                end
                return 2 -- Enum.MapCanvasPosition.BottomRight
            end
        end
    "#,
    )?;
    Ok(())
}
