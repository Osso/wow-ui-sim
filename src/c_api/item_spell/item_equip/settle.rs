//! The server side of an accepted equip request: the slot, the refusals and the move.
//! The move itself is the equipment-set one. See `docs/specs/item-equip-by-name.md`.

use super::{
    EQUIP_REQUEST_REASON, EquipConfirmation, EquipRequest, StagedEquip, dispatch_lock_transition,
    find_identity_slot, is_locked_at, lock_request_item, set_lock_reason,
};
use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_spell::c_equipment_set::{
    ChangedSlots, equip_from_source, publish_changes, recompute_equipment_stats, stow_equipped_item,
};
use crate::c_api::item_spell::cursor_slot_compatibility::equipment_slots;
use crate::client_profile::ACTIVE;
use crate::lua_api::globals::missing_surface::professions::primary_profession_skill_lines;
use crate::lua_api::globals::real::cursor_model;
use crate::lua_api::globals::state_backed_queries::{
    dispatch_event_now, dispatch_game_error, dispatch_named_game_error,
};
use crate::lua_api::globals::strings::client_string;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, val_to_string};
use crate::lua_api::state::{CursorInfo, SimState};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

const MAIN_HAND: i32 = 16;
const OFF_HAND: i32 = 17;
/// The weapon slots, which can change in combat.
const COMBAT_SLOTS: [i32; 3] = [16, 17, 18];
const TWO_HAND_TYPE: u8 = 17;
/// One-Hand and Off Hand weapons need dual wield in the off hand.
const DUAL_WIELD_TYPES: [u8; 2] = [13, 22];
const PROFESSION_CLASS: u8 = 19;
const BIND_ON_EQUIP: u8 = 2;

type Primaries = [Option<i32>; 2];

#[derive(Debug, Clone, Copy)]
enum Refusal {
    NotEquippable,
    WrongSlot,
    NoDualWield,
    NoSkill,
    WrongClass,
    LevelTooLow(u16),
    InCombat,
    NoRoom,
    /// A locked item is in the way; the client says nothing.
    Busy,
}

struct EquipPlan {
    source: ItemSlot,
    target: i32,
    /// The special source bag cannot take the old item, so it leaves first.
    stow_target: bool,
    /// The other hand, when its item cannot be held with the new one.
    stow_other: Option<i32>,
}

enum Outcome {
    Move(EquipPlan),
    Refused(Refusal),
    /// No modeled equipment slot takes the item, such as a bag: the reply moves nothing.
    NoSlot,
}

/// Carry out an accepted request.
pub(super) fn submit_request(
    state: &mut LuaState,
    staged: StagedEquip,
    destination: Option<i32>,
) -> LuaResult<()> {
    match outcome(state, staged, destination)? {
        Outcome::Move(_) | Outcome::NoSlot => answer_request(state, staged, destination),
        Outcome::Refused(refusal) => refuse(state, staged.identity, refusal),
    }
}

/// Refuse before a binding dialog opens. Returns whether the request ends here.
/// A refundable item asks first, also for a character that cannot wear it.
pub(super) fn refuse_if_blocked(
    state: &mut LuaState,
    staged: StagedEquip,
    destination: Option<i32>,
    confirmation: EquipConfirmation,
) -> LuaResult<bool> {
    let Outcome::Refused(refusal) = outcome(state, staged, destination)? else {
        return Ok(false);
    };
    let eligibility = matches!(refusal, Refusal::LevelTooLow(_) | Refusal::WrongClass);
    if eligibility && confirmation == EquipConfirmation::Refundable {
        return Ok(false);
    }
    refuse(state, staged.identity, refusal)?;
    Ok(true)
}

pub(super) fn holds_identity(state: &LuaState, identity: u64) -> LuaResult<bool> {
    let sim = borrow_state(state)?;
    Ok(
        matches!(sim.cursor_item, Some(CursorInfo::Item { owned_identity: Some(held), .. }) if held == identity),
    )
}

fn outcome(
    state: &mut LuaState,
    staged: StagedEquip,
    destination: Option<i32>,
) -> LuaResult<Outcome> {
    let primaries = primary_profession_skill_lines(state);
    let sim = borrow_state(state)?;
    let Some(source) = find_identity_slot(&sim, staged.identity) else {
        return Ok(Outcome::NoSlot);
    };
    let item_id = staged.item_id;
    let target = choose_target(&sim, item_id, destination, primaries);
    let planned = target.and_then(|target| {
        let Some(target) = target else {
            return Ok(Outcome::NoSlot);
        };
        check_limits(&sim, item_id, target)?;
        plan_moves(&sim, source, item_id, target, primaries).map(Outcome::Move)
    });
    Ok(planned.unwrap_or_else(Outcome::Refused))
}

fn choose_target(
    sim: &SimState,
    item_id: u32,
    destination: Option<i32>,
    primaries: Primaries,
) -> Result<Option<i32>, Refusal> {
    let Some(kind) = sim.item_kind(item_id) else {
        return Ok(None);
    };
    if kind.inventory_type == 0 {
        return Err(Refusal::NotEquippable);
    }
    let slots: Vec<i32> = equipment_slots(sim, item_id, primaries).collect();
    let target = match destination {
        Some(slot) if slots.contains(&slot) => slot,
        Some(_) => return Err(Refusal::WrongSlot),
        None => match automatic_slot(sim, &slots, primaries) {
            Some(slot) => slot,
            None if kind.class == PROFESSION_CLASS => return Err(Refusal::NoSkill),
            None => return Ok(None),
        },
    };
    let needs_dual_wield = target == OFF_HAND && DUAL_WIELD_TYPES.contains(&kind.inventory_type);
    if needs_dual_wield && dual_wield(sim) == Some(false) {
        return Err(Refusal::NoDualWield);
    }
    Ok(Some(target))
}

/// INFERRED: take an empty slot, else replace the first. A one-hand item takes the off
/// hand beside the main hand only with a known dual wield and no two-hand weapon there.
fn automatic_slot(sim: &SimState, slots: &[i32], primaries: Primaries) -> Option<i32> {
    let main_hand_only = slots.contains(&MAIN_HAND)
        && (dual_wield(sim) != Some(true) || holds_two_hander(sim, primaries));
    let usable: Vec<i32> = slots
        .iter()
        .copied()
        .filter(|&slot| !(main_hand_only && slot == OFF_HAND))
        .collect();
    usable
        .iter()
        .find(|slot| !sim.player.equipped_items.contains_key(slot))
        .or_else(|| usable.first())
        .copied()
}

/// `None` is unknown: the off hand then takes only a requested item.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn dual_wield(sim: &SimState) -> Option<bool> {
    Some(sim.global_observations.allows_dual_wield())
}

/// Wrath, Mists, Era and Anniversary: `Some` for a known Dual Wield spell. Their class
/// data does not teach it, so its absence stays unknown.
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
fn dual_wield(sim: &SimState) -> Option<bool> {
    const DUAL_WIELD_SPELL: u32 = 674;
    crate::lua_api::globals::spellbook_data::player_knows_spell(sim, DUAL_WIELD_SPELL)
        .then_some(true)
}

/// A two-hand weapon that cannot go into the off hand.
fn takes_both_hands(sim: &SimState, item_id: u32, primaries: Primaries) -> bool {
    sim.item_kind(item_id)
        .is_some_and(|kind| kind.inventory_type == TWO_HAND_TYPE)
        && !equipment_slots(sim, item_id, primaries).any(|slot| slot == OFF_HAND)
}

fn holds_two_hander(sim: &SimState, primaries: Primaries) -> bool {
    let main = sim.player.equipped_items.get(&MAIN_HAND);
    main.is_some_and(|item| takes_both_hands(sim, item.item_id, primaries))
}

fn check_limits(sim: &SimState, item_id: u32, target: i32) -> Result<(), Refusal> {
    if sim.in_combat_lockdown() && !COMBAT_SLOTS.contains(&target) {
        return Err(Refusal::InCombat);
    }
    if let Some(level) = unmet_level(sim, item_id) {
        return Err(Refusal::LevelTooLow(level));
    }
    if !class_allows(sim, item_id) {
        return Err(Refusal::WrongClass);
    }
    Ok(())
}

/// The error of a character that cannot use the item: the name after `ERR_`. VERIFIED on Retail and
/// Mists (clean room answer 306, A); INFERRED: PTR and Forever as Retail, the others as Mists.
pub(crate) fn missing_requirement(sim: &SimState, item_id: u32) -> Option<&'static str> {
    if unmet_level(sim, item_id).is_some() {
        return Some(if ACTIVE.shares_retail_12_api() {
            "SCALING_STAT_ITEM_LEVEL_TOO_LOW"
        } else {
            "CANT_USE_ITEM"
        });
    }
    (!class_allows(sim, item_id)).then_some("CANT_USE_ITEM")
}

/// The level that the item needs and the character does not have.
fn unmet_level(sim: &SimState, item_id: u32) -> Option<u16> {
    let required = sim.item_info(item_id).map(|item| item.required_level);
    required.filter(|&level| i32::from(level) > sim.player.level)
}

/// The client's check before the binding question.
pub(super) fn meets_level_and_class(sim: &SimState, item_id: u32) -> bool {
    unmet_level(sim, item_id).is_none() && class_allows(sim, item_id)
}

/// ItemSparse.AllowableClass; only the retail item data has it.
fn class_allows(sim: &SimState, item_id: u32) -> bool {
    if !ACTIVE.uses_retail_model() {
        return true;
    }
    let input = super::super::item_spec_derive::item_spec_input(item_id);
    input.is_none_or(|item| item.allowable_classes & (1 << (sim.player.class_index - 1)) != 0)
}

/// Nothing moves without a free slot for each item that leaves the equipment.
fn plan_moves(
    sim: &SimState,
    source: ItemSlot,
    item_id: u32,
    target: i32,
    primaries: Primaries,
) -> Result<EquipPlan, Refusal> {
    check_swap_back(sim, source, target, primaries)?;
    let occupied = sim.player.equipped_items.contains_key(&target);
    let general_source = matches!(source, ItemSlot::Bag(bag, _) if is_general_bag(sim, bag));
    let stow_target = occupied && matches!(source, ItemSlot::Bag(..)) && !general_source;
    let stow_other = conflicting_hand(sim, item_id, target, primaries)
        .filter(|&hand| holds_after_swap(sim, source, target, hand));
    let mut involved = [Some(target), stow_other].into_iter().flatten();
    if involved.any(|slot| is_locked_at(sim, ItemSlot::Equipment(slot))) {
        return Err(Refusal::Busy);
    }
    let vacated = general_source && !occupied;
    let free = sim.inventory().free_general_bag_slots().count() + usize::from(vacated);
    if usize::from(stow_target) + usize::from(stow_other.is_some()) > free {
        return Err(Refusal::NoRoom);
    }
    Ok(EquipPlan {
        source,
        target,
        stow_target,
        stow_other,
    })
}

/// Two worn items change places, so the old one must fit the slot of the new one.
fn check_swap_back(
    sim: &SimState,
    source: ItemSlot,
    target: i32,
    primaries: Primaries,
) -> Result<(), Refusal> {
    if let ItemSlot::Equipment(from) = source
        && let Some(old) = sim.player.equipped_items.get(&target)
        && !equipment_slots(sim, old.item_id, primaries).any(|slot| slot == from)
    {
        return Err(Refusal::WrongSlot);
    }
    Ok(())
}

fn is_general_bag(sim: &SimState, bag: i32) -> bool {
    sim.bag_info.get(&bag).is_some_and(|info| info.family == 0)
}

fn conflicting_hand(
    sim: &SimState,
    item_id: u32,
    target: i32,
    primaries: Primaries,
) -> Option<i32> {
    match target {
        MAIN_HAND if takes_both_hands(sim, item_id, primaries) => Some(OFF_HAND),
        OFF_HAND if holds_two_hander(sim, primaries) => Some(MAIN_HAND),
        _ => None,
    }
}

fn holds_after_swap(sim: &SimState, source: ItemSlot, target: i32, hand: i32) -> bool {
    let slot = match source {
        ItemSlot::Equipment(from) if from == hand => target,
        _ => hand,
    };
    sim.player.equipped_items.contains_key(&slot)
}

/// Lock, send, then the simulated server's reply: unlock, and move if a slot takes
/// the item. INFERRED: the reply also unlocks an item that does not move.
fn answer_request(
    state: &mut LuaState,
    staged: StagedEquip,
    destination: Option<i32>,
) -> LuaResult<()> {
    let Some(source) = send_request(state, staged, destination)? else {
        return Ok(());
    };
    let unlocked = set_lock_reason(
        &mut *borrow_state_mut(state)?,
        source,
        staged.identity,
        EQUIP_REQUEST_REASON,
        false,
    );
    let changes = receive_reply(state, staged, destination)?;
    // INFERRED: the unlock names the old place of the item and comes before the changes.
    if unlocked {
        dispatch_lock_transition(state, source, false)?;
    }
    let Some(changes) = changes else {
        return Ok(());
    };
    publish_changes(state, changes)?;
    let unit = create_string(state, "player");
    dispatch_event_now(state, "UNIT_INVENTORY_CHANGED", &[unit])
}

/// The move of the reply. The lock handlers ran, so it is planned again.
fn receive_reply(
    state: &mut LuaState,
    staged: StagedEquip,
    destination: Option<i32>,
) -> LuaResult<Option<ChangedSlots>> {
    let Outcome::Move(plan) = outcome(state, staged, destination)? else {
        return Ok(None);
    };
    let mut sim = borrow_state_mut(state)?;
    bind_on_equip(&mut sim, staged);
    Ok(Some(apply(&mut sim, &plan)))
}

/// Lock the item, keep the request and free the cursor. Returns the place of the
/// item, or `None` when it is gone.
fn send_request(
    state: &mut LuaState,
    staged: StagedEquip,
    destination: Option<i32>,
) -> LuaResult<Option<ItemSlot>> {
    let Some(source) = find_identity_slot(&*borrow_state(state)?, staged.identity) else {
        return Ok(None);
    };
    lock_request_item(state, staged.identity)?;
    record(&mut *borrow_state_mut(state)?, staged, source, destination);
    if holds_identity(state, staged.identity)? {
        cursor_model::clear_retaining_equip_lock(state)?;
    }
    Ok(Some(source))
}

fn record(sim: &mut SimState, staged: StagedEquip, source: ItemSlot, destination: Option<i32>) {
    sim.item_equip.requests.push(EquipRequest {
        identity: staged.identity,
        item_id: staged.item_id,
        source: source.into(),
        destination,
    });
}

/// A bind-on-equip item is bound once it is equipped.
fn bind_on_equip(sim: &mut SimState, staged: StagedEquip) {
    let bonding = sim.item_info(staged.item_id).map(|item| item.bonding);
    if bonding == Some(BIND_ON_EQUIP) {
        let inputs = sim.item_equip.inputs.entry(staged.identity).or_default();
        inputs.bound_marker = 1;
    }
}

fn apply(sim: &mut SimState, plan: &EquipPlan) -> ChangedSlots {
    let mut changes = ChangedSlots::default();
    if plan.stow_target {
        stow(sim, plan.target, &mut changes);
    }
    equip_from_source(sim, plan.source, plan.target, &mut changes);
    if let Some(hand) = plan.stow_other {
        stow(sim, hand, &mut changes);
    }
    recompute_equipment_stats(sim);
    changes
}

fn stow(sim: &mut SimState, slot: i32, changes: &mut ChangedSlots) {
    let destination = sim
        .inventory()
        .free_general_bag_slots()
        .next()
        .expect("the plan counted a free slot");
    stow_equipped_item(sim, slot, destination);
    changes.equipment.insert(slot);
    changes.bags.insert(destination.0);
}

fn refuse(state: &mut LuaState, identity: u64, refusal: Refusal) -> LuaResult<()> {
    if holds_identity(state, identity)? {
        cursor_model::clear(state)?;
    }
    let name = match refusal {
        Refusal::NotEquippable => "NOT_EQUIPPABLE",
        Refusal::WrongSlot => "WRONG_SLOT",
        Refusal::NoDualWield => "2HSKILLNOTFOUND",
        Refusal::NoSkill => "CANT_EQUIP_SKILL",
        Refusal::WrongClass => "CANT_EQUIP_EVER",
        Refusal::InCombat => "NOT_IN_COMBAT",
        Refusal::NoRoom => "INV_FULL",
        Refusal::LevelTooLow(level) => return publish_level_error(state, level),
        Refusal::Busy => return Ok(()),
    };
    dispatch_named_game_error(
        state,
        &format!("LE_GAME_ERR_{name}"),
        &format!("ERR_{name}"),
    )
}

fn publish_level_error(state: &mut LuaState, level: u16) -> LuaResult<()> {
    let format = client_string(state, "ERR_CANT_EQUIP_LEVEL_I")?;
    let text = val_to_string(state, format).unwrap_or_default();
    let message = create_string(state, &text.replacen("%d", &level.to_string(), 1));
    dispatch_game_error(state, "LE_GAME_ERR_CANT_EQUIP_LEVEL_I", message)
}
