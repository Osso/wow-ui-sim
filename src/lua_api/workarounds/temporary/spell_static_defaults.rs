//! Temporary `C_Spell` static/default fallbacks.
//!
//! The Rust `C_Spell` surface owns state-backed spell metadata, links, costs,
//! cooldowns, charges, and flyout data. GetVisibilityInfo is registered by the
//! Retail C API producer; its neutral result input lives in SimState.

use rilua::LuaApiMut;

const SPELL_STATIC_DEFAULTS_LUA: &str = r#"
local publishLegacyNative = ...
C_Spell = C_Spell or __wow_namespace()

if publishLegacyNative and rawget(C_Spell, "GetMawPowerBorderAtlasBySpellID") == nil then
    function C_Spell.GetMawPowerBorderAtlasBySpellID(_spellID)
        return nil
    end
end
"#;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    let bootstrap = lua.load_bytes(
        SPELL_STATIC_DEFAULTS_LUA.as_bytes(),
        "@spell-static-defaults",
    )?;
    lua.call_function(
        &bootstrap,
        &[rilua::Val::Bool(!cfg!(feature = "maw-power-rarity-info"))],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn installs_spell_static_defaults() {
        let env = WowLuaEnv::new().expect("lua env should initialize");

        #[cfg(not(feature = "maw-power-rarity-info"))]
        let (maw_atlas_is_nil, charge_is_nil): (bool, bool) = env
            .eval(
                r#"
                local charges = C_Spell.GetSpellCharges(116)
                return C_Spell.GetMawPowerBorderAtlasBySpellID(116) == nil,
                       charges == nil
                "#,
            )
            .expect("spell static defaults should be callable");

        #[cfg(not(feature = "maw-power-rarity-info"))]
        {
            assert!(maw_atlas_is_nil);
            assert!(charge_is_nil);
        }
        #[cfg(feature = "maw-power-rarity-info")]
        env.exec(
            r#"
            assert(C_Spell.GetOverrideSpell(116) == 116)
            assert(rawget(C_Spell, "GetMawPowerBorderAtlasBySpellID") == nil)
            assert(C_Spell.GetSpellCharges(116) == nil)
        "#,
        )
        .unwrap();
    }

    #[test]
    fn preserves_existing_spell_static_provider() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec(
            r#"
            C_Spell = C_Spell or __wow_namespace()

            function C_Spell.GetMawPowerBorderAtlasBySpellID(_spellID)
                return "maw-border"
            end
            "#,
        )
        .expect("fixture should install existing spell static provider");

        super::apply_bootstrap(&mut env.rilua_mut()).expect("workaround should apply");

        let result: String = env
            .eval(
                r#"
                return C_Spell.GetMawPowerBorderAtlasBySpellID(116)
                "#,
            )
            .expect("existing spell static provider should remain callable");

        assert_eq!(result, "maw-border");
    }
}
