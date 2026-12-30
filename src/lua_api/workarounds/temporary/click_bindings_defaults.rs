//! Temporary `C_ClickBindings` gaps outside the modeled interaction profile.

use rilua::LuaApiMut;

const CLICK_BINDINGS_DEFAULTS_LUA: &str = r#"
local publishLegacyNative, publishLegacyTutorial = ...
C_ClickBindings = C_ClickBindings or __wow_namespace()

if not publishLegacyNative then
    -- Retired in 12.0.7: ordinary namespace lookup must not fabricate them.
    local removedMap = rawget(_G, "__wow_namespace_removed_keys")
    if type(removedMap) ~= "table" then
        removedMap = setmetatable({}, { __mode = "k" })
        rawset(_G, "__wow_namespace_removed_keys", removedMap)
    end
    local removed = removedMap[C_ClickBindings] or {}
    removed.GetStringFromModifiers = true
    removed.MakeModifiers = true
    removedMap[C_ClickBindings] = removed
end

if rawget(C_ClickBindings, "CanSpellBeClickBound") == nil then
    function C_ClickBindings.CanSpellBeClickBound(_spellID)
        return true
    end
end

if publishLegacyTutorial and rawget(C_ClickBindings, "ExecuteBinding") == nil then
    function C_ClickBindings.ExecuteBinding(_targetToken, _button, _modifiers)
    end
end

-- Legacy namespace forwards to the Rust-owned global.
if publishLegacyNative and rawget(C_ClickBindings, "GetStringFromModifiers") == nil then
    function C_ClickBindings.GetStringFromModifiers(modifiers)
        return GetStringFromModifiers(modifiers)
    end
end

if publishLegacyTutorial and rawget(C_ClickBindings, "GetTutorialShown") == nil then
    function C_ClickBindings.GetTutorialShown()
        return true
    end
end

if publishLegacyNative and rawget(C_ClickBindings, "MakeModifiers") == nil then
    function C_ClickBindings.MakeModifiers()
        return MakeModifiers()
    end
end

if publishLegacyTutorial and rawget(C_ClickBindings, "SetTutorialShown") == nil then
    function C_ClickBindings.SetTutorialShown(_shown)
    end
end
"#;

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
const MAKE_MODIFIERS_DEFAULT_LUA: &str = r#"
if MakeModifiers == nil then
    function MakeModifiers()
        local modifiers = 0
        if type(IsShiftKeyDown) == "function" and IsShiftKeyDown() then modifiers = modifiers + 1 end
        if type(IsControlKeyDown) == "function" and IsControlKeyDown() then modifiers = modifiers + 2 end
        if type(IsAltKeyDown) == "function" and IsAltKeyDown() then modifiers = modifiers + 4 end
        return modifiers
    end
end
"#;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    let bootstrap = lua.load_bytes(
        CLICK_BINDINGS_DEFAULTS_LUA.as_bytes(),
        "@click-bindings-defaults",
    )?;
    lua.call_function(
        &bootstrap,
        &[
            rilua::Val::Bool(!cfg!(feature = "retail-12-0-7")),
            rilua::Val::Bool(!crate::c_api::c_click_bindings::has_modeled_click_execution()),
        ],
    )?;
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    lua.exec(MAKE_MODIFIERS_DEFAULT_LUA)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[cfg(not(classic_client_api))]
    #[test]
    fn default_interaction_binding_does_not_execute_a_spell() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec("ClearTarget()").expect("target should clear");

        let binding_type: i32 = env
            .eval("return C_ClickBindings.GetBindingType('LeftButton', MakeModifiers())")
            .expect("binding type should be queryable");
        assert_eq!(binding_type, 3);

        env.exec("C_ClickBindings.ExecuteBinding('party1', 'LeftButton', 0)")
            .expect("interaction bindings are handled by the original unit button");
        let casting: bool = env.eval("return UnitCastingInfo('player') ~= nil").unwrap();
        assert!(!casting);

        let target_exists: bool = env
            .eval("return UnitExists('target')")
            .expect("target state should be readable");
        assert!(!target_exists);
    }

    #[test]
    fn make_modifiers_reads_modeled_modifier_keys() {
        let env = WowLuaEnv::new().expect("lua env should initialize");

        let initial: i32 = env
            .eval("return MakeModifiers()")
            .expect("initial modifiers");
        assert_eq!(initial, 0);

        env.exec("A_Admin.SetShiftKeyDown(true)")
            .expect("shift should set");
        env.exec("A_Admin.SetAltKeyDown(true)")
            .expect("alt should set");

        let shifted_alt: i32 = env.eval("return MakeModifiers()").expect("held modifiers");
        assert_eq!(shifted_alt, 5);
    }

    #[cfg(not(classic_client_api))]
    #[test]
    fn preserves_existing_click_bindings_provider() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec(
            r#"
            C_ClickBindings = C_ClickBindings or __wow_namespace()

            function C_ClickBindings.GetBindingType(_button, _modifiers)
                return 99
            end

            function C_ClickBindings.ExecuteBinding(targetToken, _button, _modifiers)
                _G.existingClickBindingTarget = targetToken
            end
            "#,
        )
        .expect("fixture should install existing click-bindings provider");

        super::apply_bootstrap(&mut env.rilua_mut()).expect("workaround should apply");

        let result: (i32, String) = env
            .eval(
                r#"
                C_ClickBindings.ExecuteBinding("party2", "LeftButton", 0)
                return C_ClickBindings.GetBindingType("LeftButton", 0), _G.existingClickBindingTarget
                "#,
            )
            .expect("existing click-bindings provider should remain callable");

        assert_eq!(result, (99, "party2".to_string()));
    }
}
