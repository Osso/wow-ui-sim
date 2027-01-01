use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::PetActionSlot;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[test]
fn pet_tamers_for_map_are_state_backed_and_return_copies() {
    let env = env();
    let (
        has_two_tamers,
        first_name_ok,
        first_position_ok,
        second_call_isolated,
        unknown_map_empty,
    ): (bool, bool, bool, bool, bool) = env
        .eval(
            PET_TAMER_SNAPSHOTS,
        )
        .unwrap();

    assert!(has_two_tamers, "expected two map tamers for configured map");
    assert!(first_name_ok, "expected first tamer name from state");
    assert!(
        first_position_ok,
        "expected first tamer position to match configured state"
    );
    assert!(
        second_call_isolated,
        "GetPetTamersForMap should return fresh copies instead of shared tables"
    );
    assert!(
        unknown_map_empty,
        "unknown maps should return an empty list"
    );
}

const PET_TAMER_SNAPSHOTS: &str = r#"
            debug.getregistry().__wow_C_PetInfo_state.petTamersByMapID = {
                [2025] = {
                    {
                        areaPoiID = 9001,
                        position = { x = 0.25, y = 0.75 },
                        name = "Aki the Chosen",
                        atlasName = "poi-battlepet",
                        textureIndex = 6,
                    },
                    {
                        areaPoiID = 9002,
                        position = { x = 0.52, y = 0.24 },
                        name = "Li the Master",
                    },
                },
            }

            local firstRead = C_PetInfo.GetPetTamersForMap(2025)
            local first = firstRead[1]
            local hasTwoTamers = #firstRead == 2
            local firstNameOk = first and first.name == "Aki the Chosen"
            local firstPositionOk = first and first.position and first.position.x == 0.25 and first.position.y == 0.75

            firstRead[1].name = "Mutated"
            firstRead[1].position.x = 0

            local secondRead = C_PetInfo.GetPetTamersForMap("2025")
            local second = secondRead[1]
            local secondCallIsolated = second and second.name == "Aki the Chosen" and second.position and second.position.x == 0.25
            local unknownMapEmpty = #C_PetInfo.GetPetTamersForMap(9999) == 0

            return hasTwoTamers, firstNameOk, firstPositionOk, secondCallIsolated, unknownMapEmpty
            "#;

#[test]
fn pet_action_spell_lookup_reads_state_mappings() {
    let env = env();
    let (
        direct_mapping_ok,
        string_mapping_ok,
        table_mapping_ok,
        unknown_returns_nil,
        invalid_returns_nil,
    ): (bool, bool, bool, bool, bool) = env.eval(PET_ACTION_SPELL_MAPPINGS).unwrap();

    assert!(direct_mapping_ok, "direct mapping");
    assert!(string_mapping_ok, "numeric-string mapping");
    assert!(table_mapping_ok, "petActionsByID mapping");
    assert!(unknown_returns_nil, "unknown action ID");
    assert!(invalid_returns_nil, "invalid action ID");
}

const PET_ACTION_SPELL_MAPPINGS: &str = r#"
            debug.getregistry().__wow_C_PetInfo_state.spellByPetActionID = {
                [1] = 17253,
                [2] = "49966",
            }
            debug.getregistry().__wow_C_PetInfo_state.petActionsByID = {
                [3] = {
                    spellID = 2649,
                    isPassive = true,
                },
            }

            return C_PetInfo.GetSpellForPetAction(1) == 17253,
                   C_PetInfo.GetSpellForPetAction("2") == 49966,
                   C_PetInfo.GetSpellForPetAction(3) == 2649,
                   C_PetInfo.GetSpellForPetAction(4) == nil,
                   C_PetInfo.GetSpellForPetAction("invalid") == nil
            "#;

/// The argument is a packed pet action: tag 1 and the spell ID in the low 24 bits.
#[test]
fn a_passive_pet_action_is_a_passive_row_of_the_pet() {
    let env = env();
    env.exec(
        r#"
        A_Admin.SetPet({ icon = 'icon', name = 'Wolf', level = 10, healthMax = 100 })
        A_Admin.SetPetSpells([=[[
            {"spellId": 17253, "name": "Bite", "icon": 132278},
            {"spellId": 19596, "name": "Bestial Swiftness", "icon": 132120, "passive": true}
        ]]=])
        "#,
    )
    .unwrap();
    env.state().borrow_mut().pet_actions[2] = PetActionSlot {
        has_action: true,
        spell_id: Some(1234),
        passive: true,
        ..PetActionSlot::default()
    };
    env.exec(
        r#"
        local ABILITY = 0x01000000
        local passive = C_PetInfo.IsPetActionPassive
        assert(passive(ABILITY + 19596) == true, 'a passive row of the pet book')
        assert(passive(ABILITY + 1234) == true, 'a passive slot of the pet bar')
        assert(passive(ABILITY + 17253) == false, 'an active ability')
        assert(passive(ABILITY + 5678) == false, 'an unknown ability')
        assert(passive('bad-input') == false)
        A_Admin.ClearPet()
        assert(passive(ABILITY + 19596) == false, 'the rows go away with the pet')
        "#,
    )
    .unwrap();
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-mists"))]
#[test]
fn pet_journal_ability_list_table_has_level_entries_and_info() {
    let env = env();
    env.exec(
        r#"
        local petID, speciesID = C_PetJournal.GetPetInfoByIndex(1)
        local abilities = C_PetJournal.GetPetAbilityListTable(speciesID)
        local firstAbilityID = abilities[1] and abilities[1].abilityID
        local name, icon, petType = C_PetJournal.GetPetAbilityInfo(firstAbilityID)
        assert(#abilities == 6)
        assert(type(firstAbilityID) == 'number' and abilities[1].level == 1)
        assert(abilities[2] and abilities[2].level == 2)
        assert(type(name) == 'string' and type(icon) == 'number' and type(petType) == 'number')
    "#,
    )
    .unwrap();
    env.exec(METAL_FIST_DETAILS).unwrap();
}

/// The pet tables of these clients have no rows.
#[cfg(any(
    feature = "client-wowforever",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn a_client_without_pet_abilities_lists_none() {
    env()
        .exec(
            r#"
            local _, speciesID = C_PetJournal.GetPetInfoByIndex(1)
            assert(type(speciesID) == 'number')
            assert(#C_PetJournal.GetPetAbilityListTable(speciesID) == 0)
            assert(C_PetJournal.GetPetAbilityInfo(384) == nil)
        "#,
        )
        .unwrap();
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-mists"))]
const METAL_FIST_DETAILS: &str = r#"
    local rows = C_PetJournal.GetPetAbilityListTable(39)
    assert(rows[1].abilityID == 384 and rows[6].abilityID == 278)
    assert(rows[6].level == 20)
    local name, icon, kind = C_PetJournal.GetPetAbilityInfo(384)
    assert(name == 'Metal Fist' and icon == 133832 and kind == 10)
"#;
