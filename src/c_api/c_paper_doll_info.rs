use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::globals::inventory_slot;
#[cfg(feature = "temporary-enchant-cancel")]
use crate::lua_bridge::FromStack;
use crate::lua_bridge::stack_val;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
#[cfg(feature = "temporary-enchant-cancel")]
use sim_base::c_api::c_paper_doll_info::weapon_enchant_slot;
use sim_items::c_api::c_paper_doll_info::get_temporary_enchantment_info;
use sim_items::c_api::c_paper_doll_info::inspect_azerite_choices;
use sim_items::c_api::c_paper_doll_info::offhand_has_shield;
pub(crate) use sim_items::c_api::c_paper_doll_info::register_admin;
use sim_items::c_api::c_paper_doll_info::register_stats;

pub(crate) fn register_c_paper_doll_info_surface(state: &mut LuaState) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_PaperDollInfo")?;
    register_stats(state, ns)?;
    #[cfg(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        feature = "client-mists"
    ))]
    super::c_pvp::rating_observations::register_inspected(state, ns)?;
    register_inventory_queries(state, ns)?;
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(
            state,
            ns,
            "GetInspectAzeriteItemEmpoweredChoices",
            inspect_azerite_choices,
        )?;
    }
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        // Retail PaperDollInfoDocumentation.lua:258; Forever:267.
        table_set_rust_fn_static(state, ns, "OffhandHasShield", offhand_has_shield)?;
    }
    #[cfg(modern_retail_api)]
    register_cursor_queries(state, ns)?;
    Ok(())
}

fn register_inventory_queries(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    if cfg!(any(
        feature = "retail-12-1-0",
        feature = "client-wowforever"
    )) {
        register_inventory_slot_methods(state, ns)?;
        table_set_rust_fn_static(
            state,
            ns,
            "GetTemporaryEnchantmentInfo",
            get_temporary_enchantment_info,
        )?;
    }
    table_set_rust_fn_static(
        state,
        ns,
        "IsInventorySlotEnabled",
        is_inventory_slot_enabled,
    )?;
    #[cfg(feature = "temporary-enchant-cancel")]
    table_set_rust_fn_static(
        state,
        ns,
        "CancelTemporaryEnchantment",
        cancel_temporary_enchantment,
    )?;
    Ok(())
}

#[cfg(modern_retail_api)]
fn register_cursor_queries(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    use crate::client_profile::ACTIVE;
    if ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(
            state,
            ns,
            "CanAutoEquipCursorItem",
            crate::c_api::item_spell::cursor_slot_compatibility::can_auto_equip_cursor_item,
        )?;
        // Retail 12.1.5 PaperDollInfoDocumentation.lua:20; PTR/Forever :41.
        let name = if ACTIVE == crate::client_profile::ClientProfile::Retail {
            "CanCursorCanGoInSlot"
        } else {
            "CursorCanGoInSlot"
        };
        table_set_rust_fn_static(
            state,
            ns,
            name,
            crate::c_api::item_spell::cursor_slot_compatibility::can_cursor_go_in_slot,
        )?;
    }
    Ok(())
}

/// Removes the temporary enchants of a weapon slot.
#[cfg(feature = "temporary-enchant-cancel")]
fn cancel_temporary_enchantment(state: &mut LuaState) -> LuaResult<u32> {
    match weapon_enchant_slot(i32::from_stack(state, 1)?) {
        Some(slot) => super::weapon_enchants::remove_temporary(state, slot),
        None => Ok(0),
    }
}

fn register_inventory_slot_methods(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        ns,
        "GetInventorySlotInfo",
        inventory_slot::get_inventory_slot_info,
    )?;
    table_set_rust_fn_static(
        state,
        ns,
        "GetInventorySlotInfoForInvSlot",
        get_inventory_slot_info_for_inv_slot,
    )
}

fn get_inventory_slot_info_for_inv_slot(state: &mut LuaState) -> LuaResult<u32> {
    // VERIFIED: Retail PaperDollInfoDocumentation.lua:173; Forever :182.
    let Val::Num(id) = stack_val(state, 1) else {
        return Ok(0);
    };
    let Some((name, icon)) = inventory_slot::lookup_numeric_slot(id) else {
        return Ok(0);
    };
    let slot_name = crate::lua_api::methods::create_string_static(state, name);
    state.push(Val::Num(id));
    state.push(Val::Num(f64::from(icon)));
    state.push(Val::Bool(false));
    state.push(slot_name);
    Ok(4)
}

fn is_inventory_slot_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let name = match stack_val(state, 1) {
        Val::Str(s) => state
            .gc
            .string_arena
            .get(s)
            .and_then(|lua_str| std::str::from_utf8(lua_str.data()).ok())
            .map(str::to_owned),
        _ => None,
    };

    let enabled = name
        .as_deref()
        .and_then(inventory_slot::lookup_slot)
        .is_some();
    state.push(Val::Bool(enabled));
    Ok(1)
}
