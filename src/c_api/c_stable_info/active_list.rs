pub use sim_base::c_api::c_stable_info::active_list::PetInfo;
pub(crate) use sim_housing::c_api::c_stable_info::active_list::register_admin;
#[cfg(all(test, feature = "client-retail"))]
#[test]
fn active_pet_count_follows_supplied_list() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        local function pet(slot)
            return {slotID=slot,icon=10,level=80,displayID=20,uiModelSceneID=30,petNumber=40+slot,
                creatureID=50,specID=60,name="Pet "..slot,familyName="Cat",specialization="Ferocity",
                type="Cat",isFavorite=false,isExotic=false,petAbilities={},specAbilities={}}
        end
        A_Admin.SetActivePetList({pet(1),pet(3)})
        assert(C_StableInfo.GetNumActivePets() == 2)
        A_Admin.RemoveActivePet(1)
        assert(C_StableInfo.GetNumActivePets() == 1)
        A_Admin.SetActivePetList({})
        assert(C_StableInfo.GetNumActivePets() == 0)
    "#).unwrap();
}
