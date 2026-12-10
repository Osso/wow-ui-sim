//! Forever API gaps 30: two-input selectors over supplied simulator state.
//! Each test supplies two distinct host inputs and asserts the declared
//! contract. Camelot-excluded panels are not claimed as consumers.

#[cfg(feature = "client-wowforever")]
mod forever {
    use crate::c_api::c_stable_info::forever::PetInfo;
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn inspect_rated_bg() {
        let env = WowLuaEnv::new().unwrap();
        env.exec("local d = C_PaperDollInfo.GetInspectRatedBGData(); assert(d.rating == 0 and d.played == 0 and d.won == 0); assert(C_PaperDollInfo.GetInspectRatedSoloShuffleData().rating == 0)").unwrap();
        env.exec("A_Admin.SetPartySize(1); A_Admin.SetPartyMember(1, 'Jaina', 8, 80); InspectUnit('party1'); A_Admin.FireEvent('INSPECT_READY', UnitGUID('party1'))").unwrap();
        env.exec("A_Admin.SetInspectRatings('party1', '{\"4\":{\"rating\":1500,\"played\":10,\"won\":6}}'); local d = C_PaperDollInfo.GetInspectRatedBGData(); assert(d.rating == 1500 and d.played == 10 and d.won == 6); assert(C_PaperDollInfo.GetInspectRatedSoloShuffleData().rating == 0)").unwrap();
    }

    #[test]
    fn inspect_shuffle_blitz() {
        let env = WowLuaEnv::new().unwrap();
        env.exec("A_Admin.SetPartySize(1); A_Admin.SetPartyMember(1, 'Jaina', 8, 80); InspectUnit('party1'); A_Admin.FireEvent('INSPECT_READY', UnitGUID('party1'))").unwrap();
        env.exec("A_Admin.SetInspectRatings('party1', '{\"7\":{\"rating\":1800,\"played\":20,\"won\":11,\"roundsPlayed\":40,\"roundsWon\":22},\"9\":{\"rating\":1900,\"played\":30,\"won\":17}}'); local s = C_PaperDollInfo.GetInspectRatedSoloShuffleData(); assert(s.rating == 1800 and s.roundsPlayed == 40 and s.roundsWon == 22); local b = C_PaperDollInfo.GetInspectRatedBGBlitzData(); assert(b.rating == 1900 and b.gamesPlayed == 30 and b.gamesWon == 17)").unwrap();
    }

    #[test]
    fn pet_stable_display() {
        let env = WowLuaEnv::new().unwrap();
        env.state().borrow_mut().stable_reads.pets.insert(
            2,
            PetInfo {
                display_id: 12345,
                ..pet_info_stub()
            },
        );
        env.exec("assert(C_PlayerInfo.GetPetStableCreatureDisplayInfoID(2) == 12345); assert(C_PlayerInfo.GetPetStableCreatureDisplayInfoID(5) == 0)").unwrap();
    }

    fn pet_info_stub() -> PetInfo {
        PetInfo {
            native_record_id: 1,
            native_flags: 0,
            icon: 0,
            name: String::new(),
            level: 0,
            family_name: String::new(),
            specialization: String::new(),
            pet_type: String::new(),
            pet_abilities: Vec::new(),
            spec_abilities: Vec::new(),
            display_id: 0,
            is_favorite: false,
            is_exotic: false,
            ui_model_scene_id: 0,
            pet_number: 0,
            creature_id: 0,
            spec_id: 0,
            loyalty_level: 0,
            loyalty_name: String::new(),
            happiness_level: 0,
            experience: 0,
            experience_needed: 0,
        }
    }

    #[test]
    fn restricted_lockdown() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(
            "assert(not C_RestrictedActions.InCombatLockdown()); assert(not InCombatLockdown())",
        )
        .unwrap();
        env.state().borrow_mut().player.in_combat = true;
        env.exec("assert(C_RestrictedActions.InCombatLockdown()); assert(InCombatLockdown())")
            .unwrap();
    }

    #[test]
    fn rune_count() {
        let env = WowLuaEnv::new().unwrap();
        env.state().borrow_mut().player.class_index = 6;
        env.exec("assert(GetRuneCount(1) == 2); assert(GetRuneCount(2) == 1); assert(GetRuneCount(3) == 3)").unwrap();
        env.state().borrow_mut().player.class_index = 1;
        env.exec("assert(GetRuneCount(1) == 0); assert(GetRuneCount(4) == nil)")
            .unwrap();
    }

    #[test]
    fn matches_current_spec_set() {
        let env = WowLuaEnv::new().unwrap();
        let (class_id, active_index) = {
            let sim = env.state().borrow();
            (sim.player.class_index as u32, sim.player.active_spec_index)
        };
        let active = crate::specializations::specs_for_class(class_id)
            .nth((active_index.max(1) - 1) as usize)
            .map(|spec| spec.id)
            .unwrap_or(0);
        assert_ne!(active, 0);
        let lua = format!(
            "assert(C_SpecializationInfo.MatchesCurrentSpecSet({active})); assert(not C_SpecializationInfo.MatchesCurrentSpecSet({other}))",
            other = active + 9999
        );
        env.exec(&lua).unwrap();
    }

    #[test]
    fn season_best_for_map() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(
            "local a, b = C_MythicPlus.GetSeasonBestForMap(999); assert(a == nil and b == nil)",
        )
        .unwrap();
        env.state()
            .borrow_mut()
            .mythic_plus
            .season_best_per_map
            .insert(
                399,
                (
                    Some(crate::lua_api::state_types::MythicPlusWeeklyBest {
                        map_challenge_mode_id: 399,
                        duration_sec: 1500,
                        level: 12,
                        score: 250.5,
                        affix_ids: vec![9, 124],
                        members: Vec::new(),
                        completion_date: Some(crate::c_api::c_mythic_plus_calendar::CalendarTime {
                            month_day: 3,
                            month: 4,
                            weekday: 2,
                            year: 2026,
                            hour: 20,
                            minute: 30,
                        }),
                    }),
                    None,
                ),
            );
        env.exec("local a, b = C_MythicPlus.GetSeasonBestForMap(399); assert(a.durationSec == 1500 and a.level == 12 and a.dungeonScore == 250.5 and a.completionDate.month == 4 and a.affixIDs[1] == 9 and a.affixIDs[2] == 124); assert(b == nil)").unwrap();
    }

    #[test]
    fn realm_queries() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(
            "A_Admin.SetGlobalObservations('{\"nativeRealmId\":501}'); assert(GetRealmID() == 501)",
        )
        .unwrap();
        env.state().borrow_mut().player.realm_name = Some("Test Realm".into());
        env.exec("assert(GetRealmID() == 501); assert(SelectedRealmName() == 'Test Realm'); assert(SelectedRealmName() == GetRealmName())").unwrap();
    }

    #[test]
    fn european_numbers() {
        let env = WowLuaEnv::new().unwrap();
        env.exec("assert(not IsEuropeanNumbers()); SetEuropeanNumbers(true); assert(IsEuropeanNumbers())").unwrap();
        env.exec("SetEuropeanNumbers(false); assert(not IsEuropeanNumbers())")
            .unwrap();
    }

    #[test]
    fn ticks_per_second() {
        let env = WowLuaEnv::new().unwrap();
        env.exec("assert(C_AddOnProfiler.GetTicksPerSecond() == 1000000000); assert(C_AddOnProfiler.GetTicksPerSecond() > 0)").unwrap();
    }
}
