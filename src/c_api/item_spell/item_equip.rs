//! Owned-item state for Retail equip requests (WM44-B, WM57).

pub(crate) mod dialogs;
mod settle;
pub(crate) use settle::missing_requirement;
pub(crate) use settle::{dual_wield, takes_both_hands};

use std::collections::{HashMap, HashSet};

use crate::c_api::container_purchase::PurchaseRecord;
use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_overlay::owned_context::OwnedItemContext;
use crate::c_api::item_spell::cursor_slot_compatibility::equipment_slots;
use crate::lua_api::globals::missing_surface::professions::primary_profession_skill_lines;
use crate::lua_api::globals::real::protected_globals::refused_inside;
use crate::lua_api::state::{CursorInfo, SimState};

/// Native flags and locally retained lock reasons for a single owned item.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OwnedItemEquipInputs {
    pub native_flags: u32,
    pub lock_reasons: u32,
    pub bound_marker: u8,
    /// Whether any supplied enchantment record has the binding flag.
    pub binding_enchantment: bool,
    pub owned_data_flags: u32,
    pub species_flags: u32,
    /// Native refund timer value before the 7200-second comparison.
    pub refund_timer_delta: Option<i64>,
    pub refund_flags: u32,
    /// Native trade timer value before the 14400-second comparison.
    pub trade_timer_delta: Option<i64>,
    pub trade_flags: u32,
    pub confirmation_eligible: Option<bool>,
    pub account_conversion: bool,
    pub use_prompts: UsePromptInputs,
}

/// Supplied outcomes of the item-use prompt predicates (WM68). Binding and refund
/// also follow from the item (clean room answer 164). The dispatcher tests them in
/// field order.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UsePromptInputs {
    pub bind: bool,
    pub before_use: bool,
    pub no_refund: bool,
    pub end_bound_tradeable: bool,
}

/// An accepted equip request, recorded before the item moves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EquipRequest {
    pub identity: u64,
    pub item_id: u32,
    pub source: EquipSource,
    pub destination: Option<i32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EquipSource {
    Bag(i32, i32),
    Equipment(i32),
}

impl From<ItemSlot> for EquipSource {
    fn from(slot: ItemSlot) -> Self {
        match slot {
            ItemSlot::Bag(bag, index) => Self::Bag(bag, index),
            ItemSlot::Equipment(index) => Self::Equipment(index),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EquipConfirmation {
    Refundable,
    Tradeable,
    Bind,
    AccountConversion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PendingEquip {
    pub identity: u64,
    pub item_id: u32,
    pub source: EquipSource,
    pub destination: Option<i32>,
    pub confirmation: EquipConfirmation,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct StagedEquip {
    pub identity: u64,
    pub item_id: u32,
    pub source: ItemSlot,
}

#[derive(Debug)]
pub struct ItemEquipState {
    next_identity: u64,
    pub inputs: HashMap<u64, OwnedItemEquipInputs>,
    pub requests: Vec<EquipRequest>,
    /// Owned identities submitted for conversion, independently of equip requests.
    pub conversion_requests: Vec<u64>,
    pub pending_confirmation: Option<PendingEquip>,
    pub confirmations: Vec<Option<PendingEquip>>,
    pub(crate) staged: Option<StagedEquip>,
    /// The place and the count of each item that kept its pickup lock after the cursor was
    /// cleared, by identity.
    left_over_locks: HashMap<u64, (ItemSlot, i32)>,
    /// The used charges of each item that is not full, by identity.
    used_charges: HashMap<u64, u32>,
    /// The items that were bound by equipping them, by identity. See `item_bound.rs`.
    bound: HashSet<u64>,
    /// UI initialization enables pickup control (WM57 Q7).
    pub pickup_control_enabled: bool,
    /// Native enable marker for two-handed weapons in the off hand (WM67).
    /// Its upstream meaning is UNKNOWN; best-guess default is clear.
    pub offhand_two_hand_marker: bool,
}

impl Default for ItemEquipState {
    fn default() -> Self {
        Self {
            next_identity: 0,
            inputs: HashMap::new(),
            requests: Vec::new(),
            conversion_requests: Vec::new(),
            pending_confirmation: None,
            confirmations: Vec::new(),
            staged: None,
            left_over_locks: HashMap::new(),
            used_charges: HashMap::new(),
            bound: HashSet::new(),
            pickup_control_enabled: true,
            offhand_two_hand_marker: false,
        }
    }
}

const NATIVE_LOCK_FLAG: u32 = 2048;
/// Ammunition goes into no slot that the model has.
const PROJECTILE_CLASS: u8 = 6;
pub(crate) const EQUIP_REQUEST_REASON: u32 = 1;
/// VERIFIED (clean room 269, Retail 70688): a pickup and a pending item have one lock reason. The
/// lock of a held item comes from the cursor, so this bit is the reason after the cursor clear.
/// INFERRED (simulator representation): the bit is not a native reason value.
pub(crate) const PICKUP_LOCK_REASON: u32 = 2;

impl ItemEquipState {
    pub fn is_locked(&self, identity: Option<u64>) -> bool {
        identity
            .and_then(|id| self.inputs.get(&id))
            .is_some_and(owned_item_is_locked)
    }

    pub(crate) fn used_charges(&self, identity: Option<u64>) -> u32 {
        let used = identity.and_then(|id| self.used_charges.get(&id));
        used.copied().unwrap_or_default()
    }

    pub(super) fn use_charge(&mut self, identity: u64) {
        *self.used_charges.entry(identity).or_default() += 1;
    }

    /// A split part has the charges of its stack: the client has one value for each stack (VERIFIED,
    /// clean room answer 309, E). The part needs an identity only for used charges.
    fn keep_used_charges(&mut self, identity: u64, used: u32) {
        self.used_charges.insert(identity, used);
        self.next_identity = identity;
    }

    pub(super) fn refill_charges(&mut self, identity: u64) {
        self.used_charges.remove(&identity);
    }

    pub(super) fn bind(&mut self, identity: u64) {
        self.bound.insert(identity);
    }

    pub(super) fn was_bound(&self, identity: Option<u64>) -> bool {
        identity.is_some_and(|id| self.bound.contains(&id))
    }
}

/// The records of an identity that keep two stacks apart. INFERRED: the server decides this.
#[derive(Default, PartialEq)]
pub(crate) struct MergeRecords {
    inputs: OwnedItemEquipInputs,
    context: OwnedItemContext,
    refund: Option<PurchaseRecord>,
    battle_pay: bool,
    /// Our choice: stacks with different charges do not join. The rule of the server is UNKNOWN.
    used_charges: u32,
    bound: bool,
}

/// An identity without a record equals no identity. A lock is not a record.
pub(crate) fn merge_records(sim: &SimState, identity: Option<u64>) -> MergeRecords {
    let Some(id) = identity else {
        return MergeRecords::default();
    };
    let mut inputs = sim.item_equip.inputs.get(&id).cloned().unwrap_or_default();
    inputs.lock_reasons = 0;
    inputs.native_flags &= !NATIVE_LOCK_FLAG;
    MergeRecords {
        inputs,
        context: sim.owned_item_context.get(&id).cloned().unwrap_or_default(),
        refund: sim.purchase_inputs.records.get(&id).cloned(),
        battle_pay: sim.purchase_inputs.battle_pay.contains(&id),
        used_charges: sim.item_equip.used_charges(identity),
        bound: sim.item_equip.was_bound(identity),
    }
}

/// The stack of this identity went into another stack or was used up: its records and locks go too.
pub(crate) fn forget_stack(sim: &mut SimState, identity: Option<u64>) {
    let Some(id) = identity else {
        return;
    };
    sim.item_equip.inputs.remove(&id);
    sim.item_equip.refill_charges(id);
    sim.item_equip.bound.remove(&id);
    sim.owned_item_context.remove(&id);
    sim.purchase_inputs.records.remove(&id);
    sim.purchase_inputs.battle_pay.remove(&id);
}

fn owned_item_is_locked(item: &OwnedItemEquipInputs) -> bool {
    item.native_flags & NATIVE_LOCK_FLAG != 0 || item.lock_reasons != 0
}

pub(crate) fn identity_at(sim: &SimState, slot: ItemSlot) -> Option<u64> {
    match slot {
        ItemSlot::Bag(bag, index) => sim.bag_items.get(&(bag, index))?.owned_identity,
        ItemSlot::Equipment(index) => {
            let equipped = sim.player.equipped_items.get(&index);
            equipped.and_then(|item| item.owned_identity).or_else(|| {
                sim.bag_info
                    .values()
                    .find(|bag| {
                        bag.inventory_slot == Some(index)
                            && bag.item_id.is_some()
                            && equipped.is_none_or(|item| bag.item_id == Some(item.item_id))
                    })
                    .and_then(|bag| bag.owned_identity)
            })
        }
    }
}

/// Assign a session-local identity without reusing an explicitly supplied one.
pub(crate) fn ensure_identity(sim: &mut SimState, slot: ItemSlot) -> Option<u64> {
    if let Some(id) = identity_at(sim, slot) {
        write_identity(sim, slot, id)?;
        return Some(id);
    }
    let id = allocate_identity(sim)?;
    write_identity(sim, slot, id)?;
    sim.item_equip.next_identity = id;
    Some(id)
}

/// The identity of a part that leaves the stack of `source`.
pub(crate) fn split_part_identity(sim: &mut SimState, source: Option<u64>) -> Option<u64> {
    let used = sim.item_equip.used_charges(source);
    if used == 0 {
        return None;
    }
    let part = allocate_identity(sim)?;
    sim.item_equip.keep_used_charges(part, used);
    Some(part)
}

fn allocate_identity(sim: &SimState) -> Option<u64> {
    let cursor_id = match sim.cursor_item.as_ref() {
        Some(CursorInfo::Item { owned_identity, .. }) => *owned_identity,
        _ => None,
    };
    let greatest = [
        sim.bag_items
            .values()
            .filter_map(|item| item.owned_identity)
            .max(),
        sim.player
            .equipped_items
            .values()
            .filter_map(|item| item.owned_identity)
            .max(),
        sim.bag_info
            .values()
            .filter_map(|bag| bag.owned_identity)
            .max(),
        sim.item_equip.inputs.keys().copied().max(),
        cursor_id,
        Some(sim.item_equip.next_identity),
    ]
    .into_iter()
    .flatten()
    .max()?;
    greatest.checked_add(1)
}

pub(crate) fn set_lock_reason(
    sim: &mut SimState,
    slot: ItemSlot,
    identity: u64,
    reason: u32,
    locked: bool,
) -> bool {
    let was_locked = is_locked_at(sim, slot) || identity_is_locked(sim, identity);
    let input = sim.item_equip.inputs.entry(identity).or_default();
    if locked {
        input.lock_reasons |= reason;
    } else {
        input.lock_reasons &= !reason;
    }
    let is_locked = is_locked_at(sim, slot) || identity_is_locked(sim, identity);
    was_locked != is_locked
}

/// The item is attached to the outgoing letter and stays locked in its bag slot.
pub(crate) fn is_selected_for_mail(sim: &SimState, slot: ItemSlot) -> bool {
    use crate::lua_api::globals::mail_verbs::MAIL_SELECTION_LOCK;
    identity_at(sim, slot)
        .and_then(|identity| sim.item_equip.inputs.get(&identity))
        .is_some_and(|input| input.lock_reasons & MAIL_SELECTION_LOCK != 0)
}

fn identity_is_locked(sim: &SimState, identity: u64) -> bool {
    sim.item_equip
        .inputs
        .get(&identity)
        .is_some_and(owned_item_is_locked)
}

fn write_identity(sim: &mut SimState, slot: ItemSlot, id: u64) -> Option<()> {
    match slot {
        ItemSlot::Bag(bag, index) => {
            sim.bag_items.get_mut(&(bag, index))?.owned_identity = Some(id);
        }
        ItemSlot::Equipment(index) => {
            let item_id = if let Some(item) = sim.player.equipped_items.get_mut(&index) {
                item.owned_identity = Some(id);
                Some(item.item_id)
            } else {
                None
            };
            if let Some(bag) = sim.bag_info.values_mut().find(|bag| {
                bag.inventory_slot == Some(index)
                    && bag.item_id.is_some()
                    && item_id.is_none_or(|item| bag.item_id == Some(item))
            }) {
                bag.owned_identity = Some(id);
            } else if item_id.is_none() {
                return None;
            }
        }
    }
    Some(())
}

// INFERRED: comparison descriptors must identify a particular owned copy.
// This is a simulator token over the existing identity, not native GUID grammar.
pub(crate) fn owned_tooltip_guid(identity: u64) -> String {
    format!("Item-Owned-{identity}")
}

pub(crate) fn parse_owned_tooltip_guid(guid: &str) -> Option<u64> {
    let identity = guid.strip_prefix("Item-Owned-")?.parse().ok()?;
    (owned_tooltip_guid(identity) == guid).then_some(identity)
}

/// Resolve the current location of a simulator-owned identity.
pub(crate) fn find_identity_slot(sim: &SimState, identity: u64) -> Option<ItemSlot> {
    sim.bag_items
        .iter()
        .find_map(|(&(bag, slot), item)| {
            (item.owned_identity == Some(identity)).then_some(ItemSlot::Bag(bag, slot))
        })
        .or_else(|| {
            sim.player.equipped_items.iter().find_map(|(&slot, item)| {
                (item.owned_identity == Some(identity)).then_some(ItemSlot::Equipment(slot))
            })
        })
        .or_else(|| {
            sim.bag_info.values().find_map(|bag| {
                let slot = ItemSlot::Equipment(bag.inventory_slot?);
                (bag.owned_identity == Some(identity) && slot.item_id(sim) == bag.item_id)
                    .then_some(slot)
            })
        })
}

/// ITEM_LOCK_CHANGED and its pair name a bag slot or an equipment slot.
fn lock_event_args(slot: ItemSlot) -> [rilua::Val; 2] {
    use rilua::Val;
    match slot {
        ItemSlot::Bag(bag, index) => [Val::Num(f64::from(bag)), Val::Num(f64::from(index))],
        ItemSlot::Equipment(index) => [Val::Num(f64::from(index)), Val::Nil],
    }
}

/// Publish an effective lock transition for a resolved item location.
pub(crate) fn dispatch_lock_transition(
    state: &mut rilua::vm::state::LuaState,
    slot: ItemSlot,
    locked: bool,
) -> rilua::LuaResult<()> {
    let args = lock_event_args(slot);
    let dispatch = crate::lua_api::globals::state_backed_queries::dispatch_event_now;
    dispatch(state, "ITEM_LOCK_CHANGED", &args)?;
    // The 12340 interface code registers ITEM_UNLOCKED (EquipmentManager.lua:47, 67) and has no
    // ITEM_LOCKED. Whether that client fires ITEM_LOCKED is UNKNOWN.
    if locked && crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        return Ok(());
    }
    dispatch(
        state,
        if locked {
            "ITEM_LOCKED"
        } else {
            "ITEM_UNLOCKED"
        },
        &args,
    )
}

/// Remove the equip reason when a staged cursor is restored.
pub(crate) fn restore_staged_lock(sim: &mut SimState) -> Option<ItemSlot> {
    let staged = sim.item_equip.staged.take()?;
    let slot = find_identity_slot(sim, staged.identity)?;
    let was_locked = is_locked_at(sim, slot);
    if let Some(item) = sim.item_equip.inputs.get_mut(&staged.identity) {
        item.lock_reasons &= !EQUIP_REQUEST_REASON;
    }
    (was_locked && !is_locked_at(sim, slot)).then_some(slot)
}

/// VERIFIED (clean room 270, Retail 70688): the return to life removes the pickup reason from all
/// carried and worn items.
pub(crate) fn release_pickup_locks(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<()> {
    let unlocked = clear_pickup_reasons(&mut *crate::lua_api::methods::borrow_state_mut(state)?);
    for slot in unlocked {
        dispatch_lock_transition(state, slot, false)?;
    }
    Ok(())
}

/// Keeps the pickup lock of the item in `slot` after the cursor lets go of it.
pub(crate) fn keep_pickup_lock(sim: &mut SimState, slot: ItemSlot) {
    let Some(identity) = ensure_identity(sim, slot) else {
        return;
    };
    set_lock_reason(sim, slot, identity, PICKUP_LOCK_REASON, true);
    let place = (slot, count_at(sim, slot));
    sim.item_equip.left_over_locks.insert(identity, place);
}

fn count_at(sim: &SimState, slot: ItemSlot) -> i32 {
    match slot {
        ItemSlot::Bag(bag, index) => sim
            .bag_items
            .get(&(bag, index))
            .map_or(0, |item| item.stack_count),
        ItemSlot::Equipment(_) => 1,
    }
}

/// VERIFIED (clean room 270, Retail 70688): an update of the slot of the item removes the pickup
/// reason. INFERRED: an update of its stack count also does. The model sees a slot update only
/// as a new place or a new count of the item.
pub(crate) fn release_changed_left_over_locks(
    state: &mut rilua::vm::state::LuaState,
) -> rilua::LuaResult<()> {
    let unlocked = {
        let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
        clear_changed_left_over_locks(&mut sim)
    };
    for slot in unlocked {
        dispatch_lock_transition(state, slot, false)?;
    }
    Ok(())
}

fn clear_changed_left_over_locks(sim: &mut SimState) -> Vec<ItemSlot> {
    let mut unlocked = Vec::new();
    let mut left_over: Vec<_> = std::mem::take(&mut sim.item_equip.left_over_locks)
        .into_iter()
        .collect();
    left_over.sort_unstable_by_key(|&(identity, _)| identity);
    for (identity, place) in left_over {
        let slot = find_identity_slot(sim, identity);
        if slot.map(|slot| (slot, count_at(sim, slot))) == Some(place) {
            sim.item_equip.left_over_locks.insert(identity, place);
        } else if let Some(slot) = slot
            && set_lock_reason(sim, slot, identity, PICKUP_LOCK_REASON, false)
        {
            unlocked.push(slot);
        }
    }
    unlocked
}

/// The slots that have no lock now. INFERRED: the order of the items.
fn clear_pickup_reasons(sim: &mut SimState) -> Vec<ItemSlot> {
    let has_reason = |item: &OwnedItemEquipInputs| item.lock_reasons & PICKUP_LOCK_REASON != 0;
    let mut identities: Vec<u64> = sim
        .item_equip
        .inputs
        .iter()
        .filter_map(|(&identity, item)| has_reason(item).then_some(identity))
        .collect();
    identities.sort_unstable();
    identities
        .into_iter()
        .filter_map(|identity| {
            let slot = find_identity_slot(sim, identity).filter(|&slot| is_with_player(slot))?;
            set_lock_reason(sim, slot, identity, PICKUP_LOCK_REASON, false).then_some(slot)
        })
        .collect()
}

fn is_with_player(slot: ItemSlot) -> bool {
    match slot {
        ItemSlot::Bag(bag, _) => sim_inventory::CARRIED_BAG_IDS.contains(&bag),
        ItemSlot::Equipment(_) => true,
    }
}

/// Effective item lock: identity-owned reasons, the keystone and the cursor.
pub(crate) fn is_locked_at(sim: &SimState, slot: ItemSlot) -> bool {
    if slot.item_id(sim).is_none() {
        return false;
    }
    let keystone_slot = match slot {
        ItemSlot::Bag(bag, index) => {
            crate::c_api::c_challenge_mode::KeystoneLocation::Bag(bag, index)
        }
        ItemSlot::Equipment(index) => {
            crate::c_api::c_challenge_mode::KeystoneLocation::Equipment(index)
        }
    };
    sim.keystone.is_locked(keystone_slot)
        || sim.item_equip.is_locked(identity_at(sim, slot))
        || is_selected_for_mail(sim, slot)
        || crate::c_api::cursor_hold::locks(sim, slot)
}

pub(super) fn is_locked(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
    let location = crate::lua_bridge::stack_val(state, 1);
    let location = rilua::table_security::unwrap_secret(state, location)?;
    let slot = crate::c_api::item_location::read_numeric_item_slot(state, location)
        .ok_or_else(|| rilua::runtime_error("C_Item.IsLocked: expected item location"))?;
    let locked = is_locked_at(&*crate::lua_api::methods::borrow_state(state)?, slot);
    state.push(rilua::Val::Bool(locked));
    Ok(1)
}

/// Selector 14 searches the backpack and carried bags first. Selector 0 then
/// admits player root slots 0–29 (WM57).
fn find_owned_item(sim: &SimState, item_id: u32) -> Option<ItemSlot> {
    find_carried_item(sim, item_id).or_else(|| find_root_item(sim, item_id))
}

fn equipped_bag_matches(sim: &SimState, bag: i32, item_id: u32) -> Option<ItemSlot> {
    if bag == 0 {
        return None;
    }
    let info = sim.bag_info.get(&bag)?;
    if info.item_id != Some(item_id) {
        return None;
    }
    let slot = info.inventory_slot.map(ItemSlot::Equipment)?;
    (slot.item_id(sim) == Some(item_id)).then_some(slot)
}

/// Backpack and carried bags in order; each bag precedes its contents.
pub(super) fn find_carried_item(sim: &SimState, item_id: u32) -> Option<ItemSlot> {
    for bag in sim_inventory::CARRIED_BAG_IDS {
        if let Some(slot) = equipped_bag_matches(sim, bag, item_id) {
            return Some(slot);
        }
        let found = sim
            .bag_items
            .iter()
            .filter_map(|(&(bag_id, slot), item)| {
                (bag_id == bag
                    && slot > 0
                    && slot <= sim.inventory().bag_num_slots(bag)
                    && item.item_id == item_id
                    && item.stack_count > 0)
                    .then_some(slot)
            })
            .min();
        if let Some(slot) = found {
            return Some(ItemSlot::Bag(bag, slot));
        }
    }
    None
}

/// Player root slots in increasing order.
pub(super) fn find_root_item(sim: &SimState, item_id: u32) -> Option<ItemSlot> {
    sim.player
        .equipped_items
        .iter()
        .filter_map(|(&slot, item)| {
            ((1..=30).contains(&slot) && item.item_id == item_id).then_some(slot)
        })
        .min()
        .map(ItemSlot::Equipment)
}

fn read_destination(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<Option<i32>> {
    let value =
        rilua::table_security::unwrap_secret(state, crate::lua_bridge::stack_val(state, 2))?;
    if value.is_nil() {
        return Ok(None);
    }
    // `/equipslot` gives the slot as text.
    match crate::c_api::item_location::location_number(state, value) {
        Some(number) if number.is_finite() => {
            let slot = (number - 1.0).trunc();
            if (0.0..=18.0).contains(&slot) {
                Ok(Some(slot as i32 + 1))
            } else {
                Err(rilua::runtime_error(
                    "C_Item.EquipItemByName: Invalid inventory dstSlot",
                ))
            }
        }
        _ => Err(rilua::runtime_error(
            "C_Item.EquipItemByName: expected destination slot",
        )),
    }
}

fn cursor_for_item(sim: &SimState, staged: StagedEquip) -> Option<CursorInfo> {
    let (stack_count, applied_transmog) = match staged.source {
        ItemSlot::Bag(bag, slot) => {
            let item = sim.bag_items.get(&(bag, slot))?;
            (item.stack_count, item.applied_transmog)
        }
        ItemSlot::Equipment(slot) => (
            1,
            sim.player
                .equipped_items
                .get(&slot)
                .and_then(|item| item.applied_transmog),
        ),
    };
    Some(CursorInfo::Item {
        owned_identity: Some(staged.identity),
        item_id: staged.item_id,
        stack_count,
        origin: staged.source.cursor_origin(),
        applied_transmog,
    })
}

fn stage_item(state: &mut rilua::vm::state::LuaState, staged: StagedEquip) -> rilua::LuaResult<()> {
    use crate::lua_api::globals::real::cursor_model;
    use crate::lua_api::methods::borrow_state;
    if !crate::c_api::cursor_return::return_then(state, cursor_model::clear)? {
        return Ok(());
    }
    let cursor = {
        let sim = borrow_state(state)?;
        if staged.source.item_id(&sim) != Some(staged.item_id)
            || identity_at(&sim, staged.source) != Some(staged.identity)
        {
            return Ok(());
        }
        cursor_for_item(&sim, staged)
    };
    if let Some(cursor) = cursor {
        cursor_model::place_after_clear(state, cursor, Some(staged))?;
    }
    Ok(())
}

fn lock_request_item(
    state: &mut rilua::vm::state::LuaState,
    identity: u64,
) -> rilua::LuaResult<bool> {
    let transition = {
        let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
        let Some(slot) = find_identity_slot(&sim, identity) else {
            return Ok(false);
        };
        let was_locked = is_locked_at(&sim, slot);
        sim.item_equip
            .inputs
            .entry(identity)
            .or_default()
            .lock_reasons |= EQUIP_REQUEST_REASON;
        (!was_locked && is_locked_at(&sim, slot)).then_some(slot)
    };
    if let Some(slot) = transition {
        dispatch_lock_transition(state, slot, true)?;
    }
    Ok(true)
}

fn confirmation_for_item(inputs: &OwnedItemEquipInputs, bonding: u8) -> Option<EquipConfirmation> {
    let tradeable = is_tradeable_bound_item(inputs);
    if bonding != 2 && !tradeable {
        return None;
    }
    // INFERRED: without a supplied answer, an item that is not yet bound asks.
    let eligible = inputs
        .confirmation_eligible
        .unwrap_or(inputs.bound_marker == 0);
    eligible.then_some(if tradeable {
        EquipConfirmation::Tradeable
    } else {
        EquipConfirmation::Bind
    })
}

pub(crate) fn is_tradeable_bound_item(inputs: &OwnedItemEquipInputs) -> bool {
    const BINDING_ENCHANT_EXCLUDED: u32 = 8192;
    const SPECIES_BOUND: u32 = 16;
    let binding_enchantment =
        inputs.binding_enchantment && inputs.owned_data_flags & BINDING_ENCHANT_EXCLUDED == 0;
    let bound = inputs.bound_marker == 1 || inputs.species_flags & SPECIES_BOUND != 0;
    bound
        && !binding_enchantment
        && inputs.trade_flags & 256 != 0
        && inputs
            .trade_timer_delta
            .is_some_and(|delta| delta.saturating_add(14400) > 0)
}

pub(crate) fn is_refundable(inputs: &OwnedItemEquipInputs) -> bool {
    inputs.refund_flags & 1 == 0
        && inputs
            .refund_timer_delta
            .is_some_and(|delta| delta.saturating_add(7200) > 0)
}

fn confirmation_for_staged(sim: &SimState, staged: StagedEquip) -> Option<EquipConfirmation> {
    let default_inputs = OwnedItemEquipInputs::default();
    let inputs = sim
        .item_equip
        .inputs
        .get(&staged.identity)
        .unwrap_or(&default_inputs);
    // A refundable owned instance does not need the template's bonding metadata.
    if is_refundable(inputs) {
        return Some(EquipConfirmation::Refundable);
    }
    let bonding = sim.item_info(staged.item_id)?.bonding;
    // No binding question for a character that cannot wear the item.
    confirmation_for_item(inputs, bonding).filter(|&confirmation| {
        confirmation != EquipConfirmation::Bind
            || settle::meets_level_and_class(sim, staged.item_id)
    })
}

fn publish_equip_confirmation(
    state: &mut rilua::vm::state::LuaState,
    staged: StagedEquip,
    destination: Option<i32>,
    confirmation: EquipConfirmation,
) -> rilua::LuaResult<()> {
    use rilua::Val;

    if settle::refuse_if_blocked(state, staged, destination, confirmation)? {
        return Ok(());
    }
    let (token, location) = {
        let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
        let token = sim.item_equip.confirmations.len();
        sim.item_equip.confirmations.push(Some(PendingEquip {
            identity: staged.identity,
            item_id: staged.item_id,
            source: staged.source.into(),
            destination,
            confirmation,
        }));
        (token, find_identity_slot(&sim, staged.identity))
    };
    // The Wrath interface code has no `ItemLocation` and reads only the record number.
    #[cfg(feature = "client-wrath")]
    let _ = location;
    #[cfg(not(feature = "client-wrath"))]
    let location = build_confirmation_location(state, location)?;
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        confirmation_event(confirmation),
        &[
            Val::Num(token as f64),
            #[cfg(not(feature = "client-wrath"))]
            location,
        ],
    )
}

#[cfg(not(feature = "client-wrath"))]
fn build_confirmation_location(
    state: &mut rilua::vm::state::LuaState,
    location: Option<ItemSlot>,
) -> rilua::LuaResult<rilua::Val> {
    use crate::lua_api::methods::{call_function_state, table_get};
    use rilua::Val;
    let factory = crate::c_api::global_val(state, "ItemLocation");
    let method = table_get(
        state,
        factory,
        match location {
            Some(ItemSlot::Bag(..)) => "CreateFromBagAndSlot",
            Some(ItemSlot::Equipment(..)) => "CreateFromEquipmentSlot",
            None => "CreateEmpty",
        },
    );
    let mut args = vec![factory];
    match location {
        Some(ItemSlot::Bag(bag, slot)) => {
            args.extend([Val::Num(f64::from(bag)), Val::Num(f64::from(slot))])
        }
        Some(ItemSlot::Equipment(slot)) => args.push(Val::Num(f64::from(slot))),
        None => {}
    }
    call_function_state(state, method, &args)
}

fn confirmation_event(confirmation: EquipConfirmation) -> &'static str {
    match confirmation {
        EquipConfirmation::Bind => "EQUIP_BIND_CONFIRM",
        EquipConfirmation::Tradeable => "EQUIP_BIND_TRADEABLE_CONFIRM",
        EquipConfirmation::Refundable => "EQUIP_BIND_REFUNDABLE_CONFIRM",
        EquipConfirmation::AccountConversion => unreachable!("conversion has no token"),
    }
}

fn process_automatic(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<()> {
    let staged = crate::lua_api::methods::borrow_state(state)?
        .item_equip
        .staged;
    let Some(staged) = staged else {
        return Ok(());
    };
    if matches!(staged.source, ItemSlot::Equipment(20..=35)) {
        return crate::lua_api::globals::real::cursor_model::clear(state);
    }
    let (kind, confirmation, conversion) = {
        let sim = crate::lua_api::methods::borrow_state(state)?;
        let present = find_identity_slot(&sim, staged.identity).is_some();
        let Some(kind) = sim.item_kind(staged.item_id).filter(|_| present) else {
            return Ok(());
        };
        let confirmation = confirmation_for_staged(&sim, staged);
        (kind, confirmation, asks_conversion(&sim, staged.identity))
    };
    if let Some(confirmation) = confirmation {
        return publish_equip_confirmation(state, staged, None, confirmation);
    }
    if conversion {
        return ask_conversion(state, staged);
    }
    if kind.class == PROJECTILE_CLASS {
        return crate::lua_api::globals::real::cursor_model::clear(state);
    }
    settle::submit_request(state, staged, None)
}

/// Only the Mainline clients have the account conversion.
fn asks_conversion(sim: &SimState, identity: u64) -> bool {
    let inputs = sim.item_equip.inputs.get(&identity);
    crate::client_profile::ACTIVE.shares_retail_12_api()
        && inputs.is_some_and(|inputs| inputs.account_conversion)
}

/// Keep the staged cursor, lock the item and ask.
fn ask_conversion(
    state: &mut rilua::vm::state::LuaState,
    staged: StagedEquip,
) -> rilua::LuaResult<()> {
    let pending = PendingEquip {
        identity: staged.identity,
        item_id: staged.item_id,
        source: staged.source.into(),
        destination: None,
        confirmation: EquipConfirmation::AccountConversion,
    };
    crate::lua_api::methods::borrow_state_mut(state)?
        .item_equip
        .pending_confirmation = Some(pending);
    if lock_request_item(state, staged.identity)? {
        crate::lua_api::globals::state_backed_queries::dispatch_event_now(
            state,
            "CONVERT_TO_BIND_TO_ACCOUNT_CONFIRM",
            &[],
        )?;
    }
    Ok(())
}

/// Without a cursor step: ask for a binding first, else equip.
fn equip_or_confirm(
    state: &mut rilua::vm::state::LuaState,
    staged: StagedEquip,
    destination: Option<i32>,
) -> rilua::LuaResult<()> {
    let confirmation = {
        let sim = crate::lua_api::methods::borrow_state(state)?;
        confirmation_for_staged(&sim, staged)
    };
    match confirmation {
        Some(confirmation) => publish_equip_confirmation(state, staged, destination, confirmation),
        None => settle::submit_request(state, staged, destination),
    }
}

/// A right click on a bag item that an equipment slot takes equips it. Returns whether
/// the use ends here.
pub(crate) fn equip_used_bag_item(
    state: &mut rilua::vm::state::LuaState,
    (bag, slot): (i32, i32),
) -> rilua::LuaResult<bool> {
    let primaries = primary_profession_skill_lines(state);
    let source = ItemSlot::Bag(bag, slot);
    let staged = {
        let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
        let Some(item_id) = source.item_id(&sim).filter(|_| sim.player.present) else {
            return Ok(false);
        };
        if equipment_slots(&sim, item_id, primaries).next().is_none() {
            return Ok(false);
        }
        if is_locked_at(&sim, source) {
            return Ok(true);
        }
        let Some(identity) = ensure_identity(&mut sim, source) else {
            return Ok(false);
        };
        StagedEquip {
            identity,
            item_id,
            source,
        }
    };
    if refused_inside(state, "UseContainerItem")? {
        return Ok(true);
    }
    equip_used(state, staged)?;
    Ok(true)
}

/// The conversion popup closes without an item on the cursor, so that path holds it.
fn equip_used(state: &mut rilua::vm::state::LuaState, staged: StagedEquip) -> rilua::LuaResult<()> {
    let converts = {
        let sim = crate::lua_api::methods::borrow_state(state)?;
        asks_conversion(&sim, staged.identity)
    };
    if !converts {
        return equip_or_confirm(state, staged, None);
    }
    stage_item(state, staged)?;
    process_automatic(state)
}

/// An accepted request moves the item at once, as the server reply would.
pub(crate) fn equip_item_by_name(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
    let item = rilua::table_security::unwrap_secret(state, crate::lua_bridge::stack_val(state, 1))?;
    // VERIFIED (clean room answer 117): nil is an argument error on Retail. UNKNOWN for a macro
    // line. `/equip 16` with an empty slot passes nil, and the user gets no Lua error there.
    if item.is_nil()
        && crate::lua_api::methods::borrow_state(state)?
            .macro_run
            .is_active()
    {
        return Ok(0);
    }
    let item_id = super::parse_item_id_key(state, item)
        .ok_or_else(|| rilua::runtime_error("C_Item.EquipItemByName: expected itemInfo"))?;
    let destination = read_destination(state)?;
    let staged = {
        let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
        if !sim.player.present {
            return Ok(0);
        }
        let Some(source) = find_owned_item(&sim, item_id) else {
            return Ok(0);
        };
        if destination.is_none() && matches!(source, ItemSlot::Equipment(1..=19)) {
            return Ok(0);
        }
        if destination.is_some_and(|slot| source == ItemSlot::Equipment(slot)) {
            return Ok(0);
        }
        if is_locked_at(&sim, source) {
            return Ok(0);
        }
        let identity = ensure_identity(&mut sim, source).ok_or_else(|| {
            rilua::runtime_error("C_Item.EquipItemByName: cannot assign owned item identity")
        })?;
        StagedEquip {
            identity,
            item_id,
            source,
        }
    };
    if destination.is_some() {
        if !refused_inside(state, "C_Item.EquipItemByName")? {
            equip_or_confirm(state, staged, destination)?;
        }
        return Ok(0);
    }
    let can_stage = {
        let sim = crate::lua_api::methods::borrow_state(state)?;
        sim.item_equip.pickup_control_enabled || sim.player.on_taxi
    };
    if can_stage {
        stage_item(state, staged)?;
    }
    // VERIFIED on Retail (WM44-B): the check comes after the item is on the cursor.
    if !refused_inside(state, "C_Item.EquipItemByName")? {
        process_automatic(state)?;
    }
    Ok(0)
}
