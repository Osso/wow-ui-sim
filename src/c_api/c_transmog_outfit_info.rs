//! Outfit settings, catalog queries, and applied selection.
//!
//! The module is compiled for retail API epochs, WoW Forever and modern-engine
//! classic profiles whose pinned API docs declare `C_TransmogOutfitInfo`.

mod catalog;
pub use catalog::{OutfitCatalog, OutfitEntry};

mod actions;
mod viewed;
#[cfg(feature = "retail-12-0-5")]
pub(crate) use actions::run_outfit_command;

mod pending_cost;
mod pending_cost_info;
pub use pending_cost_info::PendingTransmogCost;

mod viewed_slot_info;
mod viewed_slots;
pub use viewed_slot_info::ViewedOutfitSlotInfo;

mod model;
pub use model::{OutfitContents, OutfitState, SituationCategory, SituationGroup};
mod imports;
mod lifecycle;
mod pending;
#[cfg(feature = "retail-12-0-5")]
mod sheathe;
#[cfg(feature = "retail-12-0-5")]
pub(crate) use sheathe::register_admin as register_sheathe_admin;
mod situation_catalog;
mod situations;
mod slots;
mod visuals;

use super::helpers::ensure_namespace;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
#[cfg(feature = "client-wowforever")]
use crate::lua_bridge::TableBuilder;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;

#[cfg(feature = "client-wowforever")]
pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    lifecycle::register_admin(builder)
}

/// Forever (TransmogOutfitInfoDocumentation.lua) declares the Retail members
/// with `GetOptionsForSlot`/`SetViewedOptionForSlot` in place of the weapon
/// option pair. Its pinned temporary Lua fallback still owns the applied and
/// viewed-ID getters and the slot-location helpers (their lib tests pin that
/// behaviour), so Forever skips those members here.
pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_TransmogOutfitInfo")?;
    register_event_flags(state, namespace)?;
    pending_cost::register(state, namespace)?;
    lifecycle::register(state, namespace)?;
    pending::register(state, namespace)?;
    #[cfg(feature = "retail-12-0-5")]
    sheathe::register(state, namespace)?;
    situations::register(state, namespace)?;
    slots::register(state, namespace)?;
    imports::register(state, namespace)?;
    visuals::register(state)?;
    catalog::register(state, namespace)?;
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::WowForever {
        actions::register(state, namespace)?;
    }
    viewed::register(state, namespace)?;
    viewed_slots::register(state, namespace)?;
    register_settings(state, namespace)
}

fn register_event_flags(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "InTransmogEvent", |s| {
        let value = borrow_state(s)?.transmog_outfits.in_event;
        s.push(Val::Bool(value));
        Ok(1)
    })?;
    table_set_rust_fn_static(state, namespace, "TransmogEventActive", |s| {
        let value = borrow_state(s)?.transmog_outfits.event_active;
        s.push(Val::Bool(value));
        Ok(1)
    })?;
    table_set_rust_fn_static(state, namespace, "IsUsableDiscountAvailable", |s| {
        let value = borrow_state(s)?.transmog_outfits.usable_discount_available;
        s.push(Val::Bool(value));
        Ok(1)
    })
}

fn register_settings(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    table_set_rust_fn_static(
        state,
        namespace,
        "CanPlayerTransmogSlot",
        player_slot::can_player_transmog_slot,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetOutfitSituationsEnabled",
        get_outfit_situations_enabled,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "SetOutfitSituationsEnabled",
        set_outfit_situations_enabled,
    )
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
mod player_slot {
    use crate::lua_api::methods::borrow_state;
    use crate::lua_bridge::stack_val;
    use rilua::vm::state::LuaState;
    use rilua::{LuaResult, Val};

    /// `Enum.TransmogOutfitSlot` spans Head (0) through WeaponRanged (14).
    const TRANSMOG_SLOT_WEAPON_RANGED: i32 = 14;
    const HUNTER_CLASS_ID: i32 = 3;

    /// INFERRED: retail ranged weapons are Hunter-only, so only Hunters own a
    /// transmoggable ranged slot (Blizzard_Transmog hides the ranged preview
    /// toggle otherwise); every other outfit slot is available to all classes.
    pub(super) fn can_player_transmog_slot(state: &mut LuaState) -> LuaResult<u32> {
        let valid = match stack_val(state, 1) {
            Val::Num(slot) if slot.fract() == 0.0 => match slot as i32 {
                0..TRANSMOG_SLOT_WEAPON_RANGED => true,
                TRANSMOG_SLOT_WEAPON_RANGED => {
                    borrow_state(state)?.player.class_index == HUNTER_CLASS_ID
                }
                _ => false,
            },
            _ => false,
        };
        state.push(Val::Bool(valid));
        Ok(1)
    }
}

fn get_outfit_situations_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.outfit_situations_enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn set_outfit_situations_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Bool(enabled) = stack_val(state, 1) else {
        return Err(rilua::runtime_error(
            "SetOutfitSituationsEnabled requires a boolean",
        ));
    };
    borrow_state_mut(state)?.outfit_situations_enabled = enabled;
    Ok(0)
}
