//! Temporary quest/objective tracker query defaults.
//!
//! Keep unsupported spell-targetable quest and auto-popup defaults in the
//! workaround layer instead of the central runtime bootstrap.

use crate::lua_api::LoaderEnv;

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
const LEGACY_QUEST_TARGET_LUA: &str = r#"
if SpellCanTargetQuest == nil then
  function SpellCanTargetQuest()
    return false
  end
end
"#;

// Retail and Forever use the current relations published by c_api::c_quest_hub.
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
const QUEST_OBJECTIVE_DEFAULTS_LUA: &str = r#"
if type(GetBuildInfo) == "function" and select(4, GetBuildInfo()) >= 120100 then
  C_QuestHub = C_QuestHub or __wow_namespace()
  if rawget(C_QuestHub, "IsAreaPOICurrentlyRelatedToHub") == nil then
    function C_QuestHub.IsAreaPOICurrentlyRelatedToHub()
      return false
    end
  end
end
"#;

// Classic and historical Retail builds retain the empty popup domain.
const UNMODELED_POPUPS_LUA: &str = r#"
if GetNumAutoQuestPopUps == nil then
  function GetNumAutoQuestPopUps() return 0 end
end
if GetAutoQuestPopUp == nil then
  function GetAutoQuestPopUp(_index) return nil, nil end
end
"#;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    if !crate::c_api::quest_objectives::AUTO_QUEST_POPUPS_ENABLED {
        lua.exec(UNMODELED_POPUPS_LUA)?;
    }
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    lua.exec(QUEST_OBJECTIVE_DEFAULTS_LUA)?;
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    lua.exec(LEGACY_QUEST_TARGET_LUA)?;
    Ok(())
}

pub(crate) fn patch_loader(env: &LoaderEnv<'_>) {
    if !crate::c_api::quest_objectives::AUTO_QUEST_POPUPS_ENABLED {
        let _ = env.exec(UNMODELED_POPUPS_LUA);
    }
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    let _ = env.exec(QUEST_OBJECTIVE_DEFAULTS_LUA);
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    let _ = env.exec(LEGACY_QUEST_TARGET_LUA);
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[cfg(all(feature = "profile-retail", not(feature = "client-retail")))]
    #[test]
    fn historical_retail_keeps_read_only_popup_defaults() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(
            r#"
            assert(rawget(_G, 'AddAutoQuestPopUp') == nil)
            assert(rawget(_G, 'RemoveAutoQuestPopUp') == nil)
            assert(GetNumAutoQuestPopUps() == 0)
            assert(select('#', GetAutoQuestPopUp(1)) == 2)
            "#,
        )
        .unwrap();
    }

    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    #[test]
    fn installs_empty_quest_objective_defaults() {
        let env = WowLuaEnv::new().expect("lua env should initialize");

        let result: String = env
            .eval(
                r#"
                if SpellCanTargetQuest() ~= false then return "target_quest" end
                if GetNumAutoQuestPopUps() ~= 0 then return "popup_count" end
                local popupQuestID, popupType = GetAutoQuestPopUp(1)
                if popupQuestID ~= nil or popupType ~= nil then return "popup_entry" end
                return "ok"
                "#,
            )
            .expect("quest objective defaults should be callable");

        assert_eq!(result, "ok");
    }

    #[cfg(not(classic_client_api))]
    #[test]
    fn preserves_existing_quest_objective_members() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec(
            r#"
            function SpellCanTargetQuest() return true end
            function GetNumAutoQuestPopUps() return 2 end
            function GetAutoQuestPopUp(index) return 1000 + index, "COMPLETE" end
            "#,
        )
        .expect("fixture should install existing quest members");

        {
            let mut lua = env.lua.borrow_mut();
            super::apply_bootstrap(&mut lua).expect("quest objective defaults should apply");
        }

        let result: String = env
            .eval(
                r#"
                if SpellCanTargetQuest() ~= true then return "overwrote_target_quest" end
                if GetNumAutoQuestPopUps() ~= 2 then return "overwrote_popup_count" end
                local popupQuestID, popupType = GetAutoQuestPopUp(4)
                if popupQuestID ~= 1004 or popupType ~= "COMPLETE" then return "overwrote_popup_entry" end
                return "ok"
                "#,
            )
            .expect("quest objective preservation probe should run");

        assert_eq!(result, "ok");
    }
}
