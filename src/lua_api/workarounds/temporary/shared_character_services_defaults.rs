//! Temporary `C_SharedCharacterServices` defaults.
//!
//! Legacy shared-upgrade inventory compatibility. Retail uses the supplied Rust
//! model in `c_api::c_shared_character_services`.

const SHARED_CHARACTER_SERVICES_DEFAULTS_LUA: &str = r#"
C_SharedCharacterServices = C_SharedCharacterServices or __wow_namespace()

if rawget(C_SharedCharacterServices, "GetUpgradeDistributions") == nil then
    function C_SharedCharacterServices.GetUpgradeDistributions()
        return {}
    end
end
"#;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Retail {
        return Ok(());
    }
    lua.exec(SHARED_CHARACTER_SERVICES_DEFAULTS_LUA)?;
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        // The promotional-upgrade inventory is not modeled yet. R22 verifies
        // false without a qualifying promotion on Retail and PTR.
        lua.exec(
            r#"
            if rawget(C_SharedCharacterServices, "HasFreePromotionalUpgrade") == nil then
                function C_SharedCharacterServices.HasFreePromotionalUpgrade()
                    return false
                end
            end
        "#,
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn installs_upgrade_distribution_empty_list_default() {
        let env = WowLuaEnv::new().expect("lua env should initialize");

        let count: i32 = env
            .eval(
                r#"
                local distributions = C_SharedCharacterServices.GetUpgradeDistributions()
                return #distributions
                "#,
            )
            .expect("upgrade distributions should be queryable");

        assert_eq!(count, 0);
    }

    #[test]
    fn preserves_existing_upgrade_distribution_provider() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec(
            r#"
            C_SharedCharacterServices = C_SharedCharacterServices or __wow_namespace()

            function C_SharedCharacterServices.GetUpgradeDistributions()
                return { { distributionID = 42 } }
            end
            "#,
        )
        .expect("fixture should install existing C_SharedCharacterServices provider");

        super::apply_bootstrap(&mut env.rilua_mut()).expect("workaround should apply");

        let distribution_id: i32 = env
            .eval(
                r#"
                local distributions = C_SharedCharacterServices.GetUpgradeDistributions()
                return distributions[1].distributionID
                "#,
            )
            .expect("existing upgrade distribution provider should remain callable");

        assert_eq!(distribution_id, 42);
    }
}
