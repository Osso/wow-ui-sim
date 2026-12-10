use crate::lua_api::WowLuaEnv;

#[cfg(feature = "client-wowforever")]
mod forever {
    use super::*;
    use crate::c_api::{
        modified_instance::ModifiedInstanceInfo, profession_spec_inputs::ProfessionPathRanks,
    };
    use crate::lua_api::{MajorFactionData, state::GuildMember};

    #[test]
    fn guild_rank_order() {
        let env = WowLuaEnv::new().unwrap();
        env.state().borrow_mut().world.guild_members = vec![
            GuildMember {
                name: "Ash".into(),
                guid: Some("Player-1-00000001".into()),
                rank_index: 2,
                online: true,
            },
            GuildMember {
                name: "Elm".into(),
                guid: Some("Player-1-00000002".into()),
                rank_index: 4,
                online: false,
            },
        ];
        env.exec("assert(C_GuildInfo.GetGuildRankOrder('Player-1-00000001') == 2); assert(C_GuildInfo.GetGuildRankOrder('Player-1-00000002') == 4)").unwrap();
    }

    #[test]
    fn weekly_cap() {
        let env = WowLuaEnv::new().unwrap();
        env.state().borrow_mut().major_factions.insert(
            2507,
            MajorFactionData {
                faction_id: 2507,
                renown_level: 3,
                ..Default::default()
            },
        );
        env.exec("A_Admin.SetMajorFactionWeeklyRenownCap(2507, 4); assert(not C_MajorFactions.IsWeeklyRenownCapped(2507))").unwrap();
        env.state()
            .borrow_mut()
            .major_factions
            .get_mut(&2507)
            .unwrap()
            .renown_level = 4;
        env.exec("assert(C_MajorFactions.IsWeeklyRenownCapped(2507))")
            .unwrap();
    }

    #[test]
    fn party_minimum() {
        let env = WowLuaEnv::new().unwrap();
        let mut sim = env.state().borrow_mut();
        let name = sim.player.name.clone();
        sim.party_item_levels
            .extend([((0, name.clone()), 123.0), ((3, name), 456.0)]);
        drop(sim);
        env.exec("local n, name = C_PartyInfo.GetMinItemLevel(0); assert(n == 123 and name == UnitName('player')); n, name = C_PartyInfo.GetMinItemLevel(3); assert(n == 456 and name == UnitName('player'))").unwrap();
    }

    #[test]
    fn modified_instance() {
        let env = WowLuaEnv::new().unwrap();
        let mut sim = env.state().borrow_mut();
        sim.world.modified_instances.extend([
            (
                601,
                ModifiedInstanceInfo {
                    description: "One".into(),
                    normal_item_level: Some(225),
                    ..Default::default()
                },
            ),
            (
                602,
                ModifiedInstanceInfo {
                    description: "Two".into(),
                    heroic_item_level: Some(245),
                    ..Default::default()
                },
            ),
        ]);
        drop(sim);
        env.exec("local a = C_ModifiedInstance.GetModifiedInstanceInfoFromMapID(601); assert(a.description == 'One' and a.normalItemLevel == 225 and a.heroicItemLevel == nil); local b = C_ModifiedInstance.GetModifiedInstanceInfoFromMapID(602); assert(b.description == 'Two' and b.heroicItemLevel == 245 and b.normalItemLevel == nil)").unwrap();
    }

    #[test]
    fn role_difficulty() {
        let env = WowLuaEnv::new().unwrap();
        let mut check = crate::lua_api::globals::real::lfg_role_check::LfgRoleCheck {
            max_level: Some(35),
            is_level_reduced: true,
            ..Default::default()
        };
        env.state().borrow_mut().lfg_role_check = Some(check.clone());
        env.exec("local n, reduced = C_LFGInfo.GetRoleCheckDifficultyDetails(); assert(n == 35 and reduced)").unwrap();
        check.max_level = Some(60);
        check.is_level_reduced = false;
        env.state().borrow_mut().lfg_role_check = Some(check);
        env.exec("local n, reduced = C_LFGInfo.GetRoleCheckDifficultyDetails(); assert(n == 60 and not reduced)").unwrap();
    }

    #[test]
    fn scenario_availability() {
        let env = WowLuaEnv::new().unwrap();
        env.state().borrow_mut().scenario_finder_availability = Some((false, "Locked".into()));
        env.exec("local ok, why = C_LFGInfo.CanPlayerUseScenarioFinder(); assert(not ok and why == 'Locked')").unwrap();
        env.state().borrow_mut().scenario_finder_availability = Some((true, String::new()));
        env.exec(
            "local ok, why = C_LFGInfo.CanPlayerUseScenarioFinder(); assert(ok and why == '')",
        )
        .unwrap();
    }

    #[test]
    fn turn_strafe_style() {
        let env = WowLuaEnv::new().unwrap();
        env.exec("C_KeyBindings.SetTurnStrafeStyle(Enum.TurnStrafeStyle.Modern); assert(C_KeyBindings.GetTurnStrafeStyle() == Enum.TurnStrafeStyle.Modern); C_KeyBindings.SetTurnStrafeStyle(Enum.TurnStrafeStyle.Legacy); assert(C_KeyBindings.GetTurnStrafeStyle() == Enum.TurnStrafeStyle.Legacy)").unwrap();
    }

    #[test]
    fn can_unlock_tab() {
        let env = WowLuaEnv::new().unwrap();
        env.state()
            .borrow_mut()
            .profession_spec_inputs
            .tab_states
            .extend([(101, 2), (102, 1)]);
        env.exec("assert(C_ProfSpecs.CanUnlockTab(101, 700)); assert(not C_ProfSpecs.CanUnlockTab(102, 700))").unwrap();
    }

    #[test]
    fn can_refund_path() {
        let env = WowLuaEnv::new().unwrap();
        let mut sim = env.state().borrow_mut();
        let inputs = &mut sim.profession_spec_inputs;
        inputs.trait_config_ids.insert(700);
        inputs.path_ranks_by_config.extend([
            (
                (1001, 700),
                ProfessionPathRanks {
                    current: 2,
                    effective_max: 4,
                },
            ),
            (
                (2001, 700),
                ProfessionPathRanks {
                    current: 3,
                    effective_max: 5,
                },
            ),
        ]);
        drop(sim);
        env.exec("assert(C_Traits.StageConfig(700))").unwrap();
        env.state()
            .borrow_mut()
            .profession_spec_inputs
            .path_ranks_by_config
            .get_mut(&(1001, 700))
            .unwrap()
            .current = 3;
        env.exec("assert(C_ProfSpecs.CanRefundPath(1001,700)); assert(not C_ProfSpecs.CanRefundPath(2001,700)); assert(C_Traits.RollbackConfig(700)); assert(not C_ProfSpecs.CanRefundPath(1001,700))").unwrap();
    }
}

#[test]
fn class_talent_spell() {
    let env = WowLuaEnv::new().unwrap();
    env.state()
        .borrow_mut()
        .spellbook_class_talents
        .insert(35395);
    env.exec(
        "assert(C_Spell.IsClassTalentSpell(35395)); assert(not C_Spell.IsClassTalentSpell(853))",
    )
    .unwrap();
}

#[test]
fn pvp_talent_spell() {
    use crate::c_api::c_spec::PvpTalentInfoRecord;
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().pvp_talents.info_by_id.insert(
        1,
        PvpTalentInfoRecord {
            spell_id: 853,
            ..Default::default()
        },
    );
    env.exec("assert(C_Spell.IsPvPTalentSpell(853)); assert(not C_Spell.IsPvPTalentSpell(35395))")
        .unwrap();
}
