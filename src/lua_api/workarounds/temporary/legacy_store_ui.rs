//! Unmodeled legacy store availability.
//! The store visibility notification is now owned by c_api::store_public_eligibility.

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
