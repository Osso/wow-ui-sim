//! `UnitAttackBothHands` gives the weapon skill of each hand on the Classic clients,
//! and the original character and pet windows show it.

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
        function checkSkills(unit, ...)
            assert(select('#', UnitAttackBothHands(unit)) == 4, unit .. ' value count')
            local actual = {UnitAttackBothHands(unit)}
            for index = 1, 4 do
                local expected = select(index, ...)
                assert(actual[index] == expected,
                    unit .. ' value ' .. index .. ': ' .. tostring(actual[index]) .. ' not ' .. expected)
            end
        end
    "#;

    fn env() -> WowLuaEnv {
        let env = WowLuaEnv::new().unwrap();
        env.exec(CHECK).unwrap();
        env
    }

    #[test]
    fn units_without_skill_lines_have_five_points_per_level() {
        let env = env();
        env.exec(
            r#"
            local skill = UnitLevel('player') * 5
            assert(skill > 50)
            checkSkills('player', skill, 0, skill, 0)
            A_Admin.SetPet({icon = 'Pet', name = 'Wolf', level = 10, health = 1, healthMax = 1})
            checkSkills('pet', 50, 0, 50, 0)
            checkSkills('mouseover', 0, 0, 0, 0)
            "#,
        )
        .unwrap();
    }

    #[test]
    fn unit_defense_has_a_modifier_and_the_level_of_the_pet() {
        env()
            .exec(
                r#"
                A_Admin.SetPet({icon = 'Pet', name = 'Wolf', level = 10, health = 1, healthMax = 1})
                local base, modifier = UnitDefense('pet')
                assert(base == 50 and modifier == 0)
                assert(select(2, UnitDefense('player')) == 0)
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

    /// Worn Shortsword (25), Compact Hammer (1009) and a shield (876).
    #[cfg(not(feature = "client-mists"))]
    #[test]
    fn the_skill_line_of_each_equipped_weapon_gives_the_values() {
        let env = env();
        env.state().borrow_mut().wrath_legacy.skills.clear();
        learn(&env, "Swords", 290, 5, 3);
        learn(&env, "Maces", 120, 0, -2);
        learn(&env, "Unarmed", 40, 0, 0);
        env.exec(
            r#"
            A_Admin.EquipItem(16, 25)
            A_Admin.EquipItem(17, 1009)
            checkSkills('player', 295, 3, 120, -2)
            A_Admin.EquipItem(17, 876)
            checkSkills('player', 295, 3, 40, 0)
            A_Admin.UnequipItem(16)
            A_Admin.UnequipItem(17)
            checkSkills('player', 40, 0, 40, 0)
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
                assert(GetNumSkillLines() == 4)
                local header, isHeader = GetSkillLineInfo(1)
                assert(header == 'Weapon Skills' and isHeader)
                for row, expected in ipairs({'Defense', 'Two-Handed Maces', 'Unarmed'}) do
                    local name, _, _, rank, temporary, modifier, maxRank = GetSkillLineInfo(row + 1)
                    assert(name == expected, tostring(name))
                    assert(rank == cap and maxRank == cap and temporary == 0 and modifier == 0, name)
                    assert(select(13, GetSkillLineInfo(row + 1)):find('^Higher'), name)
                end
                ToggleCharacter('SkillFrame')
                assert(SkillFrame:IsVisible())
                assert(SkillRankFrame2SkillName:GetText() == 'Defense')
                assert(SkillRankFrame2SkillRank:GetText() == cap .. '/' .. cap)
                "#,
            )
            .unwrap();
            assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
        }

        #[test]
        fn the_character_key_shows_the_attack_value() {
            let env = classic_env();
            env.state().borrow_mut().wrath_legacy.skills.clear();
            env.send_key_press("C", None).unwrap();
            env.exec(
                r#"
                assert(PaperDollFrame:IsVisible())
                assert(CharacterAttackFrameStatText:GetText() == tostring(UnitLevel('player') * 5))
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
