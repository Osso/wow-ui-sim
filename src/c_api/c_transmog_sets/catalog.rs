pub use sim_base::c_api::c_transmog_sets::catalog::TransmogSetInfo;
pub use sim_base::c_api::c_transmog_sets::catalog::TransmogSetItemInfo;
pub use sim_base::c_api::c_transmog_sets::catalog::TransmogSetPrimaryAppearanceInfo;
pub use sim_base::c_api::c_transmog_sets::catalog::TransmogSets;
#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn catalog_source_relations_project_membership_in_both_directions() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        A_Admin.SetTransmogSetCatalog({
            {setID=11,name='A',collected=false,validForCharacter=true,
             slotSources={{slot=1,sourceIDs={105,106}},{slot=2,sourceIDs={106,107}}}},
            {setID=22,name='B',collected=true,validForCharacter=true,
             slotSources={{slot=1,sourceIDs={105,209}}}},
        })
        assert(table.concat(C_TransmogSets.GetAllSourceIDs(11), ',') == '105,106,107')
        assert(table.concat(C_TransmogSets.GetAllSourceIDs(22), ',') == '105,209')
        assert(table.concat(C_TransmogSets.GetSetsContainingSourceID(105), ',') == '11,22')
        assert(table.concat(C_TransmogSets.GetSetsContainingSourceID(209), ',') == '22')
        assert(C_TransmogSets.GetSetsContainingSourceID(99) == nil)
        assert(C_TransmogSets.GetAllSourceIDs(99) == nil)
    "#,
        )
        .unwrap();
}

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn catalog_counts_distinguish_base_sets_variants_and_character_validity() {
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetTransmogSetCatalog({
            {setID=101,name="A",collected=false,validForCharacter=true},
            {setID=102,name="B",baseSetID=101,collected=true,validForCharacter=false},
            {setID=201,name="C",collected=true,validForCharacter=false},
        })
        local collected, total = C_TransmogSets.GetFullBaseSetsCounts()
        assert(collected == 1 and total == 2)
        collected, total = C_TransmogSets.GetValidBaseSetsCountsForCharacter()
        assert(collected == 0 and total == 1)
        assert(C_TransmogSets.HasUsableSets() == false)
        A_Admin.SetTransmogSetCatalog({
            {setID=101,name="A",collected=true,validForCharacter=true},
            {setID=201,name="C",collected=true,validForCharacter=true},
            {setID=202,name="D",baseSetID=201,collected=false,validForCharacter=true},
        })
        collected, total = C_TransmogSets.GetFullBaseSetsCounts()
        assert(collected == 2 and total == 2)
        collected, total = C_TransmogSets.GetValidBaseSetsCountsForCharacter()
        assert(collected == 2 and total == 2)
        assert(C_TransmogSets.HasUsableSets() == true)
    "#,
    )
    .unwrap();
}
