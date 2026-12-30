//! Public handle, turn and equipped-bag contracts through simulator openers.
use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("create Lua environment")
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
fn publish_secret_number(env: &WowLuaEnv, name: &str, value: f64) {
    use rilua::LuaApiMut;
    let loader = env.loader_env();
    let mut lua = loader.rilua_mut();
    rilua::table_security::register_table_security(&mut lua).unwrap();
    let secret = rilua::table_security::wrap_host_secret_number(lua.state_mut(), value);
    lua.state_mut().push(secret);
    lua.set_global_val(name, secret).unwrap();
    lua.state_mut().pop();
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
#[test]
fn sound_volume_override_round_trips_and_unknown_handle_is_zero() {
    env()
        .exec(
            r#"
        local ok, handle = C_Sound.PlaySoundWithOptions({soundKitID = 829, volumeOverride = 0.25})
        assert(ok == true and type(handle) == 'number')
        local volume = rawget(C_Sound, 'GetSoundScaledVolume')
        assert(volume(handle) == 0.25 and volume(424242) == 0)
        assert(select('#', volume(424242)) == 1)
        for _, query in ipairs({volume, rawget(C_Sound, 'IsPlaying')}) do
            assert(debug.getinfo(query, 'S').source ~= '=(string)')
            assert(not pcall(query))
            assert(not pcall(query, 'invalid'))
        end
    "#,
        )
        .unwrap();
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
#[test]
fn sound_is_playing_tracks_play_and_stop() {
    env()
        .exec(
            r#"
        local ok, handle = C_Sound.PlaySoundWithOptions({soundKitID = 829, volumeOverride = 0.5})
        local _, other = C_Sound.PlaySoundWithOptions({soundKitID = 829})
        assert(ok == true and handle ~= other)
        assert(C_Sound.IsPlaying(handle) == true)
        assert(C_Sound.GetSoundScaledVolume(handle) == 0.5)
        StopSound(handle)
        assert(C_Sound.IsPlaying(handle) == false)
        assert(C_Sound.GetSoundScaledVolume(handle) == 0)
        assert(C_Sound.IsPlaying(424242) == false)
        assert(select('#', C_Sound.IsPlaying(424242)) == 1)
        assert(C_Sound.IsPlaying(other) and C_Sound.GetSoundScaledVolume(other) == 1)
        local _, silent = C_Sound.PlaySoundWithOptions({soundKitID = 829, volumeOverride = 0})
        assert(silent ~= handle and not C_Sound.IsPlaying(handle))
        assert(C_Sound.IsPlaying(silent) and C_Sound.GetSoundScaledVolume(silent) == 0)
    "#,
        )
        .unwrap();
}

// Preservation only: native mute results are UNKNOWN. Keep the base arities.
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
#[test]
fn sound_unsupported_kit_returns_no_values() {
    env()
        .exec(
            r#"
        assert(select('#', C_Sound.PlaySoundWithOptions({soundKitID = 1, volumeOverride = 0.5})) == 0)
        assert(select('#', C_Sound.PlaySoundWithOptions({soundKitID = 424242})) == 0)
    "#,
        )
        .unwrap();
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
#[test]
fn sound_mute_set_round_trips_distinct_files() {
    env()
        .exec(
            r#"
        assert(MuteSoundFile(123) == true)
        assert(MuteSoundFile(123) == true)
        assert(UnmuteSoundFile(123) == true)
        assert(UnmuteSoundFile(999) == true)
        assert(select('#', MuteSoundFile(123)) == 1)
        assert(select('#', UnmuteSoundFile(123)) == 1)
        assert(select('#', Sound_GameSystem_RestartSoundSystem()) == 0)
    "#,
        )
        .unwrap();
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
#[test]
fn sound_queries_reject_secret_handles_from_tainted_execution() {
    let env = env();
    let handle: f64 = env
        .eval(
            r#"
        local ok, handle = C_Sound.PlaySoundWithOptions({soundKitID = 829, volumeOverride = 0.5})
        assert(ok == true and handle ~= nil)
        SOUND_HANDLE = handle
        return handle
    "#,
        )
        .unwrap();
    publish_secret_number(&env, "SECRET_SOUND_HANDLE", handle);
    env.exec(r#"
        local function tainted()
            local denied = 'Secret values are only allowed during untainted execution for this argument.'
            for _, query in ipairs({C_Sound.GetSoundScaledVolume, C_Sound.IsPlaying}) do
                local ok, message = pcall(query, SECRET_SOUND_HANDLE)
                assert(not ok and message:find(denied, 1, true), tostring(message))
            end
            assert(C_Sound.GetSoundScaledVolume(SOUND_HANDLE) == 0.5)
        end
        debug.setobjecttaint(tainted, 'KeepModels89Probe')
        tainted()
        assert(C_Sound.GetSoundScaledVolume(SECRET_SOUND_HANDLE) == 0.5)
        assert(C_Sound.IsPlaying(SECRET_SOUND_HANDLE) == true)
    "#).unwrap();
}

#[cfg(not(any(feature = "retail-12-1-0", feature = "client-wowforever")))]
#[test]
fn sound_queries_keep_base_lua_defaults_on_classic_profiles() {
    env()
        .exec(
            r#"
        assert(C_Sound.GetSoundScaledVolume(424242) == 1)
        assert(C_Sound.IsPlaying(424242) == false)
        assert(MuteSoundFile(123) == true and UnmuteSoundFile(123) == true)
    "#,
        )
        .unwrap();
}

#[cfg(any(feature = "client-ptr", feature = "client-mists"))]
#[test]
fn pet_battle_legality_round_trips_on_ptr_and_mists() {
    env().exec(r#"
        local swap, skip = rawget(C_PetBattles, 'CanPetSwapIn'), rawget(C_PetBattles, 'IsSkipAvailable')
        assert(swap(1) == false and skip() == false)
        assert(rawget(C_PetBattles, 'CanActivePetSwapOut') ~= nil)
        local supply = A_Admin.SetPetBattleActionLegality
        supply(true, false, true, true, true)
        assert(swap(1) == true and swap(2) == false and swap(3) == true)
        assert(rawget(C_PetBattles, 'CanActivePetSwapOut')() == true)
        assert(swap(4) == false and skip() == true)
        assert(not pcall(supply, false, true, false, false, 1))
        assert(swap(1) and skip())
        supply(false, true, false, true, false)
        assert(not swap(1) and swap(2) and not swap(3) and not skip())
    "#).unwrap();
    #[cfg(feature = "client-mists")]
    env()
        .exec("assert(rawget(A_Admin, 'SetPetBattleDuelEligibility') == nil)")
        .unwrap();
}

#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn pet_battle_legality_absent_on_wrath_era_anniversary() {
    env()
        .exec(
            r#"
        assert(rawget(C_PetBattles, 'CanPetSwapIn') == nil)
        assert(rawget(C_PetBattles, 'IsSkipAvailable') == nil)
        assert(rawget(A_Admin, 'SetPetBattleActionLegality') == nil)
    "#,
        )
        .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn equip_bag_slot(env: &WowLuaEnv, item: Option<u32>) {
    let slot: i32 = env
        .eval("return C_Container.ContainerIDToInventoryID(1)")
        .unwrap();
    let mut sim = env.state().borrow_mut();
    sim.player.equipped_items.remove(&slot);
    let bag = sim.bag_info.get_mut(&1).unwrap();
    bag.inventory_slot = Some(slot);
    bag.item_id = item;
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn forever_profession_bag_query_uses_supplied_classification() {
    let env = env();
    env.exec(
        r#"A_Admin.SetGlobalObservations('{"professionBagItemIds":[21858,6948]}')
        BagSlot = C_Container.ContainerIDToInventoryID(1)
        BagQuery = rawget(_G, 'IsInventoryItemProfessionBag')
        assert(debug.getinfo(BagQuery, 'S').source ~= '=(string)')"#,
    )
    .unwrap();
    equip_bag_slot(&env, Some(21858));
    env.exec(r#"
        assert(select('#', BagQuery('player', BagSlot)) == 1 and BagQuery('player', BagSlot) == true)
        assert(select('#', BagQuery('nonexistentunit', BagSlot)) == 0)
    "#).unwrap();
    equip_bag_slot(&env, Some(21841));
    env.exec(r#"assert(select('#', BagQuery('player', BagSlot)) == 1 and BagQuery('player', BagSlot) == false)"#).unwrap();
    equip_bag_slot(&env, Some(6948));
    env.exec(
        r#"assert(GetInventoryItemID('player', BagSlot) == 6948)
        assert(select('#', BagQuery('player', BagSlot)) == 0)"#,
    )
    .unwrap();
    equip_bag_slot(&env, None);
    env.exec(
        r#"assert(GetInventoryItemID('player', BagSlot) == nil)
        assert(select('#', BagQuery('player', BagSlot)) == 0)"#,
    )
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_profession_bag_filter_menu_agrees_with_classification() {
    use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;
    with_blizzard_addon_startup_shape(&["Blizzard_UIPanels_Game"], &[], |env, loaded| {
        assert!(loaded.iter().any(|addon| addon == "Blizzard_UIPanels_Game"));
        env.exec(r#"A_Admin.SetGlobalObservations('{"professionBagItemIds":[21858]}')"#)
            .unwrap();
        let query = "return ContainerFrame_CanContainerUseFilterMenu(1)";
        for (item, expected) in [(Some(21858), false), (Some(21841), true), (None, true)] {
            equip_bag_slot(env, item);
            let allowed: bool = env.eval(query).expect("original filter-menu query");
            assert_eq!(allowed, expected, "equipped bag item {item:?}");
        }
    });
}
