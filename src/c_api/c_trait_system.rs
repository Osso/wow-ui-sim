//! Trait tree to system membership from the pinned public DB2 catalogue.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::c_api::helpers::read_untainted_signed32_argument;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::client_profile::ACTIVE;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use rilua::Val;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use std::collections::BTreeMap;
use std::sync::LazyLock;

const ROWS: &str = include_str!("../../data/db2/retail-12.1.5.70688/trait-tree-systems.tsv");
static SYSTEMS: LazyLock<BTreeMap<u32, u32>> = LazyLock::new(|| {
    ROWS.lines()
        .skip(1)
        .map(|line| {
            let (tree, system) = line.split_once('\t').expect("trait tree system row");
            (
                tree.parse().expect("tree ID"),
                system.parse().expect("trait system ID"),
            )
        })
        .collect()
});

pub(crate) fn system_id(tree_id: u32) -> Option<u32> {
    SYSTEMS.get(&tree_id).copied()
}

// INFERRED: missing/zero system association yields no values. Retail
// SharedTraitsDocumentation.lua:391; Forever/PTR :438.
pub(crate) fn register(_state: &mut LuaState, _ns: GcRef<Table>) -> LuaResult<()> {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    if ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(_state, _ns, "GetSystemIDByTreeID", get_system_id)?;
    }
    Ok(())
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_system_id(state: &mut LuaState) -> LuaResult<u32> {
    let tree = read_untainted_signed32_argument(state, 1, "GetSystemIDByTreeID", "treeID")?;
    let Some(system) = u32::try_from(tree).ok().and_then(system_id) else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(system)));
    Ok(1)
}
