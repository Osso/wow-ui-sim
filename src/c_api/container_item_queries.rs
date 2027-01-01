//! Retail/PTR/Forever `C_Container` item queries over the bag and equipment
//! models: ContainerDocumentation.lua `PlayerHasHearthstone` and
//! `GetContainerItemEquipmentSetInfo` (identical in Retail 12.1.5 and Forever
//! 1.60.1), and `SetBagPortraitTexture` of every client.

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use rilua::Val;
use rilua::vm::state::LuaState;
pub(crate) use sim_items::c_api::container_item_queries::bag_portrait;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use sim_items::c_api::container_item_queries::carried_hearthstone_slot;
use sim_items::c_api::container_item_queries::equipment_set_info;
use sim_items::c_api::container_item_queries::has_hearthstone;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_items::c_api::container_item_queries::show_sell_cursor;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::ensure_namespace(state, "C_Container")?;
    table_set_rust_fn_static(state, namespace, "PlayerHasHearthstone", has_hearthstone)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    table_set_rust_fn_static(state, namespace, "UseHearthstone", use_hearthstone)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetContainerItemEquipmentSetInfo",
        equipment_set_info,
    )
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn use_hearthstone(state: &mut LuaState) -> LuaResult<u32> {
    use super::item_location::ItemSlot;
    use super::item_spell::{item_cast::submit_item_use, item_equip::is_locked_at};
    let slot = {
        let sim = borrow_state(state)?;
        carried_hearthstone_slot(&sim)
            .map(|(bag, slot)| ItemSlot::Bag(bag, slot))
            .filter(|&slot| !is_locked_at(&sim, slot))
    };
    let used = match slot {
        Some(slot) => submit_item_use(state, slot, None)?,
        None => false,
    };
    state.push(Val::Bool(used));
    Ok(1)
}
