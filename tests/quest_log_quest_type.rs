//! `GetQuestLogQuestType(index)`. See `docs/specs/quest-log-actions.md`.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

const SCENARIO_TYPE: i32 = 98;

/// Gives the quest the type through the input that its client has.
fn supply_type(env: &WowLuaEnv, quest_id: i32) {
    #[cfg(not(classic_client_api))]
    env.exec(&format!(
        r#"A_Admin.SetQuestOfferClassification({quest_id}, '{{"questType":{SCENARIO_TYPE}}}')
           assert(C_QuestLog.GetQuestType({quest_id}) == {SCENARIO_TYPE})"#
    ))
    .unwrap();
    #[cfg(classic_client_api)]
    for quest in &mut env.state().borrow_mut().quest_log_entries.entries {
        if quest.quest_id == quest_id {
            quest.tag_id = Some(SCENARIO_TYPE);
        }
    }
}

#[test]
fn the_type_belongs_to_the_quest_at_the_index_or_to_the_selected_quest() {
    let env = WowLuaEnv::new().unwrap();
    let quest = env.state().borrow().quest_log_entries.entries[0].quest_id;
    supply_type(&env, quest);
    env.exec(&format!("QUEST = {quest}")).unwrap();
    env.exec(
        r##"
        function expect(expected, ...)
            local count, value = select("#", GetQuestLogQuestType(...)), GetQuestLogQuestType(...)
            assert(count == 1 and value == expected, tostring((...)) .. " gave " .. tostring(value))
        end
        -- Retail, PTR and Forever have no global functions for the index and the row.
        local index = (GetQuestLogIndexByID or C_QuestLog.GetLogIndexForQuestID)(QUEST)
        local header
        if GetQuestLogTitle then
            header = select(4, GetQuestLogTitle(1))
        else
            header = C_QuestLog.GetInfo(1).isHeader
        end
        expect(98, index)
        expect(98, index + 0.9)
        expect(98, tostring(index))
        assert(header, "row 1 is a header")
        for _, bad in ipairs({ 1, 0, -1, 9999 }) do expect(0, bad) end
        "##,
    )
    .unwrap();
    env.state().borrow_mut().selected_quest_log_id = u32::try_from(quest).ok();
    env.exec(r#"expect(98) expect(98, nil) expect(98, "no number") expect(98, {}) expect(0, 1)"#)
        .unwrap();
    env.state().borrow_mut().selected_quest_log_id = None;
    env.exec("expect(0)").unwrap();
}
