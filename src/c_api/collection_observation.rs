//! Host-supplied collection facts behind the wardrobe and journal queries.
mod collection_illusion;
mod collection_source;
mod wardrobe_acquisition;
// C_TransmogCollection.HasFavorites: Retail TransmogItemsDocumentation.lua:690; Forever TransmogItemsDocumentation.lua:700.
// C_ArtifactUI.DoesEquippedArtifactHaveAnyRelicsSlotted: ArtifactUIDocumentation.lua:120.
use super::helpers::{read_input, register_methods};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct CollectionObservation {
    equipped_artifact_relic_item_ids: BTreeSet<u32>,
    favorite_appearance_ids: BTreeSet<u32>,
    account_collectable_sources: BTreeSet<i64>,
    appearance_details: BTreeMap<i64, collection_source::AppearanceDetails>,
    illusion_strings: BTreeMap<i64, collection_illusion::IllusionStrings>,
    pet_creatures: BTreeMap<u32, PetCreature>,
    wardrobe_acquisition: wardrobe_acquisition::WardrobeAcquisition,
}

impl CollectionObservation {
    pub(crate) fn supplied_source_is_known(&self, id: i64) -> Option<bool> {
        self.appearance_details
            .get(&id)
            .map(|details| details.source_is_known)
    }
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PetCreature {
    species_id: u32,
    max_allowed: u32,
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let observation = read_input(state)?;
    borrow_state_mut(state)?.collection_observation = observation;
    Ok(0)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetCollectionObservation", supply)
}

fn project(
    state: &mut LuaState,
    value: impl FnOnce(&CollectionObservation) -> bool,
) -> LuaResult<u32> {
    let result = value(&borrow_state(state)?.collection_observation);
    state.push(Val::Bool(result));
    Ok(1)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    // The Mists documentation has no equipped-relic query.
    if ACTIVE != ClientProfile::Mists {
        register_methods(
            state,
            "C_ArtifactUI",
            &[("DoesEquippedArtifactHaveAnyRelicsSlotted", relics_slotted)],
        )?;
    }
    register_favorites(state)?;
    register_source_queries(state)?;
    register_illusion_queries(state)?;
    wardrobe_acquisition::register(state)?;
    // Retail, Forever and Mists PetJournalInfoDocumentation.lua.
    register_methods(
        state,
        "C_PetJournal",
        &[("GetNumPetsInJournal", pet_counts)],
    )
}

fn relics_slotted(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| !o.equipped_artifact_relic_item_ids.is_empty())
}

fn has_favorites(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| !o.favorite_appearance_ids.is_empty())
}

// Retail TransmogItemsDocumentation.lua:505,690,1048; Forever:506,700,1058.
fn register_favorites(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_TransmogCollection",
        &[
            ("HasFavorites", has_favorites),
            ("GetIsAppearanceFavorite", is_appearance_favorite),
            ("SetIsAppearanceFavorite", set_appearance_favorite),
        ],
    )
}

fn read_visual_id(state: &LuaState) -> LuaResult<u32> {
    let id = crate::c_api::c_transmog_collection::appearance_sources::read_source_id(state)?;
    u32::try_from(id).map_err(|_| rilua::runtime_error("itemAppearanceID must be unsigned"))
}

fn is_appearance_favorite(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_visual_id(state)?;
    project(state, |o| o.favorite_appearance_ids.contains(&id))
}

// INFERRED: the same visual-ID set drives all three collection queries.
fn set_appearance_favorite(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_visual_id(state)?;
    let value =
        rilua::table_security::unwrap_secret(state, crate::lua_bridge::stack_val(state, 2))?;
    let Val::Bool(favorite) = value else {
        return Err(rilua::runtime_error("isFavorite must be a boolean"));
    };
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let favorites = &mut sim.collection_observation.favorite_appearance_ids;
        if favorite {
            favorites.insert(id)
        } else {
            favorites.remove(&id)
        }
    };
    if changed {
        crate::lua_api::globals::state_backed_queries::dispatch_event_now(
            state,
            "TRANSMOG_COLLECTION_UPDATED",
            &[],
        )?;
    }
    Ok(0)
}

fn register_source_queries(state: &mut LuaState) -> LuaResult<()> {
    // Retail TransmogItemsDocumentation.lua:11,164,279; Forever:11,164,280.
    register_methods(
        state,
        "C_TransmogCollection",
        &[
            (
                "AccountCanCollectSource",
                collection_source::account_can_collect,
            ),
            (
                "GetAppearanceInfoBySource",
                collection_source::appearance_info,
            ),
            ("GetCategoryForItem", collection_source::category),
            #[cfg(modern_retail_api)]
            (
                "IsCategoryValidForItem",
                collection_source::is_category_valid,
            ),
        ],
    )
}

fn register_illusion_queries(state: &mut LuaState) -> LuaResult<()> {
    // Retail TransmogItemsDocumentation.lua:446,462; Forever:447,463.
    register_methods(
        state,
        "C_TransmogCollection",
        &[
            ("GetIllusionInfo", collection_illusion::info),
            ("GetIllusionStrings", collection_illusion::strings),
        ],
    )
}

fn pet_counts(state: &mut LuaState) -> LuaResult<u32> {
    let creature = u32::from_stack(state, 1)?;
    let (max, count) = {
        let sim = borrow_state(state)?;
        match sim.collection_observation.pet_creatures.get(&creature) {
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
    // Retail 70783 BattlePetSpecies-pet-icon-subset.csv: Pocopoc is 3247, not 2403.
    let species = if cfg!(feature = "client-retail") {
        3247
    } else if cfg!(feature = "client-wowforever") {
        757
    } else {
        2403
    };
    let probe = PET_COLLECTION_PROBE.replace("POCOPOC", &species.to_string());
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(&probe)
        .unwrap();
}

#[cfg(test)]
const PET_COLLECTION_PROBE: &str = r#"
        A_Admin.SetCollectionObservation('{"petCreatures":{"1001":{"speciesId":39,"maxAllowed":3},"1002":{"speciesId":POCOPOC,"maxAllowed":1}}}')
        A_Admin.CollectPet(39); A_Admin.UncollectPet(POCOPOC)
        local max,owned = C_PetJournal.GetNumPetsInJournal(1001)
        assert(max == 3 and owned == 1)
        max,owned = C_PetJournal.GetNumPetsInJournal(1002)
        assert(max == 1 and owned == 0)
        A_Admin.UncollectPet(39); A_Admin.CollectPet(POCOPOC)
        max,owned = C_PetJournal.GetNumPetsInJournal(1001)
        assert(max == 3 and owned == 0)
        max,owned = C_PetJournal.GetNumPetsInJournal(1002)
        assert(max == 1 and owned == 1)
        A_Admin.SetCollectionObservation('{}')
        max,owned = C_PetJournal.GetNumPetsInJournal(1002)
        assert(max == 0 and owned == 0)
    "#;
