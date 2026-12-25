//! Shared Retail cursor behavior plus PTR ActionBar transitions (R29).
//!
//! Retail uses this model for all represented cursor producers. PTR uses it for
//! `PickupAction` and `PlaceAction`; other PTR producers keep their prior path.

use crate::c_api::item_location::ItemSlot;
use crate::c_api::{cursor_hold, cursor_return};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::{CursorInfo, CursorItemOrigin, SimState};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_inventory::BagItem;

pub(crate) const MODE_ITEM: u8 = 1;
pub(crate) const MODE_MONEY: u8 = 2;
pub(crate) const MODE_SPELL: u8 = 3;
pub(crate) const MODE_PET_ACTION: u8 = 4;
pub(crate) const MODE_MERCHANT: u8 = 5;
pub(crate) const MODE_ACTION_BAR: u8 = 6;
pub(crate) const MODE_MACRO: u8 = 7;
pub(crate) const MODE_STABLE_PET: u8 = 9;
pub(crate) const MODE_EQUIPMENT_SET: u8 = 12;
pub(crate) const MODE_CURRENCY: u8 = 13;
pub(crate) const MODE_BATTLE_PET: u8 = 16;
pub(crate) const MODE_MOUNT: u8 = 17;
pub(crate) const MODE_OUTFIT: u8 = 21;

/// Item properties not present in the public cursor projection.
#[derive(Debug, Clone)]
pub(crate) struct BagCursorDetails {
    pub origin: CursorItemOrigin,
    pub item_id: u32,
    pub hyperlink: Option<String>,
    pub durability: Option<(u32, u32)>,
}

impl BagCursorDetails {
    pub(crate) fn new(origin: CursorItemOrigin, item: &BagItem) -> Self {
        Self {
            origin,
            item_id: item.item_id,
            hyperlink: item.hyperlink.clone(),
            durability: item.durability,
        }
    }
}

/// Native cursor storage and the retained details of its current bag payload.
#[derive(Debug, Clone)]
pub struct CursorStorage {
    /// Base and displayed cursor selectors; these are separate from held content.
    pub presentation_base: u8,
    pub presentation_display: u8,
    /// WM86's two native gates have unknown meaning; supplied independently.
    pub presentation_gate_a: bool,
    pub presentation_gate_b: bool,
    /// Supplied refresh and notification controls; native defaults are unknown.
    pub presentation_refresh: bool,
    pub presentation_notifications: bool,
    /// Shared item-ID storage S, reported as the previous stored ID.
    pub stored_item_id: u32,
    /// Grid flag: set by grid-showing pickups, cleared by the shared clear.
    pub grid_shown: bool,
    /// Present only for a payload that is in no inventory slot.
    pub(crate) bag_details: Option<BagCursorDetails>,
    /// Slots of a submitted move, locked until the server answers.
    pub(crate) moving: Vec<ItemSlot>,
    /// Current item location reported by an inventory tooltip's mouse-enter handler.
    pub hovered_item: Option<crate::lua_api::state::ItemLocationData>,
    /// Whether the pointer is over the other participant's trade item.
    pub hovering_trade_item: bool,
}

impl Default for CursorStorage {
    fn default() -> Self {
        Self {
            presentation_base: 1,
            presentation_display: 1,
            presentation_gate_a: false,
            presentation_gate_b: false,
            presentation_refresh: false,
            presentation_notifications: false,
            stored_item_id: 0,
            grid_shown: false,
            bag_details: None,
            moving: Vec::new(),
            hovered_item: None,
            hovering_trade_item: false,
        }
    }
}

/// Whether this profile uses native cursor behavior for every represented producer.
pub(crate) fn modeled() -> bool {
    ACTIVE.uses_retail_model()
}

/// Whether this profile uses native cursor transitions for modeled producers.
pub(crate) fn retail_and_ptr_transitions_modeled() -> bool {
    matches!(ACTIVE, ClientProfile::Retail | ClientProfile::Ptr)
}

/// Whether this payload uses a native `GetCursorInfo` projection on this profile.
pub(crate) fn native_projection_supported(cursor: &CursorInfo) -> bool {
    modeled()
        // VERIFIED (answer 130) for Mists. Wrath `ContainerFrame.lua:707` and
        // `Classic/ContainerFrame_Shared.lua:1302` read the same ("merchant", index).
        || native_mode(cursor) == Some(MODE_MERCHANT)
        || (ACTIVE == ClientProfile::WowForever
            && matches!(
                cursor,
                CursorInfo::PetAction { .. } | CursorInfo::Currency { .. }
            ))
        || (ACTIVE == ClientProfile::Ptr
            && matches!(
                cursor,
                CursorInfo::Action { .. }
                    | CursorInfo::Spell { .. }
                    | CursorInfo::PetAction { .. }
                    | CursorInfo::Item { .. }
                    | CursorInfo::ActionBar { .. }
                    | CursorInfo::Macro { .. }
                    | CursorInfo::Money { .. }
            ))
}

/// Native UICursorType of a payload. Talent cursors have none: WM54's Flyout 14
/// or Spell 3 selection needs talent records, spell relationships and flyout
/// records that the simulator lacks.
pub(crate) fn native_mode(cursor: &CursorInfo) -> Option<u8> {
    match cursor {
        CursorInfo::Item {
            origin: CursorItemOrigin::Merchant { .. },
            ..
        } => Some(MODE_MERCHANT),
        CursorInfo::Item { .. } => Some(MODE_ITEM),
        CursorInfo::Money { .. } => Some(MODE_MONEY),
        CursorInfo::Spell { .. } | CursorInfo::Action { .. } => Some(MODE_SPELL),
        CursorInfo::PetAction { .. } => Some(MODE_PET_ACTION),
        CursorInfo::ActionBar { .. } => Some(MODE_ACTION_BAR),
        CursorInfo::Macro { .. } => Some(MODE_MACRO),
        CursorInfo::EquipmentSet { .. } => Some(MODE_EQUIPMENT_SET),
        CursorInfo::Currency { .. } => Some(MODE_CURRENCY),
        CursorInfo::BattlePet { .. } => Some(MODE_BATTLE_PET),
        CursorInfo::StablePet { .. } => Some(MODE_STABLE_PET),
        CursorInfo::Mount { .. } => Some(MODE_MOUNT),
        CursorInfo::TransmogOutfit { .. } => Some(MODE_OUTFIT),
        CursorInfo::Talent { .. } => None,
    }
}

/// Item ID the payload's setter writes to S (merchant and ActionBar).
fn stored_item_id(cursor: &CursorInfo) -> Option<u32> {
    match cursor {
        CursorInfo::Item {
            item_id,
            origin: CursorItemOrigin::Merchant { .. },
            ..
        }
        | CursorInfo::ActionBar { item_id } => Some(*item_id),
        _ => None,
    }
}

/// Modes whose clear zeros S; every other mode keeps a stale value.
fn clear_zeroes_stored_id(mode: u8) -> bool {
    matches!(mode, 5 | 6 | 10 | 18 | 19 | 20)
}

/// Whether a successful pickup sets the grid flag. Owned items (mode 1) use
/// the WM54 Q4 predicate on their item ID.
fn shows_grid(cursor: &CursorInfo, mode: u8) -> bool {
    match cursor {
        CursorInfo::Item { item_id, .. } if mode == MODE_ITEM => {
            crate::c_api::item_spell::owned_item_shows_grid(*item_id)
        }
        _ => matches!(mode, 3 | 4 | 6 | 7 | 12 | 13 | 14 | 16 | 17 | 21),
    }
}

/// Current native mode; zero for an empty cursor.
pub(crate) fn current_mode(state: &LuaState) -> LuaResult<u8> {
    let sim = borrow_state(state)?;
    Ok(sim.cursor_item.as_ref().and_then(native_mode).unwrap_or(0))
}

/// Shared clear: HIDEGRID when flagged, then CURSOR_CHANGED(true, 0, oldMode,
/// S before the clear) for a nonempty cursor. A held item unlocks first.
pub(crate) fn clear(state: &mut LuaState) -> LuaResult<()> {
    clear_with_restoration(state, true, modeled())
}

/// The model part of `clear`, without events.
pub(crate) fn clear_model(sim: &mut SimState) {
    take_payload(sim, true);
}

/// What the shared clear removed.
struct ClearedPayload {
    /// Native mode of the payload; `None` inside for a talent, which has none.
    mode: Option<Option<u8>>,
    stored_item_id: u32,
    grid_shown: bool,
    unlocked: Option<ItemSlot>,
}

fn take_payload(sim: &mut SimState, restore: bool) -> ClearedPayload {
    let (old, unlocked) = take_cursor(sim, restore);
    let storage = &mut sim.cursor_storage;
    let stored_item_id = storage.stored_item_id;
    let mode = old.map(|cursor| native_mode(&cursor));
    if mode.flatten().is_some_and(clear_zeroes_stored_id) {
        storage.stored_item_id = 0;
    }
    ClearedPayload {
        mode,
        stored_item_id,
        grid_shown: std::mem::take(&mut storage.grid_shown),
        unlocked,
    }
}

/// The shared clear, with the simulator's event on the clients without the Retail model.
pub(crate) fn clear_and_announce(state: &mut LuaState) -> LuaResult<()> {
    clear(state)?;
    legacy_changed(state);
    Ok(())
}

/// Clear an ActionBar cursor using the PTR R29 transition model.
pub(crate) fn clear_action_bar(state: &mut LuaState) -> LuaResult<()> {
    clear_with_restoration(state, true, ACTIVE == ClientProfile::Ptr)
}

/// An equip request keeps reason 1 when it clears the staged cursor (WM57).
pub(crate) fn clear_retaining_equip_lock(state: &mut LuaState) -> LuaResult<()> {
    clear_with_restoration(state, false, modeled())
}

/// Empty the cursor and end the lock of its item. Without `restore`, an equip request keeps
/// its lock. Returns the slot that this unlocks.
fn take_cursor(sim: &mut SimState, restore: bool) -> (Option<CursorInfo>, Option<ItemSlot>) {
    use crate::c_api::item_spell::item_equip::{is_locked_at, restore_staged_lock};
    let held = cursor_hold::held_slot(sim);
    let cursor = sim.cursor_item.take();
    sim.cursor_storage.bag_details = None;
    let staged = if restore {
        restore_staged_lock(sim)
    } else {
        sim.item_equip.staged = None;
        None
    };
    crate::c_api::c_challenge_mode::release_cursor_keystone(sim);
    // A staged item is not held. A lock with another reason stays.
    let unlocked = held.filter(|slot| !is_locked_at(sim, *slot)).or(staged);
    (cursor, unlocked)
}

fn clear_with_restoration(
    state: &mut LuaState,
    restore: bool,
    native_model: bool,
) -> LuaResult<()> {
    if !native_model {
        return clear_legacy_cursor(state, restore);
    }
    let cleared = take_payload(&mut *borrow_state_mut(state)?, restore);
    if let Some(slot) = cleared.unlocked {
        crate::c_api::item_spell::item_equip::dispatch_lock_transition(state, slot, false)?;
    }
    if cleared.grid_shown {
        dispatch_event_now(state, "ACTIONBAR_HIDEGRID", &[])?;
    }
    match cleared.mode {
        None => Ok(()),
        Some(Some(mode)) => notify(state, mode, cleared.stored_item_id),
        // Talent cursors keep the simulator's argument-less event.
        Some(None) => dispatch_event_now(state, "CURSOR_CHANGED", &[]),
    }
}

/// The clients without the Retail model keep the simulator's cursor projection, but the held
/// item has the same lock events (VERIFIED for Mists, clean room 172; INFERRED for the others).
fn clear_legacy_cursor(state: &mut LuaState, restore: bool) -> LuaResult<()> {
    let (_, unlocked) = take_cursor(&mut *borrow_state_mut(state)?, restore);
    if let Some(slot) = unlocked {
        crate::c_api::item_spell::item_equip::dispatch_lock_transition(state, slot, false)?;
    }
    Ok(())
}

/// Every setter runs the shared clear, even from an empty cursor (WM54 Q2),
/// then installs its payload. The set-side event reports a previous mode and
/// a stored ID that depend on the setter (WM46, WM54 Q1):
/// - typed setters: the mode saved before the clear, and 0;
/// - owned item (1): the mode saved after the clear, and 0;
/// - item-ID setters (5, 6): the mode and S saved after the clear.
///
/// It fires only when that previous mode differs from the new one, so a
/// same-mode typed replacement reports only the clear.
///
/// A held item or held copper returns first; without a free source the pickup is
/// refused. A detached item differs: its caller took it from a place outside the inventory.
pub(crate) fn place(state: &mut LuaState, cursor: CursorInfo) -> LuaResult<()> {
    cursor_return::return_then(state, |state| {
        place_with_staged(state, cursor, None, modeled(), None)
    })?;
    Ok(())
}

/// Place an item that is in no inventory slot; the cursor keeps its data.
pub(crate) fn place_detached_item(
    state: &mut LuaState,
    item: BagItem,
    origin: CursorItemOrigin,
) -> LuaResult<()> {
    let cursor = CursorInfo::Item {
        owned_identity: item.owned_identity,
        item_id: item.item_id,
        stack_count: item.stack_count,
        origin,
        applied_transmog: item.applied_transmog,
    };
    let details = BagCursorDetails::new(origin, &item);
    cursor_return::return_copper_then(state, |state| {
        place_with_staged(state, cursor, None, modeled(), Some(details))
    })
}

/// Place a cursor payload through the ActionBar native transition path.
pub(crate) fn place_action_bar(state: &mut LuaState, cursor: CursorInfo) -> LuaResult<()> {
    let native_model = retail_and_ptr_transitions_modeled();
    cursor_return::return_then(state, |state| {
        place_with_staged(state, cursor, None, native_model, None)
    })?;
    Ok(())
}

/// Install an owned item that is still in its slot, after the caller cleared the cursor.
pub(crate) fn place_after_clear(
    state: &mut LuaState,
    cursor: CursorInfo,
    staged: Option<crate::c_api::item_spell::item_equip::StagedEquip>,
) -> LuaResult<()> {
    let post_clear_mode = current_mode(state)?;
    install_cursor(state, cursor, staged, post_clear_mode, None)
}

fn place_with_staged(
    state: &mut LuaState,
    cursor: CursorInfo,
    staged: Option<crate::c_api::item_spell::item_equip::StagedEquip>,
    native_model: bool,
    details: Option<BagCursorDetails>,
) -> LuaResult<()> {
    if !native_model {
        clear_legacy_cursor(state, true)?;
        store_cursor(state, cursor, staged, details, false)?;
        return Ok(());
    }
    let pre_clear_mode = current_mode(state)?;
    clear_with_restoration(state, true, native_model)?;
    install_cursor(state, cursor, staged, pre_clear_mode, details)
}

fn install_cursor(
    state: &mut LuaState,
    cursor: CursorInfo,
    staged: Option<crate::c_api::item_spell::item_equip::StagedEquip>,
    pre_clear_mode: u8,
    details: Option<BagCursorDetails>,
) -> LuaResult<()> {
    let post_clear_mode = current_mode(state)?;
    let mode = native_mode(&cursor);
    let grid = mode.is_some_and(|mode| shows_grid(&cursor, mode));
    let post_clear_id = store_cursor(state, cursor, staged, details, true)?;
    let Some(mode) = mode else {
        return Ok(());
    };
    if grid {
        dispatch_event_now(state, "ACTIONBAR_SHOWGRID", &[])?;
        borrow_state_mut(state)?.cursor_storage.grid_shown = true;
    }
    let (previous, reported_id) = match mode {
        MODE_ITEM => (post_clear_mode, 0),
        MODE_MERCHANT | MODE_ACTION_BAR => (post_clear_mode, post_clear_id),
        _ => (pre_clear_mode, 0),
    };
    if previous == mode {
        return Ok(());
    }
    notify(state, previous, reported_id)
}

fn store_cursor(
    state: &mut LuaState,
    cursor: CursorInfo,
    staged: Option<crate::c_api::item_spell::item_equip::StagedEquip>,
    details: Option<BagCursorDetails>,
    store_native_id: bool,
) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let previous = sim.cursor_storage.stored_item_id;
    if let Some(id) = stored_item_id(&cursor).filter(|_| store_native_id) {
        sim.cursor_storage.stored_item_id = id;
    }
    sim.cursor_storage.bag_details = details;
    sim.cursor_item = Some(cursor);
    if store_native_id {
        sim.item_equip.staged = staged;
    }
    Ok(previous)
}

/// Replace a held action with an occupied slot's action without clearing first.
/// Same-mode swaps suppress `CURSOR_CHANGED` (PTR R29).
pub(crate) fn replace_action_bar_cursor(state: &mut LuaState, cursor: CursorInfo) -> LuaResult<()> {
    let previous_mode = current_mode(state)?;
    let previous_id = borrow_state(state)?.cursor_storage.stored_item_id;
    let mode = native_mode(&cursor);
    let grid = mode.is_some_and(|mode| shows_grid(&cursor, mode));
    let new_stored_id = stored_item_id(&cursor);
    let unlocked = {
        let mut sim = borrow_state_mut(state)?;
        let (_, unlocked) = take_cursor(&mut sim, true);
        if let Some(item_id) = new_stored_id {
            sim.cursor_storage.stored_item_id = item_id;
        }
        sim.cursor_item = Some(cursor);
        unlocked
    };
    if let Some(slot) = unlocked {
        crate::c_api::item_spell::item_equip::dispatch_lock_transition(state, slot, false)?;
    }
    if grid {
        dispatch_event_now(state, "ACTIONBAR_SHOWGRID", &[])?;
        borrow_state_mut(state)?.cursor_storage.grid_shown = true;
    }
    if mode.is_some_and(|mode| mode != previous_mode) {
        notify(state, previous_mode, previous_id)?;
    }
    Ok(())
}

/// CURSOR_CHANGED with its first two arguments read from the cursor at
/// notification time, so callback re-entry is reflected (WM54 Q1).
fn notify(state: &mut LuaState, previous_mode: u8, stored_id: u32) -> LuaResult<()> {
    let (empty, mode) = {
        let sim = borrow_state(state)?;
        let cursor = sim.cursor_item.as_ref();
        (cursor.is_none(), cursor.and_then(native_mode).unwrap_or(0))
    };
    let payload = changed_payload(empty, mode, previous_mode, stored_id);
    dispatch_event_now(state, "CURSOR_CHANGED", &payload)?;
    if empty && previous_mode == MODE_BATTLE_PET {
        dispatch_event_now(state, "BATTLE_PET_CURSOR_CLEAR", &[])?;
    }
    Ok(())
}

/// The simulator's argument-less CURSOR_CHANGED, kept for unmodelled profiles.
pub(crate) fn legacy_changed(state: &mut LuaState) {
    if !modeled() {
        fire_named_event_state(state, "CURSOR_CHANGED", &[]);
    }
}

fn changed_payload(empty: bool, mode: u8, previous_mode: u8, stored_id: u32) -> [Val; 4] {
    [
        Val::Bool(empty),
        Val::Num(f64::from(mode)),
        Val::Num(f64::from(previous_mode)),
        Val::Num(f64::from(stored_id)),
    ]
}
