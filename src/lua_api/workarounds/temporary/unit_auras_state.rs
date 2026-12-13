//! Temporary `C_UnitAuras` namespace guarantee.
//!
//! Aura lookup and blocked-aura/provider-switch state are Rust-backed in
//! `globals::auras`. Private warning placement is owned by
//! `c_api::private_aura_anchors`. Group-buff settings are Rust-backed
//! on Retail/Ptr/Mists/Forever. Wrath, Era and Anniversary never
//! registered them (the old Lua was gated on `retail-12-1-0`) and
//! still do not.

/// `C_UnitAuras` group-buff settings are Rust-backed on Retail,
/// Ptr, Mists and Forever (see `c_api::c_unit_auras`). This
/// bootstrap only guarantees the namespace table exists for the
/// aura lookup surfaces installed separately.
pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    lua.exec("if type(C_UnitAuras) ~= \"table\" then C_UnitAuras = {} end")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn installs_private_warning_text_anchor_without_replacing_aura_state() {
        let env = WowLuaEnv::new().expect("lua env should initialize");

        let result: String = env
            .eval(
                r#"
                if type(C_UnitAuras.SetPrivateWarningTextAnchor) ~= "function" then
                    return "missing_warning_anchor"
                end
                if type(C_UnitAuras.AddBlockedAura) ~= "function" then
                    return "missing_blocked_aura"
                end
                if type(C_UnitAuras._blockedAuras) ~= "table" then
                    return "missing_blocked_state"
                end
                if C_UnitAuras._providerSwitched ~= false then
                    return "bad_provider_state"
                end
                local parent = CreateFrame("Frame")
                C_UnitAuras.SetPrivateWarningTextAnchor(parent, {
                    point = "TOP", relativeTo = parent, relativePoint = "TOP",
                    offsetX = 1, offsetY = 2,
                })
                return "ok"
                "#,
            )
            .expect("unit aura compatibility probe should run");

        assert_eq!(result, "ok");
    }
}
