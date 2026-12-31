//! Retail pet commands from R88h191 (70688) and the selected Blizzard consumers.
//! The Classic clients use the same orders and reaction state.

use super::CURRENT_PET_SLOT;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::targeting_verbs::resolve_unit_snapshot;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::{PetActionSlot, PetOrder, PetState, WorldState};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

// VERIFIED: R88h191 cached reaction values and ordinary dismissal delay.
const PASSIVE: u8 = 0;
// INFERRED: the original order of the two stances that Retail removed.
pub(super) const DEFENSIVE: u8 = 1;
const AGGRESSIVE: u8 = 2;
const ASSIST: u8 = 3;
pub(super) const DEFENSIVE_ASSIST: u8 = 4;
const DISMISS_DELAY: f64 = 10_000.0;
/// The native limit is 8 for two kinds of names (UNKNOWN which); they have no model.
const MAX_NAME_LENGTH: usize = 12;

/// INFERRED on Forever: its pet bar, pet menu, spellbook and slash commands call the same functions
/// (`Shared/PetActionBar.lua:386`, `UnitPopupSharedButtonMixins.lua:1125`).
pub(super) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    let functions: &[(&str, fn(&mut LuaState) -> LuaResult<u32>)] = &[
        ("PetAggressiveMode", retired_reaction),
        ("PetDefensiveMode", retired_reaction),
        ("PetDefensiveAssistMode", defensive_assist),
        ("PetPassiveMode", passive),
        ("PetCanBeAbandoned", can_abandon),
        ("PetCanBeDismissed", can_dismiss),
        ("PetHasSpellbook", super::pet_has_action_bar),
        ("IsPetActive", is_active),
        ("PetDismiss", dismiss),
        ("PetUsesPetFrame", uses_pet_frame),
    ];
    for (name, function) in functions {
        LuaApiMut::register_function(lua, *name, *function)?;
    }
    #[cfg(modern_retail_api)]
    register_old_queries(lua)?;
    register_orders(lua)
}

/// No stock file calls these (clean-room answer 651i).
#[cfg(modern_retail_api)]
fn register_old_queries(lua: &mut rilua::Lua) -> crate::Result<()> {
    use crate::c_api::helpers::push_nil;
    // INFERRED: usable while a pet is there. VERIFIED: false without a player.
    LuaApiMut::register_function(lua, "GetPetActionsUsable", is_active)?;
    // No modeled pet has a timer.
    LuaApiMut::register_function(lua, "GetPetTimeRemaining", push_nil::<()>)?;
    LuaApiMut::register_function(lua, "IsPetAttackActive", is_attack_active)?;
    LuaApiMut::register_function(lua, "PetStopAttack", stop_attack)?;
    LuaApiMut::register_function(lua, "SetSpellbookPetAction", set_spellbook_action)?;
    Ok(())
}

#[cfg(modern_retail_api)]
fn attacks(pet: &PetState) -> bool {
    pet.is_present() && matches!(pet.order, Some(PetOrder::Attack(_)))
}

#[cfg(modern_retail_api)]
fn is_attack_active(state: &mut LuaState) -> LuaResult<u32> {
    let active = attacks(&borrow_state(state)?.pet);
    state.push(Val::Bool(active));
    Ok(1)
}

/// VERIFIED: nothing happens without an attack. INFERRED: the pet follows the player again.
#[cfg(modern_retail_api)]
fn stop_attack(state: &mut LuaState) -> LuaResult<u32> {
    if !attacks(&borrow_state(state)?.pet) {
        return Ok(0);
    }
    borrow_state_mut(state)?.pet.order = Some(PetOrder::Follow);
    fire_named_event_state(state, "PET_BAR_UPDATE", &[]);
    Ok(0)
}

/// `SetSpellbookPetAction(slot, target)`. Only the slot check is known; the command of each slot is
/// UNKNOWN, so an accepted call does nothing. INFERRED: the error texts.
#[cfg(modern_retail_api)]
fn set_spellbook_action(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: SetSpellbookPetAction(slot, target)";
    let slot = crate::lua_api::globals::real::stdlib_arguments::usage_integer(state, usage)?;
    match slot {
        1..=7 => Ok(0),
        _ => Err(rilua::runtime_error(
            "Invalid slot in SetSpellbookPetAction",
        )),
    }
}

/// Wrath calls these in `FrameXML/ChatFrame.lua:1337-1378` and `UnitPopup.lua:796-808,1274`;
/// Mists, Era and Anniversary in `Blizzard_ChatFrameBase/Shared/SlashCommands.lua:660-745`.
pub(super) fn register_classic(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "PetPassiveMode", passive)?;
    LuaApiMut::register_function(lua, "PetDefensiveMode", defensive)?;
    // VERIFIED on Mists (clean room answer 113): the function is an empty native body.
    let aggressive: rilua::RustFn = if ACTIVE == ClientProfile::Mists {
        retired_reaction
    } else {
        aggressive
    };
    LuaApiMut::register_function(lua, "PetAggressiveMode", aggressive)?;
    LuaApiMut::register_function(lua, "PetCanBeAbandoned", can_abandon)?;
    LuaApiMut::register_function(lua, "PetCanBeRenamed", can_rename)?;
    LuaApiMut::register_function(lua, "PetCanBeDismissed", can_dismiss)?;
    LuaApiMut::register_function(lua, "PetDismiss", dismiss)?;
    LuaApiMut::register_function(lua, "PetRename", rename)?;
    LuaApiMut::register_function(lua, "PetAbandon", abandon)?;
    if ACTIVE != ClientProfile::Wrath {
        LuaApiMut::register_function(lua, "PetUsesPetFrame", uses_pet_frame)?;
        let has_spellbook = crate::lua_api::globals::real::pet_spell_book::pet_has_spellbook;
        LuaApiMut::register_function(lua, "PetHasSpellbook", has_spellbook)?;
        LuaApiMut::register_function(lua, "PetDefensiveAssistMode", defensive_assist)?;
        LuaApiMut::register_function(lua, "IsPetAssistAvailable", is_assist_available)?;
        LuaApiMut::register_function(lua, "IsPetActive", is_active)?;
    }
    register_orders(lua)
}

/// The pet tab of the Mists talent window is grey without a pet
/// (`Blizzard_TalentUI/Mists/Blizzard_TalentUI.lua:1159`). INFERRED: a companion pet does not count.
fn is_active(state: &mut LuaState) -> LuaResult<u32> {
    let is_active = borrow_state(state)?.pet.is_present();
    state.push(Val::Bool(is_active));
    Ok(1)
}

/// `/petassist` of Mists, Era and Anniversary (`Classic/SlashCommandsOverrides.lua:18`) sets the
/// stance only after a true result. VERIFIED: always true on Mists (clean room answer 117).
/// INFERRED: false on the others.
fn is_assist_available(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(ACTIVE == ClientProfile::Mists));
    Ok(1)
}

/// `Classic/PetFrame.lua:165` and `Mainline/PetFrame.lua` (`UpdateShownState`) show the frame of a visible pet only after a true result.
/// VERIFIED on Mists and Retail (clean-room answer 161): false without a pet, true for a normal pet.
/// A possessed unit and a vehicle have no model.
fn uses_pet_frame(state: &mut LuaState) -> LuaResult<u32> {
    let present = borrow_state(state)?.pet.is_present();
    state.push(Val::Bool(present));
    Ok(1)
}

fn register_orders(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "PetAttack", attack)?;
    LuaApiMut::register_function(lua, "PetFollow", follow)?;
    LuaApiMut::register_function(lua, "PetWait", wait)?;
    Ok(())
}

// VERIFIED: both obsolete stance commands share the native zero-value no-op.
fn retired_reaction(_: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn defensive_assist(state: &mut LuaState) -> LuaResult<u32> {
    set_reaction(state, DEFENSIVE_ASSIST)
}

fn defensive(state: &mut LuaState) -> LuaResult<u32> {
    set_reaction(state, DEFENSIVE)
}

fn aggressive(state: &mut LuaState) -> LuaResult<u32> {
    set_reaction(state, AGGRESSIVE)
}

fn passive(state: &mut LuaState) -> LuaResult<u32> {
    set_reaction(state, PASSIVE)
}

fn set_reaction(state: &mut LuaState, reaction: u8) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        if sim.pet.icon.is_none() {
            return Ok(0);
        }
        sim.pet.reaction = reaction;
    }
    fire_named_event_state(state, "PET_BAR_UPDATE", &[]);
    Ok(0)
}

/// A click on an order or stance of the pet bar. INFERRED: it does the same as the function of
/// that order or stance; `unit` is the target of an attack.
pub(super) fn run_bar_command(state: &mut LuaState, token: &str, unit: &str) -> LuaResult<u32> {
    match token {
        "PET_ACTION_ATTACK" => attack_unit(state, unit),
        "PET_ACTION_FOLLOW" => follow(state),
        "PET_ACTION_WAIT" => wait(state),
        "PET_ACTION_MOVE_TO" => move_to(state),
        "PET_MODE_PASSIVE" => passive(state),
        "PET_MODE_DEFENSIVE" => defensive(state),
        "PET_MODE_AGGRESSIVE" => aggressive(state),
        "PET_MODE_ASSIST" => set_reaction(state, ASSIST),
        "PET_MODE_DEFENSIVEASSIST" => defensive_assist(state),
        _ => Ok(0),
    }
}

fn attack(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    attack_unit(state, &unit)
}

/// INFERRED: an accepted order updates the bar, as the other orders do.
fn attack_unit(state: &mut LuaState, unit: &str) -> LuaResult<u32> {
    let token = if unit.is_empty() { "target" } else { unit };
    let target = {
        let sim = borrow_state(state)?;
        if sim.pet.icon.is_none() {
            return Ok(0);
        }
        resolve_unit_snapshot(&sim, token).filter(|target| target.is_enemy && target.health > 0)
    };
    // VERIFIED R88h191 (Retail 70688): the cursor reset precedes the
    // final request decision, including a failed per-unit acceptance check.
    super::super::cursor_presentation::reset_cursor(state)?;
    if let Some(target) = target {
        borrow_state_mut(state)?.pet.order = Some(PetOrder::Attack(target.guid));
        fire_named_event_state(state, "PET_BAR_UPDATE", &[]);
    }
    Ok(0)
}

fn follow(state: &mut LuaState) -> LuaResult<u32> {
    set_position_order(state, PetOrder::Follow)
}

fn wait(state: &mut LuaState) -> LuaResult<u32> {
    set_position_order(state, PetOrder::Stay)
}

fn set_position_order(state: &mut LuaState, order: PetOrder) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        if sim.pet.icon.is_none() {
            return Ok(0);
        }
        sim.pet.order = Some(order);
        sim.pet.move_to_pending = false;
        sim.pet.move_to_screen_click_started = false;
    }
    fire_named_event_state(state, "PET_BAR_UPDATE", &[]);
    super::super::cursor_presentation::reset_cursor(state)
}

pub(super) fn move_to(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    if sim.pet.icon.is_some() {
        sim.pet.move_to_pending = true;
        sim.pet.move_to_screen_click_started = false;
    }
    Ok(0)
}

pub(super) fn project_command_slot(pet: &PetState, slot: &mut PetActionSlot) {
    if !slot.is_token {
        return;
    }
    let token = slot.name.as_deref().unwrap_or_default();
    if let Some(active) = reaction_active(pet, token).or_else(|| order_active(pet, token)) {
        slot.is_active = active;
    }
}

fn reaction_active(pet: &PetState, token: &str) -> Option<bool> {
    match token {
        "PET_MODE_ASSIST" => Some(pet.control_mask & 4 == 0 && pet.reaction == ASSIST),
        "PET_MODE_DEFENSIVEASSIST" => Some(pet.icon.is_some() && pet.reaction == DEFENSIVE_ASSIST),
        "PET_MODE_PASSIVE" => Some(pet.icon.is_some() && pet.reaction == PASSIVE),
        "PET_MODE_DEFENSIVE" if ACTIVE.is_classic() => Some(pet.reaction == DEFENSIVE),
        "PET_MODE_AGGRESSIVE" if ACTIVE.is_classic() => Some(pet.reaction == AGGRESSIVE),
        _ => None,
    }
}

fn order_active(pet: &PetState, token: &str) -> Option<bool> {
    let order = pet.order.as_ref()?;
    match token {
        "PET_ACTION_ATTACK" => Some(matches!(order, PetOrder::Attack(_))),
        "PET_ACTION_FOLLOW" => Some(matches!(order, PetOrder::Follow)),
        "PET_ACTION_WAIT" => Some(matches!(order, PetOrder::Stay)),
        _ => None,
    }
}

fn can_abandon(state: &mut LuaState) -> LuaResult<u32> {
    let allowed = {
        let sim = borrow_state(state)?;
        sim.pet.icon.is_some() && sim.pet.can_abandon
    };
    state.push(Val::Bool(allowed));
    Ok(1)
}

/// The other clients replace the only caller with a test of `PetCanBeAbandoned`
/// (`Blizzard_UnitPopup`, `UnitPopupPetRenameButtonMixin:CanShow`).
fn can_rename(state: &mut LuaState) -> LuaResult<u32> {
    let allowed = {
        let sim = borrow_state(state)?;
        sim.pet.icon.is_some() && sim.pet.can_rename
    };
    state.push(Val::Bool(allowed));
    Ok(1)
}

fn can_dismiss(state: &mut LuaState) -> LuaResult<u32> {
    let allowed = {
        let sim = borrow_state(state)?;
        sim.pet.icon.is_none() || !sim.pet.dismissal_restricted
    };
    state.push(Val::Bool(allowed));
    Ok(1)
}

fn dismiss(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        if sim.pet.icon.is_none() || sim.pet.dismissal_restricted {
            return Ok(0);
        }
        sim.pet.dismiss_requested = true;
    }
    fire_named_event_state(state, "PET_DISMISS_START", &[Val::Num(DISMISS_DELAY)]);
    Ok(0)
}

/// The dialog `PETRENAMECONFIRM` calls this: Wrath `StaticPopup.lua:1115`, others
/// `Classic/GameDialogDefs.lua:281`. VERIFIED on Mists (clean room answer 119): an
/// empty or missing name and a name above the limit are refused, and the tests of
/// `PetCanBeRenamed` apply again. INFERRED: the other clients, the event, and a name of spaces.
fn rename(state: &mut LuaState) -> LuaResult<u32> {
    let name = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    if name.trim().is_empty() || name.chars().count() > MAX_NAME_LENGTH {
        return Ok(0);
    }
    {
        let mut sim = borrow_state_mut(state)?;
        if sim.pet.icon.is_none() || !sim.pet.can_rename {
            return Ok(0);
        }
        if let Some(Some(record)) = sim.stable_pet_slots.get_mut(&CURRENT_PET_SLOT) {
            record.rename(&name);
        }
        sim.pet.can_rename = false;
        sim.pet.name = Some(name);
    }
    let unit = create_string(state, "pet");
    fire_named_event_state(state, "UNIT_NAME_UPDATE", &[unit]);
    Ok(0)
}

fn in_arena(world: &WorldState) -> bool {
    world.in_instance && world.instance_type == "arena"
}

/// The dialog `ABANDON_PET` calls this: Wrath `StaticPopup.lua:1676`, others
/// `Classic/GameDialogDefs.lua:745`. VERIFIED on Mists (clean room answer 119):
/// no test of the rename permission or the owner, and a refusal on one map type (INFERRED: arena).
/// INFERRED: the events, those of each pet change.
fn abandon(state: &mut LuaState) -> LuaResult<u32> {
    let is_new_book = {
        let mut sim = borrow_state_mut(state)?;
        if sim.pet.icon.is_none() || in_arena(&sim.world) {
            return Ok(0);
        }
        sim.stable_pet_slots.remove(&CURRENT_PET_SLOT);
        super::change::replace_pet(&mut sim, PetState::default())
    };
    super::change::publish_pet_change(state, is_new_book)?;
    Ok(0)
}
