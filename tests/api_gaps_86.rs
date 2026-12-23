#![cfg(any(feature = "client-retail", feature = "client-ptr"))]

use wow_ui_sim::lua_api::WowLuaEnv;

/// PTR MinimapDocumentation passes an owner id first and `isCircular` last.
#[cfg(feature = "optional-tests")]
fn set_inset_call((min, max, scalar): (f64, f64, f64)) -> String {
    if cfg!(feature = "client-ptr") {
        format!(
            "C_Minimap.SetMinimapInsetInfo('ExpansionLandingPageOverlay', {min}, {max}, {scalar}, true)"
        )
    } else {
        format!("C_Minimap.SetMinimapInsetInfo({min}, {max}, {scalar})")
    }
}

#[cfg(feature = "optional-tests")]
prefork_full_ui_case! {
fn landing_page_set_minimap_inset(env: &WowLuaEnv) {
    env.state().borrow_mut().expansion_landing_page_unlocked = true;
    env.exec("ExpansionLandingPage:RefreshExpansionOverlay()").unwrap();
    assert_eq!(env.state().borrow().minimap_inset, Some((2.10, 2.54, 0.8)));
    env.exec(&set_inset_call((0.5, 1.0, 0.9))).unwrap();
    assert_eq!(env.state().borrow().minimap_inset, Some((0.5, 1.0, 0.9)));
}
}

#[cfg(feature = "optional-tests")]
prefork_full_ui_case! {
fn landing_page_clear_minimap_inset(env: &WowLuaEnv) {
    env.state().borrow_mut().expansion_landing_page_unlocked = false;
    env.exec("ExpansionLandingPage:RefreshExpansionOverlay()").unwrap();
    for inset in [(0.1, 0.4, 0.6), (0.7, 1.2, 0.8)] {
        env.exec(&set_inset_call(inset)).unwrap();
        assert_eq!(env.state().borrow().minimap_inset, Some(inset));
        env.exec("ExpansionLandingPage.overlay = MidnightLandingOverlayMixin; ExpansionLandingPage:RefreshExpansionOverlay()").unwrap();
        assert_eq!(env.state().borrow().minimap_inset, None);
    }
}
}

#[cfg(all(feature = "optional-tests", feature = "client-retail"))]
prefork_full_ui_case! {
fn pet_tooltip_proc_turn_indices(env: &WowLuaEnv) {
    env.state().borrow_mut().pet_battles.runtime.ability_proc_turns.extend([((384, 1), 2), ((389, 1), 4)]);
    env.exec(r#"
        local parse, info = SharedPetAbilityTooltip_ParseText, SharedPetBattleAbilityTooltip_GetInfoTable()
        assert(parse(info, '[getProcIndex(1,384)]') == '2')
        assert(parse(info, '[getProcIndex(1,389)]') == '4')
    "#).unwrap();
}
}

#[cfg(feature = "client-retail")]
#[test]
fn party_minimum_category_and_name() {
    let env = WowLuaEnv::new().unwrap();
    let mut sim = env.state().borrow_mut();
    let name = sim.player.name.clone();
    sim.party_item_levels
        .extend([((0, name.clone()), 123.0), ((3, name), 456.0)]);
    drop(sim);
    env.exec(
        r#"
        local level, name = C_PartyInfo.GetMinItemLevel(0)
        assert(level == 123 and name == UnitName('player'))
        level, name = C_PartyInfo.GetMinItemLevel(3)
        assert(level == 456 and name == UnitName('player'))
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn inspect_powers_use_unit_and_slot() {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().inspected_azerite_powers.extend([
        (("target".into(), 1), vec![43, 77]),
        (("target".into(), 3), vec![88]),
    ]);
    env.exec(
        r#"
        local first = C_PaperDollInfo.GetInspectAzeriteItemEmpoweredChoices('target', 1)
        local second = C_PaperDollInfo.GetInspectAzeriteItemEmpoweredChoices('target', 3)
        assert(#first == 2 and first[1] == 43 and first[2] == 77)
        assert(#second == 1 and second[1] == 88)
        assert(C_PaperDollInfo.GetInspectAzeriteItemEmpoweredChoices('player', 1) == nil)
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn pet_journal_clear_two_searches() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        for _, term in ipairs({'Cat', 'Dragon'}) do
            C_PetJournal.SetSearchFilter(term)
            assert(C_PetJournal.GetSearchFilter() ~= '')
            C_PetJournal.ClearSearchFilter()
            assert(C_PetJournal.GetSearchFilter() == '')
        end
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn pet_random_favorite_follows_owned_candidates() {
    let env = WowLuaEnv::new().unwrap();
    for index in [0, 1] {
        let mut sim = env.state().borrow_mut();
        for pet in &mut sim.world.pets {
            pet.is_favorite = false;
        }
        let pet = &mut sim.world.pets[index];
        pet.is_collected = true;
        pet.is_favorite = true;
        let expected = pet.pet_id.clone();
        drop(sim);
        let actual: String = env
            .eval("return C_PetJournal.GetSummonRandomFavoritePetGUID()")
            .unwrap();
        assert_eq!(actual, expected);
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn heirloom_catalog_ids_follow_catalog() {
    let env = WowLuaEnv::new().unwrap();
    let ids: Vec<u32> = env
        .state()
        .borrow()
        .world
        .heirlooms
        .iter()
        .map(|row| row.item_id)
        .collect();
    assert!(ids.len() >= 2);
    let expected: String = ids.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
    let actual: String = env
        .eval("return table.concat(C_Heirloom.GetHeirloomItemIDs(), ',')")
        .unwrap();
    assert_eq!(actual, expected);
    env.state().borrow_mut().world.heirlooms.remove(0);
    let actual: String = env
        .eval("return table.concat(C_Heirloom.GetHeirloomItemIDs(), ',')")
        .unwrap();
    assert_eq!(
        actual,
        ids[1..]
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(",")
    );
}
