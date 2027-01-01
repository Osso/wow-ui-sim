//! Validated carried-bag snapshots. Missing data is not an empty inventory.

use crate::c_api::new_items::publish_bag_updates;
use crate::c_api::owned_stock::{accept_stock, publish_bag_update_delayed};
use crate::lua_api::WowLuaEnv;
use rilua::{LuaApiMut, Val};
pub(super) use sim_loading::server_snapshot_import::bags::BagSnapshot;
use sim_loading::server_snapshot_import::bags::apply_equipped_bag;
use sim_loading::server_snapshot_import::bags::clear_carried_bags;
use sim_loading::server_snapshot_import::bags::parse;
use std::collections::BTreeSet;

pub(super) fn read(env: &WowLuaEnv) -> crate::Result<Option<BagSnapshot>> {
    let value = super::snapshot_domain(env, "bags")?;
    if value.is_nil() {
        return Ok(None);
    }
    let mut lua = env.rilua_mut();
    parse(lua.state_mut(), value).map(Some)
}

pub(super) fn apply(env: &WowLuaEnv, snapshot: BagSnapshot) -> Vec<i32> {
    let container_count = snapshot.metadata.len();
    let item_count = snapshot.items.len();
    let mut sim = env.state().borrow_mut();
    // A bank bag of the classic clients is container 5; keep it unless captured.
    let last =
        (snapshot.metadata.keys().copied()).fold(sim_inventory::LAST_CARRIED_BAG_ID, i32::max);
    let changed: BTreeSet<_> = sim
        .bag_info
        .keys()
        .chain(snapshot.metadata.keys())
        .copied()
        .filter(|bag| (0..=last).contains(bag))
        .collect();
    clear_carried_bags(&mut sim, last);
    for (bag, info) in snapshot.metadata {
        apply_equipped_bag(&mut sim, &info);
        sim.bag_info.insert(bag, info);
    }
    sim.bag_items.extend(snapshot.items);
    // The items were there before the start: they are no change of a stack.
    accept_stock(&mut sim);
    crate::logging::eprintln_elapsed(&format!(
        "[ServerSnapshot] Imported {container_count} carried containers and {item_count} occupied slots"
    ));
    changed.into_iter().collect()
}

pub(super) fn notify(env: &WowLuaEnv, bags: &[i32]) -> crate::Result<()> {
    for bag in bags {
        publish_bag_updates(env.rilua_mut().state_mut(), [*bag])?;
        env.fire_event_with_args("BAG_CONTAINER_UPDATE", &[Val::Num(*bag as f64)])?;
    }
    publish_bag_update_delayed(env.rilua_mut().state_mut())?;
    Ok(())
}
