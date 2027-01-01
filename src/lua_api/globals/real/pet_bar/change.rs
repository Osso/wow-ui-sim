//! The arrival and the departure of the pet: one place that sends the pet events.
//! See `docs/specs/classic-command-globals.md`.

use super::commands::{DEFENSIVE, DEFENSIVE_ASSIST};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, table_get, val_to_string,
};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::{PetActionSlot, PetOrder, PetState, PetVitals, SimState};
use crate::lua_bridge::{TableBuilder, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

/// (slot index, name token, texture token) of the bar of a new pet. INFERRED: the slots.
const COMMAND_SLOTS: [(usize, &str, &str); 6] = [
    (0, "PET_ACTION_ATTACK", "PET_ATTACK_TEXTURE"),
    (1, "PET_ACTION_FOLLOW", "PET_FOLLOW_TEXTURE"),
    (2, "PET_ACTION_WAIT", "PET_WAIT_TEXTURE"),
    THIRD_STANCE,
    DEFENSIVE_STANCE,
    (9, "PET_MODE_PASSIVE", "PET_PASSIVE_TEXTURE"),
];

/// VERIFIED on Mists (answer 113) and Retail: the aggressive stance does nothing. INFERRED: these
/// clients, PTR and Forever have the assist stance in its place.
const THIRD_STANCE: (usize, &str, &str) = match ACTIVE {
    ClientProfile::Wrath | ClientProfile::Era | ClientProfile::Anniversary => {
        (7, "PET_MODE_AGGRESSIVE", "PET_AGGRESSIVE_TEXTURE")
    }
    _ => (7, "PET_MODE_ASSIST", "PET_ASSIST_TEXTURE"),
};

/// VERIFIED on Retail: `PetDefensiveMode` does nothing; `PetDefensiveAssistMode` replaces it.
/// INFERRED on PTR and Forever.
const DEFENSIVE_STANCE: (usize, &str, &str) = if ACTIVE.shares_retail_12_api() {
    (8, "PET_MODE_DEFENSIVEASSIST", "PET_DEFENSIVEASSIST_TEXTURE")
} else {
    (8, "PET_MODE_DEFENSIVE", "PET_DEFENSIVE_TEXTURE")
};

/// The stance of a new pet.
const START_REACTION: u8 = if ACTIVE.shares_retail_12_api() {
    DEFENSIVE_ASSIST
} else {
    DEFENSIVE
};

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetPet", set_pet)?
        .set_function("ClearPet", clear_pet)
}

/// `A_Admin.SetPet({ icon, name, level, health, ... })` gives the player a new pet.
fn set_pet(state: &mut LuaState) -> LuaResult<u32> {
    let record = stack_val(state, 1);
    if !matches!(record, Val::Table(_)) {
        return Err(runtime_error("SetPet: expected a table"));
    }
    let pet = read_pet(state, record)?;
    let is_new_book = {
        let mut sim = borrow_state_mut(state)?;
        let is_new_book = replace_pet(&mut sim, pet);
        fill_command_slots(&mut sim.pet_actions);
        is_new_book
    };
    publish_pet_change(state, is_new_book)?;
    Ok(0)
}

fn clear_pet(state: &mut LuaState) -> LuaResult<u32> {
    dismiss_pet(state)?;
    Ok(0)
}

/// The unit "pet" leaves and the pet events follow. Nothing without a pet.
pub(crate) fn dismiss_pet(state: &mut LuaState) -> LuaResult<()> {
    let is_new_book = {
        let mut sim = borrow_state_mut(state)?;
        if !sim.pet.is_present() {
            return Ok(());
        }
        replace_pet(&mut sim, PetState::default())
    };
    publish_pet_change(state, is_new_book)
}

/// Empties the pet bar. The companion pet is a different unit and stays. The result: are the
/// abilities in the pet spellbook different now?
pub(super) fn replace_pet(sim: &mut SimState, pet: PetState) -> bool {
    let is_new_book = sim.pet.spells != pet.spells;
    sim.usability_watch.mark_dirty();
    sim.pet_actions.fill(PetActionSlot::default());
    *sim.pet = PetState {
        summoned_battle_pet_guid: sim.pet.summoned_battle_pet_guid.take(),
        ..pet
    };
    is_new_book
}

/// VERIFIED on Mists (clean-room answer 161): `PET_UI_CLOSE` only for a new hunter pet, then
/// `UNIT_PET` and `PET_BAR_UPDATE`. `PET_UI_UPDATE` comes from a separate update of a present pet,
/// after `PET_BAR_UPDATE`. INFERRED: the same on the other clients, and one bar update for both.
/// UNKNOWN: the position of `SPELLS_CHANGED`, which the spellbook needs to drop the old rows.
pub(super) fn publish_pet_change(state: &mut LuaState, is_new_book: bool) -> LuaResult<()> {
    let (is_present, is_hunter_pet) = {
        let sim = borrow_state(state)?;
        (sim.pet.is_present(), sim.has_hunter_pet())
    };
    if is_hunter_pet {
        fire_named_event_state(state, "PET_UI_CLOSE", &[]);
    }
    let owner = create_string(state, "player");
    fire_named_event_state(state, "UNIT_PET", &[owner]);
    fire_named_event_state(state, "PET_BAR_UPDATE", &[]);
    if is_present {
        fire_named_event_state(state, "PET_UI_UPDATE", &[]);
    }
    if is_new_book {
        fire_named_event_state(state, "SPELLS_CHANGED", &[]);
    }
    Ok(())
}

fn fill_command_slots(slots: &mut [PetActionSlot]) {
    for (index, name, texture) in COMMAND_SLOTS {
        if let Some(slot) = slots.get_mut(index) {
            *slot = PetActionSlot {
                has_action: true,
                name: Some(name.into()),
                texture: Some(texture.into()),
                is_token: true,
                is_attack: name == "PET_ACTION_ATTACK",
                ..PetActionSlot::default()
            };
        }
    }
}

fn read_pet(state: &mut LuaState, record: Val) -> LuaResult<PetState> {
    Ok(PetState {
        icon: Some(required_text(state, record, "icon")?),
        name: Some(required_text(state, record, "name")?),
        vitals: Some(read_vitals(state, record)?),
        happiness: number(state, record, "happiness"),
        damage_percent: number(state, record, "damagePercent"),
        loyalty_rate: number(state, record, "loyaltyRate"),
        xp: number(state, record, "xp"),
        xp_max: number(state, record, "xpMax"),
        can_abandon: flag(state, record, "canAbandon"),
        can_rename: flag(state, record, "canRename"),
        creature_family_id: read_family(state, record)?,
        reaction: START_REACTION,
        order: Some(PetOrder::Follow),
        ..PetState::default()
    })
}

fn read_family(state: &mut LuaState, record: Val) -> LuaResult<Option<u32>> {
    let id = match table_get(state, record, "creatureFamilyID") {
        Val::Nil => return Ok(None),
        Val::Num(id) => id as u32,
        _ => 0,
    };
    let family = crate::c_api::creature_family::by_id(id);
    let family = family.ok_or_else(|| runtime_error("SetPet: unknown creatureFamilyID"))?;
    Ok(Some(family.id))
}

fn read_vitals(state: &mut LuaState, record: Val) -> LuaResult<PetVitals> {
    let vitals = PetVitals {
        level: number(state, record, "level"),
        health: number(state, record, "health"),
        health_max: number(state, record, "healthMax"),
        power: number(state, record, "power"),
        power_max: number(state, record, "powerMax"),
        power_type: number(state, record, "powerType"),
    };
    if vitals.level < 1 || vitals.health_max < 1 {
        return Err(runtime_error("SetPet: expected level and healthMax"));
    }
    Ok(vitals)
}

fn required_text(state: &mut LuaState, record: Val, key: &str) -> LuaResult<String> {
    let value = table_get(state, record, key);
    val_to_string(state, value).ok_or_else(|| runtime_error(format!("SetPet: expected {key}")))
}

/// An absent field is 0.
fn number(state: &mut LuaState, record: Val, key: &str) -> i32 {
    match table_get(state, record, key) {
        Val::Num(value) => value as i32,
        _ => 0,
    }
}

fn flag(state: &mut LuaState, record: Val, key: &str) -> bool {
    matches!(table_get(state, record, key), Val::Bool(true))
}
