//! Names that patch 12.1.0 removed.

use rilua::LuaApiMut;

// Members removed in 12.1.0. Marking (not deleting) stops the namespace
// fallback from fabricating them while Blizzard deprecation fallbacks
// (Blizzard_Deprecated/Mainline/Deprecated_12_1_0.lua) can still assign them.
const PATCH_12_1_REMOVED_NAMESPACE_KEYS: &[(&str, &[&str])] = &[
    (
        "C_DyeColor",
        &["GetDyeColorForItem", "GetDyeColorForItemLocation"],
    ),
    ("C_Housing", &["IsInsideOwnHouse"]),
    ("C_Ping", &["GetContextualPingTypeForUnit"]),
    ("C_RecruitAFriend", &["IsEnabled"]),
    ("C_SuperTrack", &["GetNextWaypointForMap"]),
    ("C_UnitAuras", &["TriggerPrivateAuraShowDispelType"]),
];

fn mark_removed_namespace_keys(state: &mut rilua::vm::state::LuaState) -> crate::Result<()> {
    for &(namespace, keys) in PATCH_12_1_REMOVED_NAMESPACE_KEYS {
        let table = crate::c_api::ensure_namespace(state, namespace)?;
        crate::c_api::mark_namespace_keys_removed(state, table, keys);
    }
    Ok(())
}

pub fn init(lua: &mut rilua::Lua) -> crate::Result<()> {
    mark_removed_namespace_keys(lua.state_mut())
}
