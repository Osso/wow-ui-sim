//! Temporary quest/objective tracker query defaults.
//!
//! Keep unsupported spell-targetable quest and auto-popup defaults in the
//! workaround layer instead of the central runtime bootstrap.

use crate::lua_api::LoaderEnv;

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
const LEGACY_QUEST_TARGET_LUA: &str = r#"
if SpellCanTargetQuest == nil then
  function SpellCanTargetQuest()
    return false
  end
end
"#;

// Retail and Forever use the current relations published by c_api::c_quest_hub.
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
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

// The selected Retail/Forever cache publishes these helpers before tracker use.
const QUEST_HELPER_DEFAULTS_LUA: &str = r#"
-- Keep these adapters only where the selected profile has no cached provider.
if QuestCache == nil then
  local Quest = {}
  Quest.__index = Quest

  function Quest:GetID() return self.questID end
  function Quest:GetQuestLogIndex() return C_QuestLog.GetLogIndexForQuestID(self.questID) end
  function Quest:IsComplete() return C_QuestLog.IsComplete(self.questID) end
  function Quest:IsDisabledForSession() return C_QuestLog.IsQuestDisabledForSession(self.questID) end
  function Quest:IsCalling() return self:GetQuestClassification() == Enum.QuestClassification.Calling end
  function Quest:GetQuestClassification() return C_QuestInfoSystem.GetQuestClassification(self.questID) end

  QuestCache = {}
  function QuestCache:Get(questID)
    local quest = setmetatable({ questID = questID }, Quest)
    quest.title = C_QuestLog.GetTitleForQuestID(questID) or ""
    quest.requiredMoney = C_QuestLog.GetRequiredMoney(questID) or 0
    quest.isAutoComplete, quest.isBounty, quest.isTask = false, false, false
    return quest
  end
end

QuestUtil = QuestUtil or {}
if QuestUtil.CanCreateQuestGroup == nil then
  function QuestUtil.CanCreateQuestGroup(questID)
    if C_LFGList ~= nil and type(C_LFGList.CanCreateQuestGroup) == "function" then
      return C_LFGList.CanCreateQuestGroup(questID)
    end
    return false
  end
end
if QuestUtil.QuestShowsItemByIndex == nil then
  function QuestUtil.QuestShowsItemByIndex(questLogIndex, isQuestComplete)
    if type(GetQuestLogSpecialItemInfo) ~= "function" then return false end
    local _, item, _, showItemWhenComplete = GetQuestLogSpecialItemInfo(questLogIndex)
    return item ~= nil and (not isQuestComplete or showItemWhenComplete)
  end
end
"#;

const LEGACY_TASKS_TABLE_LUA: &str = r#"-- Bonus / world-quest objective trackers iterate the task list at startup.
-- Return an empty table so the `for ... in ipairs(tasksTable)` loops no-op.
if GetTasksTable == nil then
  function GetTasksTable()
    return {}
  end
end"#;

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
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    lua.exec(QUEST_OBJECTIVE_DEFAULTS_LUA)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    lua.exec(LEGACY_QUEST_TARGET_LUA)?;
    if !uses_cached_quest_helpers() {
        lua.exec(QUEST_HELPER_DEFAULTS_LUA)?;
    }
    if !crate::c_api::quest_objectives::ENABLED {
        lua.exec(LEGACY_TASKS_TABLE_LUA)?;
    }
    Ok(())
}

pub(crate) fn patch_loader(env: &LoaderEnv<'_>) {
    if !crate::c_api::quest_objectives::AUTO_QUEST_POPUPS_ENABLED {
        let _ = env.exec(UNMODELED_POPUPS_LUA);
    }
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    let _ = env.exec(QUEST_OBJECTIVE_DEFAULTS_LUA);
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    let _ = env.exec(LEGACY_QUEST_TARGET_LUA);
    if !uses_cached_quest_helpers() {
        let _ = env.exec(QUEST_HELPER_DEFAULTS_LUA);
    }
    if !crate::c_api::quest_objectives::ENABLED {
        let _ = env.exec(LEGACY_TASKS_TABLE_LUA);
    }
}

fn uses_cached_quest_helpers() -> bool {
    matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
    )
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

    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    #[test]
    fn installs_empty_quest_objective_defaults() {
        let env = WowLuaEnv::new().expect("lua env should initialize");

        let result: String = env
            .eval(
                r#"
                if type(GetTasksTable()) ~= "table" then return "tasks_type" end
                if #GetTasksTable() ~= 0 then return "tasks_count" end
                if SpellCanTargetQuest() ~= false then return "target_quest" end
                if GetNumAutoQuestPopUps() ~= 0 then return "popup_count" end
                local popupQuestID, popupType = GetAutoQuestPopUp(1)
                if popupQuestID ~= nil or popupType ~= nil then return "popup_entry" end
                local quest = QuestCache:Get(401)
                if quest:GetID() ~= 401 then return "quest_id" end
                if type(quest.title) ~= "string" then return "quest_title" end
                if quest:IsComplete() ~= false then return "quest_complete" end
                if quest:IsDisabledForSession() ~= false then return "quest_disabled" end
                if type(quest:GetQuestClassification()) ~= "number" then return "quest_classification" end
                if QuestUtil.CanCreateQuestGroup(401) ~= false then return "quest_group" end
                if QuestUtil.QuestShowsItemByIndex(1, false) ~= false then return "quest_item" end
                return "ok"
                "#,
            )
            .expect("quest objective defaults should be callable");

        assert_eq!(result, "ok");
    }

    #[test]
    fn preserves_existing_quest_objective_members() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec(
            r#"
            function GetTasksTable() return { 7 } end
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
                if GetTasksTable()[1] ~= 7 then return "overwrote_tasks" end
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

    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    #[test]
    fn reapply_restores_quest_util_defaults_after_addon_reset() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec("QuestUtil = {}")
            .expect("fixture should reset QuestUtil like FrameXMLUtil");

        {
            let mut lua = env.lua.borrow_mut();
            super::apply_bootstrap(&mut lua).expect("quest objective defaults should reapply");
        }

        let result: String = env
            .eval(
                r#"
                if QuestUtil.CanCreateQuestGroup(401) ~= false then return "quest_group" end
                if QuestUtil.QuestShowsItemByIndex(1, false) ~= false then return "quest_item" end
                return "ok"
                "#,
            )
            .expect("quest util defaults should be callable after reapply");

        assert_eq!(result, "ok");
    }

    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    #[test]
    fn quest_util_group_creation_uses_lfg_list_backing_when_available() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec(
            r#"
            QuestUtil = {}
            A_Admin.SetQuestGroupCreatable(401, true)
            A_Admin.SetQuestGroupCreatable(402, false)
            "#,
        )
        .expect("fixture should supply distinct LFG quest states");

        {
            let mut lua = env.lua.borrow_mut();
            super::apply_bootstrap(&mut lua).expect("quest objective defaults should reapply");
        }

        let capabilities: (bool, bool) = env
            .eval("return QuestUtil.CanCreateQuestGroup(401), QuestUtil.CanCreateQuestGroup(402)")
            .expect("quest group probes should run");

        assert_eq!(capabilities, (true, false));
    }
}
