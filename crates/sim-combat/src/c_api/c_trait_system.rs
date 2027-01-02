//! Trait tree to system membership from the pinned public DB2 catalogue.
#[cfg(modern_retail_api)]
use crate::c_api::helpers::read_untainted_signed32_argument;
#[cfg(modern_retail_api)]
use crate::client_profile::ACTIVE;
#[cfg(modern_retail_api)]
use crate::lua_bridge::table_set_rust_fn_static;
#[cfg(modern_retail_api)]
use rilua::LuaResult;
#[cfg(modern_retail_api)]
use rilua::Val;
#[cfg(modern_retail_api)]
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use std::collections::BTreeMap;
use std::sync::LazyLock;

#[cfg(not(ptr_forever_api))]
const ROWS: &str =
    include_str!("../../../../data/blizzard/db2/retail-12.1.5.70688/trait-tree-systems.tsv");
#[cfg(feature = "client-ptr")]
const ROWS: &str =
    include_str!("../../../../data/blizzard/db2/ptr-12.1.7.70668/trait-tree-systems.tsv");
#[cfg(feature = "client-wowforever")]
const ROWS: &str =
    include_str!("../../../../data/blizzard/db2/wowforever-1.60.1.70707/trait-tree-systems.tsv");

/// One tree with a trait system. A text is `-` when the tree does not have it.
struct TreeRow {
    system: u32,
    texture_kit: &'static str,
    title: &'static str,
}

static TREES: LazyLock<BTreeMap<u32, TreeRow>> =
    LazyLock::new(|| ROWS.lines().skip(1).map(parse_row).collect());

fn parse_row(line: &'static str) -> (u32, TreeRow) {
    let columns: Vec<_> = line.split('\t').collect();
    let [tree, system, texture_kit, title] = columns[..] else {
        panic!("trait tree system row: {line}");
    };
    let row = TreeRow {
        system: system.parse().expect("trait system ID"),
        texture_kit,
        title,
    };
    (tree.parse().expect("tree ID"), row)
}

pub fn system_id(tree_id: u32) -> Option<u32> {
    TREES.get(&tree_id).map(|tree| tree.system)
}

/// The `uiTextureKit` of a tree, on Retail and PTR. The Forever trees have none.
pub(crate) fn texture_kit(tree_id: u32) -> Option<&'static str> {
    presentation(tree_id, |tree| tree.texture_kit)
}

/// The `titleText` of a tree, on Retail and PTR. The Forever trees have none.
pub(crate) fn title(tree_id: u32) -> Option<&'static str> {
    presentation(tree_id, |tree| tree.title)
}

fn presentation(tree_id: u32, text: fn(&TreeRow) -> &'static str) -> Option<&'static str> {
    use crate::client_profile::ClientProfile;
    if !matches!(
        crate::client_profile::ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr
    ) {
        return None;
    }
    TREES.get(&tree_id).map(text).filter(|&text| text != "-")
}

// INFERRED: missing/zero system association yields no values. Retail
// SharedTraitsDocumentation.lua:391; Forever/PTR :438.
#[cfg(modern_retail_api)]
pub(crate) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    if ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(state, ns, "GetSystemIDByTreeID", get_system_id)?;
    }
    Ok(())
}

#[cfg(modern_retail_api)]
fn get_system_id(state: &mut LuaState) -> LuaResult<u32> {
    let tree = read_untainted_signed32_argument(state, 1, "treeID")?;
    let Some(system) = u32::try_from(tree).ok().and_then(system_id) else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(system)));
    Ok(1)
}
