use super::fields::read_domain;
use crate::lua_api::WowLuaEnv;
use crate::lua_api::globals::admin_actionbars_bags::publish_supplied_action_slot;
use rilua::LuaApiMut;
use sim_loading::server_snapshot_import::action_bars::import_equipment_sets;
use sim_loading::server_snapshot_import::action_bars::import_macros;
use sim_loading::server_snapshot_import::action_bars::import_slots;

/// Returns the number of filled slots.
pub(super) fn apply(env: &WowLuaEnv) -> crate::Result<i64> {
    let macros = read_domain(env, "macros")?;
    let sets = read_domain(env, "equipmentSets")?;
    let bars = read_domain(env, "actionBars")?;
    let (filled, skipped) = {
        let mut sim = env.state().borrow_mut();
        import_macros(&mut sim, &macros["entries"]);
        import_equipment_sets(&mut sim, &sets);
        import_slots(&mut sim, &bars["slots"])
    };
    if !skipped.is_empty() {
        crate::logging::eprintln_elapsed(&format!(
            "[ServerSnapshot] action slots without a known action: {}",
            skipped.join(", ")
        ));
    }
    if bars["slots"].is_object() {
        publish_supplied_action_slot(env.rilua_mut().state_mut(), 0)?;
    }
    Ok(filled)
}
