//! `GetQuestLogIsAutoComplete` of Mists, Era and Anniversary, as `WatchFrame.lua` calls it.
#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn only_a_quest_with_auto_complete_reports_it_at_its_log_index() {
    let env = WowLuaEnv::new().expect("create env");
    let quest_id: i32 = env
        .eval("return (select(8, GetQuestLogTitle(GetQuestIndexForWatch(1))))")
        .expect("the first watched quest");
    env.exec("assert(GetQuestLogIsAutoComplete(GetQuestIndexForWatch(1)) == false)")
        .expect("no auto-complete by default");

    env.state()
        .borrow_mut()
        .quest_log_entries
        .readiness
        .auto_complete
        .insert(quest_id);
    env.exec(
        r#"
        local first = GetQuestIndexForWatch(1)
        for index = 1, GetNumQuestLogEntries() do
            assert(GetQuestLogIsAutoComplete(index) == (index == first), index)
        end
        assert(GetQuestLogIsAutoComplete(0) == false)
    "#,
    )
    .expect("only the row of the quest reports auto-complete");
}
