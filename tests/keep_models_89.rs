//! keep-models-89: three temporary-workaround replacements with
//! declaration-backed contracts.
//!
//! 1. Sound handle queries — `C_Sound.GetSoundScaledVolume` and
//!    `C_Sound.IsPlaying` (Retail/Forever/PTR `SoundDocumentation.lua`:
//!    one non-nilable number handle in, one non-nilable result out) plus
//!    the legacy `MuteSoundFile`/`UnmuteSoundFile`/
//!    `Sound_GameSystem_RestartSoundSystem` globals. The Rust model holds
//!    per-handle volume/playing state and a muted-file set; unknown
//!    handles publish 0 / false (INFERRED — a tainted secret handle
//!    instead raises the `AllowedWhenUntainted` error, VERIFIED shape).
//! 2. Pet-battle action legality — `C_PetBattles.CanPetSwapIn` /
//!    `IsSkipAvailable` gain the existing Rust model on PTR and Mists,
//!    whose Blizzard PetBattleUI consumers call them; Retail/Forever
//!    already have the Rust producer. Wrath/Era/Anniversary keep base
//!    publication (no functions at all).
//! 3. `IsInventoryItemProfessionBag` — Forever registers the supplied
//!    classification already present on Retail; its Mainline
//!    ContainerFrame consumer is runtime-selected there. Other profiles
//!    keep the base Lua `false` default.
//!
//! `ContentTrackingUtil.MakeCombinedID`/`SplitCombinedID` deliberately
//! stay Blizzard Lua: no native `C_` function backs them (see
//! `docs/specs/content-tracking-util.md`).

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

/// Publish a host secret number wrapping `value` as global `name`
/// (pattern from `tests/keep_models_85.rs`).
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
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

// ── 1. Sound handle queries ────────────────────────────────────────────

/// Retail/Forever/PTR: volume override round-trips per handle, unknown
/// handles publish 0, and the producers are Rust (a Lua constant fails).
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn sound_volume_override_round_trips_and_unknown_handle_is_zero() {
    let env = env();
    env.exec(
        r#"
        local ok, handle = C_Sound.PlaySoundWithOptions({
            soundKitID = 56103, volumeOverride = 0.25 })
        assert(ok == true and handle ~= nil, "options play must return a handle")
        assert(C_Sound.GetSoundScaledVolume(handle) == 0.25)
        assert(C_Sound.GetSoundScaledVolume(424242) == 0)
        assert(debug.getinfo(C_Sound.GetSoundScaledVolume, "S").source ~= "=(string)",
            "GetSoundScaledVolume must be the Rust producer")
        assert(debug.getinfo(C_Sound.IsPlaying, "S").source ~= "=(string)",
            "IsPlaying must be the Rust producer")
        assert(debug.getinfo(MuteSoundFile, "S").source ~= "=(string)",
            "MuteSoundFile must be the Rust producer")
        assert(debug.getinfo(UnmuteSoundFile, "S").source ~= "=(string)",
            "UnmuteSoundFile must be the Rust producer")
        assert(debug.getinfo(Sound_GameSystem_RestartSoundSystem, "S").source ~= "=(string)",
            "RestartSoundSystem must be the Rust producer")
        "#,
    )
    .unwrap();
}

/// Retail/Forever/PTR: a handle from ordinary playback reports playing
/// until stopped; stopping clears it and the recorded volume.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn sound_is_playing_tracks_play_and_stop() {
    let env = env();
    env.exec(
        r#"
        local ok, handle = C_Sound.PlaySoundWithOptions({
            soundKitID = 56103, volumeOverride = 0.5 })
        assert(ok == true and handle ~= nil)
        assert(C_Sound.IsPlaying(handle) == true)
        assert(C_Sound.GetSoundScaledVolume(handle) == 0.5)
        StopSound(handle)
        assert(C_Sound.IsPlaying(handle) == false)
        assert(C_Sound.GetSoundScaledVolume(handle) == 0)
        assert(C_Sound.IsPlaying(424242) == false)
        "#,
    )
    .unwrap();
}

/// Mute/Unmute round-trip the muted set through distinct file IDs;
/// restart returns no values (base Lua contract).
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn sound_mute_set_round_trips_distinct_files() {
    let env = env();
    env.exec(
        r#"
        assert(MuteSoundFile(123) == true)
        assert(MuteSoundFile(123) == true)
        assert(UnmuteSoundFile(123) == true)
        assert(UnmuteSoundFile(999) == true)
        assert(select('#', Sound_GameSystem_RestartSoundSystem()) == 0)
        "#,
    )
    .unwrap();
}

/// Retail/Forever/PTR: a tainted secret handle raises instead of
/// publishing a volume or a playing flag; an untainted caller reads the
/// same handle normally. A constant Lua producer fails both halves.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn sound_queries_reject_secret_handles_from_tainted_execution() {
    let env = env();
    env.exec(
        r#"
        local ok, handle = C_Sound.PlaySoundWithOptions({
            soundKitID = 56103, volumeOverride = 0.5 })
        assert(ok == true and handle ~= nil)
        SOUND_HANDLE = handle
        "#,
    )
    .unwrap();
    let handle: f64 = env.eval("return SOUND_HANDLE").unwrap();
    publish_secret_number(&env, "SECRET_SOUND_HANDLE", handle);
    env.exec(
        r#"
        local function tainted()
            local ok1, message1 = pcall(C_Sound.GetSoundScaledVolume, SECRET_SOUND_HANDLE)
            local has_error1 = message1:find(
                'Secret values are only allowed during untainted execution for this argument.',
                1, true)
            assert(not ok1 and has_error1, tostring(message1))
            local ok2, message2 = pcall(C_Sound.IsPlaying, SECRET_SOUND_HANDLE)
            local has_error2 = message2:find(
                'Secret values are only allowed during untainted execution for this argument.',
                1, true)
            assert(not ok2 and has_error2, tostring(message2))
            assert(C_Sound.GetSoundScaledVolume(SOUND_HANDLE) == 0.5, 'plain input still works')
        end
        debug.setobjecttaint(tainted, 'KeepModels89Probe')
        tainted()
        assert(C_Sound.GetSoundScaledVolume(SECRET_SOUND_HANDLE) == 0.5, 'secure caller reads the wrapped handle')
        assert(C_Sound.IsPlaying(SECRET_SOUND_HANDLE) == true)
        "#,
    )
    .unwrap();
}

/// Mists/Wrath/Era/Anniversary keep base publication: the Lua defaults
/// still answer (volume 1, not playing) and unknown handles stay neutral.
#[cfg(any(
    feature = "client-mists",
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn sound_queries_keep_base_lua_defaults_on_classic_profiles() {
    let env = env();
    env.exec(
        r#"
        assert(C_Sound.GetSoundScaledVolume(424242) == 1)
        assert(C_Sound.IsPlaying(424242) == false)
        assert(MuteSoundFile(123) == true)
        assert(UnmuteSoundFile(123) == true)
        "#,
    )
    .unwrap();
}

// ── 2. Pet-battle action legality ──────────────────────────────────────

/// PTR/Mists: the Rust legality model now backs the getters the
/// PetBattleUI consumer calls; supplied legality round-trips distinctly
/// and the producers are Rust (the Lua `false` constants fail).
#[cfg(any(feature = "client-ptr", feature = "client-mists"))]
#[test]
fn pet_battle_legality_round_trips_on_ptr_and_mists() {
    let env = env();
    env.exec(
        r#"
        assert(C_PetBattles.CanPetSwapIn(1) == false)
        assert(C_PetBattles.IsSkipAvailable() == false)
        A_Admin.SetPetBattleActionLegality(true, false, true, true, true)
        assert(C_PetBattles.CanPetSwapIn(1) == true)
        assert(C_PetBattles.CanPetSwapIn(2) == false)
        assert(C_PetBattles.CanPetSwapIn(3) == true)
        assert(C_PetBattles.CanPetSwapIn(4) == false)
        assert(C_PetBattles.IsSkipAvailable() == true)
        assert(debug.getinfo(C_PetBattles.CanPetSwapIn, "S").source ~= "=(string)",
            "CanPetSwapIn must be the Rust producer")
        assert(debug.getinfo(C_PetBattles.IsSkipAvailable, "S").source ~= "=(string)",
            "IsSkipAvailable must be the Rust producer")
        "#,
    )
    .unwrap();
}

/// Wrath/Era/Anniversary publish neither getter (base publication).
#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn pet_battle_legality_absent_on_wrath_era_anniversary() {
    let env = env();
    env.exec(
        r#"
        assert(C_PetBattles.CanPetSwapIn == nil)
        assert(C_PetBattles.IsSkipAvailable == nil)
        "#,
    )
    .unwrap();
}

// ── 3. Equipped profession-bag classification ──────────────────────────

/// Forever: the supplied classification backs the query the Mainline
/// ContainerFrame consumer calls; an empty slot returns no values and
/// the producer is Rust (the Lua `false` fails every assertion).
#[cfg(feature = "client-wowforever")]
#[test]
fn forever_profession_bag_query_uses_supplied_classification() {
    let env = env();
    let inventory_slot: i32 = env
        .eval("return C_Container.ContainerIDToInventoryID(1)")
        .unwrap();
    // Bare env equips a default bag; clear it for a real empty slot.
    {
        let mut sim = env.state().borrow_mut();
        sim.player.equipped_items.remove(&inventory_slot);
        if let Some(bag) = sim.bag_info.values_mut().find(|bag| {
            bag.inventory_slot == Some(inventory_slot)
        }) {
            bag.item_id = None;
        }
    }
    env.exec(
        r#"
        A_Admin.SetGlobalObservations('{"professionBagItemIds":[21858]}')
        local bagID = 1
        local inventorySlot = C_Container.ContainerIDToInventoryID(bagID)
        assert(inventorySlot ~= nil)
        assert(GetInventoryItemID("player", inventorySlot) == nil)
        local count = select('#', IsInventoryItemProfessionBag("player", inventorySlot))
        assert(count == 0, "empty slot returns no values")
        assert(select('#', IsInventoryItemProfessionBag("nonexistentunit", inventorySlot)) == 0,
            "unresolvable unit returns no values")
        assert(debug.getinfo(IsInventoryItemProfessionBag, "S").source ~= "=(string)",
            "IsInventoryItemProfessionBag must be the Rust producer")
        "#,
    )
    .unwrap();
}

/// Forever consumer agreement: with a classified equipped bag the
/// original filter-menu policy denies the menu; an ordinary bag allows it.
#[cfg(feature = "client-wowforever")]
#[test]
fn forever_profession_bag_filter_menu_agrees_with_classification() {
    use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;
    with_blizzard_addon_startup_shape(&["Blizzard_UIPanels_Game"], &[], |env, loaded| {
        assert!(loaded.iter().any(|addon| addon == "Blizzard_UIPanels_Game"));
        env.exec(r#"A_Admin.SetGlobalObservations('{"professionBagItemIds":[21858]}')"#)
            .unwrap();
        let query = "return ContainerFrame_CanContainerUseFilterMenu(1)";
        let slot: i32 = env
            .eval("return C_Container.ContainerIDToInventoryID(1)")
            .unwrap();
        for (item, expected) in [(Some(21858), false), (Some(21841), true)] {
            let mut sim = env.state().borrow_mut();
            let bag = sim.bag_info.get_mut(&1).unwrap();
            bag.inventory_slot = Some(slot);
            bag.item_id = item;
            drop(sim);
            let allowed: bool = env.eval(query).expect("original filter-menu query");
            assert_eq!(allowed, expected, "equipped bag item {item:?}");
        }
    });
}
