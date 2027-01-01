//! Retail Pet Journal collection and loadout mutations from the original consumer.

use crate::lua_api::globals::real::cursor_model;
#[cfg(feature = "retail-12-1-5")]
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::{CursorInfo, SimState};
use crate::lua_api::state_types::PetData;
use crate::lua_bridge::{FromStack, IntoStack, stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

// Blizzard_PetCollection.lua:2 declares MAX_ACTIVE_PETS = 3.
#[cfg(feature = "retail-12-1-5")]
const LOADOUT_SIZE: usize = 3;

#[derive(Debug, Clone, Default)]
#[cfg(feature = "retail-12-1-5")]
pub(crate) struct PetJournalState {
    pub(super) filters: PetFilters,
    loadout: [Option<LoadoutPet>; LOADOUT_SIZE],
    pub(super) sort_parameter: i32,
    retired_ids: std::collections::HashSet<String>,
}

#[cfg(feature = "retail-12-1-5")]
pub(super) const ABILITY_SLOT_COUNT: usize = 3;

#[derive(Debug, Clone)]
#[cfg(feature = "retail-12-1-5")]
struct LoadoutPet {
    id: String,
    abilities: [u32; ABILITY_SLOT_COUNT],
}

// LE_PET_JOURNAL_FILTER_* from enum_data/missing_constants.lua:1312–1315.
// The default exposes the complete stock journal; the native defaults are unknown.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg(feature = "retail-12-1-5")]
pub(super) struct PetFilters {
    collection: [bool; 4],
    families: [bool; 10],
    sources: [bool; 10],
}

#[cfg(feature = "retail-12-1-5")]
impl Default for PetFilters {
    fn default() -> Self {
        Self {
            collection: [true; 4],
            families: [true; 10],
            sources: [true; 10],
        }
    }
}

#[cfg(feature = "retail-12-1-5")]
impl PetFilters {
    pub(super) fn includes(&self, pet: &PetData) -> bool {
        let collection_filter = if pet.is_collected { 0 } else { 1 };
        let battle_filter = if pet.quality > 0 { 2 } else { 3 };
        self.collection[collection_filter]
            && self.collection[battle_filter]
            && selected(&self.families, pet.pet_type_index())
            && pet.source_index.map_or_else(
                || self.sources.iter().any(|flag| *flag),
                |index| selected(&self.sources, index),
            )
    }
}

pub(super) fn register_collection(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    for (name, function) in [
        ("SetFavorite", set_favorite as rilua::RustFn),
        ("PetIsFavorite", is_favorite),
        ("HasFavoritePets", has_favorites),
        ("PickupPet", pickup_pet),
    ] {
        table_set_rust_fn_static(state, ns, name, function)?;
    }
    Ok(())
}

// VERIFIED R88h218: the selected Classic dropdown (Blizzard_PetCollection.lua
// 89–109, 710–723) enables both ownership categories independently by default.
#[cfg(feature = "client-wowforever")]
#[derive(Debug, Clone)]
pub(crate) struct OwnershipFilters([bool; 2]);

#[cfg(feature = "client-wowforever")]
impl Default for OwnershipFilters {
    fn default() -> Self {
        Self([true; 2])
    }
}

#[cfg(feature = "client-wowforever")]
impl OwnershipFilters {
    pub(super) fn includes(&self, pet: &PetData) -> bool {
        self.0[usize::from(!pet.is_collected)]
    }
}

#[cfg(feature = "client-wowforever")]
pub(super) fn register_ownership_filters(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "IsFilterChecked", is_ownership_checked)?;
    table_set_rust_fn_static(state, ns, "SetFilterChecked", set_ownership_checked)
}

#[cfg(feature = "client-wowforever")]
fn ownership_index(state: &LuaState) -> LuaResult<Option<usize>> {
    let index = u32::from_stack(state, 1)? as usize;
    // LE_PET_JOURNAL_FILTER_COLLECTED=1, NOT_COLLECTED=2.
    Ok(index.checked_sub(1).filter(|&index| index < 2))
}

#[cfg(feature = "client-wowforever")]
fn is_ownership_checked(state: &mut LuaState) -> LuaResult<u32> {
    let index = ownership_index(state)?;
    let sim = borrow_state(state)?;
    let checked = index.is_some_and(|i| sim.world.forever_pet_filters.0[i]);
    drop(sim);
    checked.into_stack(state)
}

#[cfg(feature = "client-wowforever")]
fn set_ownership_checked(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = ownership_index(state)? else {
        return Ok(0);
    };
    let checked = bool::from_stack(state, 2)?;
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let value = &mut sim.world.forever_pet_filters.0[index];
        let changed = *value != checked;
        *value = checked;
        changed
    };
    if changed {
        publish_list_update(state);
    }
    Ok(0)
}

#[cfg(feature = "retail-12-1-5")]
pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    for (name, function) in [
        ("SetCustomName", set_custom_name as rilua::RustFn),
        ("SetPetLoadOutInfo", set_loadout),
        ("SetAbility", set_ability),
        ("GetPetLoadOutInfo", get_loadout),
        ("GetPetTeamAverageLevel", team_average_level),
        ("PetIsSlotted", is_slotted),
        ("SetFilterChecked", set_filter),
        ("IsFilterChecked", is_filter_checked),
        ("SetDefaultFilters", reset_filters),
        ("IsUsingDefaultFilters", uses_default_filters),
    ] {
        table_set_rust_fn_static(state, ns, name, function)?;
    }
    register_journal_filters(state, ns)?;
    table_set_rust_fn_static(state, ns, "ReleasePetByID", release_pet)
}

/// VERIFIED (SpellName of 1.60.1.70707): Forever has no spell 119467, which opens the first slot.
/// Thus no slot takes a pet and a team has no level.
#[cfg(feature = "client-wowforever")]
pub(super) fn register_locked_loadout(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "SetPetLoadOutInfo", |_| Ok(0))?;
    table_set_rust_fn_static(state, ns, "GetPetTeamAverageLevel", |state| {
        state.push(Val::Num(0.0));
        Ok(1)
    })
}

fn publish_list_update(state: &mut LuaState) {
    fire_named_event_state(state, "PET_JOURNAL_LIST_UPDATE", &[]);
}

fn owned_pet_mut<'a>(sim: &'a mut SimState, id: &str) -> Option<&'a mut PetData> {
    sim.world
        .pets
        .iter_mut()
        .find(|p| p.is_collected && p.pet_id == id)
}

// Blizzard_PetCollection.lua:20-32 passes the name or empty string to reset it.
#[cfg(feature = "retail-12-1-5")]
fn set_custom_name(state: &mut LuaState) -> LuaResult<u32> {
    let id = String::from_stack(state, 1)?;
    let name = String::from_stack(state, 2)?;
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let Some(pet) = owned_pet_mut(&mut sim, &id) else {
            return Ok(0);
        };
        let new_name = (!name.is_empty()).then_some(name);
        let changed = pet.custom_name != new_name;
        pet.custom_name = new_name;
        changed
    };
    if changed {
        publish_list_update(state);
    }
    Ok(0)
}

// Blizzard_PetCollection.lua:930-934 sends numeric 0/1, not Lua truthiness.
fn set_favorite(state: &mut LuaState) -> LuaResult<u32> {
    let id = String::from_stack(state, 1)?;
    let favorite = favorite_flag(state)?;
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let Some(pet) = owned_pet_mut(&mut sim, &id) else {
            return Ok(0);
        };
        let changed = pet.is_favorite != favorite;
        pet.is_favorite = favorite;
        changed
    };
    if changed {
        publish_list_update(state);
    }
    Ok(0)
}

fn favorite_flag(state: &LuaState) -> LuaResult<bool> {
    match stack_val(state, 2) {
        Val::Num(0.0) => Ok(false),
        Val::Num(1.0) => Ok(true),
        Val::Bool(value) => Ok(value),
        _ => Err(rilua::runtime_error(
            "SetFavorite expects 0, 1 or a boolean",
        )),
    }
}

fn is_favorite(state: &mut LuaState) -> LuaResult<u32> {
    let id = String::from_stack(state, 1)?;
    let favorite =
        super::find_pet_by_pet_id(state, &id).is_some_and(|p| p.is_collected && p.is_favorite);
    favorite.into_stack(state)
}

fn has_favorites(state: &mut LuaState) -> LuaResult<u32> {
    let favorite = borrow_state(state)?
        .world
        .pets
        .iter()
        .any(|p| p.is_collected && p.is_favorite);
    favorite.into_stack(state)
}

fn owned_pet(state: &LuaState, id: &str) -> Option<PetData> {
    super::find_pet_by_pet_id(state, id).filter(|p| p.is_collected)
}

// The original list item forwards its GUID into PickupPet at line 1055.
fn pickup_pet(state: &mut LuaState) -> LuaResult<u32> {
    let id = String::from_stack(state, 1)?;
    if owned_pet(state, &id).is_some() {
        cursor_model::place(state, CursorInfo::BattlePet { pet_id: id })?;
        cursor_model::legacy_changed(state);
    }
    Ok(0)
}

#[cfg(feature = "retail-12-1-5")]
fn loadout_slot(state: &LuaState) -> LuaResult<Option<usize>> {
    let slot = u32::from_stack(state, 1)? as usize;
    Ok(slot.checked_sub(1).filter(|&slot| slot < LOADOUT_SIZE))
}

// Blizzard_PetCollection.xml:571-603 consumes the cursor GUID and puts it in a one-based slot.
// INFERRED (tooltip-320b): a locked slot rejects the assignment. The
// pinned consumer only shows a plate's setButton for unlocked slots
// (Blizzard_PetCollection.lua:1057-1065) and clears petID in the
// locked branch (:546-577), so no UI path assigns into a locked slot;
// rejecting keeps GetPetLoadOutInfo (id, locked) coherent.
#[cfg(feature = "retail-12-1-5")]
fn set_loadout(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = loadout_slot(state)? else {
        return Ok(0);
    };
    {
        let sim = borrow_state(state)?;
        if loadout_slot_locked(&sim, slot) {
            return Ok(0);
        }
    }
    let id = String::from_stack(state, 2)?;
    let Some(pet) = owned_pet(state, &id) else {
        return Ok(0);
    };
    if pet.quality <= 0 {
        return Ok(0);
    }
    let mut sim = borrow_state_mut(state)?;
    if loadout_slot_locked(&sim, slot) {
        return Ok(0);
    }
    let loadout = &mut sim.world.pet_journal_state.loadout;
    if let Some(previous) = loadout
        .iter()
        .position(|p| p.as_ref().is_some_and(|p| p.id == id))
    {
        loadout.swap(slot, previous);
    } else {
        loadout[slot] = Some(LoadoutPet {
            id,
            abilities: super::abilities::default_loadout_abilities(pet.species_id),
        });
    }
    drop(sim);
    publish_list_update(state);
    Ok(0)
}

// INFERRED (R88h210): Shared/Blizzard_PetCollection.xml:773–783 passes the
// loadout slot, ability position and chosen ID before it rereads the loadout.
#[cfg(feature = "retail-12-1-5")]
fn set_ability(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = loadout_slot(state)? else {
        return Ok(0);
    };
    let Some(index) = (u32::from_stack(state, 2)? as usize).checked_sub(1) else {
        return Ok(0);
    };
    let ability = u32::from_stack(state, 3)?;
    if set_unlocked_ability(&mut *borrow_state_mut(state)?, slot, index, ability).is_some() {
        publish_list_update(state);
    }
    Ok(0)
}

#[cfg(feature = "retail-12-1-5")]
fn set_unlocked_ability(sim: &mut SimState, slot: usize, index: usize, ability: u32) -> Option<()> {
    let loadout = sim.world.pet_journal_state.loadout[slot].as_mut()?;
    let selected = loadout.abilities.get_mut(index)?;
    if *selected == ability {
        return None;
    }
    let pet = sim
        .world
        .pets
        .iter()
        .find(|pet| pet.is_collected && pet.pet_id == loadout.id)?;
    let level = u32::try_from(pet.level).ok()?;
    if !super::abilities::is_unlocked_choice(pet.species_id, level, index, ability) {
        return None;
    }
    *selected = ability;
    Some(())
}

// PetJournalInfoDocumentation.lua:182-198 provides the five-result shape.
// VERIFIED (Retail consumer): Blizzard_PetCollection.lua:7-11,565-573
// gates slots 1-3 on knowing spell 119467 / earning achievements
// 7433 / 6566; the fifth result is the locked flag it branches on.
// INFERRED: native reads the same modeled earned/known state.
#[cfg(feature = "retail-12-1-5")]
fn get_loadout(state: &mut LuaState) -> LuaResult<u32> {
    let (pet, locked) = {
        let sim = borrow_state(state)?;
        let slot = loadout_slot(state)?;
        let pet = slot.and_then(|slot| sim.world.pet_journal_state.loadout[slot].clone());
        let locked = slot.is_some_and(|slot| loadout_slot_locked(&sim, slot));
        (pet, locked)
    };
    let (id, abilities) = match pet {
        Some(pet) => (create_string(state, &pet.id), pet.abilities),
        None => (Val::Nil, [0; 3]),
    };
    state.push(id);
    for ability in abilities {
        state.push(Val::Num(f64::from(ability)));
    }
    state.push(Val::Bool(locked));
    Ok(5)
}

#[cfg(feature = "retail-12-1-5")]
fn loadout_slot_locked(sim: &crate::lua_api::state::SimState, slot: usize) -> bool {
    match slot {
        0 => !crate::lua_api::globals::spellbook_data::player_knows_spell(sim, 119467),
        1 => !sim.world.earned_achievements.contains(&7433),
        2 => !sim.world.earned_achievements.contains(&6566),
        _ => false,
    }
}

// INFERRED: average the levels of present, owned pets in the active loadout.
// VERIFIED (clean-room answer 651i): an integer division, and 0 without a team.
#[cfg(feature = "retail-12-1-5")]
fn team_average_level(state: &mut LuaState) -> LuaResult<u32> {
    let (total, count) = {
        let sim = borrow_state(state)?;
        sim.world
            .pet_journal_state
            .loadout
            .iter()
            .flatten()
            .filter_map(|slot| {
                sim.world
                    .pets
                    .iter()
                    .find(|p| p.is_collected && p.pet_id == slot.id)
            })
            .fold((0, 0), |(sum, count), p| {
                (sum + i64::from(p.level), count + 1)
            })
    };
    let average = total.checked_div(count).unwrap_or(0);
    state.push(Val::Num(average as f64));
    Ok(1)
}

#[cfg(feature = "retail-12-1-5")]
fn is_slotted(state: &mut LuaState) -> LuaResult<u32> {
    let id = String::from_stack(state, 1)?;
    let slotted = borrow_state(state)?
        .world
        .pet_journal_state
        .loadout
        .iter()
        .flatten()
        .any(|p| p.id == id);
    slotted.into_stack(state)
}

#[cfg(feature = "retail-12-1-5")]
fn filter_slot(state: &LuaState) -> LuaResult<Option<usize>> {
    let index = u32::from_stack(state, 1)? as usize;
    Ok(index.checked_sub(1).filter(|&index| index < 4))
}

#[cfg(feature = "retail-12-1-5")]
fn is_filter_checked(state: &mut LuaState) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    let selected =
        filter_slot(state)?.is_some_and(|i| sim.world.pet_journal_state.filters.collection[i]);
    drop(sim);
    selected.into_stack(state)
}

#[cfg(feature = "retail-12-1-5")]
fn set_filter(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = filter_slot(state)? else {
        return Ok(0);
    };
    let selected = bool::from_stack(state, 2)?;
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let flags = &mut sim.world.pet_journal_state.filters.collection;
        let changed = flags[index] != selected;
        flags[index] = selected;
        changed
    };
    if changed {
        publish_list_update(state);
    }
    Ok(0)
}

#[cfg(feature = "retail-12-1-5")]
fn reset_filters(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.world.pet_journal_state.filters = PetFilters::default();
    publish_list_update(state);
    Ok(0)
}

#[cfg(feature = "retail-12-1-5")]
fn uses_default_filters(state: &mut LuaState) -> LuaResult<u32> {
    let default = borrow_state(state)?.world.pet_journal_state.filters == PetFilters::default();
    default.into_stack(state)
}

#[cfg(feature = "retail-12-1-5")]
fn register_journal_filters(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    for (name, function) in [
        ("IsPetTypeChecked", is_family as rilua::RustFn),
        ("IsPetSourceChecked", is_source),
        ("SetPetTypeFilter", set_family),
        ("SetPetSourceChecked", set_source),
        ("SetAllPetTypesChecked", set_all_families),
        ("SetAllPetSourcesChecked", set_all_sources),
        ("GetPetSortParameter", get_sort),
        ("SetPetSortParameter", set_sort),
    ] {
        table_set_rust_fn_static(state, ns, name, function)?;
    }
    Ok(())
}

#[cfg(feature = "retail-12-1-5")]
fn selected(flags: &[bool], index: i32) -> bool {
    index
        .checked_sub(1)
        .and_then(|i| flags.get(i as usize))
        .copied()
        .unwrap_or(false)
}

#[cfg(feature = "retail-12-1-5")]
fn is_family(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let value = selected(
        &borrow_state(state)?
            .world
            .pet_journal_state
            .filters
            .families,
        index,
    );
    value.into_stack(state)
}

#[cfg(feature = "retail-12-1-5")]
fn is_source(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let value = selected(
        &borrow_state(state)?.world.pet_journal_state.filters.sources,
        index,
    );
    value.into_stack(state)
}

#[cfg(feature = "retail-12-1-5")]
fn update_filter_group(state: &mut LuaState, family: bool, all: bool) -> LuaResult<u32> {
    let index = if all {
        None
    } else {
        Some(i32::from_stack(state, 1)?)
    };
    let checked = bool::from_stack(state, if all { 1 } else { 2 })?;
    {
        let mut sim = borrow_state_mut(state)?;
        let filters = &mut sim.world.pet_journal_state.filters;
        let flags = if family {
            &mut filters.families
        } else {
            &mut filters.sources
        };
        match index {
            None => flags.fill(checked),
            Some(index) => {
                if let Some(flag) = index.checked_sub(1).and_then(|i| flags.get_mut(i as usize)) {
                    *flag = checked;
                }
            }
        }
    }
    publish_list_update(state);
    Ok(0)
}

#[cfg(feature = "retail-12-1-5")]
fn set_family(state: &mut LuaState) -> LuaResult<u32> {
    update_filter_group(state, true, false)
}
#[cfg(feature = "retail-12-1-5")]
fn set_source(state: &mut LuaState) -> LuaResult<u32> {
    update_filter_group(state, false, false)
}
#[cfg(feature = "retail-12-1-5")]
fn set_all_families(state: &mut LuaState) -> LuaResult<u32> {
    update_filter_group(state, true, true)
}
#[cfg(feature = "retail-12-1-5")]
fn set_all_sources(state: &mut LuaState) -> LuaResult<u32> {
    update_filter_group(state, false, true)
}

#[cfg(feature = "retail-12-1-5")]
fn get_sort(state: &mut LuaState) -> LuaResult<u32> {
    let parameter = borrow_state(state)?.world.pet_journal_state.sort_parameter;
    parameter.into_stack(state)
}

// LE_SORT_BY_{NAME,LEVEL,RARITY,PETTYPE} from enum_data/missing_constants.lua:1338–1341.
#[cfg(feature = "retail-12-1-5")]
fn set_sort(state: &mut LuaState) -> LuaResult<u32> {
    let parameter = i32::from_stack(state, 1)?;
    if (0..=4).contains(&parameter) {
        borrow_state_mut(state)?
            .world
            .pet_journal_state
            .sort_parameter = parameter;
        publish_list_update(state);
    }
    Ok(0)
}

#[cfg(feature = "retail-12-1-5")]
fn release_pet(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let released = {
        let mut sim = borrow_state_mut(state)?;
        release_owned_pet(&mut sim, &guid)
    };
    if released {
        publish_list_update(state);
    }
    Ok(0)
}

#[cfg(feature = "retail-12-1-5")]
fn release_owned_pet(sim: &mut SimState, guid: &str) -> bool {
    if sim
        .world
        .pet_journal_state
        .loadout
        .iter()
        .flatten()
        .any(|pet| pet.id == guid)
    {
        return false;
    }
    let Some(pet) = owned_pet_mut(sim, guid).filter(|pet| pet.release_allowed) else {
        return false;
    };
    pet.is_collected = false;
    pet.pet_id.clear();
    pet.is_favorite = false;
    pet.custom_name = None;
    pet.release_allowed = false;
    remember_release(sim, guid);
    true
}

#[cfg(feature = "retail-12-1-5")]
fn remember_release(sim: &mut SimState, guid: &str) {
    sim.world
        .pet_journal_state
        .retired_ids
        .insert(guid.to_owned());
    if sim.pet.summoned_battle_pet_guid.as_deref() == Some(guid) {
        sim.pet.summoned_battle_pet_guid = None;
    }
}

#[cfg(feature = "retail-12-1-5")]
pub(crate) fn recollect_released_catalog_pet(sim: &mut SimState, species: u32) {
    let Some(index) = sim
        .world
        .pets
        .iter()
        .position(|pet| pet.species_id == species && pet.pet_id.is_empty())
    else {
        return;
    };
    let id = (1u64..)
        .map(|serial| format!("BattlePet-0-{serial:08X}"))
        .find(|id| {
            !sim.world.pet_journal_state.retired_ids.contains(id)
                && !sim.world.pets.iter().any(|pet| &pet.pet_id == id)
        })
        .expect("simulated pet GUID space exhausted");
    sim.world.pets[index].pet_id = id;
}
