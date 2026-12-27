use crate::common;
use crate::common::blizzard_ui_dir;

use std::path::Path;

use wow_ui_sim::loader::{discover_blizzard_addons, load_addon};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::startup::{fire_one_on_update_tick, fire_startup_events, process_pending_timers};

fn full_game_env_after_startup() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1600.0, 1200.0);

    {
        let mut state = env.state().borrow_mut();
        state.addon_base_paths = vec![blizzard_ui_dir()];
    }

    common::load_profile_framexml(&env);
    load_all_blizzard_addons(&env, &blizzard_ui_dir());
    common::load_startup_bootstraps(&env);
    env.apply_post_load_workarounds();
    fire_startup_events(&env);
    env.apply_post_event_workarounds();
    env.state().borrow_mut().widgets.rebuild_anchor_index();
    process_pending_timers(&env);
    fire_one_on_update_tick(&env);

    env
}

fn load_all_blizzard_addons(env: &WowLuaEnv, ui: &Path) {
    for (name, toc_path) in &discover_blizzard_addons(ui) {
        if let Err(err) = load_addon(&env.loader_env(), toc_path) {
            panic!("[load {name}] FAILED: {err}");
        }
    }
}

#[test]
fn social_panel_uses_current_provider_without_legacy_wow_friend_rows() {
    common::with_perf_lock(|| {
        common::with_timeout(120, || {
            let env = full_game_env_after_startup();
            if cfg!(feature = "client-wrath") {
                let native: String = env
                    .eval(include_str!("friends_panel/wrath.lua"))
                    .expect("native FriendsFrame consumer and friend identities");
                // friends-legacy-12340.md: offline connected is nil, not modern false.
                assert_eq!(native, "3|2|Arthax\nSylvara|Durotan|nil");
                return;
            }

            if cfg!(classic_client_api) {
                let rows: String = env
                    .eval(include_str!("friends_panel/classic.lua"))
                    .expect("rows of the native HybridScrollFrame");
                assert_eq!(
                    rows,
                    "wow:Arthax|wow:Sylvara|bnet:Uther|divider|wow:Durotan|bnet:Thrall"
                );
                return;
            }

            let (
                legacy_friend_system_enabled,
                social_panel_shown,
                provider_exists,
                provider_row_count,
                has_legacy_wow_row,
                online_names,
                offline_name,
                offline_connected,
            ): (bool, bool, bool, i64, bool, String, String, bool) = env
                .eval(
                    r#"
                    ToggleFriendsFrame(FRIEND_TAB_FRIENDS)
                    FriendsList_Update(true)

                    local provider = FriendsListFrame.ScrollBox:GetDataProvider()
                    -- BNGetNumFriends counts the supplied BNet friends since
                    -- 04eaf48352, so their rows and dividers are expected here.
                    local bnetRowTypes = {
                        [FRIENDS_BUTTON_TYPE_BNET] = true,
                        [FRIENDS_BUTTON_TYPE_DIVIDER] = true,
                        [FRIENDS_BUTTON_TYPE_INVITE_HEADER] = true,
                        [FRIENDS_BUTTON_TYPE_INVITE] = true,
                    }
                    local providerRowCount = 0
                    local bnetFriendRows = 0
                    local hasLegacyWowRow = false
                    for _, elementData in FriendsListFrame.ScrollBox:EnumerateDataProviderEntireRange() do
                        if not bnetRowTypes[elementData.buttonType] then
                            providerRowCount = providerRowCount + 1
                        end
                        if elementData.buttonType == FRIENDS_BUTTON_TYPE_BNET then
                            bnetFriendRows = bnetFriendRows + 1
                        end
                        if elementData.buttonType == FRIENDS_BUTTON_TYPE_WOW then
                            hasLegacyWowRow = true
                        end
                    end
                    assert(bnetFriendRows == BNGetNumFriends(), "one row per supplied BNet friend")

                    local onlineNames = {}
                    local offlineName = ""
                    local offlineConnected = true
                    for index = 1, C_FriendList.GetNumFriends() do
                        local info = C_FriendList.GetFriendInfoByIndex(index)
                        if info.connected then
                            table.insert(onlineNames, info.name)
                        else
                            offlineName = info.name
                            offlineConnected = info.connected
                        end
                    end
                    table.sort(onlineNames)

                    return C_FriendList.IsLegacyFriendSystemEnabled(),
                        FriendsListFrame:IsShown(),
                        provider ~= nil,
                        providerRowCount,
                        hasLegacyWowRow,
                        table.concat(onlineNames, "\n"),
                        offlineName,
                        offlineConnected
                    "#,
                )
                .unwrap();

            assert!(
                !legacy_friend_system_enabled,
                "retail fixture must retain unsupported legacy friend-system semantics"
            );
            assert!(
                social_panel_shown,
                "ToggleSocialPanel should show the social panel"
            );
            assert!(
                provider_exists,
                "current retail FriendsList panel should retain its data provider"
            );
            assert_eq!(
                provider_row_count, 0,
                "current retail provider should contain zero legacy WoW friend rows"
            );
            assert!(
                !has_legacy_wow_row,
                "current retail provider must not add legacy WoW friend rows"
            );
            assert_eq!(online_names, "Arthax\nSylvara");
            assert_eq!(offline_name, "Durotan");
            assert!(!offline_connected, "Durotan should remain offline");
        });
    });
}
