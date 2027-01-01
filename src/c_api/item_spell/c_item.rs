use crate::c_api::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
pub(crate) use sim_base::c_api::item_spell::c_item::item_guid_for_bag_slot;
pub(crate) use sim_base::c_api::item_spell::c_item::parse_item_guid;
pub(crate) use sim_base::c_api::item_spell::c_item::parse_item_id_key;
#[cfg(all(
    any(feature = "retail-12-0-5", feature = "client-wowforever"),
    feature = "retail-12-0-5"
))]
pub(crate) use sim_base::c_api::item_spell::c_item::parse_prefixed_id;
pub(crate) use sim_items::c_api::item_spell::c_item::c_item_get_item_info;
use sim_items::c_api::item_spell::c_item::c_item_get_item_inventory_type;
use sim_items::c_api::item_spell::c_item::c_item_get_item_inventory_type_by_id;
use sim_items::c_api::item_spell::c_item::c_item_get_item_num_added_sockets;
use sim_items::c_api::item_spell::c_item::c_item_get_item_num_sockets;
pub(crate) use sim_items::c_api::item_spell::c_item::c_item_is_consumable_item;
pub(crate) use sim_items::c_api::item_spell::c_item::c_item_is_equippable_item;
pub(crate) use sim_items::c_api::item_spell::c_item::c_item_is_equipped_item;
use sim_items::c_api::item_spell::c_item::c_item_is_harmful_item;
use sim_items::c_api::item_spell::c_item::c_item_is_helpful_item;
pub(crate) use sim_items::c_api::item_spell::c_item::item_link_for_parsed;
use sim_items::c_api::item_spell::c_item::register_c_item_data_request;
use sim_items::c_api::item_spell::c_item::register_c_item_dressability_query;
use sim_items::c_api::item_spell::c_item::register_c_item_existence_queries;
use sim_items::c_api::item_spell::c_item::register_c_item_general_inventory_queries;
use sim_items::c_api::item_spell::c_item::register_c_item_guid_surface;
use sim_items::c_api::item_spell::c_item::register_c_item_metadata_queries;
use sim_items::c_api::item_spell::c_item::register_c_item_methods;
use sim_items::c_api::item_spell::c_item::register_c_item_retail_inventory_query_group_one;
use sim_items::c_api::item_spell::c_item::register_c_item_shared_inventory_queries;
use sim_items::c_api::item_spell::c_item::register_c_item_supplied_queries;
use sim_items::c_api::item_spell::c_item::register_owned_item_queries;

pub(super) fn register_c_item(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_Item")?;
    register_c_item_data_request(state, table_ref)?;
    table_set_rust_fn_static(state, table_ref, "GetItemSpell", super::get_item_spell)?;
    register_c_item_methods(
        state,
        table_ref,
        &[
            ("IsHelpfulItem", c_item_is_helpful_item),
            ("IsHarmfulItem", c_item_is_harmful_item),
        ],
    )?;
    if ACTIVE.shares_retail_12_api() {
        register_c_item_methods(
            state,
            table_ref,
            &[
                // ItemDocumentation.lua:689-718 (Retail) and 711-740 (Forever).
                ("GetItemInventoryType", c_item_get_item_inventory_type),
                (
                    "GetItemInventoryTypeByID",
                    c_item_get_item_inventory_type_by_id,
                ),
            ],
        )?;
    }
    register_c_item_existence_queries(state, table_ref)?;
    register_c_item_metadata_queries(state, table_ref)?;
    register_c_item_inventory_queries(state, table_ref)?;
    register_c_item_dressability_query(state, table_ref)?;
    if ACTIVE != ClientProfile::Wrath {
        // ItemDocumentation.lua:854-867 (Retail), 876-889 (PTR, Forever) and
        // 586-598 (Mists, Era, Anniversary):
        // GetItemNumSockets(itemInfo) -> socketCount.
        table_set_rust_fn_static(
            state,
            table_ref,
            "GetItemNumSockets",
            c_item_get_item_num_sockets,
        )?;
        // ItemDocumentation.lua:839-852 (Retail), 861-874 (Forever):
        // GetItemNumAddedSockets(itemInfo) -> socketCount.
        table_set_rust_fn_static(
            state,
            table_ref,
            "GetItemNumAddedSockets",
            c_item_get_item_num_added_sockets,
        )?;
        table_set_rust_fn_static(
            state,
            table_ref,
            "PickupItem",
            super::item_pickup::pickup_item,
        )?;
    }
    // Forever ItemDocumentation.lua:262 and Mists :141 declare the same ItemLocation query.
    #[cfg(any(modern_retail_api, feature = "client-mists"))]
    if ACTIVE.shares_retail_12_api() || ACTIVE == ClientProfile::Mists {
        crate::c_api::applied_item_transmog::register(state, table_ref)?;
    }
    Ok(())
}

fn register_c_item_inventory_queries(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    register_c_item_guid_surface(state, table_ref)?;
    register_c_item_supplied_queries(state, table_ref)?;
    if ACTIVE != ClientProfile::Wrath {
        super::item_use_confirm::register(state, table_ref)?;
        super::item_confirmations::register(state, table_ref)?;
    }
    #[cfg(not(feature = "client-wrath"))]
    super::item_rules::register(state, table_ref)?;
    if ACTIVE.shares_retail_12_api() {
        super::limited_currency::register(state, table_ref)?;
        register_c_item_shared_inventory_queries(state, table_ref)?;
    }
    if ACTIVE.uses_retail_model() {
        register_c_item_retail_inventory_queries(state, table_ref)?;
    } else if ACTIVE == ClientProfile::WowForever {
        register_forever_inventory_queries(state, table_ref)?;
    } else if ACTIVE != ClientProfile::Wrath {
        // Mists, Era, Anniversary. Wrath has only the globals.
        register_classic_item_use_and_equip(state, table_ref)?;
    }
    register_c_item_general_inventory_queries(state, table_ref)
}

/// Mists, Era and Anniversary ItemDocumentation.lua:131,839,1052. Their
/// `/equip` command and secure `item` action call these.
fn register_classic_item_use_and_equip(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    register_item_use_by_name(state, table_ref)?;
    register_c_item_methods(
        state,
        table_ref,
        &[
            ("IsEquippedItem", c_item_is_equipped_item),
            ("EquipItemByName", super::item_equip::equip_item_by_name),
        ],
    )
}

/// INFERRED over the shared inventory and owned-item models. Forever 70707
/// ItemDocumentation.lua:251,939,954,1566,1596,1627,1678,1740.
fn register_forever_inventory_queries(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    register_owned_item_queries(state, table_ref)?;
    register_item_use_and_drop(state, table_ref)?;
    register_c_item_retail_inventory_query_group_one(state, table_ref)
}

fn register_c_item_retail_inventory_queries(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    register_c_item_retail_inventory_query_group_one(state, table_ref)?;
    register_owned_item_queries(state, table_ref)?;
    register_item_use_and_drop(state, table_ref)
}

fn register_item_use_by_name(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table_ref,
        "UseItemByName",
        super::item_use_by_name::use_item_by_name,
    )
}

fn register_item_use_and_drop(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    register_item_use_by_name(state, table_ref)?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "DropItemOnUnit",
        super::item_drop_on_unit::drop_item_on_unit,
    )?;
    Ok(())
}
