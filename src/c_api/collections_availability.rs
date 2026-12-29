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
use crate::lua_bridge::{IntoStack, TableBuilder};
use rilua::LuaResult;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use std::sync::LazyLock;

#[cfg(feature = "client-ptr")]
const MOUNT_EQUIPMENT_CSV: &str =
    include_str!("../../data/db2/ptr-12.1.7.70493/MountEquipment.csv");
#[cfg(feature = "client-wowforever")]
const MOUNT_EQUIPMENT_CSV: &str =
    include_str!("../../data/db2/wowforever-1.60.1.71139/MountEquipment.csv");
#[cfg(not(any(feature = "client-ptr", feature = "client-wowforever")))]
const MOUNT_EQUIPMENT_CSV: &str =
    include_str!("../../data/db2/retail-12.1.5.70783/MountEquipment.csv");

/// The items of the client `MountEquipment` table.
pub(crate) static MOUNT_EQUIPMENT_ITEMS: LazyLock<Vec<u32>> = LazyLock::new(|| {
    MOUNT_EQUIPMENT_CSV
        .lines()
        .skip(1)
        .map(|row| row.split(',').nth(1).expect("MountEquipment.Item column"))
        .map(|item| item.parse().expect("pinned mount equipment item ID"))
        .collect()
});

fn publishes_availability() -> bool {
    matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    )
}

pub(crate) fn register_mount_equipment_available(tb: TableBuilder) -> LuaResult<TableBuilder> {
    if !publishes_availability() {
        return Ok(tb);
    }
    tb.set_function("MountEquipmentAvailable", mount_equipment_available)
}

fn mount_equipment_available(state: &mut LuaState) -> LuaResult<u32> {
    let available = !MOUNT_EQUIPMENT_ITEMS.is_empty();
    available.into_stack(state)
}

pub(crate) fn register_heirlooms_available(
    state: &mut LuaState,
    namespace: GcRef<Table>,
) -> LuaResult<()> {
    if !publishes_availability() {
        return Ok(());
    }
    crate::lua_bridge::table_set_rust_fn_static(
        state,
        namespace,
        "HeirloomsAvailable",
        heirlooms_available,
    )
}

fn heirlooms_available(state: &mut LuaState) -> LuaResult<u32> {
    let available = !borrow_state(state)?.world.heirlooms.is_empty();
    available.into_stack(state)
}

pub(crate) fn register_warband_scenes_available(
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

// INFERRED (R88h84 pending): Warcraft Wiki, Mount equipment, patch 9.0.1
// history records a per-character level 10 unlock. The selected Retail UI
// reads this requirement at collection initialization and updates slot visibility
// from C_PlayerInfo.CanPlayerUseMountEquipment.
const RETAIL_MOUNT_EQUIPMENT_UNLOCK_LEVEL: i32 = 10;

pub(crate) fn mount_equipment_unlock_level(state: &mut LuaState) -> LuaResult<u32> {
    let level = if cfg!(feature = "retail-12-1-5") {
        RETAIL_MOUNT_EQUIPMENT_UNLOCK_LEVEL
    } else {
        0
    };
    level.into_stack(state)
}

pub(crate) fn can_player_use_mount_equipment(state: &mut LuaState) -> LuaResult<u32> {
    let eligible = mount_equipment_eligible(&*borrow_state(state)?);
    eligible.into_stack(state)
}

pub(crate) fn mount_equipment_eligible(sim: &crate::lua_api::SimState) -> bool {
    cfg!(feature = "retail-12-1-5") && sim.player.level >= RETAIL_MOUNT_EQUIPMENT_UNLOCK_LEVEL
}
