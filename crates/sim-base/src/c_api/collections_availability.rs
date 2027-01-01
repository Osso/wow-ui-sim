//! Collections journal subsystem availability.
//!
//! PTR 12.1.5 and WowForever 1.60.1 declare all three getters in their pinned
//! `Blizzard_APIDocumentationGenerated` addon:
//!
//! - `HeirloomInfoDocumentation.lua:29` — `C_HeirloomInfo.HeirloomsAvailable`.
//! - `MountJournalDocumentation.lua:498` — `C_MountJournal.MountEquipmentAvailable`.
//! - `WarbandSceneInfoDocumentation.lua:92` — `C_WarbandScene.WarbandScenesAvailable`.
//!
//! None of these names is declared in the Retail 12.1.5 pin, so they stay
//! unpublished there. The original consumers are
//! `Blizzard_Collections/Shared/Blizzard_Collections.lua:25,29` (PTR) / `:21,25`
//! (WowForever), which decide whether the Heirlooms and Warband Scenes tabs
//! exist, and `Blizzard_Collections/Mainline/Blizzard_MountCollection.lua:161`,
//! which wires or hides the mount-equipment inset.
//!
//! VERIFIED (clean-room answer 354; mount equipment on PTR: INFERRED): each getter
//! returns whether the client table of the content has more than 0 records. No player
//! data, CVar or server flag changes the result.

use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::IntoStack;
use rilua::LuaResult;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;

pub fn publishes_availability() -> bool {
    matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    )
}

pub fn register_warband_scenes_available(
    state: &mut LuaState,
    namespace: GcRef<Table>,
) -> LuaResult<()> {
    if !publishes_availability() {
        return Ok(());
    }
    crate::lua_bridge::table_set_rust_fn_static(
        state,
        namespace,
        "WarbandScenesAvailable",
        warband_scenes_available,
    )
}

fn warband_scenes_available(state: &mut LuaState) -> LuaResult<u32> {
    let available = !borrow_state(state)?.world.warband_scenes.is_empty();
    available.into_stack(state)
}
