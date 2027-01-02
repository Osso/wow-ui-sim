//! Owned-item state for Retail equip requests (WM44-B, WM57).

pub(crate) use sim_base::c_api::item_spell::item_equip::EQUIP_REQUEST_REASON;
pub use sim_base::c_api::item_spell::item_equip::EquipConfirmation;
pub use sim_base::c_api::item_spell::item_equip::EquipRequest;
pub use sim_base::c_api::item_spell::item_equip::OwnedItemEquipInputs;
pub(crate) use sim_base::c_api::item_spell::item_equip::PICKUP_LOCK_REASON;
pub use sim_base::c_api::item_spell::item_equip::PendingEquip;
pub(crate) use sim_base::c_api::item_spell::item_equip::StagedEquip;
use sim_base::c_api::item_spell::item_equip::count_at;
pub(crate) use sim_base::c_api::item_spell::item_equip::dispatch_lock_transition;
pub(crate) use sim_base::c_api::item_spell::item_equip::ensure_identity;
pub(crate) use sim_base::c_api::item_spell::item_equip::find_identity_slot;
pub(crate) use sim_base::c_api::item_spell::item_equip::forget_stack;
pub(crate) use sim_base::c_api::item_spell::item_equip::identity_at;
pub(crate) use sim_base::c_api::item_spell::item_equip::is_locked_at;
pub(crate) use sim_base::c_api::item_spell::item_equip::parse_owned_tooltip_guid;
pub(crate) use sim_base::c_api::item_spell::item_equip::set_lock_reason;
pub(crate) mod dialogs;
pub mod settle;
use crate::c_api::ammo_slot;
use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_spell::cursor_slot_compatibility::equipment_slots;
use crate::lua_api::globals::missing_surface::professions::primary_profession_skill_lines;
use crate::lua_api::globals::real::protected_globals::refused_inside;
use crate::lua_api::state::{CursorInfo, SimState};
pub(crate) use settle::dual_wield;
/// Ammunition goes into no slot that the model has.
const PROJECTILE_CLASS: u8 = 6;

/// Keeps the pickup lock of the item in `slot` after the cursor lets go of it.
pub(crate) fn keep_pickup_lock(sim: &mut SimState, slot: ItemSlot) {
    let Some(identity) = ensure_identity(sim, slot) else {
        return;
    };
    set_lock_reason(sim, slot, identity, PICKUP_LOCK_REASON, true);
    let place = (slot, count_at(sim, slot));
    sim.item_equip.left_over_locks.insert(identity, place);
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
pub fn equip_used_bag_item(
    state: &mut rilua::vm::state::LuaState,
    (bag, slot): (i32, i32),
) -> rilua::LuaResult<bool> {
    let primaries = primary_profession_skill_lines(state);
    let source = ItemSlot::Bag(bag, slot);
    let ammo = {
        let sim = crate::lua_api::methods::borrow_state(state)?;
        source
            .item_id(&sim)
            .filter(|&item_id| ammo_slot::takes(&sim, item_id))
    };
    if ammo.is_some() {
        if !is_locked_at(&*crate::lua_api::methods::borrow_state(state)?, source) {
            ammo_slot::select(state, ammo)?;
        }
        return Ok(true);
    }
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
pub fn equip_item_by_name(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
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
