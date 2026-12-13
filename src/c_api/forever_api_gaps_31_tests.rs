//! Forever API gaps 31: two-input selectors over supplied simulator state.
//! Each test supplies two distinct host inputs and asserts the declared
//! contract. Camelot-excluded panels are not claimed as consumers.

#[cfg(feature = "client-wowforever")]
mod forever {
    use crate::lua_api::WowLuaEnv;
    use crate::lua_api::performance_inputs::MovieDownloadProgress;
    use crate::lua_api::state::{ArtifactInfo, AuraInfo};

    const LOBBY_SNAPSHOT: &str = "A_Admin.SetMainlineLobbyQueueEnabled(true); \
        A_Admin.SetMainlineLobbyQueueDetails(7, 2, 42, true)";

    #[test]
    fn lobby_queue_queries() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(
            "assert(C_LobbyMatchmakerInfo.GetCurrQueuePlaylistEntry() == 0); \
            assert(C_LobbyMatchmakerInfo.GetCurrQueueState() == 0); \
            assert(C_LobbyMatchmakerInfo.GetQueueStartTime() == 0); \
            assert(not C_LobbyMatchmakerInfo.GetQueueFromMainlineEnabled())",
        )
        .unwrap();
        env.exec(LOBBY_SNAPSHOT).unwrap();
        env.exec(
            "assert(C_LobbyMatchmakerInfo.GetCurrQueuePlaylistEntry() == 7); \
            assert(C_LobbyMatchmakerInfo.GetCurrQueueState() == 2); \
            assert(C_LobbyMatchmakerInfo.GetQueueStartTime() == 42); \
            assert(C_LobbyMatchmakerInfo.GetQueueFromMainlineEnabled())",
        )
        .unwrap();
    }

    #[test]
    fn lobby_abandon_queue() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(LOBBY_SNAPSHOT).unwrap();
        env.exec(
            "local seen; local obs = CreateFrame('Frame'); \
            obs:RegisterEvent('LOBBY_MATCHMAKER_QUEUE_ABANDONED'); \
            obs:SetScript('OnEvent', function() seen = true end); \
            C_LobbyMatchmakerInfo.AbandonQueue(); \
            assert(seen and not C_LobbyMatchmakerInfo.IsInQueue()); \
            assert(C_LobbyMatchmakerInfo.GetCurrQueueState() == 0); \
            assert(C_LobbyMatchmakerInfo.GetQueueStartTime() == 0)",
        )
        .unwrap();
    }

    #[test]
    fn lobby_enter_queue_records_playlist_entry() {
        // VERIFIED registration (r88h310 answer:9-10): EnterQueue is
        // registered in both builds. Observable enter effect UNKNOWN
        // (answer:62,69) — opaque helper call only; simulator records
        // the entry in the lobby queue state.
        let env = WowLuaEnv::new().unwrap();
        env.exec("A_Admin.SetMainlineLobbyQueueEnabled(true)")
            .unwrap();
        env.exec(
            "assert(type(C_LobbyMatchmakerInfo.EnterQueue) == 'function'); \
            assert(select('#', C_LobbyMatchmakerInfo.EnterQueue(9)) == 0); \
            assert(C_LobbyMatchmakerInfo.IsInQueue()); \
            assert(C_LobbyMatchmakerInfo.GetCurrQueuePlaylistEntry() == 9); \
            assert(C_LobbyMatchmakerInfo.GetCurrQueueState() == 1); \
            assert(C_LobbyMatchmakerInfo.GetQueueStartTime() == 0)",
        )
        .unwrap();
    }

    #[test]
    fn lobby_respond_decline() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(LOBBY_SNAPSHOT).unwrap();
        env.exec(
            "C_LobbyMatchmakerInfo.RespondToQueuePop(false); \
            assert(A_Admin.GetMainlineLobbyQueueResponse() == false); \
            assert(C_LobbyMatchmakerInfo.GetQueueStartTime() == 0); \
            assert(C_LobbyMatchmakerInfo.GetCurrQueueState() == 0)",
        )
        .unwrap();
        env.exec(LOBBY_SNAPSHOT).unwrap();
        env.exec(
            "C_LobbyMatchmakerInfo.RespondToQueuePop(true); \
            assert(A_Admin.GetMainlineLobbyQueueResponse() == true); \
            assert(C_LobbyMatchmakerInfo.GetQueueStartTime() == 42); \
            assert(C_LobbyMatchmakerInfo.GetCurrQueueState() == 2)",
        )
        .unwrap();
    }

    fn supplied_movie(env: &WowLuaEnv, id: i32, downloaded: f64, total: f64) {
        env.state()
            .borrow_mut()
            .performance_inputs
            .movie_downloads
            .insert(
                id,
                MovieDownloadProgress {
                    in_progress: false,
                    downloaded,
                    total,
                },
            );
    }

    #[test]
    fn movie_local_playable() {
        let env = WowLuaEnv::new().unwrap();
        supplied_movie(&env, 11, 0.0, 100.0);
        supplied_movie(&env, 22, 100.0, 100.0);
        {
            let mut sim = env.state().borrow_mut();
            sim.performance_inputs.movie_file_ids.insert(22, 812);
            sim.performance_inputs.local_movie_files.insert(812);
            sim.playable_movies.insert(22);
        }
        env.exec(
            "assert(not IsMovieLocal(11) and not IsMovieLocal(99)); \
            assert(IsMovieLocal(22)); assert(not IsMoviePlayable(11)); \
            assert(IsMoviePlayable(22) and IsMoviePlayable(99) == false)",
        )
        .unwrap();
        env.state().borrow_mut().playable_movies.insert(11);
        env.exec("assert(IsMoviePlayable(11))").unwrap();
    }

    #[test]
    fn movie_preload_cancel() {
        let env = WowLuaEnv::new().unwrap();
        supplied_movie(&env, 11, 10.0, 100.0);
        env.exec(
            "assert(select(1, GetMovieDownloadProgress(11)) == false); \
            PreloadMovie(11); \
            assert(select(1, GetMovieDownloadProgress(11)) == true); \
            CancelPreloadingMovie(11); \
            assert(select(1, GetMovieDownloadProgress(11)) == false)",
        )
        .unwrap();
        env.exec("PreloadMovie(12345); CancelPreloadingMovie(12345)")
            .unwrap();
    }

    #[test]
    fn minimap_inset_set_clear() {
        let env = WowLuaEnv::new().unwrap();
        env.exec("C_Minimap.SetMinimapInsetInfo(0.5, 1.0, 0.9)")
            .unwrap();
        assert_eq!(env.state().borrow().minimap_inset, Some((0.5, 1.0, 0.9)));
        env.exec("C_Minimap.SetMinimapInsetInfo(2.10, 2.54, 0.8)")
            .unwrap();
        assert_eq!(env.state().borrow().minimap_inset, Some((2.10, 2.54, 0.8)));
        env.exec("C_Minimap.ClearMinimapInsetInfo()").unwrap();
        assert_eq!(env.state().borrow().minimap_inset, None);
    }

    fn sample_artifact() -> ArtifactInfo {
        ArtifactInfo {
            item_id: 128_910,
            alt_item_id: 0,
            name: "Ashbringer".into(),
            icon: String::new(),
            total_xp: 0,
            points_spent: 0,
            quality: 0,
            artifact_appearance_id: 0,
            appearance_mod_id: 0,
            item_appearance_id: 0,
            alt_item_appearance_id: 0,
            alt_on_top: false,
            tier: 0,
            maxed: false,
            disabled: false,
            category: 0,
        }
    }

    fn relic_env() -> WowLuaEnv {
        let env = WowLuaEnv::new().unwrap();
        let mut sim = env.state().borrow_mut();
        sim.equipped_artifact = Some(sample_artifact());
        sim.equipped_relic_slots
            .extend([((128_910, 70001, 1), true), ((128_910, 70002, 2), false)]);
        drop(sim);
        env
    }

    #[test]
    fn artifact_can_apply_any_slot() {
        let env = relic_env();
        env.exec(
            "assert(C_ArtifactUI.CanApplyArtifactRelic(70001, true)); \
            assert(not C_ArtifactUI.CanApplyArtifactRelic(70002, true)); \
            assert(C_ArtifactUI.CanApplyArtifactRelic(70002, false)); \
            assert(not C_ArtifactUI.CanApplyArtifactRelic(70003, false))",
        )
        .unwrap();
    }

    #[test]
    fn artifact_can_apply_equipped_slot() {
        let env = relic_env();
        env.exec(
            "assert(C_ArtifactUI.CanApplyRelicItemIDToEquippedArtifactSlot(70001, 1)); \
            assert(not C_ArtifactUI.CanApplyRelicItemIDToEquippedArtifactSlot(70001, 2)); \
            assert(not C_ArtifactUI.CanApplyRelicItemIDToEquippedArtifactSlot(70002, 2))",
        )
        .unwrap();
    }

    fn buff(spell_id: i32) -> AuraInfo {
        AuraInfo {
            name: "fixture".into(),
            spell_id,
            icon: crate::lua_api::state::AuraIcon::FileId(0),
            duration: 0.0,
            expiration_time: 0.0,
            applications: 1,
            source_unit: "player".into(),
            is_helpful: true,
            is_raid: false,
            is_nameplate_only: false,
            is_stealable: false,
            can_apply_aura: true,
            is_from_player_or_player_pet: true,
            dispel_type: None,
            aura_instance_id: 1,
        }
    }

    #[test]
    fn is_insane_follows_buff() {
        let env = WowLuaEnv::new().unwrap();
        env.state().borrow_mut().player.buffs = vec![buff(12345)];
        env.exec("assert(not IsInsane())").unwrap();
        env.state().borrow_mut().player.buffs = vec![buff(194249)];
        env.exec("assert(IsInsane())").unwrap();
    }
}
