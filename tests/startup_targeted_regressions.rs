use crate::common;

use std::path::PathBuf;

use wow_ui_sim::loader::{discover_blizzard_addons, load_addon};
use wow_ui_sim::lua_api::WowLuaEnv;

fn blizzard_ui_dir() -> PathBuf {
    wow_ui_sim::paths::default_blizzard_ui_addons_path()
        .expect("Blizzard UI cache should be available")
}

fn damage_meter_saved_vars_shape(env: &WowLuaEnv) -> (String, String) {
    env.eval(
        r#"
        local saved_type = type(DamageMeterPerCharacterSettings)
        local list_type = "missing"
        if saved_type == "table" then
            list_type = type(DamageMeterPerCharacterSettings.windowDataList)
        end
        return saved_type, list_type
        "#,
    )
    .expect("damage meter saved vars probe should run")
}

fn run_standard_startup(env: &WowLuaEnv, mut after_step: impl FnMut()) {
    common::fire_addon_loaded(env, "WoWUISim");
    for event in ["VARIABLES_LOADED", "PLAYER_LOGIN"] {
        env.fire_event(event).ok();
        after_step();
    }
    env.fire_edit_mode_layouts_updated().ok();
    after_step();
    common::call_global_if_present(env, "RequestTimePlayed");
    common::fire_player_entering_world(env, true, false);
    after_step();

    for event in [
        "UNIT_AURA",
        "BAG_UPDATE_DELAYED",
        "QUEST_LOG_UPDATE",
        "GROUP_ROSTER_UPDATE",
        "UPDATE_BINDINGS",
        "DISPLAY_SIZE_CHANGED",
        "UI_SCALE_CHANGED",
        "UPDATE_CHAT_WINDOWS",
    ] {
        env.fire_event(event).ok();
        after_step();
    }

    env.fire_on_update(0.016).ok();
    after_step();
}

fn load_and_startup_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);

    let ui = blizzard_ui_dir();
    let addons = discover_blizzard_addons(&ui);

    for (_name, toc_path) in &addons {
        load_addon(&env.loader_env(), toc_path).expect("Failed to load Blizzard addon");
    }

    crate::common::load_startup_bootstraps(&env);
    env.apply_post_load_workarounds();
    run_standard_startup(&env, || {});
    env
}

fn push_addon_load_messages(
    messages: &mut Vec<String>,
    name: &str,
    result: Result<wow_ui_sim::loader::LoadResult, wow_ui_sim::loader::LoadError>,
) {
    match result {
        Ok(result) => {
            for warning in result.warnings {
                messages.push(format!("[load {name}] {warning}"));
            }
        }
        Err(error) => messages.push(format!("[load {name}] FAILED: {error}")),
    }
}

fn drain_startup_errors(env: &WowLuaEnv, messages: &mut Vec<String>) {
    messages.extend(common::drain_string_table(env, "__targeted_startup_errors"));
}

fn new_targeted_startup_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env
}

fn load_blizzard_addons_collecting(
    env: &WowLuaEnv,
    messages: &mut Vec<String>,
    mut after_load: impl FnMut(&WowLuaEnv, &mut Vec<String>),
) {
    let ui = blizzard_ui_dir();
    let addons = discover_blizzard_addons(&ui);
    for (name, toc_path) in &addons {
        let result = load_addon(&env.loader_env(), toc_path);
        push_addon_load_messages(messages, name, result);
        after_load(env, messages);
    }
}

fn load_targeted_startup_env(messages: &mut Vec<String>) -> WowLuaEnv {
    let env = new_targeted_startup_env();
    load_blizzard_addons_collecting(&env, messages, |_, _| {});

    env.apply_post_load_workarounds();
    common::install_error_collector(&env, "__targeted_startup_errors");
    env
}

fn load_with_early_error_collector(messages: &mut Vec<String>) -> WowLuaEnv {
    let env = new_targeted_startup_env();
    common::install_error_collector(&env, "__targeted_startup_errors");
    load_blizzard_addons_collecting(&env, messages, |env, messages| {
        drain_startup_errors(env, messages);
    });

    env.apply_post_load_workarounds();
    env
}

fn collect_targeted_startup_messages(env: &WowLuaEnv, messages: &mut Vec<String>) {
    run_standard_startup(env, || {
        drain_startup_errors(env, messages);
    });
}

fn load_and_startup_collect_messages() -> Vec<String> {
    let mut messages = Vec::new();
    let env = load_targeted_startup_env(&mut messages);
    collect_targeted_startup_messages(&env, &mut messages);
    messages
}

#[test]
fn startup_omits_targeted_missing_global_errors() {
    test_timeout! {
        let messages = load_and_startup_collect_messages();
        let targeted: Vec<String> = messages
            .into_iter()
            .filter(|message| {
                message.contains("GetQuestLink")
                    || message.contains("GetWorldPVPQueueStatus")
                    || message.contains("CanHearthAndResurrectFromArea")
                    || message.contains("UnitIsOtherPlayersPet")
                    || message.contains("SupportsClipCursor")
                    || message.contains("GetNumBattlefieldFlagPositions")
                    || message.contains("GetWorldMapActionButtonSpellInfo")
                    || message.contains("PlayerIsPVPInactive")
                    || message.contains("GetMouseFoci")
                    || message.contains("QuestOfferDataProvider.lua:174")
                    || message.contains("ContentTrackingDataProvider.lua:51")
                    || message.contains("DigSiteDataProvider.lua:17")
                    || message.contains("GarrisonPlotDataProvider.lua:12")
                    || message.contains("DungeonEntranceDataProvider.lua:34")
                    || message.contains("BannerDataProvider.lua:12")
                    || message.contains("MapLinkDataProvider.lua:12")
                    || message.contains("SelectableGraveyardDataProvider.lua:30")
                    || message.contains("AreaPOIEventDataProvider.lua:46")
                    || message.contains("DelveEntranceDataProvider.lua:32")
                    || message.contains("EncounterJournalDataProvider.lua:35")
                    || message.contains("invalid script handler 'OnCooldownDone'")
                    || message.contains("attempt to index field 'savedVars' (a nil value)")
                    || message.contains("attempt to call local '(for index)'")
                    || message.contains("attempt to call global 'date'")
            })
            .collect();

        assert!(
            targeted.is_empty(),
            "Startup should not report the targeted missing-global regressions:\n  {}",
            targeted.join("\n  ")
        );
    }
}

#[test]
fn startup_omits_arena_over_heal_absorb_glow_nil_error() {
    test_timeout! {
        let messages = load_and_startup_collect_messages();
        let targeted: Vec<String> = messages
            .into_iter()
            .filter(|message| {
                message.contains("ArenaEnemyMatchFrame1")
                    && message.contains("overHealAbsorbGlow")
            })
            .collect();

        assert!(
            targeted.is_empty(),
            "Startup should not report the ArenaEnemyMatchFrame1 overHealAbsorbGlow nil regression:\n  {}",
            targeted.join("\n  ")
        );
    }
}

#[test]
fn startup_omits_followup_blizzard_lua_errors() {
    test_timeout! {
        let env = load_and_startup_env();
        let state = env.state();
        let targeted: Vec<String> = state
            .borrow()
            .lua_error_records
            .iter()
            .filter(|record| {
                record.message.contains("CheckButton")
                    || record.message.contains("GetItemLevelColor")
                    || record.message.contains("ClearCursorHoveredItem")
                    || record.message.contains("SetCursorHoveredItem")
                    || record.message.contains("UnitInSubgroup")
                    || record.message.contains("GetNumGuildPerks")
                    || record.message.contains("RequestGuildRewards")
                    || record.message.contains("GetGuildRenameRequired")
                    || record.message.contains("GetAvailableBandwidth")
                    || record.message.contains("overHealAbsorbGlow")
                    || record.message.contains("transmogLocation")
                    || record.message.contains("CommunitiesUtil.lua:217")
                    || record.message.contains("WarbandSceneCollection.lua:54")
                    || record.message.contains("expected number, got nil at argument 1")
                    || record.message.contains("expected number, got string at argument 1")
            })
            .map(|record| {
                let addon = record.addon_name.as_deref().unwrap_or("<none>");
                format!("[{addon}] {}", record.message)
            })
            .collect();

        assert!(
            targeted.is_empty(),
            "Startup should not report the follow-up Blizzard Lua regressions:\n  {}",
            targeted.join("\n  ")
        );
    }
}

/// Retail publishes `GetItemLevelColor` from R88l.1 evidence
/// (docs/specs/item-level-color.md). f7c27bf0d8 deliberately removed the guessed
/// inert default; the spec keeps non-Retail behavior UNKNOWN, so Forever's
/// Camelot consumer (PaperDollFrame.lua:2423) is an open native question.
#[cfg(not(feature = "client-wowforever"))]
#[cfg(feature = "retail-12-1-5")]
fn assert_item_level_color_surface(env: &WowLuaEnv) {
    let (color_count, channels_ok): (i32, bool) = env
        .eval(
            r##"
            local r, g, b = GetItemLevelColor()
            return select("#", GetItemLevelColor()),
                type(r) == "number" and type(g) == "number" and type(b) == "number"
            "##,
        )
        .expect("GetItemLevelColor probe should run");
    assert_eq!(
        color_count, 3,
        "GetItemLevelColor should return three values"
    );
    assert!(channels_ok, "GetItemLevelColor channels should be numbers");
}

/// 3.3.5 has none of these names.
#[cfg(not(feature = "client-wrath"))]
const FOLLOWUP_SURFACES: &str = r#"
    local appearanceSlotInfo, illusionSlotInfo = C_TransmogOutfitInfo.GetAllSlotLocationInfo()
    assert(type(C_Club.GetClubStreamNotificationSettings("guild-0")) == "table", "club stream")
    assert(not C_WarbandScene or type(C_WarbandScene.SearchWarbandSceneEntries({})) == "table", "warband scene")
    assert(type(appearanceSlotInfo) == "table", "appearance slots")
    assert(type(illusionSlotInfo) == "table", "illusion slots")
    assert(GetNumGuildPerks() == 0, "guild perks")
    assert(GetGuildRenameRequired() == false, "guild rename")
    assert(type(GetAvailableBandwidth()) == "number", "download bandwidth")
    assert(type(GetDownloadedPercentage()) == "number", "download percentage")
    assert(type(SOUNDKIT.CATALOG_SHOP_SELECT_NAV_MENU) == "number", "CatalogShop nav soundkit")
    RequestGuildRewards()
"#;

#[cfg(not(feature = "client-wrath"))]
#[test]
fn startup_followup_surfaces_expose_safe_defaults() {
    test_timeout! {
        let env = load_and_startup_env();
        env.exec(FOLLOWUP_SURFACES)
            .expect("follow-up startup surfaces should expose safe defaults");
        env.exec(r#"assert(UnitInSubgroup("player") == false, "player subgroup")"#)
            .expect("the player is in no subgroup");
        #[cfg(feature = "retail-12-1-5")]
        assert_item_level_color_surface(&env);
        #[cfg(modern_retail_api)]
        assert_hovered_item_globals(&env);
    }
}

/// No Classic client has `SetCursorHoveredItem` and its companions.
#[cfg(modern_retail_api)]
#[test]
fn cursor_hovered_item_globals_are_callable() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("Failed to create Lua environment");
        assert_hovered_item_globals(&env);
    }
}

#[cfg(modern_retail_api)]
fn assert_hovered_item_globals(env: &WowLuaEnv) {
    env.exec("SetCursorHoveredItem({ equipmentSlotIndex = 16 })")
        .unwrap();
    assert_eq!(hovered_item_location(env), (Some(16), None, None));

    env.exec("SetCursorHoveredItem({ bagID = 0, slotIndex = 3 })")
        .unwrap();
    assert_eq!(hovered_item_location(env), (None, Some(0), Some(3)));

    env.exec("SetCursorHoveredItemTradeItem(true); ClearCursorHoveredItem()")
        .unwrap();
    let state = env.state().borrow();
    assert!(state.cursor_storage.hovered_item.is_none());
    assert!(state.cursor_storage.hovering_trade_item);
    drop(state);

    env.exec("SetCursorHoveredItemTradeItem(false)").unwrap();
    assert!(!env.state().borrow().cursor_storage.hovering_trade_item);
}

#[cfg(modern_retail_api)]
fn hovered_item_location(env: &WowLuaEnv) -> (Option<i32>, Option<i32>, Option<i32>) {
    let state = env.state().borrow();
    let item = state.cursor_storage.hovered_item.as_ref().unwrap();
    (item.equipment_slot_index, item.bag_id, item.slot_index)
}

#[path = "startup_targeted_regressions/late.rs"]
pub(crate) mod late;

#[path = "startup_targeted_regressions/damage_meter.rs"]
mod damage_meter;
