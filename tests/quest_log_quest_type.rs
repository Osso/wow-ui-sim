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

fn type_at(env: &WowLuaEnv, index: &str) -> Option<i32> {
    env.eval(&format!("return GetQuestLogQuestType({index})"))
        .unwrap()
}

#[test]
fn the_type_belongs_to_the_quest_at_the_index() {
    let env = WowLuaEnv::new().unwrap();
    let quests: Vec<i32> = {
        let state = env.state().borrow();
        let entries = &state.quest_log_entries.entries;
        entries.iter().map(|quest| quest.quest_id).collect()
    };
    let (typed, other) = (quests[0], quests[1]);
    let index_of = |quest: i32| format!("GetQuestLogIndexByID({quest})");
    let before = type_at(&env, &index_of(other));

    supply_type(&env, typed);
    assert_eq!(type_at(&env, &index_of(typed)), Some(SCENARIO_TYPE));
    assert_eq!(type_at(&env, &index_of(other)), before);
    assert_ne!(before, Some(SCENARIO_TYPE));
}
