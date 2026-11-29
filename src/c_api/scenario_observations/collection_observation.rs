// C_TransmogCollection.HasFavorites: Retail TransmogItemsDocumentation.lua:690; Forever TransmogItemsDocumentation.lua:700.
// C_ArtifactUI.DoesEquippedArtifactHaveAnyRelicsSlotted: ArtifactUIDocumentation.lua:120.
use super::{borrow_state, borrow_state_mut, project, read_input, register_methods};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct CollectionObservation {
    equipped_artifact_relic_item_ids: BTreeSet<u32>,
    favorite_appearance_ids: BTreeSet<u32>,
    pet_creatures: BTreeMap<u32, PetCreature>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PetCreature {
    species_id: u32,
    max_allowed: u32,
}

pub(super) fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let observation = read_input(state)?;
    borrow_state_mut(state)?
        .scenario_observations
        .collection_observation = observation;
    Ok(0)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_ArtifactUI",
        &[("DoesEquippedArtifactHaveAnyRelicsSlotted", relics_slotted)],
    )?;
    register_methods(
        state,
        "C_TransmogCollection",
        &[("HasFavorites", has_favorites)],
    )?;
    #[cfg(feature = "client-retail")]
    register_methods(
        state,
        "C_TransmogCollection",
        &[("GetIsAppearanceFavorite", is_appearance_favorite)],
    )?;
    // Retail and Forever PetJournalInfoDocumentation.lua:91.
    register_methods(
        state,
        "C_PetJournal",
        &[("GetNumPetsInJournal", pet_counts)],
    )
}

fn relics_slotted(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Bool(
            !o.collection_observation
                .equipped_artifact_relic_item_ids
                .is_empty(),
        )
    })
}

fn has_favorites(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Bool(!o.collection_observation.favorite_appearance_ids.is_empty())
    })
}

// Retail TransmogItemsDocumentation.lua:505: itemAppearanceID, not source ID.
#[cfg(feature = "client-retail")]
fn is_appearance_favorite(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    project(state, |o| {
        Val::Bool(
            o.collection_observation
                .favorite_appearance_ids
                .contains(&id),
        )
    })
}

fn pet_counts(state: &mut LuaState) -> LuaResult<u32> {
    let creature = u32::from_stack(state, 1)?;
    let (max, count) = {
        let sim = borrow_state(state)?;
        match sim
            .scenario_observations
            .collection_observation
            .pet_creatures
            .get(&creature)
        {
            Some(record) => (
                record.max_allowed,
                sim.world
                    .pets
                    .iter()
                    .filter(|pet| pet.is_collected && pet.species_id == record.species_id)
                    .count(),
            ),
            None => (0, 0),
        }
    };
    state.push(Val::Num(f64::from(max)));
    state.push(Val::Num(count as f64));
    Ok(2)
}

#[cfg(test)]
#[test]
fn pet_creature_counts_share_existing_journal_collection() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.SetCollectionObservation('{"petCreatures":{"1001":{"speciesId":39,"maxAllowed":3},"1002":{"speciesId":2403,"maxAllowed":1}}}')
        A_Admin.CollectPet(39); A_Admin.UncollectPet(2403)
        local max,owned = C_PetJournal.GetNumPetsInJournal(1001)
        assert(max == 3 and owned == 1)
        max,owned = C_PetJournal.GetNumPetsInJournal(1002)
        assert(max == 1 and owned == 0)
        A_Admin.UncollectPet(39); A_Admin.CollectPet(2403)
        max,owned = C_PetJournal.GetNumPetsInJournal(1001)
        assert(max == 3 and owned == 0)
        max,owned = C_PetJournal.GetNumPetsInJournal(1002)
        assert(max == 1 and owned == 1)
        A_Admin.SetCollectionObservation('{}')
        max,owned = C_PetJournal.GetNumPetsInJournal(1002)
        assert(max == 0 and owned == 0)
    "#).unwrap();
}
