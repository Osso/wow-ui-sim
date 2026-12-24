use crate::c_api::ensure_namespace;
use crate::c_api::item_location::location_number;
use crate::c_api::item_spell::{
    helpers::{global_table, item_cooldown_pair},
    item_link_for_id,
};
use crate::items::ItemInfo;
use crate::lua_api::SimState;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set, table_set_num,
    table_set_static,
};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};
use sim_inventory::BagItem;

pub(crate) fn register_c_item_upgrade(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_ItemUpgrade")?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "SetItemUpgradeFromLocation",
        c_item_upgrade_set_location,
    )?;
    table_set_rust_fn_static(state, table_ref, "ClearItemUpgrade", c_item_upgrade_clear)?;
    if crate::c_api::item_upgrade_preview::is_supported() {
        register_modern_item_upgrade(state, table_ref)?;
    }
    Ok(())
}

fn register_modern_item_upgrade(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    crate::c_api::item_upgrade_preview::register(state)?;
    table_set_rust_fn_static(state, ns, "CloseItemUpgrade", c_item_upgrade_close)?;
    table_set_rust_fn_static(
        state,
        ns,
        "SetItemUpgradeFromCursorItem",
        select_cursor_item,
    )
}

fn select_cursor_item(state: &mut LuaState) -> LuaResult<u32> {
    use crate::c_api::{c_cursor, item_location::ItemSlot, item_upgrade_eligibility};
    let slot = item_upgrade_eligibility::eligible_cursor_slot(&*borrow_state(state)?);
    let Some(slot @ ItemSlot::Bag(bag, index)) = slot else {
        return Ok(0);
    };
    if !crate::c_api::container_inventory::restore_cursor_to_empty_bag_slot(state, bag, index)? {
        return Ok(0);
    }
    let location = c_cursor::item_location_val(state, slot.cursor_origin());
    store_upgrade_location(state, location)?;
    crate::lua_api::globals::real::cursor_model::clear(state)?;
    notify_item_upgrade_selection(state)
}

fn c_item_upgrade_set_location(state: &mut LuaState) -> LuaResult<u32> {
    select_upgrade_location(state, stack_val(state, 1))
}

fn select_upgrade_location(state: &mut LuaState, location: Val) -> LuaResult<u32> {
    store_upgrade_location(state, location)?;
    notify_item_upgrade_selection(state)
}

fn store_upgrade_location(state: &mut LuaState, location: Val) -> LuaResult<()> {
    let slot = crate::c_api::item_location::read_numeric_item_slot(state, location);
    let mut sim = borrow_state_mut(state)?;
    crate::c_api::item_upgrade_preview::select_item(&mut sim, slot);
    drop(sim);
    let storage = global_table(state, "__item_upgrade_state");
    table_set_static(state, storage, "location", location);
    Ok(())
}

fn c_item_upgrade_clear(state: &mut LuaState) -> LuaResult<u32> {
    store_upgrade_location(state, Val::Nil)?;
    notify_item_upgrade_selection(state)
}

fn notify_item_upgrade_selection(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED: ItemUpgradeDocumentation.lua declares the synchronous event;
    // the original ItemUpgradeMixin OnEvent refreshes the selected preview.
    if crate::c_api::item_upgrade_preview::is_supported() {
        crate::lua_api::globals::state_backed_queries::dispatch_event_now(
            state,
            "ITEM_UPGRADE_MASTER_SET_ITEM",
            &[],
        )?;
    }
    Ok(0)
}

fn c_item_upgrade_close(state: &mut LuaState) -> LuaResult<u32> {
    store_upgrade_location(state, Val::Nil)?;
    crate::c_api::c_player_interaction_manager::clear_interaction_type(state, 53)?;
    Ok(0)
}

pub(crate) fn register_c_container(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_Container")?;
    register_container_query_methods(state, table_ref)?;
    register_cleanup_and_search_methods(state, table_ref)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    {
        register_bank_sorts(state, table_ref)?;
        crate::c_api::container_purchase::register(state, table_ref)?;
    }
    #[cfg(not(feature = "client-wrath"))]
    table_set_rust_fn_static(
        state,
        table_ref,
        "ShowContainerSellCursor",
        crate::c_api::container_item_queries::show_sell_cursor,
    )?;
    crate::c_api::container_quest::register(state)?;
    crate::c_api::container_socketing::register(state, table_ref)?;
    if has_modern_container_queries() {
        crate::c_api::container_item_queries::register(state)?;
    }
    register_battle_pay(state, table_ref)?;
    crate::c_api::container_inventory::register(state)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn register_bank_sorts(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, table, "SortBags", sort::sort_bags)?;
    table_set_rust_fn_static(state, table, "SortBank", sort::sort_bank)?;
    table_set_rust_fn_static(state, table, "SortBankBags", sort::sort_character_bank)?;
    table_set_rust_fn_static(state, table, "SortAccountBankBags", sort::sort_account_bank)
}

fn register_battle_pay(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(
            state,
            table_ref,
            "IsBattlePayItem",
            crate::c_api::container_purchase::is_battle_pay_item,
        )?;
    }
    Ok(())
}

/// Retail/PTR and Forever ContainerDocumentation.lua declare the item queries
/// in `container_item_queries`.
pub(crate) fn has_modern_container_queries() -> bool {
    use crate::client_profile::{ACTIVE, ClientProfile};
    matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    )
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod sort;

type ContainerScriptFn = fn(&mut LuaState) -> LuaResult<u32>;
type ContainerMethod = (&'static str, ContainerScriptFn);

const BACKPACK_BAG_INDEX: i32 = 0;
const BAG_SLOT_FLAG_DISABLE_AUTO_SORT: i32 = 1;
pub(crate) const BAG_SLOT_FLAG_EXCLUDE_JUNK_SELL: i32 = 64;

fn register_container_query_methods(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    register_container_methods(
        state,
        table_ref,
        &[
            ("GetContainerNumSlots", c_container_get_num_slots),
            ("GetContainerNumFreeSlots", c_container_get_num_free_slots),
            (
                "CalculateTotalNumberOfFreeBagSlots",
                c_container_calculate_total_number_of_free_bag_slots,
            ),
            ("GetContainerFreeSlots", c_container_get_free_slots),
            ("HasContainerItem", c_container_has_item),
            ("GetBagSlotFlag", c_container_get_bag_slot_flag),
            (
                "GetBackpackAutosortDisabled",
                c_container_get_backpack_autosort_disabled,
            ),
            (
                "GetBackpackSellJunkDisabled",
                c_container_get_backpack_sell_junk_disabled,
            ),
            ("GetContainerItemInfo", c_container_get_item_info),
            (
                "GetContainerItemCooldown",
                c_container_get_container_item_cooldown,
            ),
            ("GetItemCooldown", c_container_get_item_cooldown),
            ("GetContainerItemID", c_container_get_item_id),
            ("GetContainerItemLink", c_container_get_item_link),
            ("ContainerIDToInventoryID", c_container_id_to_inventory_id),
            ("GetBagName", c_container_get_bag_name),
            ("SetBagSlotFlag", c_container_set_bag_slot_flag),
            ("SetItemSearch", c_container_set_item_search),
        ],
    )
}

/// ContainerDocumentation.lua:405/:440/:450 (Retail and Forever).
fn register_cleanup_and_search_methods(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    use crate::client_profile::ACTIVE;
    if ACTIVE.ships_api_documentation() {
        // ContainerDocumentation.lua:140 (Retail and Forever), :107 (Mists).
        let durability = c_container_get_item_durability;
        table_set_rust_fn_static(state, table_ref, "GetContainerItemDurability", durability)?;
    }
    if !ACTIVE.shares_retail_12_api() {
        return Ok(());
    }
    crate::c_api::container_preferences::register(state)?;
    register_container_methods(
        state,
        table_ref,
        &[
            ("IsContainerFiltered", c_container_is_container_filtered),
            (
                "SetBackpackAutosortDisabled",
                c_container_set_backpack_autosort_disabled,
            ),
            (
                "SetBackpackSellJunkDisabled",
                c_container_set_backpack_sell_junk_disabled,
            ),
        ],
    )
}

fn register_container_methods(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
    entries: &[ContainerMethod],
) -> LuaResult<()> {
    for &(name, func) in entries {
        table_set_rust_fn_static(state, table_ref, name, func)?;
    }
    Ok(())
}

/// Supplied bag-item durability (`A_Admin.SetBagItemDurability`); an item
/// without a durability pair or an empty slot returns nothing.
pub(crate) fn c_container_get_item_durability(state: &mut LuaState) -> LuaResult<u32> {
    let location = (i32::from_stack(state, 1)?, i32::from_stack(state, 2)?);
    let durability = borrow_state(state)?
        .bag_items
        .get(&location)
        .and_then(|item| item.durability);
    let Some((current, maximum)) = durability else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(current)));
    state.push(Val::Num(f64::from(maximum)));
    Ok(2)
}

pub(crate) fn c_container_get_num_slots(state: &mut LuaState) -> LuaResult<u32> {
    let bag = i32::from_stack(state, 1)?;
    let num_slots = borrow_state(state)?.inventory().bag_num_slots(bag);
    state.push(Val::Num(num_slots as f64));
    Ok(1)
}

fn c_container_get_num_free_slots(state: &mut LuaState) -> LuaResult<u32> {
    let bag = i32::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let free = sim.inventory().bag_free_slots(bag);
    let family = sim.bag_info.get(&bag).map_or(0, |info| info.family);
    drop(sim);
    state.push(Val::Num(free as f64));
    state.push(Val::Num(family as f64));
    Ok(2)
}

/// INFERRED: sums the carried bags regardless of bag family; extra arguments are ignored unread.
fn c_container_calculate_total_number_of_free_bag_slots(state: &mut LuaState) -> LuaResult<u32> {
    let free_slots = {
        let sim = borrow_state(state)?;
        sim_inventory::CARRIED_BAG_IDS
            .map(|bag| sim.inventory().bag_free_slots(bag))
            .sum::<i32>()
    };

    state.push(Val::Num(free_slots as f64));
    Ok(1)
}

fn c_container_get_free_slots(state: &mut LuaState) -> LuaResult<u32> {
    let bag = i32::from_stack(state, 1)?;
    let free_slots = {
        let sim = borrow_state(state)?;
        (1..=sim.inventory().bag_num_slots(bag))
            .filter(|slot| sim.inventory().get_bag_item(bag, *slot).is_none())
            .collect::<Vec<_>>()
    };

    let table = create_table(state);
    if let Val::Table(table_ref) = table {
        for (index, slot) in free_slots.iter().enumerate() {
            table_set_num(state, table_ref, (index + 1) as f64, Val::Num(*slot as f64));
        }
    }
    state.push(table);
    Ok(1)
}

fn c_container_has_item(state: &mut LuaState) -> LuaResult<u32> {
    let bag = i32::from_stack(state, 1)?;
    let slot = i32::from_stack(state, 2)?;
    let has_item = borrow_state(state)?
        .inventory()
        .get_bag_item(bag, slot)
        .is_some();
    state.push(Val::Bool(has_item));
    Ok(1)
}

fn c_container_get_item_info(state: &mut LuaState) -> LuaResult<u32> {
    let bag = i32::from_stack(state, 1)?;
    let slot = i32::from_stack(state, 2)?;
    let Some(bag_item) = container_bag_item(state, bag, slot)? else {
        state.push(Val::Nil);
        return Ok(1);
    };

    let locked = is_container_slot_locked(state, bag, slot)?;
    let info = build_container_item_info(state, &bag_item, locked)?;
    state.push(info);
    Ok(1)
}

pub(crate) fn container_bag_item(
    state: &LuaState,
    bag: i32,
    slot: i32,
) -> LuaResult<Option<BagItem>> {
    let sim = borrow_state(state)?;
    let bag_item = sim.bag_items.get(&(bag, slot)).cloned();
    Ok(bag_item.or_else(|| crate::c_api::classic_bag_slots::bank_bag_item(&sim, bag, slot)))
}

/// Best guess, native UNKNOWN: native search also matches tooltip text; only the
/// item name is modeled. Items without a known name never match a search.
pub(crate) fn is_filtered_by_search(search: &str, item: Option<&ItemInfo>) -> bool {
    if search.is_empty() {
        return false;
    }
    let needle = search.to_lowercase();
    !item.is_some_and(|item| item.name.to_lowercase().contains(&needle))
}

fn c_container_set_item_search(state: &mut LuaState) -> LuaResult<u32> {
    let search = String::from_stack(state, 1)?;
    borrow_state_mut(state)?.item_search_text = search;
    crate::lua_api::script_helpers::fire_named_event_state(state, "INVENTORY_SEARCH_UPDATE", &[]);
    Ok(0)
}

fn build_container_item_info(
    state: &mut LuaState,
    bag_item: &BagItem,
    locked: bool,
) -> LuaResult<Val> {
    let item_id = bag_item.item_id;
    let info = create_table(state);
    table_set_static(state, info, "itemID", Val::Num(item_id as f64));
    let ((icon_file_id, quality), is_filtered) = {
        let sim = borrow_state(state)?;
        let filtered = is_filtered_by_search(&sim.item_search_text, sim.item_info(item_id));
        (container_item_look(&sim, item_id), filtered)
    };
    set_container_item_stack_and_quality(state, info, bag_item, icon_file_id, quality);
    table_set_static(state, info, "isFiltered", Val::Bool(is_filtered));
    table_set_static(state, info, "isLocked", Val::Bool(locked));
    table_set_static(state, info, "isBound", Val::Bool(false));
    table_set_static(state, info, "hasNoValue", Val::Bool(false));
    table_set_static(state, info, "isReadable", Val::Bool(false));
    table_set_static(state, info, "IsReadable", Val::Bool(false));
    set_container_item_hyperlink(state, info, bag_item);
    Ok(info)
}

/// Icon and quality of an item; an item without a catalog row has the question mark.
pub(crate) fn container_item_look(sim: &SimState, item_id: u32) -> (u32, u8) {
    let icon = sim.item_icon(item_id).unwrap_or(134400);
    let quality = sim.item_info(item_id).map_or(0, |item| item.quality);
    (icon, quality)
}

pub(crate) fn is_container_slot_locked(state: &LuaState, bag: i32, slot: i32) -> LuaResult<bool> {
    let sim = borrow_state(state)?;
    let slot = crate::c_api::item_location::ItemSlot::Bag(bag, slot);
    Ok(super::item_equip::is_locked_at(&sim, slot))
}

fn set_container_item_stack_and_quality(
    state: &mut LuaState,
    info: Val,
    bag_item: &BagItem,
    icon_file_id: u32,
    quality: u8,
) {
    table_set_static(
        state,
        info,
        "stackCount",
        Val::Num(bag_item.stack_count as f64),
    );
    table_set_static(state, info, "iconFileID", Val::Num(icon_file_id as f64));
    table_set_static(state, info, "quality", Val::Num(quality as f64));
}

fn set_container_item_hyperlink(state: &mut LuaState, info: Val, bag_item: &BagItem) {
    let hyperlink = borrow_state(state)
        .ok()
        .and_then(|sim| container_item_link(&sim, bag_item));

    match hyperlink {
        Some(link) => {
            let hyperlink = create_string(state, &link);
            table_set_static(state, info, "hyperlink", hyperlink);
        }
        None => table_set_static(state, info, "hyperlink", Val::Nil),
    }
}

pub(crate) fn container_item_link(sim: &SimState, bag_item: &BagItem) -> Option<String> {
    bag_item
        .hyperlink
        .clone()
        .or_else(|| item_link_for_id(sim, bag_item.item_id))
}

fn c_container_get_item_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = u32::from_stack(state, 1)?;
    let (start, duration) = {
        let sim = borrow_state(state)?;
        item_cooldown_pair(&sim, Some(item_id))
    };
    state.push(Val::Num(start));
    state.push(Val::Num(duration));
    state.push(Val::Num(1.0));
    Ok(3)
}

pub(crate) fn c_container_get_container_item_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    let bag = i32::from_stack(state, 1)?;
    let slot = i32::from_stack(state, 2)?;
    let (start, duration) = {
        let sim = borrow_state(state)?;
        let item_id = sim
            .inventory()
            .get_bag_item(bag, slot)
            .map(|(item_id, _)| item_id);
        item_cooldown_pair(&sim, item_id)
    };
    state.push(Val::Num(start));
    state.push(Val::Num(duration));
    state.push(Val::Num(1.0));
    Ok(3)
}

pub(crate) fn c_container_get_item_id(state: &mut LuaState) -> LuaResult<u32> {
    let bag = i32::from_stack(state, 1)?;
    let slot = i32::from_stack(state, 2)?;
    let item_id = borrow_state(state)?
        .inventory()
        .get_bag_item(bag, slot)
        .map(|(item_id, _)| item_id);
    match item_id {
        Some(item_id) => state.push(Val::Num(item_id as f64)),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

/// `/equip <bag> <slot>` gives both numbers as text.
fn read_location_argument(state: &LuaState, index: i32) -> LuaResult<i32> {
    match location_number(state, stack_val(state, index)) {
        Some(number) => Ok(number as i32),
        None => i32::from_stack(state, index),
    }
}

pub(crate) fn c_container_get_item_link(state: &mut LuaState) -> LuaResult<u32> {
    let bag = read_location_argument(state, 1)?;
    let slot = read_location_argument(state, 2)?;
    let link = match container_bag_item(state, bag, slot)? {
        Some(item) => container_item_link(&*borrow_state(state)?, &item),
        None => None,
    };
    match link {
        Some(link) => {
            let link = create_string(state, &link);
            state.push(link);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

pub(crate) fn c_container_id_to_inventory_id(state: &mut LuaState) -> LuaResult<u32> {
    let bag = i32::from_stack(state, 1)?;
    let inventory_slot = borrow_state(state)?
        .bag_info
        .get(&bag)
        .and_then(|info| info.inventory_slot);
    // VERIFIED (Mists): a container without an inventory slot returns nothing.
    if inventory_slot.is_none() && crate::lua_api::state::classic_bag_layout::layout().is_some() {
        return Ok(0);
    }
    state.push(inventory_slot.map_or(Val::Nil, |slot| Val::Num(slot as f64)));
    Ok(1)
}

pub(crate) fn c_container_get_bag_name(state: &mut LuaState) -> LuaResult<u32> {
    let bag = i32::from_stack(state, 1)?;
    let name = borrow_state(state)?
        .bag_info
        .get(&bag)
        .and_then(|info| info.name.clone());
    match name {
        Some(name) => {
            let name = create_string(state, &name);
            state.push(name);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn bag_slot_flags_storage(state: &mut LuaState) -> Val {
    global_table(state, "__bag_slot_flags")
}

fn bag_slot_flag_key(bag: i32, flag: i32) -> String {
    format!("{bag}:{flag}")
}

pub(crate) fn bag_slot_flag_is_set(state: &mut LuaState, bag: i32, flag: i32) -> bool {
    let storage = bag_slot_flags_storage(state);
    let key = bag_slot_flag_key(bag, flag);
    let value = crate::lua_api::methods::table_get(state, storage, &key);
    matches!(value, Val::Bool(true))
}

fn c_container_get_bag_slot_flag(state: &mut LuaState) -> LuaResult<u32> {
    let bag = i32::from_stack(state, 1)?;
    let flag = i32::from_stack(state, 2)?;
    let value = bag_slot_flag_is_set(state, bag, flag);
    state.push(Val::Bool(value));
    Ok(1)
}

fn c_container_get_backpack_autosort_disabled(state: &mut LuaState) -> LuaResult<u32> {
    let value = bag_slot_flag_is_set(state, BACKPACK_BAG_INDEX, BAG_SLOT_FLAG_DISABLE_AUTO_SORT);
    state.push(Val::Bool(value));
    Ok(1)
}

fn c_container_get_backpack_sell_junk_disabled(state: &mut LuaState) -> LuaResult<u32> {
    let value = bag_slot_flag_is_set(state, BACKPACK_BAG_INDEX, BAG_SLOT_FLAG_EXCLUDE_JUNK_SELL);
    state.push(Val::Bool(value));
    Ok(1)
}

fn c_container_set_bag_slot_flag(state: &mut LuaState) -> LuaResult<u32> {
    let bag = i32::from_stack(state, 1)?;
    let flag = i32::from_stack(state, 2)?;
    let value = matches!(stack_val(state, 3), Val::Bool(true));
    set_bag_slot_flag(state, bag, flag, value);
    Ok(0)
}

fn set_bag_slot_flag(state: &mut LuaState, bag: i32, flag: i32, value: bool) {
    let storage = bag_slot_flags_storage(state);
    let key = bag_slot_flag_key(bag, flag);
    table_set(state, storage, &key, Val::Bool(value));
}

/// INFERRED: R88g9 (native evidence pending). The backpack setters write the
/// same backpack flags that the existing getters read.
fn c_container_set_backpack_autosort_disabled(state: &mut LuaState) -> LuaResult<u32> {
    let disable = crate::c_api::container_preferences::truthy_argument(state)?;
    let flag = BAG_SLOT_FLAG_DISABLE_AUTO_SORT;
    set_bag_slot_flag(state, BACKPACK_BAG_INDEX, flag, disable);
    Ok(0)
}

fn c_container_set_backpack_sell_junk_disabled(state: &mut LuaState) -> LuaResult<u32> {
    let disable = crate::c_api::container_preferences::truthy_argument(state)?;
    let flag = BAG_SLOT_FLAG_EXCLUDE_JUNK_SELL;
    set_bag_slot_flag(state, BACKPACK_BAG_INDEX, flag, disable);
    Ok(0)
}

/// Retail 12.1.5 VERIFIED: false without filter context. INFERRED: R88g9
/// (native evidence pending): with an active item search, a bag is filtered
/// when none of its items match, the same name match `isFiltered` uses.
fn c_container_is_container_filtered(state: &mut LuaState) -> LuaResult<u32> {
    let bag = i32::from_stack(state, 1)?;
    let filtered = {
        let sim = borrow_state(state)?;
        let search = sim.item_search_text.as_str();
        !search.is_empty()
            && (1..=sim.inventory().bag_num_slots(bag))
                .filter_map(|slot| sim.inventory().get_bag_item(bag, slot))
                .all(|(item_id, _)| is_filtered_by_search(search, sim.item_info(item_id)))
    };
    state.push(Val::Bool(filtered));
    Ok(1)
}
