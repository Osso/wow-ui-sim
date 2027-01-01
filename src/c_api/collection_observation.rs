pub(super) use sim_housing::c_api::collection_observation::register;
pub(crate) use sim_housing::c_api::collection_observation::register_admin;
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
