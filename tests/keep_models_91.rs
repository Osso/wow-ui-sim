//! keep-models-91: PTR quest-tracker Rust publication; empty encounter-event catalog.
//! Labels per clean-room answer (docs/specs/keep-models-91.md).

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("lua env should initialize")
}

fn is_rust_producer(env: &WowLuaEnv, expr: &str) -> bool {
    let probe = format!(
        "local f = {expr}; return f ~= nil and type(f) == 'function' \
         and debug.getinfo(f, 'S').source ~= '=(string)'"
    );
    env.eval(&probe).expect("producer probe should run")
}

#[cfg(feature = "client-ptr")]
#[test]
fn ptr_tracker_globals_are_rust_producers() {
    let env = env();
    for expr in [
        "GetTasksTable",
        "GetTaskInfo",
        "AddAutoQuestPopUp",
        "GetAutoQuestPopUp",
        "GetNumAutoQuestPopUps",
        "RemoveAutoQuestPopUp",
        "SpellCanTargetQuest",
        "C_QuestHub.IsAreaPOICurrentlyRelatedToHub",
        "C_LFGList.CanCreateQuestGroup",
    ] {
        assert!(is_rust_producer(&env, expr), "{expr} must be Rust");
    }
}

#[cfg(feature = "client-ptr")]
#[test]
fn ptr_tasks_table_reuses_supplied_table() {
    let env = env();
    env.exec(
        r#"
        local supplied = { 999999 }
        local reused = GetTasksTable(supplied)
        assert(reused == supplied, "supplied table must be reused")
        assert(#reused >= 1, "seeded tasks must be listed")
        assert(reused[1] ~= 999999, "supplied table must be cleared")
        local fresh = GetTasksTable()
        assert(type(fresh) == "table" and fresh ~= supplied)
        local with_nil = GetTasksTable(nil)
        assert(type(with_nil) == "table")
        assert(not pcall(GetTasksTable, 7), "non-table arg must error")
        "#,
    )
    .unwrap();
}

#[cfg(feature = "client-ptr")]
#[test]
fn ptr_popup_quartet_round_trips_and_errors() {
    let env = env();
    env.exec(
        r#"
        assert(AddAutoQuestPopUp(0, "OFFER") == false)
        assert(GetNumAutoQuestPopUps() == 0)
        assert(select('#', GetAutoQuestPopUp(1)) == 0)
        assert(select('#', GetAutoQuestPopUp(0)) == 0)
        assert(not pcall(GetAutoQuestPopUp), "missing index must error")
        assert(not pcall(AddAutoQuestPopUp, 80000, "BOGUS"), "bad type must error")
        assert(AddAutoQuestPopUp(80000, "COMPLETE") == true)
        assert(GetNumAutoQuestPopUps() == 1)
        local id, kind = GetAutoQuestPopUp(1)
        assert(id == 80000 and kind == "COMPLETE")
        RemoveAutoQuestPopUp(80000)
        assert(GetNumAutoQuestPopUps() == 0)
        assert(select('#', RemoveAutoQuestPopUp()) == 0)
        "#,
    )
    .unwrap();
}

#[cfg(feature = "client-ptr")]
#[test]
fn ptr_spell_target_and_hub_and_group_queries_error_on_bad_args() {
    let env = env();
    env.exec(
        r#"
        assert(SpellCanTargetQuest() == false)
        assert(select('#', SpellCanTargetQuest(123)) == 1)
        assert(C_QuestHub.IsAreaPOICurrentlyRelatedToHub(424242, 434343) == false)
        assert(not pcall(C_QuestHub.IsAreaPOICurrentlyRelatedToHub, 1))
        assert(not pcall(C_QuestHub.IsAreaPOICurrentlyRelatedToHub))
        assert(C_LFGList.CanCreateQuestGroup(424242) == false)
        assert(not pcall(C_LFGList.CanCreateQuestGroup))
        A_Admin.SetQuestGroupCreatable(401, true)
        assert(C_LFGList.CanCreateQuestGroup(401) == true)
        "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn retail_forever_tracker_globals_stay_rust() {
    let env = env();
    for expr in ["GetTasksTable", "GetAutoQuestPopUp", "SpellCanTargetQuest"] {
        assert!(is_rust_producer(&env, expr), "{expr} must stay Rust");
    }
    env.exec(
        r#"
        assert(select('#', GetAutoQuestPopUp(1)) == 0)
        assert(not pcall(GetTasksTable, 7))
        "#,
    )
    .unwrap();
}

#[cfg(not(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
)))]
#[test]
fn classic_profiles_keep_base_temporary_defaults() {
    let env = env();
    env.exec(
        r#"
        assert(type(GetTasksTable) == "function")
        assert(#GetTasksTable() == 0)
        assert(GetNumAutoQuestPopUps() == 0)
        local id, kind = GetAutoQuestPopUp(1)
        assert(id == nil and kind == nil)
        assert(AddAutoQuestPopUp == nil)
        assert(SpellCanTargetQuest() == false)
        "#,
    )
    .unwrap();
}

#[test]
fn encounter_event_catalog_is_empty() {
    let env = env();
    env.exec(
        r#"
        assert(#C_EncounterEvents.GetEventList() == 0)
        assert(C_EncounterEvents.HasEventInfo(1) == false)
        assert(select('#', C_EncounterEvents.GetEventInfo(1)) == 0)
        assert(select('#', C_EncounterEvents.GetEventColor(1, 0)) == 0)
        C_EncounterEvents.SetEventColor(1, { r = 1, g = 1, b = 1, a = 1 })
        assert(select('#', C_EncounterEvents.GetEventColor(1, 0)) == 0)
        "#,
    )
    .unwrap();
}

#[cfg(feature = "client-ptr")]
#[test]
fn ptr_bonus_tracker_opens_with_rust_tasks() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape(
        &["Blizzard_ObjectiveTracker"],
        &[],
        |env: &WowLuaEnv, loaded| {
            assert!(loaded.iter().any(|name| name == "Blizzard_ObjectiveTracker"));
            env.exec("BonusObjectiveTracker:Update(2000, false)")
                .expect("stock bonus tracker update must run");
            let count: f64 = env.eval("return #GetTasksTable()").unwrap();
            assert!(count >= 1.0, "PTR tasks must come from the Rust model");
        },
    );
}
