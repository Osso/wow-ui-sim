//! `UnitAttackBothHands` and `UnitDefense` give the skill lines on the Classic clients,
//! and the original character and pet windows show them.

use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn modern_clients_do_not_have_the_function() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("assert(rawget(_G, 'UnitAttackBothHands') == nil)")
        .unwrap();
}

#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
mod classic {
    use super::*;

    const CHECK: &str = r#"
        function checkValues(query, unit, ...)
            local count = select('#', ...)
            assert(select('#', query(unit)) == count, unit .. ' value count')
            local actual = {query(unit)}
            for index = 1, count do
                local expected = select(index, ...)
                assert(actual[index] == expected,
                    unit .. ' value ' .. index .. ': ' .. tostring(actual[index]) .. ' not ' .. expected)
            end
        end
        function checkSkills(unit, ...) checkValues(UnitAttackBothHands, unit, ...) end
        function checkDefense(unit, ...) checkValues(UnitDefense, unit, ...) end
    "#;

    fn env() -> WowLuaEnv {
        let env = WowLuaEnv::new().unwrap();
        env.exec(CHECK).unwrap();
        env
    }

    /// `WowLuaEnv::new()` gives the player no skill lines.
    #[test]
    fn a_player_without_skill_lines_has_zeros() {
        env()
            .exec(
                r#"
                checkSkills('player', 0, 0, 0, 0, 0, 0)
                checkDefense('player', 0, 0)
                "#,
            )
            .unwrap();
    }

    #[test]
    fn the_pet_has_five_points_per_level_and_other_units_have_zeros() {
        env()
            .exec(
                r#"
                checkSkills('pet', 0, 0, 0, 0, 0, 0)
                A_Admin.SetPet({icon = 'Pet', name = 'Wolf', level = 10, health = 1, healthMax = 1})
                checkSkills('pet', 50, 0, 50, 0, 50, 0)
                checkDefense('pet', 50, 0)
                A_Admin.SetTarget('Practice target', 20, 1, true)
                for _, unit in ipairs({'target', 'mouseover', 'party1', 'nonsense'}) do
                    checkSkills(unit, 0, 0, 0, 0, 0, 0)
                    checkDefense(unit, 0, 0)
                end
                "#,
            )
            .unwrap();
    }

    #[test]
    fn a_target_or_focus_that_is_the_pet_has_the_pet_values() {
        let env = env();
        env.exec(
            r#"
            A_Admin.SetPet({icon = 'Pet', name = 'Wolf', level = 10, health = 1, healthMax = 1})
            A_Admin.SetTarget('Practice target', 20, 1, true)
            "#,
        )
        .unwrap();
        {
            const PET_GUID: &str = "Pet-0-0000-00000000-00000-00000";
            let state = env.state();
            let mut sim = state.borrow_mut();
            sim.unit_guid_overrides
                .insert("pet".into(), PET_GUID.into());
            sim.current_target.as_mut().unwrap().guid = PET_GUID.into();
        }
        env.exec(
            r#"
            assert(UnitGUID('pet') == 'Pet-0-0000-00000000-00000-00000', tostring(UnitGUID('pet')))
            assert(UnitGUID('target') == UnitGUID('pet'), tostring(UnitGUID('target')))
            checkSkills('target', 50, 0, 50, 0, 50, 0)
            checkDefense('target', 50, 0)
            FocusUnit('target')
            assert(UnitGUID('focus') == UnitGUID('pet'), tostring(UnitGUID('focus')))
            checkSkills('focus', 50, 0, 50, 0, 50, 0)
            checkDefense('focus', 50, 0)
            "#,
        )
        .unwrap();
    }

    #[test]
    fn a_call_without_a_unit_raises_the_usage() {
        env()
            .exec(
                r#"
                for name, query in pairs({UnitAttackBothHands = UnitAttackBothHands, UnitDefense = UnitDefense}) do
                    local usage = 'Usage: ' .. name .. '("unit")'
                    for _, call in ipairs({
                        function() query() end,
                        function() query(nil) end,
                        function() query({}) end,
                        function() query(true) end,
                    }) do
                        local ok, message = pcall(call)
                        assert(not ok and message:find(usage, 1, true), tostring(message))
                    end
                    assert(query(1) == 0, name)
                end
                "#,
            )
            .unwrap();
    }

    #[cfg(not(feature = "client-mists"))]
    fn learn(env: &WowLuaEnv, name: &str, rank: i32, temporary_points: i32, modifier: i32) {
        use wow_ui_sim::lua_api::globals::real::legacy_skills::Skill;
        env.state().borrow_mut().wrath_legacy.skills.push(Skill {
            name: name.into(),
            rank,
            temporary_points,
            modifier,
            max_rank: 300,
            ..Default::default()
        });
    }

    /// Worn Shortsword (25), Compact Hammer (1009), a shield (876), Worn Shortbow (2504)
    /// and a wand (5069).
    #[cfg(not(feature = "client-mists"))]
    #[test]
    fn the_skill_line_of_each_equipped_weapon_gives_the_values() {
        let env = env();
        learn(&env, "Swords", 290, 5, 3);
        learn(&env, "Maces", 120, 0, -2);
        learn(&env, "Unarmed", 40, 0, 0);
        learn(&env, "Bows", 200, 0, 4);
        learn(&env, "Defense", 280, 1, 7);
        env.exec(
            r#"
            A_Admin.EquipItem(16, 25)
            A_Admin.EquipItem(17, 1009)
            A_Admin.EquipItem(18, 2504)
            checkSkills('player', 295, 3, 120, -2, 200, 4)
            checkDefense('player', 281, 7)
            A_Admin.EquipItem(17, 876)
            A_Admin.EquipItem(18, 5069)
            checkSkills('player', 295, 3, 0, 0, 0, 0)
            A_Admin.UnequipItem(16)
            A_Admin.UnequipItem(17)
            A_Admin.UnequipItem(18)
            checkSkills('player', 40, 0, 40, 0, 0, 0)
            "#,
        )
        .unwrap();
    }

    /// `Player-1-00000001` is the seeded GUID of the player.
    #[cfg(not(feature = "client-mists"))]
    #[test]
    fn a_target_or_focus_that_is_the_player_has_the_player_values() {
        let env = env();
        learn(&env, "Unarmed", 40, 0, 1);
        learn(&env, "Defense", 10, 0, 2);
        env.exec(
            r#"
            A_Admin.UnequipItem(16)
            A_Admin.UnequipItem(17)
            A_Admin.UnequipItem(18)
            TargetUnit('player')
            FocusUnit('player')
            for _, unit in ipairs({'target', 'focus'}) do
                assert(UnitGUID(unit) == 'Player-1-00000001', tostring(UnitGUID(unit)))
                checkSkills(unit, 40, 1, 40, 1, 0, 0)
                checkDefense(unit, 10, 2)
            end
            "#,
        )
        .unwrap();
    }

    /// Item 2942 is a fist weapon.
    #[cfg(not(feature = "client-mists"))]
    #[test]
    fn a_fist_weapon_reads_the_unarmed_line() {
        let env = env();
        learn(&env, "Unarmed", 40, 0, 1);
        env.exec(
            r#"
            A_Admin.EquipItem(16, 2942)
            checkSkills('player', 40, 1, 40, 1, 0, 0)
            "#,
        )
        .unwrap();
    }

    #[cfg(not(feature = "client-mists"))]
    #[test]
    fn rank_zero_has_no_base_and_the_sum_is_not_negative() {
        let env = env();
        learn(&env, "Unarmed", 0, 5, -3);
        learn(&env, "Defense", 10, 0, -25);
        env.exec(
            r#"
            checkSkills('player', 0, 0, 0, 0, 0, 0)
            checkDefense('player', 10, -10)
            "#,
        )
        .unwrap();
    }

    #[cfg(feature = "client-wrath")]
    #[test]
    fn the_original_stat_row_shows_both_hands() {
        let env = crate::common::panel_fixtures::setup_env();
        env.state().borrow_mut().wrath_legacy.skills.clear();
        learn(&env, "Swords", 290, 0, 3);
        env.exec(
            r#"
            A_Admin.EquipItem(16, 25)
            PaperDollFrame_SetAttackBothHands(PlayerStatFrameLeft1)
            assert(PlayerStatFrameLeft1StatText:GetText():find('293', 1, true))
            assert(PlayerStatFrameLeft1.weaponSkill:find('+3', 1, true))
            "#,
        )
        .unwrap();
    }

    #[cfg(any(feature = "client-era", feature = "client-anniversary"))]
    mod vanilla_windows {
        use super::*;
        use crate::classic_bags_bank::classic_env;
        use crate::common::panel_fixtures::recorded_lua_errors;

        /// SIMULATOR SCENARIO DATA: the default character wears a two-handed mace.
        #[test]
        fn the_shipped_character_has_the_skills_of_its_weapons() {
            let env = classic_env();
            env.state().borrow_mut().populate_shipped_scenario();
            env.exec(
                r#"
                local cap = UnitLevel('player') * 5
                assert(GetSkillLineInfo(1) == 'Professions')
                CollapseSkillHeader(1)
                assert(GetNumSkillLines() == 5)
                local header, isHeader = GetSkillLineInfo(2)
                assert(header == 'Weapon Skills' and isHeader)
                for row, expected in ipairs({'Defense', 'Two-Handed Maces', 'Unarmed'}) do
                    local name, _, _, rank, temporary, modifier, maxRank = GetSkillLineInfo(row + 2)
                    assert(name == expected, tostring(name))
                    assert(rank == cap and maxRank == cap and temporary == 0 and modifier == 0, name)
                    assert(select(13, GetSkillLineInfo(row + 2)):find('^Higher'), name)
                end
                ToggleCharacter('SkillFrame')
                assert(SkillFrame:IsVisible())
                assert(SkillRankFrame3SkillName:GetText() == 'Defense')
                assert(SkillRankFrame3SkillRank:GetText() == cap .. '/' .. cap)
                "#,
            )
            .unwrap();
            assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
        }

        #[test]
        fn the_character_key_shows_the_attack_value() {
            let env = classic_env();
            env.state().borrow_mut().populate_shipped_scenario();
            env.send_key_press("C", None).unwrap();
            env.exec(
                r#"
                assert(PaperDollFrame:IsVisible())
                assert(CharacterAttackFrameStatText:GetText() == tostring(UnitLevel('player') * 5))
                "#,
            )
            .unwrap();
            env.state().borrow_mut().wrath_legacy.skills.clear();
            env.exec(
                r#"
                PaperDollFrame_UpdateStats()
                assert(CharacterAttackFrameStatText:GetText() == '0')
                "#,
            )
            .unwrap();
            assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());

            learn(&env, "Swords", 290, 0, 3);
            env.exec(
                r#"
                A_Admin.EquipItem(16, 25)
                PaperDollFrame_UpdateStats()
                assert(CharacterAttackFrameStatText:GetText() ==
                    GREEN_FONT_COLOR_CODE .. '293' .. FONT_COLOR_CODE_CLOSE)
                "#,
            )
            .unwrap();
            assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
        }

        #[test]
        fn the_pet_tab_shows_attack_and_defense() {
            let env = classic_env();
            env.state().borrow_mut().player.class_index = 3;
            env.exec(
                r#"
                A_Admin.SetPet({icon = 'Pet', name = 'Wolf', level = 10, health = 1, healthMax = 1})
                ToggleCharacter('PetPaperDollFrame')
                assert(PetPaperDollFrame:IsVisible())
                assert(PetAttackFrameStatText:GetText() == '50')
                assert(PetDefenseFrameStatText:GetText() == '50')
                "#,
            )
            .unwrap();
            assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
        }
    }
}
