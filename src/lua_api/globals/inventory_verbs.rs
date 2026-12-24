//! Inventory pickup verbs that move items through `SimState.cursor_item`
//! and the existing `bag_items` / `equipped_items` maps.
//!
//! Migrates 7 entries off `GLOBAL_NIL_STUBS`:
//!
//! - `PickupContainerItem(bag, slot)` — bag → cursor
//! - `PickupInventoryItem(slot)`      — equip slot → cursor
//! - `PickupBagFromSlot(slot)`        — bag container slot → cursor
//!   (bag container slots are the same equipment slot range covered by
//!    `PickupInventoryItem`; this is a named alias for the bag slots 20-23)
//! - `PickupMerchantItem(index)`      — supplied merchant offer → cursor
//! - `PutItemInBackpack()`            — cursor item → backpack slot 1-16
//! - `PutItemInBag(slot)`             — cursor item → equipped bag slot
//! - `EquipCursorItem(slot)`          — cursor → equip slot
//! - `DeleteCursorItem()`             — clears cursor
//! - `PlaceAction(slot)`              — cursor action → action bar slot (PTR swaps occupied slots)
//!
//! Registered from `register_tail_globals` after `missing_surface` so the
//! Rust impls supersede any `stub_nil` entries that slipped through.

use crate::c_api::classic_bag_slots;
use crate::c_api::container_inventory::{
    equip_cursor_item, pickup_container_item, pickup_inventory_item, split_container_item,
    use_container_item,
};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::real::cursor_model;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, create_string, frame_ref, table_get,
};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::{SimState, classic_bag_layout};
use crate::lua_api::state_types::{CollectionAction, CursorInfo, CursorItemOrigin};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

fn stack_i32(state: &mut LuaState, index: i32) -> Option<i32> {
    match stack_val(state, index) {
        Val::Num(n) => Some(n as i32),
        _ => None,
    }
}

fn stack_u32(state: &mut LuaState, index: i32) -> Option<u32> {
    stack_i32(state, index).and_then(|n| u32::try_from(n).ok())
}

/// PTR ActionBar slots are limited to 1–360 (R29); other profiles keep their prior range.
fn action_slot_valid(slot: u32) -> bool {
    ACTIVE != ClientProfile::Ptr || (1..=360).contains(&slot)
}

/// PTR reports the changed slot; other profiles keep the legacy broadcast value 0.
fn fire_actionbar_slot_changed(state: &mut LuaState, slot: u32) {
    let event_slot = if ACTIVE == ClientProfile::Ptr {
        slot
    } else {
        0
    };
    fire_named_event_state(
        state,
        "ACTIONBAR_SLOT_CHANGED",
        &[Val::Num(f64::from(event_slot))],
    );
}

/// Coalesce PTR cooldown refreshes until the next update tick (R29).
#[cfg(feature = "client-ptr")]
fn queue_actionbar_update_cooldown(state: &mut LuaState) -> LuaResult<()> {
    borrow_state_mut(state)?.actionbar_cooldown_update_pending = true;
    Ok(())
}

#[cfg(not(feature = "client-ptr"))]
fn queue_actionbar_update_cooldown(_state: &mut LuaState) -> LuaResult<()> {
    Ok(())
}

fn refresh_action_ui_buttons(state: &mut LuaState, slot: u32) {
    let button_ids = {
        let Ok(sim) = borrow_state(state) else {
            return;
        };
        sim.action_ui_buttons
            .iter()
            .filter_map(|(button_id, action)| (*action == slot).then_some(*button_id))
            .collect::<Vec<_>>()
    };

    for button_id in button_ids {
        let Ok(button) = frame_ref(state, button_id) else {
            continue;
        };
        let update_action = table_get(state, button, "UpdateAction");
        if matches!(update_action, Val::Function(_)) {
            let _ = call_function_state(state, update_action, &[button, Val::Bool(true)]);
        }
    }
}

fn action_spell_id(state: &mut LuaState, slot: u32) -> Option<u32> {
    borrow_state(state).ok()?.action_bars.get(&slot).copied()
}

fn action_outfit_id(state: &mut LuaState, slot: u32) -> Option<i64> {
    borrow_state(state).ok()?.action_outfits.get(&slot).copied()
}

fn place_cursor_item_in_backpack(state: &mut LuaState) -> LuaResult<u32> {
    let Some(item) = take_cursor_item(state) else {
        return Ok(0);
    };
    let Some(slot) = find_first_free_backpack_slot(state) else {
        return Ok(0);
    };

    store_cursor_item_in_backpack(state, slot, item);
    cursor_model::clear(state)?;
    cursor_model::legacy_changed(state);
    if classic_bag_layout::layout().is_some() {
        classic_bag_slots::publish_slot_change(state, 0, slot)?;
    }
    state.push(Val::Bool(true));
    Ok(1)
}

fn take_cursor_item(state: &mut LuaState) -> Option<sim_inventory::BagItem> {
    let Ok(st) = borrow_state(state) else {
        return None;
    };
    let cursor = st.cursor_item.clone()?;
    let CursorInfo::Item {
        item_id,
        stack_count,
        applied_transmog,
        owned_identity,
        ..
    } = cursor
    else {
        return None;
    };
    Some(sim_inventory::BagItem {
        item_id,
        stack_count,
        hyperlink: None,
        durability: None,
        applied_transmog,
        owned_identity,
    })
}

fn find_first_free_backpack_slot(state: &mut LuaState) -> Option<i32> {
    let Ok(st) = borrow_state(state) else {
        return None;
    };
    (1..=st.inventory().bag_num_slots(0)).find(|slot| !st.bag_items.contains_key(&(0, *slot)))
}

fn store_cursor_item_in_backpack(state: &mut LuaState, slot: i32, item: sim_inventory::BagItem) {
    if let Ok(mut st) = borrow_state_mut(state) {
        crate::c_api::item_upgrade_eligibility::swap_with_cursor(
            &mut st,
            crate::c_api::item_location::ItemSlot::Bag(0, slot),
        );
        st.inventory_mut().insert_new_bag_item((0, slot), item);
    }
}

/// `PickupBagFromSlot(slot)` — alias for `PickupInventoryItem` targeted at
/// the bag container slot range. Shares the same implementation.
fn pickup_bag_from_slot(state: &mut LuaState) -> LuaResult<u32> {
    pickup_inventory_item(state)
}

/// `PickupAction(slot [, ignoreRemoval])` — place the spell/action from the
/// action bar on the cursor. When `ignoreRemoval` is truthy, the source slot
/// stays populated.
fn pickup_action(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = stack_u32(state, 1) else {
        return Ok(0);
    };
    if !action_slot_valid(slot) {
        return Ok(0);
    }
    if ACTIVE == ClientProfile::Ptr
        && crate::lua_api::globals::real::protected_globals::protected_call_refused(
            state,
            "PickupAction",
            true,
        )?
    {
        return Ok(0);
    }
    let ignore_removal = matches!(stack_val(state, 2), Val::Bool(true));
    pickup_action_slot(state, slot, ignore_removal)
}

fn pickup_action_slot(state: &mut LuaState, slot: u32, ignore_removal: bool) -> LuaResult<u32> {
    let Ok(mut st) = borrow_state_mut(state) else {
        return Ok(0);
    };
    let Some(cursor) = action_cursor(&st, slot) else {
        return Ok(0);
    };
    if !ignore_removal {
        crate::c_api::action_macros::clear_slot(&mut st, slot);
    }
    drop(st);
    cursor_model::place_action_bar(state, cursor)?;
    if !ignore_removal {
        fire_actionbar_slot_changed(state, slot);
        refresh_action_ui_buttons(state, slot);
        if ACTIVE == ClientProfile::Ptr {
            queue_actionbar_update_cooldown(state)?;
        }
    }
    if !cursor_model::retail_and_ptr_transitions_modeled() {
        cursor_model::legacy_changed(state);
    }
    Ok(0)
}

fn has_action(state: &mut LuaState) -> LuaResult<u32> {
    let has = stack_u32(state, 1).is_some_and(|slot| {
        action_spell_id(state, slot).is_some()
            || action_outfit_id(state, slot).is_some()
            || borrow_state(state).is_ok_and(|sim| {
                sim.action_macros.contains_key(&slot) || sim.action_collections.contains_key(&slot)
            })
    });
    state.push(Val::Bool(has));
    Ok(1)
}

fn get_action_texture(state: &mut LuaState) -> LuaResult<u32> {
    let slot = stack_u32(state, 1);
    let texture = {
        let sim = borrow_state(state)?;
        slot.and_then(|slot| crate::c_api::c_action_bar::action_texture_path(&sim, slot))
    };
    match texture {
        Some(path) => {
            let path_val = create_string(state, &path);
            state.push(path_val);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn get_action_info(state: &mut LuaState) -> LuaResult<u32> {
    let slot = stack_u32(state, 1);
    if let Some(id) = slot.and_then(|slot| action_flyout_at_slot(state, slot)) {
        push_cursor_kind_id(state, "flyout", id)?;
        state.push(Val::Nil);
        return Ok(3);
    }
    #[cfg(feature = "client-wowforever")]
    if let Some(id) = slot.and_then(|slot| read_macro_cast_spell(state, slot)) {
        push_cursor_kind_id(state, "macro", id)?;
        let subtype = create_string(state, "spell");
        state.push(subtype);
        return Ok(3);
    }
    push_action_info(
        state,
        slot.and_then(|slot| action_cursor_at_slot(state, slot)),
    )
}

// INFERRED: project the spell for a single unconditional /cast command.
#[cfg(feature = "client-wowforever")]
fn read_macro_cast_spell(state: &LuaState, slot: u32) -> Option<u32> {
    let sim = borrow_state(state).ok()?;
    let body = &crate::c_api::action_macros::macro_at_action_slot(&sim, slot)?.body;
    let mut commands = body
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with('/'));
    let (verb, name) = commands.next()?.split_once(char::is_whitespace)?;
    if !verb.eq_ignore_ascii_case("/cast") || commands.next().is_some() {
        return None;
    }
    super::combat_verbs::resolve_spell_id_by_name(state, name.trim())
}

fn action_flyout_at_slot(state: &LuaState, slot: u32) -> Option<u32> {
    borrow_state(state)
        .ok()?
        .action_flyout_ids
        .get(&slot)
        .copied()
}

fn push_action_info(state: &mut LuaState, action: Option<CursorInfo>) -> LuaResult<u32> {
    match action {
        Some(CursorInfo::TransmogOutfit { outfit_id }) => {
            push_cursor_kind_number(state, "outfit", outfit_id as f64)?
        }
        Some(CursorInfo::Macro { macro_index }) => {
            push_cursor_kind_id(state, "macro", macro_index)?
        }
        Some(CursorInfo::Action { spell_id, .. }) => push_cursor_kind_id(state, "spell", spell_id)?,
        Some(CursorInfo::ActionBar { item_id }) => push_cursor_kind_id(state, "item", item_id)?,
        Some(CursorInfo::Mount { mount_id, .. }) => {
            push_cursor_kind_id(state, "summonmount", mount_id)?
        }
        Some(CursorInfo::EquipmentSet { set_id }) => {
            push_cursor_kind_number(state, "equipmentset", f64::from(set_id))?
        }
        Some(CursorInfo::BattlePet { pet_id }) => return push_pet_action_info(state, &pet_id),
        _ => {
            state.push(Val::Nil);
            state.push(Val::Nil);
            2
        }
    };
    state.push(Val::Nil);
    Ok(3)
}

fn push_pet_action_info(state: &mut LuaState, id: &str) -> LuaResult<u32> {
    let kind = create_string(state, "summonpet");
    let id = create_string(state, id);
    state.push(kind);
    state.push(id);
    state.push(Val::Nil);
    Ok(3)
}

/// `PickupMerchantItem(index)` — move a supplied merchant offer to the cursor (R37).
fn pickup_merchant_item(state: &mut LuaState) -> LuaResult<u32> {
    if ACTIVE != ClientProfile::Ptr || cursor_has_owned_item(state)? {
        return pickup_legacy_merchant_item(state);
    }
    let Some(index) = parse_merchant_index(state)? else {
        cursor_model::clear_merchant(state)?;
        return Ok(0);
    };
    if index <= 0 {
        cursor_model::clear_merchant(state)?;
        return Ok(0);
    }
    let item_id = borrow_state(state)?
        .merchant_items
        .get((index - 1) as usize)
        .copied()
        .filter(|item_id| *item_id != 0);
    let Some(item_id) = item_id else {
        cursor_model::clear_merchant(state)?;
        return Ok(0);
    };
    if cursor_has_item_id(state, item_id)? {
        return pickup_legacy_merchant_item(state);
    }
    let cursor = CursorInfo::Item {
        owned_identity: None,
        item_id,
        stack_count: 1,
        origin: CursorItemOrigin::Merchant {
            index: index as u32,
        },
        applied_transmog: None,
    };
    cursor_model::place_merchant(state, cursor)?;
    Ok(0)
}

fn parse_merchant_index(state: &mut LuaState) -> LuaResult<Option<i32>> {
    let Val::Num(number) = stack_val(state, 1) else {
        return Ok(None);
    };
    if !(f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&number) {
        return Err(rilua::runtime_error(format!(
            "integer overflow attempting to store {number:.6}"
        )));
    }
    Ok(Some(number.trunc() as i32))
}

fn cursor_has_owned_item(state: &LuaState) -> LuaResult<bool> {
    Ok(borrow_state(state)?
        .cursor_item
        .as_ref()
        .is_some_and(|cursor| {
            matches!(
                cursor,
                CursorInfo::Item {
                    origin: CursorItemOrigin::Bag { .. } | CursorItemOrigin::Equipped { .. },
                    ..
                }
            )
        }))
}

fn cursor_has_item_id(state: &LuaState, item_id: u32) -> LuaResult<bool> {
    Ok(borrow_state(state)?
        .cursor_item
        .as_ref()
        .is_some_and(|cursor| match cursor {
            CursorInfo::Item { item_id: held, .. } | CursorInfo::ActionBar { item_id: held } => {
                *held == item_id
            }
            _ => false,
        }))
}

/// Keep existing behavior for profiles without R37 evidence and R37 paths
/// whose native results are UNKNOWN.
fn pickup_legacy_merchant_item(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = stack_u32(state, 1) else {
        return Ok(0);
    };
    let cursor = CursorInfo::Item {
        owned_identity: None,
        item_id: 100_000 + index,
        stack_count: 1,
        origin: CursorItemOrigin::Merchant { index },
        applied_transmog: None,
    };
    cursor_model::place(state, cursor)?;
    Ok(0)
}

/// `PutItemInBackpack()` — move a cursor item into the first free backpack
/// slot. Silent no-op for non-item cursors or when the backpack is full.
fn put_item_in_backpack(state: &mut LuaState) -> LuaResult<u32> {
    place_cursor_item_in_backpack(state)
}

/// `PutItemInBag(slot)` — move a cursor item into an equipped bag slot. Slot 0 is
/// the backpack; only the classic clients model the other bag slots.
fn put_item_in_bag(state: &mut LuaState) -> LuaResult<u32> {
    let Some(bag_slot) = stack_i32(state, 1) else {
        return Ok(0);
    };
    if bag_slot == 0 {
        return place_cursor_item_in_backpack(state);
    }
    if classic_bag_layout::layout().is_none() {
        return Ok(0);
    }
    let had_item = classic_bag_slots::put_in_bag_slot(state, bag_slot)?;
    state.push(Val::Bool(had_item));
    Ok(1)
}

/// `DeleteCursorItem()` — clear the cursor. If the cursor was carrying a
/// bag item, it is NOT returned to the bag (deletion semantics).
fn delete_cursor_item(state: &mut LuaState) -> LuaResult<u32> {
    clear_cursor_payload(state)
}

/// `ClearCursor()` — clear any cursor payload and fire `CURSOR_CHANGED`.
fn clear_cursor(state: &mut LuaState) -> LuaResult<u32> {
    if crate::c_api::container_inventory::return_classic_cursor_item(state)? {
        return Ok(0);
    }
    #[cfg(feature = "client-retail")]
    cancel_cursor_payload(state)?;
    #[cfg(not(feature = "client-retail"))]
    clear_cursor_payload(state)?;
    Ok(0)
}

#[cfg(feature = "client-retail")]
pub(crate) fn cancel_cursor_payload(state: &mut LuaState) -> LuaResult<bool> {
    let restored = crate::c_api::container_inventory::return_bag_cursor_to_source(
        &mut *borrow_state_mut(state)?,
    );
    let Ok(bag) = restored else {
        return Ok(false);
    };
    clear_cursor_payload(state)?;
    if let Some(bag) = bag {
        crate::c_api::new_items::publish_bag_receipt(state, bag)?;
    }
    Ok(true)
}

pub(crate) fn clear_cursor_payload(state: &mut LuaState) -> LuaResult<u32> {
    crate::c_api::item_upgrade_eligibility::discard_cursor(&mut *borrow_state_mut(state)?);
    cursor_model::clear(state)?;
    cursor_model::legacy_changed(state);
    Ok(0)
}

/// `CursorHasItem()` — Retail tests native mode 1 only (WM46); other
/// profiles accept any item stack, merchant rows included.
fn cursor_has_item(state: &mut LuaState) -> LuaResult<u32> {
    let has_item = if cursor_model::modeled() {
        cursor_model::current_mode(state)? == cursor_model::MODE_ITEM
    } else {
        borrow_state(state)?
            .cursor_item
            .as_ref()
            .is_some_and(|cursor| matches!(cursor, CursorInfo::Item { .. }))
    };
    state.push(Val::Bool(has_item));
    Ok(1)
}

fn push_mode_test(state: &mut LuaState, mode: u8) -> LuaResult<u32> {
    let matches = cursor_model::current_mode(state)? == mode;
    state.push(Val::Bool(matches));
    Ok(1)
}

/// Retail `CursorHasMoney()`: mode 2 only; guild-bank money fails (WM46).
fn cursor_has_money(state: &mut LuaState) -> LuaResult<u32> {
    push_mode_test(state, cursor_model::MODE_MONEY)
}

/// Retail `CursorHasSpell()`: mode 3 only (WM46).
fn cursor_has_spell(state: &mut LuaState) -> LuaResult<u32> {
    push_mode_test(state, cursor_model::MODE_SPELL)
}

/// Retail `CursorHasMacro()`: mode 7 only (WM46).
fn cursor_has_macro(state: &mut LuaState) -> LuaResult<u32> {
    push_mode_test(state, cursor_model::MODE_MACRO)
}

/// `GetCursorInfo()` — expose the cursor payload in WoW's coarse-grained
/// `(kind, id, ...)` shape. Only the spell/item cases used by the simulator
/// test surface are modeled.
fn get_cursor_info(state: &mut LuaState) -> LuaResult<u32> {
    let cursor = borrow_state(state)?.cursor_item.clone();
    // WM44-A: the empty cursor (mode 0) projects zero values.
    let Some(cursor) = cursor else {
        return Ok(0);
    };
    push_cursor_info(state, cursor)
}

fn push_cursor_info(state: &mut LuaState, cursor: CursorInfo) -> LuaResult<u32> {
    if cursor_model::native_projection_supported(&cursor)
        && let Some(count) = push_native_projection(state, &cursor)?
    {
        return Ok(count);
    }
    push_shared_projection(state, cursor)
}

fn push_shared_projection(state: &mut LuaState, cursor: CursorInfo) -> LuaResult<u32> {
    match cursor {
        CursorInfo::Action { spell_id, .. }
        | CursorInfo::Spell { spell_id }
        | CursorInfo::PetAction { spell_id, .. } => push_cursor_kind_id(state, "spell", spell_id),
        CursorInfo::Talent { talent_id, .. } => push_cursor_kind_id(state, "talent", talent_id),
        CursorInfo::Macro { macro_index } => push_cursor_kind_id(state, "macro", macro_index),
        CursorInfo::Item {
            item_id,
            stack_count,
            ..
        } => push_legacy_item_cursor(state, item_id, stack_count),
        CursorInfo::ActionBar { item_id } => push_item_id_cursor(state, item_id),
        CursorInfo::Money { copper } => push_cursor_kind_number(state, "money", copper as f64),
        // INFERRED cursor kind; native documentation does not specify outfit payloads.
        CursorInfo::TransmogOutfit { outfit_id } => {
            push_cursor_kind_number(state, "transmogoutfit", outfit_id as f64)
        }
        // Retail-only producers, projected above.
        CursorInfo::EquipmentSet { .. } | CursorInfo::Currency { .. } => Ok(0),
        CursorInfo::BattlePet { pet_id } => push_battle_pet_cursor(state, &pet_id),
        CursorInfo::StablePet { slot } => push_cursor_kind_id(state, "pet", slot),
        CursorInfo::Mount {
            mount_id,
            display_index,
            ..
        } => push_mount_cursor(state, mount_id, display_index),
    }
}

/// Retail WM46 projections that differ from the simulator's historical tuples;
/// None leaves the payload to the shared match.
fn push_native_projection(state: &mut LuaState, cursor: &CursorInfo) -> LuaResult<Option<u32>> {
    let count = match *cursor {
        // Mode 5: the stored zero-based row plus one, the Lua index.
        CursorInfo::Item {
            origin: CursorItemOrigin::Merchant { index },
            ..
        } => push_cursor_kind_id(state, "merchant", index)?,
        // Mode 1: ("item", owned item ID, generated link or nil). The cursor
        // carries no owned modifiers, so the link is built from the item ID.
        CursorInfo::Item { item_id, .. } => {
            let link = crate::c_api::item_spell::item_link_for_id(&*borrow_state(state)?, item_id);
            push_cursor_kind_id(state, "item", item_id)?;
            let link = link.map_or(Val::Nil, |link| create_string(state, &link));
            state.push(link);
            3
        }
        // Mode 3, spell content of any producer.
        CursorInfo::Spell { spell_id } | CursorInfo::Action { spell_id, .. } => {
            push_spell_cursor(state, spell_id)?
        }
        CursorInfo::PetAction { packed_action, .. } => {
            push_pet_action_cursor(state, packed_action)?
        }
        // Mode 12: the record's text, INFERRED to be the set name.
        CursorInfo::EquipmentSet { set_id } => push_equipment_set_cursor(state, set_id)?,
        // Mode 13: the metadata integer, INFERRED to be the icon; zero is nil.
        CursorInfo::Currency { currency_id } => push_currency_cursor(state, currency_id)?,
        // Mode 21.
        CursorInfo::TransmogOutfit { outfit_id } => {
            push_cursor_kind_number(state, "outfit", outfit_id as f64)?
        }
        _ => return Ok(None),
    };
    Ok(Some(count))
}

fn push_legacy_item_cursor(state: &mut LuaState, item_id: u32, stack_count: i32) -> LuaResult<u32> {
    push_cursor_kind_id(state, "item", item_id)?;
    // Simulator-authored third result: supplied stack count.
    state.push(Val::Num(stack_count as f64));
    Ok(3)
}

fn push_mount_cursor(state: &mut LuaState, mount_id: u32, display_index: i32) -> LuaResult<u32> {
    let index = if ACTIVE == ClientProfile::Retail {
        borrow_state(state)?
            .world
            .mounts
            .iter()
            .position(|mount| mount.mount_id == mount_id)
            .map_or(0, |index| index + 1) as f64
    } else {
        f64::from(display_index)
    };
    push_cursor_kind_id(state, "mount", mount_id)?;
    state.push(Val::Num(index));
    Ok(3)
}

/// Mode 3: ("spell", book slot, book type, spell ID, override or nil) (WM46,
/// WM56). The main book is searched first; a miss is slot 0 with "spell".
/// Gaps: only a pet-book hit selects "pet", but the simulator's pet book has no
/// slot order, so its search is a miss; overrides are identity-only, so the
/// override is nil; companion classification is not modelled.
fn push_spell_cursor(state: &mut LuaState, spell_id: u32) -> LuaResult<u32> {
    let slot = crate::lua_api::globals::spellbook_data::find_catalogue_slot(
        crate::lua_api::globals::spellbook_data::catalogue_for_lua(state),
        spell_id,
    )
    .map_or(0, |(slot, _)| slot);
    push_cursor_kind_number(state, "spell", f64::from(slot))?;
    let book = create_string(state, "spell");
    state.push(book);
    state.push(Val::Num(f64::from(spell_id)));
    state.push(Val::Nil);
    Ok(5)
}

/// Mode 4: ("petaction", low 24 bits, pet-book slot or nil, override or nil)
/// (WM46, WM56). The unordered pet-book model cannot resolve a slot or override,
/// so category 1 returns 0/nil. PTR categories 6 and 7 also return 0/nil (R29);
/// Retail returns nil/nil for those categories. R88h241 verifies Forever's
/// book-miss result of zero for both pet spells and commands.
fn push_pet_action_cursor(state: &mut LuaState, packed_action: u32) -> LuaResult<u32> {
    const CATEGORY_SPELL: u32 = 1;
    let category = (packed_action >> 24) & 63;
    push_cursor_kind_number(state, "petaction", f64::from(packed_action & 0x00FF_FFFF))?;
    let searches_book = match ACTIVE {
        ClientProfile::WowForever => true,
        ClientProfile::Ptr => matches!(category, CATEGORY_SPELL | 6 | 7),
        _ => category == CATEGORY_SPELL,
    };
    let book = if searches_book {
        Val::Num(0.0)
    } else {
        Val::Nil
    };
    state.push(book);
    state.push(Val::Nil);
    Ok(4)
}

/// Zero values when the set record is missing (WM46).
fn push_equipment_set_cursor(state: &mut LuaState, set_id: i32) -> LuaResult<u32> {
    let name = borrow_state(state)?
        .equipment_manager
        .sets
        .iter()
        .find(|set| set.id == set_id)
        .map(|set| set.name.clone());
    let Some(name) = name else {
        return Ok(0);
    };
    let kind = create_string(state, "equipmentset");
    let name = create_string(state, &name);
    state.push(kind);
    state.push(name);
    Ok(2)
}

/// Zero values when the currency record is missing (WM46).
fn push_currency_cursor(state: &mut LuaState, currency_id: i32) -> LuaResult<u32> {
    let icon = borrow_state(state)?
        .currency_info
        .get(&currency_id)
        .map(|info| info.icon_file_id);
    let Some(icon) = icon else {
        return Ok(0);
    };
    push_cursor_kind_number(state, "currency", f64::from(currency_id))?;
    state.push(match icon {
        0 => Val::Nil,
        icon => Val::Num(f64::from(icon)),
    });
    Ok(3)
}

/// WM44-A mode 6 (ActionBar): `("item", itemID, link)` rebuilt from the ID when item
/// metadata is present, otherwise zero values.
fn push_item_id_cursor(state: &mut LuaState, item_id: u32) -> LuaResult<u32> {
    let link = crate::c_api::item_spell::item_link_for_id(&*borrow_state(state)?, item_id);
    let Some(link) = link else {
        return Ok(0);
    };
    push_cursor_kind_id(state, "item", item_id)?;
    let link = create_string(state, &link);
    state.push(link);
    Ok(3)
}

fn push_cursor_kind_id(state: &mut LuaState, kind: &str, id: u32) -> LuaResult<u32> {
    push_cursor_kind_number(state, kind, id as f64)
}

fn push_cursor_kind_number(state: &mut LuaState, kind: &str, number: f64) -> LuaResult<u32> {
    let kind = create_string(state, kind);
    state.push(kind);
    state.push(Val::Num(number));
    Ok(2)
}

fn action_cursor_at_slot(state: &LuaState, slot: u32) -> Option<CursorInfo> {
    let sim = borrow_state(state).ok()?;
    action_cursor(&sim, slot)
}

pub(crate) fn action_cursor(sim: &SimState, slot: u32) -> Option<CursorInfo> {
    if let Some(action) = sim.action_collections.get(&slot) {
        return Some(action.cursor());
    }
    if let Some(&outfit_id) = sim.action_outfits.get(&slot) {
        Some(CursorInfo::TransmogOutfit { outfit_id })
    } else if let Some(&macro_index) = sim.action_macros.get(&slot) {
        Some(CursorInfo::Macro { macro_index })
    } else {
        sim.action_bars
            .get(&slot)
            .copied()
            .map(|spell_id| CursorInfo::Action { slot, spell_id })
    }
}

fn assign_action_to_slot(sim: &mut SimState, slot: u32, cursor: &CursorInfo) -> LuaResult<bool> {
    match cursor {
        CursorInfo::Macro { macro_index } => {
            crate::c_api::action_macros::assign_macro(sim, slot, *macro_index)?;
        }
        CursorInfo::Action { spell_id, .. }
        | CursorInfo::Spell { spell_id }
        | CursorInfo::PetAction { spell_id, .. } => {
            crate::c_api::action_macros::clear_slot(sim, slot);
            sim.action_bars.insert(slot, *spell_id);
        }
        CursorInfo::Talent { talent_id, .. } => {
            crate::c_api::action_macros::clear_slot(sim, slot);
            sim.action_bars.insert(slot, *talent_id);
        }
        CursorInfo::TransmogOutfit { outfit_id } => {
            crate::c_api::action_macros::clear_slot(sim, slot);
            sim.action_outfits.insert(slot, *outfit_id);
            if *outfit_id == 0 {
                sim.equipped_gear_outfit_action_slots.insert(slot);
            }
        }
        _ => return assign_collection_action(sim, slot, cursor),
    }
    Ok(true)
}

fn assign_collection_action(sim: &mut SimState, slot: u32, cursor: &CursorInfo) -> LuaResult<bool> {
    if !matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        return Ok(false);
    }
    // Camelot's dragonriding tutorial matches the mount ID on summonmount actions.
    #[cfg(feature = "client-wowforever")]
    if let CursorInfo::Mount {
        mount_id, spell_id, ..
    } = cursor
        && !sim.world.dragonriding_mounts.contains(mount_id)
    {
        crate::c_api::action_macros::clear_slot(sim, slot);
        sim.action_bars.insert(slot, *spell_id);
        return Ok(true);
    }
    let Some(action) = collection_action(sim, cursor) else {
        return Ok(false);
    };
    crate::c_api::action_macros::clear_slot(sim, slot);
    sim.action_collections.insert(slot, action);
    Ok(true)
}

fn collection_action(sim: &SimState, cursor: &CursorInfo) -> Option<CollectionAction> {
    match cursor {
        CursorInfo::Mount {
            mount_id, spell_id, ..
        } => Some(CollectionAction::Mount {
            mount_id: *mount_id,
            spell_id: *spell_id,
        }),
        CursorInfo::ActionBar { item_id } if ACTIVE == ClientProfile::WowForever => {
            Some(classify_item_id_action(sim, *item_id))
        }
        // R88h183 (70688): a Retail toy action retains toy identity in the slot.
        CursorInfo::ActionBar { item_id } if ACTIVE == ClientProfile::Retail => {
            match classify_item_id_action(sim, *item_id) {
                action @ CollectionAction::Toy(_) => Some(action),
                _ => None,
            }
        }
        CursorInfo::Item {
            item_id,
            origin: crate::lua_api::state_types::CursorItemOrigin::Bag { .. },
            ..
        } if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) => {
            Some(CollectionAction::Item(*item_id))
        }
        CursorInfo::EquipmentSet { set_id } => equipment_set_action(sim, *set_id),
        CursorInfo::BattlePet { pet_id } => Some(CollectionAction::BattlePet(pet_id.clone())),
        _ => None,
    }
}

fn classify_item_id_action(sim: &SimState, id: u32) -> CollectionAction {
    if sim
        .world
        .toys
        .iter()
        .any(|toy| toy.item_id == id && toy.is_collected)
    {
        CollectionAction::Toy(id)
    } else {
        CollectionAction::Item(id)
    }
}

fn equipment_set_action(sim: &SimState, set_id: i32) -> Option<CollectionAction> {
    sim.equipment_manager
        .sets
        .iter()
        .any(|set| set.id == set_id)
        .then_some(CollectionAction::EquipmentSet(set_id))
}

fn cursor_spell_id(cursor: &CursorInfo) -> Option<u32> {
    match cursor {
        CursorInfo::Action { spell_id, .. }
        | CursorInfo::Spell { spell_id }
        | CursorInfo::PetAction { spell_id, .. } => Some(*spell_id),
        _ => None,
    }
}

fn place_ptr_action(state: &mut LuaState, slot: u32, cursor: CursorInfo) -> LuaResult<()> {
    let displaced = action_cursor_at_slot(state, slot);
    if displaced
        .as_ref()
        .and_then(cursor_spell_id)
        .zip(cursor_spell_id(&cursor))
        .is_some_and(|(target, incoming)| target == incoming)
    {
        cursor_model::clear_action_bar(state)?;
        return Ok(());
    }
    let assigned = {
        let mut sim = borrow_state_mut(state)?;
        assign_action_to_slot(&mut sim, slot, &cursor)?
    };
    if !assigned {
        return Ok(());
    }
    if let Some(displaced) = displaced {
        cursor_model::replace_action_bar_cursor(state, displaced)?;
    } else {
        cursor_model::clear_action_bar(state)?;
    }
    fire_actionbar_slot_changed(state, slot);
    refresh_action_ui_buttons(state, slot);
    queue_actionbar_update_cooldown(state)
}

/// `PlaceAction(slot)` — place a held action on an action-bar slot.
/// PTR swaps an occupied target onto the cursor (R29).
fn place_action(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = stack_u32(state, 1) else {
        return Ok(0);
    };
    if !action_slot_valid(slot) {
        return Ok(0);
    }
    if reject_ptr_place_action(state)? {
        return Ok(0);
    }
    let cursor = match borrow_state(state) {
        Ok(sim) => sim.cursor_item.clone(),
        Err(_) => None,
    };
    let Some(cursor) = cursor else {
        return Ok(0);
    };
    if ACTIVE == ClientProfile::Ptr {
        place_ptr_action(state, slot, cursor)?;
        return Ok(0);
    }
    if !assign_legacy_action(state, slot, &cursor)? {
        return Ok(0);
    }
    cursor_model::clear(state)?;
    fire_actionbar_slot_changed(state, slot);
    refresh_action_ui_buttons(state, slot);
    cursor_model::legacy_changed(state);
    Ok(0)
}

fn reject_ptr_place_action(state: &mut LuaState) -> LuaResult<bool> {
    let refused = ACTIVE == ClientProfile::Ptr
        && crate::lua_api::globals::real::protected_globals::protected_call_refused(
            state,
            "PlaceAction",
            true,
        )?;
    if refused {
        cursor_model::clear_action_bar(state)?;
    }
    Ok(refused)
}

fn assign_legacy_action(state: &mut LuaState, slot: u32, cursor: &CursorInfo) -> LuaResult<bool> {
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    if let CursorInfo::Item {
        origin:
            crate::lua_api::state_types::CursorItemOrigin::Bag {
                bag,
                slot: bag_slot,
            },
        ..
    } = cursor
        && !crate::c_api::container_inventory::restore_cursor_to_empty_bag_slot(
            state, *bag, *bag_slot,
        )?
    {
        return Ok(false);
    }
    let Ok(mut sim) = borrow_state_mut(state) else {
        return Ok(false);
    };
    assign_action_to_slot(&mut sim, slot, cursor)
}

/// `PickupPlayerMoney(amount)` — move `amount` copper from `player.money`
/// onto the cursor as a `Money` payload, replacing whatever was there. If
/// the player doesn't have enough money the call is a silent no-op (matches
/// the live client, which clamps below the available balance).
fn pickup_player_money(state: &mut LuaState) -> LuaResult<u32> {
    let Some(amount) = stack_i32(state, 1).and_then(|n| u64::try_from(n).ok()) else {
        return Ok(0);
    };
    if amount == 0 {
        return Ok(0);
    }
    let mut st = match borrow_state_mut(state) {
        Ok(s) => s,
        Err(_) => return Ok(0),
    };
    let available = u64::try_from(st.player.money.max(0)).unwrap_or(0);
    if amount > available {
        return Ok(0);
    }
    st.player.money -= amount as i64;
    drop(st);
    cursor_model::place(state, CursorInfo::Money { copper: amount })?;
    cursor_model::legacy_changed(state);
    fire_named_event_state(state, "PLAYER_MONEY", &[]);
    Ok(0)
}

/// `DropCursorMoney()` — return any money currently on the cursor back to
/// the player and clear the cursor. Other cursor payloads are left intact
/// (matches the live client, which only acts on money).
fn drop_cursor_money(state: &mut LuaState) -> LuaResult<u32> {
    let mut st = match borrow_state_mut(state) {
        Ok(s) => s,
        Err(_) => return Ok(0),
    };
    let Some(CursorInfo::Money { copper }) = st.cursor_item.clone() else {
        return Ok(0);
    };
    st.player.money += copper as i64;
    drop(st);
    cursor_model::clear(state)?;
    cursor_model::legacy_changed(state);
    fire_named_event_state(state, "PLAYER_MONEY", &[]);
    Ok(0)
}

/// `GetCursorMoney()` — copper currently held on the cursor (0 when the
/// cursor is empty or carrying a non-money payload).
fn get_cursor_money(state: &mut LuaState) -> LuaResult<u32> {
    let copper = match borrow_state(state)?.cursor_item {
        Some(CursorInfo::Money { copper }) => copper,
        _ => 0,
    };
    state.push(Val::Num(copper as f64));
    Ok(1)
}

/// Install in the global table. Exposed for tests that want to bypass the
/// full `register_globals` chain.
fn register_cursor_payload_queries(lua: &mut rilua::Lua) -> crate::Result<()> {
    // Forever 70707 GameCursorDocumentation.lua:35,44.
    if cursor_model::modeled()
        || crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever
    {
        LuaApiMut::register_function(lua, "CursorHasMoney", cursor_has_money)?;
        LuaApiMut::register_function(lua, "CursorHasSpell", cursor_has_spell)?;
    }
    Ok(())
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    register_inventory_transfers(lua)?;
    register_cursor_verbs(lua)
}

fn register_inventory_transfers(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "PickupContainerItem", pickup_container_item)?;
    if crate::client_profile::ACTIVE.has_legacy_item_globals() {
        LuaApiMut::register_function(lua, "SplitContainerItem", split_container_item)?;
    }
    LuaApiMut::register_function(lua, "UseContainerItem", use_container_item)?;
    LuaApiMut::register_function(lua, "PickupInventoryItem", pickup_inventory_item)?;
    LuaApiMut::register_function(lua, "PickupBagFromSlot", pickup_bag_from_slot)?;
    LuaApiMut::register_function(lua, "PickupAction", pickup_action)?;
    LuaApiMut::register_function(lua, "HasAction", has_action)?;
    LuaApiMut::register_function(lua, "GetActionTexture", get_action_texture)?;
    LuaApiMut::register_function(lua, "GetActionInfo", get_action_info)?;
    LuaApiMut::register_function(lua, "PickupMerchantItem", pickup_merchant_item)?;
    LuaApiMut::register_function(lua, "PutItemInBackpack", put_item_in_backpack)?;
    LuaApiMut::register_function(lua, "PutItemInBag", put_item_in_bag)?;
    LuaApiMut::register_function(lua, "EquipCursorItem", equip_cursor_item)?;
    register_auto_equip(lua)
}

fn register_auto_equip(lua: &mut rilua::Lua) -> crate::Result<()> {
    // Retail and Forever PlayerScriptDocumentation.lua:38.
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
    ) {
        LuaApiMut::register_function(
            lua,
            "AutoEquipCursorItem",
            crate::c_api::container_inventory::auto_equip_cursor_item,
        )?;
    }
    Ok(())
}

fn register_cursor_verbs(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "DeleteCursorItem", delete_cursor_item)?;
    LuaApiMut::register_function(lua, "ClearCursor", clear_cursor)?;
    LuaApiMut::register_function(lua, "GetCursorInfo", get_cursor_info)?;
    LuaApiMut::register_function(lua, "CursorHasItem", cursor_has_item)?;
    register_cursor_payload_queries(lua)?;
    if crate::lua_api::globals::real::macro_getters::USE_MODELED_MACRO_GETTERS {
        LuaApiMut::register_function(lua, "CursorHasMacro", cursor_has_macro)?;
    }
    LuaApiMut::register_function(lua, "PlaceAction", place_action)?;
    LuaApiMut::register_function(
        lua,
        "UseInventoryItem",
        crate::c_api::container_inventory::use_inventory_item,
    )?;
    LuaApiMut::register_function(lua, "PickupPlayerMoney", pickup_player_money)?;
    LuaApiMut::register_function(lua, "DropCursorMoney", drop_cursor_money)?;
    LuaApiMut::register_function(lua, "GetCursorMoney", get_cursor_money)?;
    Ok(())
}

// Blizzard_PetCollection.xml:592-600 reads the kind and GUID from the cursor.
fn push_battle_pet_cursor(state: &mut LuaState, pet_id: &str) -> LuaResult<u32> {
    let kind = create_string(state, "battlepet");
    let id = create_string(state, pet_id);
    state.push(kind);
    state.push(id);
    Ok(2)
}
