use super::classic_item_catalog;
use super::dressable_item::is_dressable_type;
use super::helpers::inv_type_to_subclass;
use super::helpers::item_class_name;
use super::helpers::item_cooldown_pair;
use super::helpers::item_subclass_name;
use super::item_bound;
use super::item_type::equip_location_token;
use crate::c_api::c_spell::{SpellTargeting, spell_targeting};
use crate::c_api::item_descriptor::{
    ItemDescriptor, ParsedItemLink, detailed_level, parse_bounded_item_link,
};
use crate::c_api::item_location::{ItemSlot, read_numeric_item_slot};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::items::{ItemInfo, ItemKind};
use crate::lua_api::SimState;
use crate::lua_api::globals::real::texture_result::push_texture;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, table_get, val_to_string,
};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaError, LuaResult, RuntimeError, Val, runtime_error};
pub(crate) use sim_base::c_api::item_spell::c_item::c_item_is_item_in_range;
pub(crate) use sim_base::c_api::item_spell::c_item::item_guid_for_bag_slot;
use sim_base::c_api::item_spell::c_item::item_id_by_name;
pub(crate) use sim_base::c_api::item_spell::c_item::item_id_is_keystone;
use sim_base::c_api::item_spell::c_item::item_link;
pub(crate) use sim_base::c_api::item_spell::c_item::item_link_for_id;
pub(crate) use sim_base::c_api::item_spell::c_item::item_link_payload;
pub(crate) use sim_base::c_api::item_spell::c_item::item_link_with_fields;
use sim_base::c_api::item_spell::c_item::link_character;
pub(crate) use sim_base::c_api::item_spell::c_item::location_item;
pub(crate) use sim_base::c_api::item_spell::c_item::new_link_fields;
pub(crate) use sim_base::c_api::item_spell::c_item::parse_item_guid;
use sim_base::c_api::item_spell::c_item::parse_item_id_from_val;
pub(crate) use sim_base::c_api::item_spell::c_item::parse_item_id_key;
pub(crate) use sim_base::c_api::item_spell::c_item::parse_prefixed_id;
pub(crate) use sim_base::c_api::item_spell::c_item::resolve_equipped_location_item;
use sim_base::lua_api::globals::real::usage_errors::usage_error;

pub type CItemMethod = (&'static str, fn(&mut LuaState) -> LuaResult<u32>);

/// The new link that the client builds for the item of a link (clean room answer 392, a).
pub fn item_link_for_parsed(sim: &SimState, item: &ItemInfo, parsed: &ParsedItemLink) -> String {
    item_link(item, &parsed.payload(link_character(sim)))
}

pub fn register_c_item_data_request(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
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
    if !ACTIVE.uses_retail_model() {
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

// The class of the use spell; an item without one is neither. VERIFIED on Retail, PTR, Forever and
// Mists (clean room answer 324, B1), INFERRED on the other clients. The pinned ItemDocumentation.lua
// declares AllowedWhenUntainted.
fn item_spell_classification(
    state: &mut LuaState,
    expected: SpellTargeting,
    api_name: &str,
) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let item = super::parse_item_id_key(state, value)
        .ok_or_else(|| runtime_error(format!("C_Item.{api_name}: expected itemInfo")))?;
    let spell = super::item_effects::selected_use_spell(item).map(|(spell, _)| spell);
    let sim = borrow_state(state)?;
    let targeting = spell.and_then(|spell| spell_targeting(&sim, spell));
    drop(sim);
    state.push(Val::Bool(targeting == Some(expected)));
    Ok(1)
}

pub fn c_item_is_helpful_item(state: &mut LuaState) -> LuaResult<u32> {
    item_spell_classification(state, SpellTargeting::Helpful, "IsHelpfulItem")
}

pub fn c_item_is_harmful_item(state: &mut LuaState) -> LuaResult<u32> {
    item_spell_classification(state, SpellTargeting::Harmful, "IsHarmfulItem")
}

/// GetItemInventoryType(itemLocation) -> inventoryType (Nilable,
/// AllowedWhenUntainted). Bag and equipment locations resolve through the
/// shared ItemLocation reader; the type is the catalog's InventoryType field
/// that GetItemInfoInstant publishes as itemEquipLoc.
pub fn c_item_get_item_inventory_type(state: &mut LuaState) -> LuaResult<u32> {
    let location = crate::c_api::tooltip_getter_args::allowed_when_untainted(
        state,
        1,
        "C_Item.GetItemInventoryType",
    )?;
    if !matches!(location, Val::Table(_)) {
        return Err(usage_error(
            state,
            1,
            "Usage: local inventoryType = C_Item.GetItemInventoryType(itemLocation)",
        ));
    }
    // INFERRED: R88g9 (native evidence pending). A location table that names
    // no resolvable bag or equipment item publishes nil instead of raising.
    let slot = read_numeric_item_slot(state, location);
    let item_id = {
        let sim = borrow_state(state)?;
        slot.and_then(|slot| slot.item_id(&sim))
    };
    push_item_inventory_type(state, item_id)
}

/// GetItemInventoryTypeByID(itemInfo) -> inventoryType (Nilable,
/// AllowedWhenUntainted). itemInfo accepts an item ID, link or name.
pub fn c_item_get_item_inventory_type_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let value = crate::c_api::tooltip_getter_args::allowed_when_untainted(
        state,
        1,
        "C_Item.GetItemInventoryTypeByID",
    )?;
    if !matches!(value, Val::Num(_) | Val::Str(_)) {
        return Err(usage_error(
            state,
            1,
            "Usage: local inventoryType = C_Item.GetItemInventoryTypeByID(itemInfo)",
        ));
    }
    let item_id = parse_item_id_key(state, value);
    push_item_inventory_type(state, item_id)
}

/// INFERRED: R88g9 (native evidence pending). An item missing from the
/// catalog publishes nil, the documented nilable result.
fn push_item_inventory_type(state: &mut LuaState, item_id: Option<u32>) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    let inventory_type = item_id
        .and_then(|id| sim.item_info(id))
        .map(|item| Val::Num(f64::from(item.inventory_type)));
    drop(sim);
    state.push(inventory_type.unwrap_or(Val::Nil));
    Ok(1)
}

pub fn register_c_item_dressability_query(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    if ACTIVE.is_classic() && ACTIVE.ships_api_documentation() {
        return table_set_rust_fn_static(
            state,
            table_ref,
            "IsDressableItem",
            super::dressable_item::is_dressable_item,
        );
    }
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

pub fn register_c_item_existence_queries(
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

pub fn register_c_item_metadata_queries(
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
            #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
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

/// ItemDocumentation.lua: Forever declares these supplied-state queries
/// byte-identically to Retail (item families, equipment, current items).
pub fn register_c_item_supplied_queries(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    if !ACTIVE.shares_retail_12_api() {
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

pub fn register_c_item_guid_surface(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    if ACTIVE.shares_retail_12_api() {
        super::item_guid::register_guid_queries(state, table_ref)?;
        table_set_rust_fn_static(
            state,
            table_ref,
            "GetItemInventorySlotKey",
            super::item_type::get_item_inventory_slot_key,
        )?;
    }
    if ACTIVE.shares_retail_12_api() {
        super::item_guid::register_lock_requests(state, table_ref)?;
    }
    Ok(())
}

/// Forever 70707 ItemDocumentation.lua:113, :387, :469, :515, :1353, :1642.
/// These declarations match the Retail blocks, over shared catalog/equipment state.
pub fn register_c_item_shared_inventory_queries(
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

pub fn register_c_item_retail_inventory_query_group_one(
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

pub fn register_owned_item_queries(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    register_c_item_methods(
        state,
        table_ref,
        &[
            ("GetItemSpecInfo", super::item_spec::get_item_spec_info),
            ("IsLocked", super::item_equip::is_locked),
            ("EquipItemByName", super::item_equip::equip_item_by_name),
            ("IsUsableItem", super::item_use::is_usable_item),
            ("GetItemSetInfo", super::item_set::get_item_set_info),
        ],
    )
}

pub fn register_c_item_general_inventory_queries(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    register_c_item_methods(
        state,
        table_ref,
        &[
            ("GetItemCount", crate::c_api::item_count::get_item_count),
            ("GetStackCount", c_item_get_stack_count),
            ("GetItemLink", c_item_get_item_link),
            ("GetItemCooldown", c_item_get_item_cooldown),
            ("GetItemGUID", c_item_get_item_guid),
            ("IsBound", c_item_is_bound),
            (
                "IsBoundToAccountUntilEquip",
                c_item_is_bound_to_account_until_equip,
            ),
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

pub fn register_c_item_methods(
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
        item_id.is_some_and(|id| {
            let supplied = sim.item_dressability.get(&id).copied();
            supplied.unwrap_or_else(|| {
                let item = sim.item_info(id);
                item.is_some_and(|item| is_dressable_type(item.inventory_type))
            })
        })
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

pub fn c_item_is_equipped_item(state: &mut LuaState) -> LuaResult<u32> {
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

/// An item with an inventory type in the client's item table can be equipped.
pub fn c_item_is_equippable_item(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let item_id = parse_item_id_key(state, value);
    let equippable = {
        let sim = borrow_state(state)?;
        item_id
            .and_then(|id| sim.item_kind(id))
            .is_some_and(|kind| kind.inventory_type != 0)
    };
    state.push(Val::Bool(equippable));
    Ok(1)
}

pub fn c_item_is_consumable_item(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let item_id = parse_item_id_key(state, value);
    let consumable = {
        let sim = borrow_state(state)?;
        item_id.is_some_and(|id| sim.consumable_items.contains(&id))
    };
    state.push(Val::Bool(consumable));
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
    .ok_or_else(|| {
        usage_error(
            state,
            1,
            "Usage: local isKeystone = C_Item.IsItemKeystoneByID(itemInfo)",
        )
    })?;
    let keystone = {
        let sim = borrow_state(state)?;
        item_id_is_keystone(&sim, id as u32)
    };
    state.push(Val::Bool(keystone));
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
pub fn c_item_get_item_num_sockets(state: &mut LuaState) -> LuaResult<u32> {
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
pub fn c_item_get_item_num_added_sockets(state: &mut LuaState) -> LuaResult<u32> {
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
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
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
            let icon = borrow_state(state)?.shown_item_icon(item_id);
            state.push(Val::Num(f64::from(icon)));
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn c_item_get_item_name(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 1);
    match item_id_from_location_or_item_info(state, value) {
        Some(item_id) => {
            let name = borrow_state(state)?
                .item_info(item_id)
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

/// INFERRED: all item data of the client is loaded, so an ID without a row is not.
fn item_data_is_loaded(state: &LuaState, item_id: u32) -> bool {
    borrow_state(state).is_ok_and(|sim| sim.item_info(item_id).is_some())
}

/// Unsigned keys hold signed native IDs.
fn is_positive_item_id(item_id: u32) -> bool {
    i32::try_from(item_id).is_ok_and(|id| id > 0)
}

fn c_item_get_item_icon_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = parse_item_id_key(state, stack_val(state, 1)).unwrap_or(0);
    let icon = borrow_state(state)?.shown_item_icon(item_id);
    state.push(Val::Num(f64::from(icon)));
    Ok(1)
}

fn c_item_get_item_name_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = parse_item_id_key(state, stack_val(state, 1)).unwrap_or(0);
    let name = borrow_state(state)?
        .item_info(item_id)
        .map(|item| item.name)
        .unwrap_or("Unknown");
    let name = create_string(state, name);
    state.push(name);
    Ok(1)
}

fn c_item_get_item_quality_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = parse_item_id_key(state, stack_val(state, 1)).unwrap_or(0);
    let quality = item_quality_for_id(&*borrow_state(state)?, item_id);
    state.push(Val::Num(quality));
    Ok(1)
}

fn c_item_get_item_quality(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = item_id_from_location_or_item_info(state, stack_val(state, 1)).unwrap_or(0);
    let quality = item_quality_for_id(&*borrow_state(state)?, item_id);
    state.push(Val::Num(quality));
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
    let item = borrow_state(state)?
        .item_info(item_id)
        .ok_or_else(|| runtime_error("GetDelvePreviewItemQuality: unknown item"))?;
    state.push(Val::Num(f64::from(item.quality)));
    Ok(1)
}

fn item_quality_for_id(sim: &SimState, item_id: u32) -> f64 {
    sim.item_info(item_id)
        .map(|item| item.quality as f64)
        .unwrap_or_else(|| if item_id == 1 { 1.0 } else { 0.0 })
}

fn c_item_get_item_max_stack_size_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = parse_item_id_key(state, stack_val(state, 1)).unwrap_or(0);
    let size = item_max_stack_size_for_id(&*borrow_state(state)?, item_id);
    state.push(Val::Num(size));
    Ok(1)
}

fn c_item_get_item_max_stack_size(state: &mut LuaState) -> LuaResult<u32> {
    let Some(item_id) = item_id_from_location_or_item_info(state, stack_val(state, 1)) else {
        return Ok(0);
    };
    let size = item_max_stack_size_for_id(&*borrow_state(state)?, item_id);
    state.push(Val::Num(size));
    Ok(1)
}

fn item_max_stack_size_for_id(sim: &SimState, item_id: u32) -> f64 {
    sim.item_info(item_id)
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
    let Some(kind) = borrow_state(state)?.item_kind(item_id) else {
        return Ok(0);
    };
    let icon = borrow_state(state)?.shown_item_icon(item_id);
    let class_name = create_string(state, item_class_name(kind.class.into()));
    let subclass_name = item_subclass_name(kind.class.into(), kind.subclass.into());
    let subclass_name = create_string(state, subclass_name);
    let equip_loc = create_string(state, equip_location_token(kind.inventory_type));
    state.push(Val::Num(f64::from(item_id)));
    state.push(class_name);
    state.push(subclass_name);
    state.push(equip_loc);
    state.push(Val::Num(f64::from(icon)));
    state.push(Val::Num(f64::from(kind.class)));
    state.push(Val::Num(f64::from(kind.subclass)));
    Ok(7)
}

fn push_item_info(state: &mut LuaState, item_id: u32) -> LuaResult<u32> {
    let rows = {
        let sim = borrow_state(state)?;
        sim.item_info(item_id).zip(sim.item_kind(item_id))
    };
    let Some((item, kind)) = rows else {
        super::item_info_miss::report_once(state, item_id)?;
        return Ok(0);
    };
    let fields = new_link_fields(&*borrow_state(state)?);
    let link = item_link(item, &item_link_payload(item_id, &fields));
    push_item_identity(state, item, &link, kind);
    let icon = borrow_state(state)?.shown_item_icon(item_id);
    push_texture(state, icon);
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
    let equip_loc = create_string(state, equip_location_token(item.inventory_type));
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
pub fn c_item_get_item_info(state: &mut LuaState) -> LuaResult<u32> {
    match parse_item_id_key(state, stack_val(state, 1)) {
        Some(item_id) if is_positive_item_id(item_id) => push_item_info(state, item_id),
        _ => Ok(0),
    }
}

fn c_item_get_detailed_item_level_info(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: C_Item.GetDetailedItemLevelInfo(itemInfo)";
    let value = stack_val(state, 1);
    let item_id = parse_item_id_key(state, value).ok_or_else(|| usage_error(state, 1, USAGE))?;
    let link = val_to_string(state, value)
        .and_then(|text| parse_bounded_item_link(&text))
        .unwrap_or_else(|| ParsedItemLink {
            descriptor: ItemDescriptor::catalog(item_id),
            ..ParsedItemLink::default()
        });
    let level = detailed_level(&*borrow_state(state)?, &link)
        .map_err(|error| runtime_error(format!("C_Item.GetDetailedItemLevelInfo: {error}")))?;
    let Some(level) = level else {
        return Ok(0);
    };
    state.push(Val::Num(level.actual.into()));
    // The client gives true for an item with two description flags, which no table here has.
    state.push(Val::Bool(false));
    state.push(Val::Num(level.sparse.into()));
    Ok(3)
}

fn c_item_get_current_item_level(state: &mut LuaState) -> LuaResult<u32> {
    let input = stack_val(state, 1);
    if let Some(slot) = read_numeric_item_slot(state, input) {
        let level = crate::c_api::item_upgrade_preview::owned_level(&*borrow_state(state)?, slot);
        if let Some(level) = level {
            state.push(Val::Num(f64::from(level)));
            return Ok(1);
        }
    }
    let item_id = item_id_from_location_or_item_info(state, input).unwrap_or(0);
    let level = item_level_for_id(&*borrow_state(state)?, item_id);
    state.push(Val::Num(level));
    Ok(1)
}

fn item_level_for_id(sim: &SimState, item_id: u32) -> f64 {
    sim.item_info(item_id)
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
    push_location_answer(state, item_bound::is_bound_at)
}

fn c_item_is_bound_to_account_until_equip(state: &mut LuaState) -> LuaResult<u32> {
    push_location_answer(state, item_bound::is_bound_to_account_until_equip)
}

/// False for a value that is no location, and for an empty one.
fn push_location_answer(
    state: &mut LuaState,
    answer: fn(&SimState, ItemSlot) -> bool,
) -> LuaResult<u32> {
    let location = stack_val(state, 1);
    let place = read_numeric_item_slot(state, location);
    let is_true = match place {
        Some(place) => answer(&*borrow_state(state)?, place),
        None => false,
    };
    state.push(Val::Bool(is_true));
    Ok(1)
}

fn c_item_get_item_link(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 1);
    let item = match value {
        Val::Table(_) => location_item(state, value),
        _ => parse_item_id_key(state, value).map(|item_id| (item_id, None)),
    };
    let link = {
        let sim = borrow_state(state)?;
        item.and_then(|(item_id, captured)| captured.or_else(|| item_link_for_id(&sim, item_id)))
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
    let guid = match read_numeric_item_slot(state, location) {
        Some(place) => super::item_guid::item_guid_at(&mut *borrow_state_mut(state)?, place),
        None => None,
    };
    let guid = guid.map_or(Val::Nil, |guid| create_string(state, &guid));
    state.push(guid);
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
    let token = equip_location_token(inv_type);
    table_get(state, Val::Table(state.global), token)
}
