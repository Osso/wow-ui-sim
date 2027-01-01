pub(crate) use sim_base::c_api::c_pet_journal::find_pet_by_pet_id;
pub(crate) use sim_base::c_api::c_pet_journal::find_pet_by_species_id;
pub(crate) use sim_housing::c_api::c_pet_journal::PET_MAX_XP;
pub(crate) use sim_housing::c_api::c_pet_journal::PET_XP;
#[cfg(feature = "retail-12-1-5")]
pub(crate) use sim_housing::c_api::c_pet_journal::activate_owned_pet;
pub(crate) use sim_housing::c_api::c_pet_journal::custom_name_val;
pub(crate) use sim_housing::c_api::c_pet_journal::journal_trade_flags;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_housing::c_api::c_pet_journal::pet_can_be_released;
#[cfg(collections_api)]
pub(crate) use sim_housing::c_api::c_pet_journal::register;
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
pub(crate) use sim_housing::c_api::c_pet_journal::register_pet_table_queries;
#[cfg(modern_retail_api)]
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_housing::c_api::c_pet_journal::register_release_admin;
pub(crate) use sim_housing::c_api::c_pet_journal::set_search_filter;
#[cfg(not(feature = "client-wrath"))]
pub(crate) mod abilities;

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn owned_pet_ids_follow_collection_membership() {
    // Retail 70783 BattlePetSpecies-pet-icon-subset.csv: Pocopoc is 3247, not 2403.
    let species = if cfg!(feature = "retail-12-1-5") {
        3247
    } else if cfg!(feature = "client-wowforever") {
        757
    } else {
        2403
    };
    let probe = OWNED_PET_IDS_PROBE.replace("POCOPOC", &species.to_string());
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(&probe)
        .unwrap();
}

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
const OWNED_PET_IDS_PROBE: &str = r#"
        A_Admin.CollectPet(POCOPOC)
        local total = C_PetJournal.GetNumPets()
        local wanted
        for i=1,total do
            local id, species = C_PetJournal.GetPetInfoByIndex(i)
            if species == POCOPOC then wanted = id end
        end
        assert(wanted)
        local function hasId(ids)
            for _, id in ipairs(ids) do if id == wanted then return true end end
            return false
        end
        A_Admin.UncollectPet(POCOPOC)
        local initial = #C_PetJournal.GetOwnedPetIDs()
        A_Admin.CollectPet(POCOPOC)
        local ids = C_PetJournal.GetOwnedPetIDs()
        assert(#ids == initial+1 and hasId(ids))
        A_Admin.UncollectPet(POCOPOC)
        ids = C_PetJournal.GetOwnedPetIDs()
        assert(#ids == initial and not hasId(ids))
    "#;
