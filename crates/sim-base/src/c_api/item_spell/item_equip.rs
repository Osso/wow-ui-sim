pub mod settle;

use std::collections::{HashMap, HashSet};

use crate::c_api::container_purchase::PurchaseRecord;
use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_overlay::owned_context::OwnedItemContext;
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
pub struct StagedEquip {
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
    pub staged: Option<StagedEquip>,
    /// The place and the count of each item that kept its pickup lock after the cursor was
    /// cleared, by identity.
    pub left_over_locks: HashMap<u64, (ItemSlot, i32)>,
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
pub const EQUIP_REQUEST_REASON: u32 = 1;
/// VERIFIED (clean room 269, Retail 70688): a pickup and a pending item have one lock reason. The
/// lock of a held item comes from the cursor, so this bit is the reason after the cursor clear.
/// INFERRED (simulator representation): the bit is not a native reason value.
pub const PICKUP_LOCK_REASON: u32 = 2;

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

    pub fn was_bound(&self, identity: Option<u64>) -> bool {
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
pub fn forget_stack(sim: &mut SimState, identity: Option<u64>) {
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

pub fn identity_at(sim: &SimState, slot: ItemSlot) -> Option<u64> {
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
pub fn ensure_identity(sim: &mut SimState, slot: ItemSlot) -> Option<u64> {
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

pub fn set_lock_reason(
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
pub fn is_selected_for_mail(sim: &SimState, slot: ItemSlot) -> bool {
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
pub fn owned_tooltip_guid(identity: u64) -> String {
    format!("Item-Owned-{identity}")
}

pub fn parse_owned_tooltip_guid(guid: &str) -> Option<u64> {
    let identity = guid.strip_prefix("Item-Owned-")?.parse().ok()?;
    (owned_tooltip_guid(identity) == guid).then_some(identity)
}

/// Resolve the current location of a simulator-owned identity.
pub fn find_identity_slot(sim: &SimState, identity: u64) -> Option<ItemSlot> {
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
pub fn dispatch_lock_transition(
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

pub fn count_at(sim: &SimState, slot: ItemSlot) -> i32 {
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
pub fn is_locked_at(sim: &SimState, slot: ItemSlot) -> bool {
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
