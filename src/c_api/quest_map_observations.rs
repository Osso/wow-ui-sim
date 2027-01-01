#[cfg(all(test, feature = "client-ptr"))]
#[test]
fn ptr_active_threat_maps_follow_supplied_snapshot() {
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    env.exec("assert(select('#', C_QuestLog.GetActiveThreatMaps()) == 0)")
        .unwrap();
    env.state()
        .borrow_mut()
        .quest_log_entries
        .map_observations
        .threat_maps = vec![2248, 2214];
    env.exec("local maps = C_QuestLog.GetActiveThreatMaps(); assert(#maps == 2 and maps[1] == 2248 and maps[2] == 2214)").unwrap();
}
