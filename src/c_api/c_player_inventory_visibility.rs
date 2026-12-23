//! Supplied inventory-slot presentation and transmog capability.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::WowForever | ClientProfile::Mists
    ) {
        let ns = super::ensure_namespace(state, "C_PlayerInfo")?;
        table_set_rust_fn_static(state, ns, "HasVisibleInvSlot", has_visible_slot)?;
        let transmog = super::ensure_namespace(state, "C_Transmog")?;
        table_set_rust_fn_static(
            state,
            transmog,
            "CanHaveSecondaryAppearanceForSlotID",
            can_have_secondary,
        )?;
    }
    Ok(())
}

// PlayerInfoDocumentation.lua:191 (Retail and Forever). INFERRED: no supplied visible slot returns false.
// INFERRED (Mists): a slot without a supplied value is visible when it has an item.
fn has_visible_slot(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let visible = {
        let sim = borrow_state(state)?;
        let supplied = sim.visible_inventory_slots.get(&slot).copied();
        supplied.unwrap_or_else(|| {
            ACTIVE == ClientProfile::Mists && sim.player.equipped_items.contains_key(&slot)
        })
    };
    state.push(Val::Bool(visible));
    Ok(1)
}

// TransmogDocumentation.lua:11 (Retail and Forever).
fn can_have_secondary(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let allowed = borrow_state(state)?
        .secondary_transmog_inventory_slots
        .contains(&slot);
    state.push(Val::Bool(allowed));
    Ok(1)
}
