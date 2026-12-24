//! Temporary synchronous ObjectAPI request-load callback for spells.
//!
//! Blizzard_ObjectAPI registers a listener object for async spell cache loads. Where the
//! simulator does not model that cache, the request immediately flushes its callbacks.
//! `c_api::item_spell::item_data_request` has the item request.

const OBJECT_API_REQUEST_LOAD_CALLBACKS_LUA: &str = r#"
local function __wow_fire_listener_callbacks(listener, id)
  if listener ~= nil and type(listener.FireCallbacks) == "function" then
    listener:FireCallbacks(id)
  end
end

if C_Spell ~= nil and type(rawget(C_Spell, "RequestLoadSpellData")) ~= "function" then
  function C_Spell.RequestLoadSpellData(spellID)
    __wow_fire_listener_callbacks(SpellEventListener, spellID)
    return true
  end
end
"#;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    lua.exec(OBJECT_API_REQUEST_LOAD_CALLBACKS_LUA)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn installs_the_spell_request_load_callback_when_missing() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec(
            r#"
            rawset(C_Spell, "RequestLoadSpellData", nil)
            spell_fired = nil
            SpellEventListener = {
              FireCallbacks = function(self, spellID)
                spell_fired = spellID
              end,
            }
            "#,
        )
        .expect("fixture should reset the request-load callback");

        {
            let mut lua = env.lua.borrow_mut();
            super::apply_bootstrap(&mut lua).expect("request-load callbacks should apply");
        }

        let (spell_result, spell_fired): (bool, i32) = env
            .eval(
                r#"
                local spellResult = C_Spell.RequestLoadSpellData(35395)
                return spellResult, spell_fired
                "#,
            )
            .expect("request-load callbacks should run");

        assert!(spell_result);
        assert_eq!(spell_fired, 35395);
    }

    #[test]
    fn preserves_an_existing_request_load_callback() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec(
            r#"
            C_Spell.RequestLoadSpellData = function()
              return "spell-existing"
            end
            "#,
        )
        .expect("fixture should install an existing callback");

        {
            let mut lua = env.lua.borrow_mut();
            super::apply_bootstrap(&mut lua).expect("request-load callbacks should apply");
        }

        let spell_result: String = env
            .eval(
                r#"
                return (C_Spell.RequestLoadSpellData(2))
                "#,
            )
            .expect("existing callback should run");

        assert_eq!(spell_result, "spell-existing");
    }
}
