#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn tracker_receives_supplied_completion() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape(
        &[
            "Blizzard_ContentTracking",
            "Blizzard_ObjectiveTracker",
            "Blizzard_SplashFrame",
        ],
        &[],
        |env, loaded| {
            assert!(
                loaded
                    .iter()
                    .any(|name| name == "Blizzard_ObjectiveTracker")
            );
            env.exec("A_Admin.SetQuestLogEntry(990002, 'Tracker fixture', true)")
                .unwrap();
            let before = env.state().borrow().lua_error_counts.clone();
            env.fire_event_with_args("QUEST_AUTOCOMPLETE", &[rilua::Val::Num(990002.0)])
                .unwrap();
            env.exec(
                r#"
                assert(GetNumAutoQuestPopUps() == 1, 'missing tracker popup')
                local id, kind = GetAutoQuestPopUp(1)
                assert(id == 990002 and kind == 'COMPLETE')
                assert(select('#', GetAutoQuestPopUp(2)) == 0)
            "#,
            )
            .unwrap();
            assert_eq!(env.state().borrow().lua_error_counts, before);
        },
    );
}

#[test]
fn popup_read_limit_type_errors_and_selected_removal() {
    let env = WowLuaEnv::new().unwrap();
    {
        let mut sim = env.state().borrow_mut();
        sim.selected_quest_log_id = Some(175);
        sim.quest_log_entries.readiness.popups = (1..=176).map(|id| (id, "OFFER".into())).collect();
    }
    env.exec(
        r#"
        assert(GetAutoQuestPopUp(175) == 175)
        assert(select('#', GetAutoQuestPopUp(176)) == 0, 'read limit')
        assert(not pcall(GetAutoQuestPopUp))
        assert(AddAutoQuestPopUp(0, 'OFFER') == false)
        assert(not pcall(AddAutoQuestPopUp, 1, 'unknown'))
        assert(select('#', RemoveAutoQuestPopUp()) == 0)
        assert(GetNumAutoQuestPopUps() == 175)
        for i=1,175 do assert(GetAutoQuestPopUp(i) ~= 175) end
    "#,
    )
    .unwrap();
}

#[cfg(not(feature = "client-ptr"))]
#[test]
fn task_array_reuses_supplied_table() {
    let env = WowLuaEnv::new().unwrap();
    let mut scenario = wow_ui_sim::lua_api::state::QuestScenario::default();
    let mut row = env.state().borrow().quest_log_entries.entries[0].clone();
    let id = row.quest_id;
    row.info_flags.is_task = true;
    scenario.entries.push(row);
    env.supply_quest_scenario(scenario).unwrap();
    env.exec(&format!(
        r#"
        local t = {{false, false, extra=true}}
        assert(rawequal(t, GetTasksTable(t)), 'table identity')
        assert(t[1] == {id} and t[2] == nil and t.extra == nil)
        assert(not pcall(GetTasksTable, 7))
    "#
    ))
    .unwrap();
    env.state().borrow_mut().quest_log_entries.entries.clear();
    env.exec("assert(next(GetTasksTable({1,2})) == nil)")
        .unwrap();
}

// Retail and PTR ship the native rows (tests/encounter_events.rs).
#[cfg(feature = "client-wowforever")]
#[test]
fn encounter_event_catalog_is_empty() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        assert(#C_EncounterEvents.GetEventList() == 0, 'unexpected default catalog')
        assert(not C_EncounterEvents.HasEventInfo(1))
        assert(select('#', C_EncounterEvents.GetEventInfo(1)) == 0)
        assert(not pcall(C_EncounterEvents.GetEventInfo, false))
    "#,
        )
        .unwrap();
}
