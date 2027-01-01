//! `C_Cursor` namespace — cursor-state queries used by drag/drop UIs.
//!
//! Currently exposes only `GetCursorItem`, the call surfaced by
//! `Blizzard_AzeriteRespecUI`'s slot OnClick/OnReceiveDrag handlers
//! (`Blizzard_AzeriteRespecUI.lua:153,163`). Returns an `ItemLocation`-shaped
//! table — `{bagID, slotIndex}` for items picked up from a bag, or
//! `{equipmentSlotIndex}` for items picked up from a worn slot — with
//! `ItemLocationMixin` methods (`IsBagAndSlot`, `IsEquipmentSlot`,
//! `GetBagAndSlot`, `GetEquipmentSlot`, `IsEqualTo`, …) merged in when the
//! mixin global is loaded. Returns nil when the cursor is empty, holds a
//! non-item payload (spell/talent/macro/etc), or when the item came from a
//! non-locatable origin (merchant pickup, unknown source) — matching
//! Blizzard's contract that nil means "no `ItemLocation` to act on".
//!
//! The mixin attach is intentionally lazy: at registration time
//! `ItemLocationMixin` may not yet be loaded (Blizzard_ObjectAPI hasn't run),
//! but by the time a user interacts with a slot the addon has loaded it.

use crate::c_api::helpers::copy_mixin;
use crate::lua_api::methods::create_table_with_fields;
use crate::lua_api::state::CursorItemOrigin;
use rilua::Val;
use rilua::vm::state::LuaState;

/// An `ItemLocation`-shaped table for a bag or equipment origin, with the
/// `ItemLocationMixin` methods merged in when that mixin is loaded.
pub fn item_location_val(state: &mut LuaState, origin: CursorItemOrigin) -> Val {
    let location = build_location_table(state, origin);
    copy_mixin(state, location, "ItemLocationMixin");
    location
}

fn build_location_table(state: &mut LuaState, origin: CursorItemOrigin) -> Val {
    match origin {
        CursorItemOrigin::Bag { bag, slot } => create_table_with_fields(
            state,
            &[
                ("bagID", Val::Num(bag as f64)),
                ("slotIndex", Val::Num(slot as f64)),
            ],
        ),
        CursorItemOrigin::Equipped { slot } => {
            create_table_with_fields(state, &[("equipmentSlotIndex", Val::Num(slot as f64))])
        }
        CursorItemOrigin::Merchant { .. }
        | CursorItemOrigin::GuildBank { .. }
        | CursorItemOrigin::Unknown => {
            unreachable!("filtered by locatable_cursor_origin")
        }
    }
}
