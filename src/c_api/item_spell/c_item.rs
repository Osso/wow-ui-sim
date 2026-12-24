use super::classic_item_catalog;
use super::helpers::{
    inv_type_to_equip_loc, inv_type_to_subclass, item_class_name, item_cooldown_pair,
    item_subclass_name, unit_is_reachable,
};
use super::item_name_lookup::owned_item_id_by_name;
use crate::c_api::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::items::{self, ItemInfo, ItemKind};
use crate::lua_api::SimState;
use crate::lua_api::methods::{borrow_state, create_string, table_get, val_to_string};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaError, LuaResult, RuntimeError, Val, runtime_error};
use std::collections::HashSet;

type CItemMethod = (&'static str, fn(&mut LuaState) -> LuaResult<u32>);

/// Parse the id from a hyperlink (`|Hitem:123:...|h`) or a bare link string
/// (`item:123:...`); WoW APIs accept both forms.
pub(crate) fn parse_prefixed_id(value: &str, prefix: &str) -> Option<u32> {
    let bare = format!("{prefix}:");
    let hyperlink = format!("|H{bare}");
    let fields = match value.find(&hyperlink) {
        Some(start) => &value[start + hyperlink.len()..],
        None => value.strip_prefix(&bare)?,
    };
    let digits: String = fields
        .chars()
        .take_while(|ch| ch.is_ascii_digit())
        .collect();
    digits.parse().ok()
}

fn parse_item_id_from_val(state: &LuaState, value: Val) -> Option<i32> {
    match value {
        Val::Num(number)
            if number.is_finite() && number >= i32::MIN as f64 && number <= i32::MAX as f64 =>
        {
            Some(number as i32)
        }
        Val::Str(_) => val_to_string(state, value).map(|text| {
            parse_prefixed_id(&text, "item")
                .and_then(|id| i32::try_from(id).ok())
                .or_else(|| text.parse::<i32>().ok())
                .or_else(|| item_id_by_name(state, &text))
                .unwrap_or(0)
        }),
        _ => None,
    }
}

fn item_id_by_name(state: &LuaState, name: &str) -> Option<i32> {
    let id = owned_item_id_by_name(&*borrow_state(state).ok()?, name)?;
    i32::try_from(id).ok()
}

/// Inventory and generated-data maps use unsigned keys for signed native IDs.
pub(crate) fn parse_item_id_key(state: &LuaState, value: Val) -> Option<u32> {
    parse_item_id_from_val(state, value).map(|id| id as u32)
}

pub(crate) fn item_link_for_id(item_id: u32) -> Option<String> {
    item_link_with_fields(item_id, &PLAIN_LINK_FIELDS)
}

const PLAIN_LINK_FIELDS: [i64; 18] = [0, 0, 0, 0, 0, 0, 0, 80, 70, 0, 0, 0, 0, 0, 0, 0, 0, 0];

/// Shared item-link formatter with explicit, unnamed payload fields.
/// R88l.2: complete colon-delimited zero fields are compacted; unknown
/// fields are supplied as zero, not invented level/spec/bonus values.
pub(crate) fn item_link_with_fields(item_id: u32, fields: &[i64]) -> Option<String> {
    items::get_item(item_id).map(|item| item_link(item, item_id, fields))
}

fn item_link(item: &ItemInfo, item_id: u32, fields: &[i64]) -> String {
    let mut payload = item_id.to_string();
    for field in fields {
        payload.push(':');
        if *field != 0 {
            payload.push_str(&field.to_string());
        }
    }
    format!(
        "|cnIQ{}:|Hitem:{}|h[{}]|h|r",
        item.quality, payload, item.name
    )
}

pub(crate) fn spell_link_for_id(spell_id: u32) -> Option<String> {
    let spell = crate::spell_lookup::get_spell(spell_id)?;
    Some(format_spell_link(spell_id, spell.name))
}

pub(crate) fn format_spell_link(spell_id: u32, name: &str) -> String {
    format!("|cff71d5ff|Hspell:{spell_id}|h[{name}]|h|r")
}

pub(crate) fn item_guid_for_bag_slot(bag: i32, slot: i32, item_id: u32) -> String {
    format!("Item-{bag}-{slot}-{item_id}")
}

pub(crate) fn parse_item_guid(guid: &str) -> Option<(i32, i32, u32)> {
    let mut parts = guid.split('-');
    if parts.next()? != "Item" {
        return None;
    }
    Some((
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    ))
}

pub(super) fn register_c_item(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_Item")?;
    register_c_item_data_request(state, table_ref)?;
    table_set_rust_fn_static(state, table_ref, "GetItemSpell", super::get_item_spell)?;
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        register_c_item_methods(
            state,
            table_ref,
            &[
                ("IsHelpfulItem", c_item_is_helpful_item),
                ("IsHarmfulItem", c_item_is_harmful_item),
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
    }
    // Forever ItemDocumentation.lua:262 declares the same ItemLocation query.
    #[cfg(modern_retail_api)]
    if ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(
            state,
            table_ref,
            "GetAppliedItemTransmogInfo",
            crate::c_api::applied_item_transmog::get_applied_item_transmog_info,
        )?;
    }
    Ok(())
}

fn register_c_item_data_request(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table_ref,
        "RequestLoadItemDataByID",
        super::item_data_request::request_load_item_data_by_id,
    )?;
    if ACTIVE == ClientProfile::WowForever {
        // Forever ItemDocumentation.lua:1700. INFERRED location-addressed data request.
        return table_set_rust_fn_static(
            state,
            table_ref,
            "RequestLoadItemData",
            super::item_data_request::request_location_data,
        );
    }
    if ACTIVE != ClientProfile::Retail {
        return Ok(());
    }
    table_set_rust_fn_static(
        state,
        table_ref,
        "RequestLoadItemData",
        request_load_item_data,
    )
}

fn request_load_item_data(_state: &mut LuaState) -> LuaResult<u32> {
    // No request model exists; native completion-event behavior is UNKNOWN.
    Ok(0)
}

// INFERRED: R88g9 (native evidence pending). Classify an item's selected use
// spell with the same supplied classification sets as IsHelpfulSpell/
// IsHarmfulSpell. The pinned ItemDocumentation.lua declares AllowedWhenUntainted.
fn item_spell_classification(
    state: &mut LuaState,
    helpful: bool,
    api_name: &str,
) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let item = super::parse_item_id_key(state, value)
        .ok_or_else(|| runtime_error(format!("C_Item.{api_name}: expected itemInfo")))?;
    let spell = super::item_effects::selected_use_spell(item).map(|(spell, _)| spell);
    let classified = if let Some(spell) = spell {
        let sim = borrow_state(state)?;
        if helpful {
            sim.helpful_spells.contains(&spell)
        } else {
            sim.harmful_spells.contains(&spell)
        }
    } else {
        false
    };
    state.push(Val::Bool(classified));
    Ok(1)
}

fn c_item_is_helpful_item(state: &mut LuaState) -> LuaResult<u32> {
    item_spell_classification(state, true, "IsHelpfulItem")
}

fn c_item_is_harmful_item(state: &mut LuaState) -> LuaResult<u32> {
    item_spell_classification(state, false, "IsHarmfulItem")
}

/// GetItemInventoryType(itemLocation) -> inventoryType (Nilable,
/// AllowedWhenUntainted). Bag and equipment locations resolve through the
/// shared ItemLocation reader; the type is the catalog's InventoryType field
/// that GetItemInfoInstant publishes as itemEquipLoc.
fn c_item_get_item_inventory_type(state: &mut LuaState) -> LuaResult<u32> {
    let location = crate::c_api::tooltip_getter_args::allowed_when_untainted(
        state,
        1,
        "C_Item.GetItemInventoryType",
    )?;
    if !matches!(location, Val::Table(_)) {
        return Err(runtime_error(
            "Usage: C_Item.GetItemInventoryType(itemLocation)",
        ));
    }
    // INFERRED: R88g9 (native evidence pending). A location table that names
    // no resolvable bag or equipment item publishes nil instead of raising.
    let slot = crate::c_api::item_location::read_numeric_item_slot(state, location);
    let item_id = {
        let sim = borrow_state(state)?;
        slot.and_then(|slot| slot.item_id(&sim))
    };
    push_item_inventory_type(state, item_id);
    Ok(1)
}

/// GetItemInventoryTypeByID(itemInfo) -> inventoryType (Nilable,
/// AllowedWhenUntainted). itemInfo accepts an item ID, link or name.
fn c_item_get_item_inventory_type_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let value = crate::c_api::tooltip_getter_args::allowed_when_untainted(
        state,
        1,
        "C_Item.GetItemInventoryTypeByID",
    )?;
    if !matches!(value, Val::Num(_) | Val::Str(_)) {
        return Err(runtime_error(
            "Usage: C_Item.GetItemInventoryTypeByID(itemInfo)",
        ));
    }
    let item_id = parse_item_id_key(state, value);
    push_item_inventory_type(state, item_id);
    Ok(1)
}

/// INFERRED: R88g9 (native evidence pending). An item missing from the
/// catalog publishes nil, the documented nilable result.
fn push_item_inventory_type(state: &mut LuaState, item_id: Option<u32>) {
    let inventory_type = item_id
        .and_then(items::get_item)
        .map(|item| Val::Num(f64::from(item.inventory_type)));
    state.push(inventory_type.unwrap_or(Val::Nil));
}

fn register_c_item_dressability_query(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    // Forever 70707 ItemDocumentation.lua:1309. INFERRED supplied dressability.
    if !matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        return Ok(());
    }
    table_set_rust_fn_static(
        state,
        table_ref,
        "IsDressableItemByID",
        c_item_is_dressable_item_by_id,
    )
}

fn register_c_item_existence_queries(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    register_c_item_methods(
        state,
        table_ref,
        &[
            ("DoesItemExist", c_item_does_item_exist),
            ("DoesItemExistByID", c_item_does_item_exist_by_id),
            #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
            (
                "DoesItemMatchSpellItemCondition",
                super::spell_item_condition::matches_condition,
            ),
            ("GetItemID", c_item_get_item_id),
            ("IsItemDataCached", c_item_is_item_data_cached),
            ("IsItemDataCachedByID", c_item_is_item_data_cached_by_id),
            ("GetItemIDForItemInfo", c_item_get_item_id_for_item_info),
        ],
    )
}

fn register_c_item_metadata_queries(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    register_c_item_methods(
        state,
        table_ref,
        &[
            ("GetItemIcon", c_item_get_item_icon),
            ("GetItemName", c_item_get_item_name),
            ("GetItemIconByID", c_item_get_item_icon_by_id),
            ("GetItemNameByID", c_item_get_item_name_by_id),
            ("GetItemQualityByID", c_item_get_item_quality_by_id),
            ("GetItemQuality", c_item_get_item_quality),
            #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
            (
                "GetDelvePreviewItemQuality",
                c_item_get_delve_preview_item_quality,
            ),
            // Forever 70707 ItemDocumentation.lua:1398.
            #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
            ("IsItemBindToAccount", c_item_is_item_bind_to_account),
            // Forever ItemDocumentation.lua:1414.
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            (
                "IsItemBindToAccountUntilEquip",
                c_item_is_item_bind_to_account_until_equip,
            ),
            (
                "GetItemMaxStackSizeByID",
                c_item_get_item_max_stack_size_by_id,
            ),
            ("GetItemMaxStackSize", c_item_get_item_max_stack_size),
            ("GetItemInfoInstant", c_item_get_item_info_instant),
            ("GetItemInfo", c_item_get_item_info),
            (
                "GetDetailedItemLevelInfo",
                c_item_get_detailed_item_level_info,
            ),
            ("GetCurrentItemLevel", c_item_get_current_item_level),
            ("GetItemSubClassInfo", c_item_get_item_sub_class_info),
            ("GetItemClassInfo", c_item_get_item_class_info),
        ],
    )
}

fn register_c_item_inventory_queries(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    register_c_item_guid_surface(state, table_ref)?;
    register_c_item_supplied_queries(state, table_ref)?;
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        register_c_item_use_confirmations(state, table_ref)?;
        super::item_confirmations::register(state, table_ref)?;
        super::limited_currency::register(state, table_ref)?;
        register_c_item_shared_inventory_queries(state, table_ref)?;
    }
    if ACTIVE == ClientProfile::Retail {
        register_c_item_retail_inventory_queries(state, table_ref)?;
    } else if ACTIVE == ClientProfile::WowForever {
        register_forever_inventory_queries(state, table_ref)?;
    }
    register_c_item_general_inventory_queries(state, table_ref)
}

/// ItemDocumentation.lua: Forever declares these supplied-state queries
/// byte-identically to Retail (item families, equipment, current items).
fn register_c_item_supplied_queries(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    if !matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        return Ok(());
    }
    register_c_item_methods(
        state,
        table_ref,
        &[
            ("GetItemFamily", c_item_get_item_family),
            ("IsEquippedItem", c_item_is_equipped_item),
            ("IsCurrentItem", c_item_is_current_item),
        ],
    )
}

fn register_c_item_guid_surface(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        super::item_guid::register_guid_queries(state, table_ref)?;
        table_set_rust_fn_static(
            state,
            table_ref,
            "GetItemInventorySlotKey",
            super::item_type::get_item_inventory_slot_key,
        )?;
    }
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        super::item_guid::register_lock_requests(state, table_ref)?;
    }
    Ok(())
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
    register_c_item_retail_inventory_query_group_three(state, table_ref)?;
    register_item_use_and_drop(state, table_ref)
}

/// Forever 70707 ItemDocumentation.lua:113, :387, :469, :515, :1353, :1642.
/// These declarations match the Retail blocks, over shared catalog/equipment state.
fn register_c_item_shared_inventory_queries(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    register_c_item_methods(
        state,
        table_ref,
        &[
            ("GetItemGem", super::item_gem::get_item_gem),
            ("GetItemGemID", super::item_gem::get_item_gem_id),
            (
                "IsEquippedItemType",
                super::item_type::is_equipped_item_type,
            ),
            ("GetItemChildInfo", super::item_child::get_item_child_info),
            ("GetItemCreationContext", c_item_creation_context),
            ("ItemHasRange", super::item_range::item_has_range),
            (
                "DoesItemContainSpec",
                super::item_spec::does_item_contain_spec,
            ),
        ],
    )
}

fn register_c_item_retail_inventory_query_group_one(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    register_c_item_methods(
        state,
        table_ref,
        &[
            ("IsItemKeystoneByID", is_item_keystone_by_id),
            (
                "IsAnimaItemByID",
                super::item_classifiers::is_anima_item_by_id,
            ),
            (
                "IsArtifactPowerItem",
                super::item_classifiers::is_artifact_power_item,
            ),
        ],
    )
}

fn register_owned_item_queries(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    register_c_item_methods(
        state,
        table_ref,
        &[
            ("GetItemSpecInfo", super::item_spec::get_item_spec_info),
            ("IsLocked", super::item_equip::is_locked),
            ("EquipItemByName", super::item_equip::equip_item_by_name),
            ("IsUsableItem", super::item_use::is_usable_item),
            ("PickupItem", super::item_pickup::pickup_item),
            ("GetItemSetInfo", super::item_set::get_item_set_info),
        ],
    )
}

fn register_c_item_retail_inventory_query_group_three(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetItemUniqueness",
        super::item_uniqueness::get_item_uniqueness,
    )?;
    Ok(())
}

/// ItemDocumentation.lua:80, :84, :88, :199, :209 and :1703; Forever declares
/// the same blocks byte-identically over the shared pending-use model.
fn register_c_item_use_confirmations(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    for name in ["ConfirmBindOnUse", "ConfirmNoRefundOnUse", "ConfirmOnUse"] {
        table_set_rust_fn_static(
            state,
            table_ref,
            name,
            super::item_use_confirm::confirm_on_use,
        )?;
    }
    table_set_rust_fn_static(
        state,
        table_ref,
        "EndBoundTradeable",
        super::item_use_confirm::end_bound_tradeable,
    )
}

fn register_item_use_and_drop(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table_ref,
        "UseItemByName",
        super::item_use_by_name::use_item_by_name,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "DropItemOnUnit",
        super::item_drop_on_unit::drop_item_on_unit,
    )?;
    Ok(())
}

fn register_c_item_general_inventory_queries(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    register_c_item_methods(
        state,
        table_ref,
        &[
            ("GetItemCount", c_item_get_item_count),
            ("GetStackCount", c_item_get_stack_count),
            ("GetItemLink", c_item_get_item_link),
            ("GetItemCooldown", c_item_get_item_cooldown),
            ("GetItemGUID", c_item_get_item_guid),
            ("IsBound", c_item_is_bound),
            ("IsBoundToAccountUntilEquip", c_item_is_bound),
            ("IsConsumableItem", c_item_is_consumable_item),
            ("IsEquippableItem", c_item_is_equippable_item),
            ("IsItemInRange", c_item_is_item_in_range),
            (
                "GetItemInventorySlotInfo",
                c_item_get_item_inventory_slot_info,
            ),
        ],
    )
}

fn register_c_item_methods(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
    methods: &[CItemMethod],
) -> LuaResult<()> {
    for &(name, func) in methods {
        table_set_rust_fn_static(state, table_ref, name, func)?;
    }
    Ok(())
}

fn c_item_creation_context(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let id = parse_item_id_from_val(state, value)
        .ok_or_else(|| runtime_error("C_Item.GetItemCreationContext: expected itemInfo"))?;
    let context = val_to_string(state, value)
        .and_then(|text| {
            if id <= 0 {
                return None;
            }
            let (_, item) = text.split_once("item:")?;
            let payload = item.split('|').next()?;
            payload.split(':').nth(11)?.parse::<i64>().ok()
        })
        .unwrap_or(0) as u8;
    let name = super::item_creation_context_data::CONTEXT_NAMES[usize::from(context)];
    let name = create_string(state, name);
    state.push(Val::Num(id as f64));
    state.push(name);
    Ok(2)
}

fn c_item_get_item_family(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let id = parse_item_id_key(state, value)
        .ok_or_else(|| runtime_error("C_Item.GetItemFamily: expected itemInfo"))?;
    let family = borrow_state(state)?.item_families.get(&id).copied();
    state.push(family.map_or(Val::Nil, |family| Val::Num(family as f64)));
    Ok(1)
}

fn c_item_is_dressable_item_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    if !matches!(value, Val::Num(_) | Val::Str(_)) {
        return Err(runtime_error(
            "C_Item.IsDressableItemByID: itemInfo must be a number or item link",
        ));
    }
    let item_id = parse_item_id_key(state, value);
    let dressable = {
        let sim = borrow_state(state)?;
        item_id
            .and_then(|id| sim.item_dressability.get(&id).copied())
            .unwrap_or(false)
    };
    state.push(Val::Bool(dressable));
    Ok(1)
}

fn c_item_is_current_item(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let item_id = parse_item_id_key(state, value);
    let current = {
        let sim = borrow_state(state)?;
        item_id.is_some_and(|id| id != 0 && sim.current_item_ids.contains(&id))
    };
    state.push(Val::Bool(current));
    Ok(1)
}

fn c_item_is_equipped_item(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let item_id = parse_item_id_key(state, value);
    let equipped = {
        let sim = borrow_state(state)?;
        item_id.is_some_and(|id| {
            id != 0
                && sim
                    .player
                    .equipped_items
                    .values()
                    .any(|item| item.item_id == id)
        })
    };
    state.push(Val::Bool(equipped));
    Ok(1)
}

pub(crate) fn c_item_is_equippable_item(state: &mut LuaState) -> LuaResult<u32> {
    push_item_classification(state, |sim| &sim.equippable_items)
}

pub(crate) fn c_item_is_consumable_item(state: &mut LuaState) -> LuaResult<u32> {
    push_item_classification(state, |sim| &sim.consumable_items)
}

fn push_item_classification(
    state: &mut LuaState,
    item_ids: fn(&SimState) -> &HashSet<u32>,
) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let item_id = parse_item_id_key(state, value);
    let classified = {
        let sim = borrow_state(state)?;
        item_id.is_some_and(|id| item_ids(&sim).contains(&id))
    };
    state.push(Val::Bool(classified));
    Ok(1)
}

fn is_item_keystone_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let id = match value {
        Val::Num(_) => parse_item_id_from_val(state, value),
        Val::Str(_) => val_to_string(state, value).map(|text| {
            if text.contains("item:") {
                parse_prefixed_id(&text, "item").and_then(|id| i32::try_from(id).ok())
            } else {
                item_id_by_name(state, &text)
            }
            .unwrap_or(0)
        }),
        _ => None,
    }
    .ok_or_else(|| rilua::runtime_error("Usage: C_Item.IsItemKeystoneByID(itemInfo)"))?;
    let keystone = {
        let sim = borrow_state(state)?;
        item_id_is_keystone(&sim, id as u32)
    };
    state.push(Val::Bool(keystone));
    Ok(1)
}

pub(crate) fn item_id_is_keystone(sim: &crate::lua_api::SimState, item_id: u32) -> bool {
    if ACTIVE == ClientProfile::WowForever {
        return sim
            .item_info(item_id)
            .is_some_and(|item| item.item_class == Some(5) && item.item_subclass == Some(1));
    }
    let items = sim_data::item_categories::ITEMS;
    items
        .binary_search_by_key(&item_id, |entry| entry.0)
        .ok()
        .is_some_and(|index| items[index].1 == 5 && items[index].2 == 1)
}

pub(crate) fn c_item_is_item_in_range(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 2)?.unwrap_or_default();
    let in_range = {
        let sim = borrow_state(state)?;
        unit_is_reachable(&sim, &unit)
    };
    state.push(Val::Bool(in_range));
    Ok(1)
}

fn c_item_does_item_exist(state: &mut LuaState) -> LuaResult<u32> {
    let exists = item_may_exist(state, stack_val(state, 1))?;
    state.push(Val::Bool(exists));
    Ok(1)
}

fn c_item_does_item_exist_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let exists = item_id_may_exist(state, stack_val(state, 1));
    state.push(Val::Bool(exists));
    Ok(1)
}

pub(crate) fn location_item(state: &mut LuaState, location: Val) -> Option<(u32, Option<String>)> {
    if let Val::Num(slot) = table_get(state, location, "equipmentSlotIndex") {
        let sim = borrow_state(state).ok()?;
        return resolve_equipped_location_item(&sim, slot as i32);
    }
    let bag = match table_get(state, location, "bagID") {
        Val::Num(number) => number as i32,
        _ => 0,
    };
    let slot = match table_get(state, location, "slotIndex") {
        Val::Num(number) => number as i32,
        _ => 0,
    };
    let sim = borrow_state(state).ok()?;
    if let Some(item) = sim.bag_items.get(&(bag, slot)) {
        return Some((item.item_id, item.hyperlink.clone()));
    }
    #[cfg(feature = "client-retail")]
    if let Some(item) =
        crate::c_api::scenario_observations::mount_equipment::held_at_source(&sim, (bag, slot))
    {
        return Some((item.item_id, item.hyperlink));
    }
    #[cfg(feature = "client-wowforever")]
    if let Some(item) = crate::c_api::container_inventory::bag_item_on_cursor_at(&sim, bag, slot) {
        return Some((item.item_id, item.hyperlink));
    }
    None
}

pub(crate) fn resolve_equipped_location_item(
    sim: &SimState,
    slot: i32,
) -> Option<(u32, Option<String>)> {
    let bag = sim
        .bag_info
        .values()
        .find(|bag| bag.inventory_slot == Some(slot) && bag.item_id.is_some());
    sim.player
        .equipped_items
        .get(&slot)
        .map(|item| {
            let link = bag
                .filter(|bag| bag.item_id == Some(item.item_id))
                .and_then(|bag| bag.hyperlink.clone());
            (item.item_id, link)
        })
        .or_else(|| bag.and_then(|bag| bag.item_id.map(|id| (id, bag.hyperlink.clone()))))
}

/// Fixed socket slots an item record carries: `ItemSparse.SocketType_0..2`.
/// Native counts only these three (Q2.e: a schema `SocketType_0..2` run).
const RECORD_SOCKET_SLOTS: usize = 3;

/// Sockets the item's own record declares (`ItemSparse.SocketType`).
///
/// Native (`pr46-49-decomp-answers.md` Round 2 Q2, Retail 70688, PTR 70668 and
/// Forever 70707) counts the non-zero entries of the record's three fixed socket
/// slots, then adds the effect-points dword of the `SpellItemEnchantment` entry
/// whose selector is 8 (first match of three). That second half is keyed by an
/// `itemInfo` dword that nothing writes in those builds: code-live, data-dead,
/// so it contributes 0 and the simulator models only the fixed half. The client
/// adds the two halves without a clamp; the sum cannot exceed three while the
/// bonus half stays zero. An unresolved item publishes `0`.
fn c_item_get_item_num_sockets(state: &mut LuaState) -> LuaResult<u32> {
    let input = if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        crate::c_api::tooltip_getter_args::allowed_when_untainted(
            state,
            1,
            "C_Item.GetItemNumSockets",
        )?
    } else {
        stack_val(state, 1)
    };
    let item_id = parse_item_id_key(state, input);
    let count = {
        let host = borrow_state(state)?;
        item_id.and_then(|id| host.item_info(id)).map_or(0, |item| {
            item.socket_types
                .iter()
                .take(RECORD_SOCKET_SLOTS)
                .filter(|socket_type| **socket_type != 0)
                .count()
        })
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// Added sockets only: the second half of `GetItemNumSockets`.
///
/// Native (`pr46-49-decomp-answers.md` Round 2 Q2.b, sealed answers lines
/// 215-239; Retail 70688, PTR 70668 and Forever 70707 all prove selector 8)
/// publishes the effect-points dword of the first `SpellItemEnchantment`
/// entry whose discriminator is 8. That entry is keyed by an `itemInfo`
/// dword that nothing writes in those builds (Q2.d: link parser, GUID
/// converter and per-call default all leave it zero), so the addend is code-
/// live but data-dead and this getter publishes the integer `0`. The
/// declaration return is a non-nilable number; an unresolved item also
/// publishes `0`, matching the sibling's unknown-item rule (P3).
fn c_item_get_item_num_added_sockets(state: &mut LuaState) -> LuaResult<u32> {
    if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        crate::c_api::tooltip_getter_args::allowed_when_untainted(
            state,
            1,
            "C_Item.GetItemNumAddedSockets",
        )?;
    }
    state.push(Val::Num(0.0));
    Ok(1)
}

fn item_id_from_location_or_item_info(state: &mut LuaState, value: Val) -> Option<u32> {
    match value {
        Val::Table(_) => location_item(state, value).map(|(item_id, _)| item_id),
        _ => parse_item_id_key(state, value),
    }
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn c_item_is_item_bind_to_account(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let id = item_id_from_location_or_item_info(state, value);
    // ItemConstantsDocumentation: ItemBind 7/8/9 are the three account modes.
    // INFERRED: the generic account predicate includes until-equipped mode;
    // this reads intrinsic metadata, not an individual item's bound/owner state.
    let account_bound = {
        let host = borrow_state(state)?;
        id.and_then(|id| host.item_info(id))
            .is_some_and(|item| matches!(item.bonding, 7..=9))
    };
    state.push(Val::Bool(account_bound));
    Ok(1)
}

/// Intrinsic metadata, not a particular inventory instance's bound state.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn c_item_is_item_bind_to_account_until_equip(state: &mut LuaState) -> LuaResult<u32> {
    const BIND_TO_ACCOUNT_UNTIL_EQUIPPED: u8 = 9;
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let id = parse_item_id_key(state, value);
    let until_equipped = {
        let host = borrow_state(state)?;
        id.and_then(|id| host.item_info(id))
            .is_some_and(|item| item.bonding == BIND_TO_ACCOUNT_UNTIL_EQUIPPED)
    };
    state.push(Val::Bool(until_equipped));
    Ok(1)
}

pub(crate) fn c_item_get_item_id(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 1);
    match item_id_from_location_or_item_info(state, value) {
        Some(item_id) => state.push(Val::Num(item_id as f64)),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn c_item_get_item_icon(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 1);
    match item_id_from_location_or_item_info(state, value) {
        Some(item_id) => {
            let icon = items::get_item(item_id)
                .map(|item| {
                    if item.icon_file_data_id == 0 {
                        134400.0
                    } else {
                        item.icon_file_data_id as f64
                    }
                })
                .unwrap_or(134400.0);
            state.push(Val::Num(icon));
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn c_item_get_item_name(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 1);
    match item_id_from_location_or_item_info(state, value) {
        Some(item_id) => {
            let name = items::get_item(item_id)
                .map(|item| item.name)
                .unwrap_or("Unknown");
            let name = create_string(state, name);
            state.push(name);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn c_item_is_item_data_cached(state: &mut LuaState) -> LuaResult<u32> {
    let cached = item_id_from_location_or_item_info(state, stack_val(state, 1))
        .is_some_and(|id| item_data_is_loaded(state, id));
    state.push(Val::Bool(cached));
    Ok(1)
}

fn item_may_exist(state: &mut LuaState, value: Val) -> LuaResult<bool> {
    Ok(match value {
        Val::Table(_) => location_item(state, value).is_some(),
        _ => item_id_may_exist(state, value),
    })
}

/// VERIFIED on Retail and Mists (clean room answer 129): every ID above 0 exists. The client does
/// not look in its data.
fn item_id_may_exist(state: &LuaState, value: Val) -> bool {
    parse_item_id_from_val(state, value).is_some_and(|id| id > 0)
}

fn c_item_is_item_data_cached_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let cached = parse_item_id_key(state, stack_val(state, 1))
        .is_some_and(|id| item_data_is_loaded(state, id));
    state.push(Val::Bool(cached));
    Ok(1)
}

/// INFERRED: all item data of the client is loaded, so an ID without a row is not. A client
/// without a table gives placeholder data for each ID above 0.
fn item_data_is_loaded(state: &LuaState, item_id: u32) -> bool {
    let has_row = borrow_state(state).is_ok_and(|sim| sim.item_info(item_id).is_some());
    has_row || (!items::client_has_item_table() && is_positive_item_id(item_id))
}

/// Unsigned keys hold signed native IDs.
fn is_positive_item_id(item_id: u32) -> bool {
    i32::try_from(item_id).is_ok_and(|id| id > 0)
}

fn c_item_get_item_icon_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = parse_item_id_key(state, stack_val(state, 1)).unwrap_or(0);
    let icon = items::icon_for_item(item_id).unwrap_or(134400);
    state.push(Val::Num(f64::from(icon)));
    Ok(1)
}

fn c_item_get_item_name_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = parse_item_id_key(state, stack_val(state, 1)).unwrap_or(0);
    let name = items::get_item(item_id)
        .map(|item| item.name)
        .unwrap_or("Unknown");
    let name = create_string(state, name);
    state.push(name);
    Ok(1)
}

fn c_item_get_item_quality_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = parse_item_id_key(state, stack_val(state, 1)).unwrap_or(0);
    state.push(Val::Num(item_quality_for_id(item_id)));
    Ok(1)
}

fn c_item_get_item_quality(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = item_id_from_location_or_item_info(state, stack_val(state, 1)).unwrap_or(0);
    state.push(Val::Num(item_quality_for_id(item_id)));
    Ok(1)
}

/// INFERRED: with ItemCreationContext.None the preview uses the catalog quality.
/// Context-specific preview quality has no supplied data yet.
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
fn c_item_get_delve_preview_item_quality(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = u32::from_stack(state, 1)?;
    let context = i32::from_stack(state, 2)?;
    if context != 0 {
        return Err(runtime_error(
            "GetDelvePreviewItemQuality: unsupported item creation context",
        ));
    }
    let item = items::get_item(item_id)
        .ok_or_else(|| runtime_error("GetDelvePreviewItemQuality: unknown item"))?;
    state.push(Val::Num(f64::from(item.quality)));
    Ok(1)
}

fn item_quality_for_id(item_id: u32) -> f64 {
    items::get_item(item_id)
        .map(|item| item.quality as f64)
        .unwrap_or_else(|| if item_id == 1 { 1.0 } else { 0.0 })
}

fn c_item_get_item_max_stack_size_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = parse_item_id_key(state, stack_val(state, 1)).unwrap_or(0);
    state.push(Val::Num(item_max_stack_size_for_id(item_id)));
    Ok(1)
}

fn c_item_get_item_max_stack_size(state: &mut LuaState) -> LuaResult<u32> {
    let Some(item_id) = item_id_from_location_or_item_info(state, stack_val(state, 1)) else {
        return Ok(0);
    };
    state.push(Val::Num(item_max_stack_size_for_id(item_id)));
    Ok(1)
}

fn item_max_stack_size_for_id(item_id: u32) -> f64 {
    items::get_item(item_id)
        .map(|item| item.stackable.max(1) as f64)
        .unwrap_or_else(|| {
            if is_positive_item_id(item_id) {
                1.0
            } else {
                0.0
            }
        })
}

/// VERIFIED on Retail and Mists (clean room answer 129): an `Item` row is sufficient, and an ID
/// without one gives no values. This query starts no load.
fn c_item_get_item_info_instant(state: &mut LuaState) -> LuaResult<u32> {
    let Some(item_id) = parse_item_id_key(state, stack_val(state, 1)) else {
        return Ok(0);
    };
    let supplied = borrow_state(state)?.item_overrides.get(&item_id).cloned();
    let Some(kind) = item_kind_or_placeholder(item_id, supplied.as_ref()) else {
        return Ok(0);
    };
    let class_name = create_string(state, item_class_name(kind.class.into()));
    let subclass_name = item_subclass_name(kind.class.into(), kind.subclass.into());
    let subclass_name = create_string(state, subclass_name);
    let equip_loc = create_string(state, inv_type_to_equip_loc(kind.inventory_type));
    state.push(Val::Num(f64::from(item_id)));
    state.push(class_name);
    state.push(subclass_name);
    state.push(equip_loc);
    state.push(Val::Num(f64::from(icon_or_question_mark(kind.icon))));
    state.push(Val::Num(f64::from(kind.class)));
    state.push(Val::Num(f64::from(kind.subclass)));
    Ok(7)
}

fn icon_or_question_mark(icon: u32) -> u32 {
    if icon == 0 { 134400 } else { icon }
}

/// The values of an ID without a row on a client without a table (Anniversary). Remove this when
/// that client has its table.
static UNLISTED_ITEM: ItemInfo = ItemInfo {
    name: "Unknown",
    quality: 0,
    item_level: 0,
    required_level: 0,
    inventory_type: 0,
    sell_price: 0,
    flags_0: None,
    flags_1: None,
    flags_3: None,
    item_class: Some(15),
    item_subclass: Some(0),
    stackable: 1,
    bonding: 0,
    expansion_id: 0,
    icon_file_data_id: 0,
    stat_percent_editor: [0; 10],
    stat_modifier_bonus_stat: [-1; 10],
    artifact_id: 0,
    socket_types: [0; 3],
    gem_properties: 0,
};

/// An item that the host supplied wins. Without a class of its own, it keeps the listed class.
fn supplied_item_kind(item: &ItemInfo, listed: Option<ItemKind>) -> ItemKind {
    let mut kind = items::detailed_item_kind(item);
    if let (None, Some(listed)) = (item.item_class, listed) {
        (kind.class, kind.subclass) = (listed.class, listed.subclass);
    }
    kind
}

fn item_kind_or_placeholder(item_id: u32, supplied: Option<&ItemInfo>) -> Option<ItemKind> {
    let listed = items::item_kind(item_id);
    if let Some(item) = supplied {
        return Some(supplied_item_kind(item, listed));
    }
    listed.or_else(|| {
        let unlisted = !items::client_has_item_table() && is_positive_item_id(item_id);
        unlisted.then(|| items::detailed_item_kind(&UNLISTED_ITEM))
    })
}

fn unlisted_item_link(item_id: u32) -> String {
    format!("|cnIQ1:|Hitem:{item_id}::::::::80:70:::::::::|h[Unknown]|h|r")
}

fn push_item_info(state: &mut LuaState, item_id: u32) -> LuaResult<u32> {
    let supplied = borrow_state(state)?.item_overrides.get(&item_id).cloned();
    let row = supplied.as_ref().or_else(|| items::get_item(item_id));
    if row.is_none() && items::client_has_item_table() {
        super::item_info_miss::report_once(state, item_id)?;
        return Ok(0);
    }
    let item = row.unwrap_or(&UNLISTED_ITEM);
    let link = row.map_or_else(
        || unlisted_item_link(item_id),
        |item| item_link(item, item_id, &PLAIN_LINK_FIELDS),
    );
    let kind = item_kind_or_placeholder(item_id, supplied.as_ref())
        .unwrap_or_else(|| items::detailed_item_kind(&UNLISTED_ITEM));
    push_item_identity(state, item, &link, kind);
    state.push(Val::Num(f64::from(icon_or_question_mark(
        item.icon_file_data_id,
    ))));
    state.push(Val::Num(f64::from(item.sell_price)));
    state.push(Val::Num(f64::from(kind.class)));
    state.push(Val::Num(f64::from(kind.subclass)));
    state.push(Val::Num(f64::from(item.bonding)));
    state.push(Val::Num(f64::from(item.expansion_id)));
    state.push(super::item_set::item_set_id(item_id).map_or(Val::Nil, |set| Val::Num(set as f64)));
    state.push(Val::Bool(false));
    Ok(17)
}

/// Positions 1 to 9 of `GetItemInfo`: name to equip location.
fn push_item_identity(state: &mut LuaState, item: &ItemInfo, link: &str, kind: ItemKind) {
    let name = create_string(state, item.name);
    let link = create_string(state, link);
    let class_name = create_string(state, item_class_name(kind.class.into()));
    let subclass_name = item_subclass_name(kind.class.into(), kind.subclass.into());
    let subclass_name = create_string(state, subclass_name);
    let equip_loc = create_string(state, inv_type_to_equip_loc(item.inventory_type));
    state.push(name);
    state.push(link);
    state.push(Val::Num(f64::from(item.quality)));
    state.push(Val::Num(f64::from(item.item_level)));
    state.push(Val::Num(f64::from(item.required_level)));
    state.push(class_name);
    state.push(subclass_name);
    state.push(Val::Num(f64::from(item.stackable)));
    state.push(equip_loc);
}

/// `C_Item.GetItemInfo` and the global of the Classic clients. An ID without an
/// `ItemSparse` row gives nothing (clean room answers 113 and 129). INFERRED: a text that names no
/// item gives nothing. Wrath `FrameXML/ChatFrame.lua:1033` and `CastSequenceManager.lua` of
/// Retail, PTR and Forever cast a spell only then.
pub(crate) fn c_item_get_item_info(state: &mut LuaState) -> LuaResult<u32> {
    match parse_item_id_key(state, stack_val(state, 1)) {
        Some(item_id) if is_positive_item_id(item_id) => push_item_info(state, item_id),
        _ => Ok(0),
    }
}

fn c_item_get_detailed_item_level_info(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = parse_item_id_key(state, stack_val(state, 1)).unwrap_or(0);
    let level = item_level_for_id(item_id);
    state.push(Val::Num(level));
    state.push(Val::Num(0.0));
    state.push(Val::Num(level));
    Ok(3)
}

fn c_item_get_current_item_level(state: &mut LuaState) -> LuaResult<u32> {
    let input = stack_val(state, 1);
    if let Some(slot) = crate::c_api::item_location::read_numeric_item_slot(state, input) {
        let level = crate::c_api::item_upgrade_preview::owned_level(&*borrow_state(state)?, slot);
        if let Some(level) = level {
            state.push(Val::Num(f64::from(level)));
            return Ok(1);
        }
    }
    let item_id = item_id_from_location_or_item_info(state, input).unwrap_or(0);
    state.push(Val::Num(item_level_for_id(item_id)));
    Ok(1)
}

fn item_level_for_id(item_id: u32) -> f64 {
    items::get_item(item_id)
        .map(|item| item.item_level as f64)
        .unwrap_or(0.0)
}

fn c_item_get_item_sub_class_info(state: &mut LuaState) -> LuaResult<u32> {
    let class_id = i32::from_stack(state, 1)?;
    let subclass_id = i32::from_stack(state, 2)?;
    let name = item_subclass_name(class_id, subclass_id);
    if name == "Unknown" {
        state.push(Val::Nil);
        return Ok(1);
    }

    let name = create_string(state, name);
    state.push(name);
    state.push(Val::Bool(class_id == 2 || class_id == 4));
    Ok(2)
}

fn c_item_get_item_class_info(state: &mut LuaState) -> LuaResult<u32> {
    let class_id = i32::from_stack(state, 1)?;
    let name = create_string(state, item_class_name(class_id));
    state.push(name);
    Ok(1)
}

fn c_item_get_item_id_for_item_info(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = parse_item_id_from_val(state, stack_val(state, 1));
    match item_id {
        Some(item_id) => state.push(Val::Num(item_id as f64)),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn c_item_get_item_count(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = parse_item_id_key(state, stack_val(state, 1)).unwrap_or(0);
    let count = borrow_state(state)
        .map(|sim| {
            let bag_count = sim
                .bag_items
                .values()
                .filter(|item| item.item_id == item_id)
                .map(|item| item.stack_count)
                .sum::<i32>();
            let equipped_count = sim
                .player
                .equipped_items
                .values()
                .filter(|item| item.item_id == item_id)
                .count() as i32;
            bag_count + equipped_count
        })
        .unwrap_or(0);
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn c_item_get_stack_count(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 1);
    if !matches!(value, Val::Table(_)) {
        return Err(LuaError::Runtime(RuntimeError {
            message: format!(
                "C_Item.GetStackCount: expected ItemLocation table at argument 1, got {}",
                value.type_name()
            ),
            level: 1,
            traceback: vec![],
        }));
    }
    let count = match table_get(state, value, "equipmentSlotIndex") {
        Val::Num(slot) => borrow_state(state)?
            .player
            .equipped_items
            .contains_key(&(slot as i32)) as i32,
        _ => bag_stack_count(state, value),
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn bag_stack_count(state: &mut LuaState, location: Val) -> i32 {
    let bag = match table_get(state, location, "bagID") {
        Val::Num(number) => number as i32,
        _ => 0,
    };
    let slot = match table_get(state, location, "slotIndex") {
        Val::Num(number) => number as i32,
        _ => 0,
    };
    borrow_state(state)
        .ok()
        .and_then(|sim| {
            sim.inventory()
                .get_bag_item(bag, slot)
                .map(|(_, count)| count)
        })
        .unwrap_or(0)
}

fn c_item_is_bound(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

fn c_item_get_item_link(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 1);
    let item = match value {
        Val::Table(_) => location_item(state, value),
        _ => parse_item_id_key(state, value).map(|item_id| (item_id, None)),
    };
    let link = item.and_then(|(item_id, captured)| captured.or_else(|| item_link_for_id(item_id)));
    match link {
        Some(link) => {
            let link = create_string(state, &link);
            state.push(link);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn c_item_get_item_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = parse_item_id_key(state, stack_val(state, 1));
    let (start, duration) = {
        let sim = borrow_state(state)?;
        item_cooldown_pair(&sim, item_id)
    };
    state.push(Val::Num(start));
    state.push(Val::Num(duration));
    state.push(Val::Bool(true));
    Ok(3)
}

fn c_item_get_item_guid(state: &mut LuaState) -> LuaResult<u32> {
    let location = stack_val(state, 1);
    let bag = match table_get(state, location, "bagID") {
        Val::Num(value) => value as i32,
        _ => 0,
    };
    let slot = match table_get(state, location, "slotIndex") {
        Val::Num(value) => value as i32,
        _ => 0,
    };
    let item_id = borrow_state(state)?
        .inventory()
        .get_bag_item(bag, slot)
        .map(|(item_id, _)| item_id);
    match item_id {
        Some(item_id) => {
            let guid = create_string(state, &item_guid_for_bag_slot(bag, slot, item_id));
            state.push(guid);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn c_item_get_item_inventory_slot_info(state: &mut LuaState) -> LuaResult<u32> {
    let inv_type = i32::from_stack(state, 1)?.max(0) as u8;
    let label = inventory_slot_label(state, inv_type);
    state.push(label);
    Ok(1)
}

/// The classic auction house builds its armor slot filters from these names, so
/// the classic clients answer with their localized `INVTYPE_*` string.
fn inventory_slot_label(state: &mut LuaState, inv_type: u8) -> Val {
    if classic_item_catalog::catalog().is_none() {
        return create_string(state, inv_type_to_subclass(inv_type));
    }
    let token = inv_type_to_equip_loc(inv_type);
    table_get(state, Val::Table(state.global), token)
}
