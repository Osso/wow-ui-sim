//! Original LFG consumers read modeled simulator state after retiring the
//! temporary legacy LFG defaults.
use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("lua env")
}

#[test]
#[cfg(not(feature = "client-wrath"))]
fn party_identity_and_queue_queries_follow_supplied_state() {
    let env = env();
    env.exec(
        r#"
        A_Admin.SetLfgQueueData(
            { { categoryID = 4, entryID = 555, hideName = false } }, {}
        )
        "#,
    )
    .unwrap();
    {
        let mut sim = env.state().borrow_mut();
        sim.is_party_lfg = true;
        sim.party_lfg_slot = Some((1203, 8));
    }
    let values: (i32, i32, i32) = env
        .eval("return GetPartyLFGID(), GetLFGCategoryForID(1203), GetLFGCategoryForID(555)")
        .unwrap();
    assert_eq!(values, (1203, 8, 4));
    env.state().borrow_mut().party_lfg_slot = None;
    let party_id: i32 = env.eval("return GetPartyLFGID()").unwrap();
    assert_eq!(party_id, 0);
}

#[test]
#[cfg(not(feature = "client-wrath"))]
fn queue_catalog_and_lock_queries_follow_supplied_rows() {
    let env = env();
    assert_supplied_queue_rows(&env);
    assert_replaced_and_cleared_queue_rows(&env);
}

fn assert_supplied_queue_rows(env: &WowLuaEnv) {
    env.exec(
        r#"
        A_Admin.SetLfgQueueData(
            {
                { categoryID = 8, entryID = 1203, hideName = true },
                { categoryID = 8, entryID = 2693, hideName = false },
            },
            {
                { lfgID = 1203, reason = 1, hideEntry = true },
                { lfgID = 2693, reason = 2, hideEntry = false },
            }
        )
        local entries = C_LFGInfo.GetAllEntriesForCategory(8)
        assert(#entries == 2 and entries[1] == 1203 and entries[2] == 2693)
        assert(C_LFGInfo.HideNameFromUI(1203) and not C_LFGInfo.HideNameFromUI(2693))
        assert(not C_LFGInfo.HideNameFromUI(9999))
        local locks = C_LFGInfo.GetLFDLockStates()
        assert(#locks == 2 and locks[1].lfgID == 1203 and locks[1].reason == 1)
        assert(locks[1].hideEntry and locks[2].lfgID == 2693 and locks[2].reason == 2)
        assert(not locks[2].hideEntry)
        "#,
    )
    .unwrap();
}

fn assert_replaced_and_cleared_queue_rows(env: &WowLuaEnv) {
    env.exec(
        r#"
        A_Admin.SetLfgQueueData(
            { { categoryID = 8, entryID = 555, hideName = false } },
            { { lfgID = 555, reason = 3, hideEntry = true } }
        )
        "#,
    )
    .unwrap();
    assert_replaced_queue_entries(env);
    assert_replaced_queue_visibility(env);
    assert_replaced_queue_locks(env);
    assert_cleared_queue_rows(env);
}

fn assert_replaced_queue_entries(env: &WowLuaEnv) {
    let ok: bool = env
        .eval(
            r#"
            local entries = C_LFGInfo.GetAllEntriesForCategory(8)
            return #entries == 1 and entries[1] == 555
            "#,
        )
        .unwrap();
    assert!(ok, "queue entries did not follow replacement");
}

fn assert_replaced_queue_visibility(env: &WowLuaEnv) {
    let ok: bool = env
        .eval(
            r#"
            return not C_LFGInfo.HideNameFromUI(1203)
                and not C_LFGInfo.HideNameFromUI(555)
            "#,
        )
        .unwrap();
    assert!(ok, "queue visibility did not follow replacement");
}

fn assert_replaced_queue_locks(env: &WowLuaEnv) {
    let ok: bool = env
        .eval(
            r#"
            local locks = C_LFGInfo.GetLFDLockStates()
            return #locks == 1 and locks[1].lfgID == 555
                and locks[1].reason == 3 and locks[1].hideEntry
            "#,
        )
        .unwrap();
    assert!(ok, "queue locks did not follow replacement");
}

fn assert_cleared_queue_rows(env: &WowLuaEnv) {
    env.exec("A_Admin.SetLfgQueueData({}, {})").unwrap();
    let ok: bool = env
        .eval(
            r#"
            local entries = C_LFGInfo.GetAllEntriesForCategory(8)
            return #entries == 0 and #C_LFGInfo.GetLFDLockStates() == 0
            "#,
        )
        .unwrap();
    assert!(ok, "queue rows did not clear");
}

#[test]
#[cfg(not(feature = "client-wrath"))]
fn empty_category_fallback_is_retail_and_forever_only() {
    let env = env();
    let stock = cfg!(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever"
    ));
    let unsupplied: bool = env
        .eval("return next(C_LFGInfo.GetAllEntriesForCategory(1)) ~= nil")
        .unwrap();
    assert_eq!(unsupplied, stock);
    env.exec(
        r#"
        A_Admin.SetLfgQueueData(
            { { categoryID = 1, entryID = 777, hideName = false } }, {}
        )
        local entries = C_LFGInfo.GetAllEntriesForCategory(1)
        assert(#entries == 1 and entries[1] == 777)
        A_Admin.SetLfgQueueData({}, {})
        "#,
    )
    .unwrap();
    let cleared: bool = env
        .eval("return next(C_LFGInfo.GetAllEntriesForCategory(1)) ~= nil")
        .unwrap();
    assert_eq!(cleared, stock);
}

/// Stock `LevelUpDisplay.lua` of Mists reads the name and the icon of each row that
/// `GetLevelUpInstances` names.
#[test]
#[cfg(feature = "client-mists")]
fn each_level_up_instance_has_its_name_and_icon() {
    env()
        .exec(
            r#"
            local count = 0
            for level = 1, 90 do
                for _, isRaid in ipairs({ false, true }) do
                    for _, id in ipairs(C_LFGInfo.GetLevelUpInstances(level, isRaid)) do
                        local info = C_LFGInfo.GetDungeonInfo(id)
                        assert(info.name == GetLFGDungeonInfo(id), id)
                        assert(info.link == nil, info.name)
                        count = count + 1
                    end
                end
            end
            assert(count > 50, count)
            local END_TIME = 436
            assert(C_LFGInfo.GetDungeonInfo(END_TIME).iconID == 575262)
            "#,
        )
        .unwrap();
}

#[test]
#[cfg(not(feature = "client-wrath"))]
fn get_dungeon_info_projects_supplied_catalog() {
    let env = env();
    let missing: bool = env
        .eval(
            r#"
            return select('#', C_LFGInfo.GetDungeonInfo(999999)) == 0
            "#,
        )
        .unwrap();
    assert!(missing, "missing dungeon rows return no values");
    env.exec(
        r#"
        A_Admin.SetInteractionCatalog([[{
            "dungeons": {
                "17": {"name": "First Dungeon", "iconId": 134400, "link": "|Hinstance:17|h[First Dungeon]|h"},
                "21": {"name": "Second Dungeon", "iconId": 134401}
            }
        }]])
        local first, second = C_LFGInfo.GetDungeonInfo(17), C_LFGInfo.GetDungeonInfo(21)
        assert(first.name == "First Dungeon" and first.iconID == 134400)
        assert(first.link == "|Hinstance:17|h[First Dungeon]|h")
        assert(second.name == "Second Dungeon" and second.iconID == 134401)
        assert(second.link == nil)
        "#,
    )
    .unwrap();
}

#[test]
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists"
))]
fn role_shortage_rewards_follow_supplied_offer() {
    let env = env();
    let dungeon_id = env
        .state()
        .borrow()
        .lfd_dungeons
        .iter()
        .find(|row| row.dungeon_id > 0)
        .map(|row| row.dungeon_id)
        .expect("seeded dungeon");
    env.exec(&format!(
        r#"
        assert(select('#', GetLFGRoleShortageRewards(0, 1)) == 0)
        A_Admin.SetLfgRoleShortage({dungeon_id}, 1, true, true, false, false, 7, 1234, 0, 91)
        local eligible, tank, healer, damage, itemCount, money, xp, opaque =
            GetLFGRoleShortageRewards({dungeon_id}, 1)
        assert(eligible and tank and not healer and not damage)
        assert(itemCount == 7 and money == 1234 and xp == 0 and opaque == 91)
        assert(select('#', GetLFGRoleShortageRewards({dungeon_id}, 1)) == 8)
        A_Admin.SetLfgRoleShortage({dungeon_id}, 2, false, false, true, true, 9, 4321, 5, 44)
        eligible, tank, healer, damage, itemCount, money, xp, opaque =
            GetLFGRoleShortageRewards({dungeon_id}, 2)
        assert(not eligible and not tank and healer and damage)
        assert(itemCount == 9 and money == 4321 and xp == 5 and opaque == 44)
        "#
    ))
    .unwrap();
}

#[test]
fn get_lfg_role_update_reads_supplied_check() {
    let env = env();
    env.exec(
        r#"
        local inProgress, slots, members, category, lfgID, battles = GetLFGRoleUpdate()
        assert(inProgress == false and slots == 0 and members == 0)
        assert(category == 0 and lfgID == 0 and battles == false)
        A_Admin.SetLFGRoleCheck(3, 417, 2, 3, true)
        inProgress, slots, members, category, lfgID, battles = GetLFGRoleUpdate()
        assert(inProgress == true and slots == 2 and members == 3)
        assert(category == 3 and lfgID == 417 and battles == true)
        A_Admin.ClearLFGRoleCheck()
        inProgress = GetLFGRoleUpdate()
        assert(inProgress == false)
        "#,
    )
    .unwrap();
}

#[test]
#[cfg(not(feature = "client-wrath"))]
fn ready_check_update_reads_supplied_state() {
    let env = env();
    let registered: bool = env
        .eval("return GetLFGReadyCheckUpdateBattlegroundInfo ~= nil")
        .unwrap();
    assert!(
        registered,
        "ready-check battleground query must be registered"
    );
    assert_ready_check_idle(&env);
    env.exec(r#"A_Admin.SetLFGReadyCheck(true, '["Alterac Valley"]')"#)
        .unwrap();
    assert_ready_check_supplied(&env);
    env.exec(r#"A_Admin.SetLFGReadyCheck(false, "[]")"#)
        .unwrap();
    assert_ready_check_idle(&env);
}

fn assert_ready_check_idle(env: &WowLuaEnv) {
    let (active, battles, name): (bool, bool, Option<String>) = env
        .eval(
            r#"
            local active, battles = GetLFGReadyCheckUpdate()
            return active, battles, GetLFGReadyCheckUpdateBattlegroundInfo()
            "#,
        )
        .unwrap();
    assert!(!active && !battles, "idle ready-check must be inactive");
    assert_eq!(name, None, "idle battleground name must be nil");
}

fn assert_ready_check_supplied(env: &WowLuaEnv) {
    let (active, battles, name): (bool, bool, Option<String>) = env
        .eval(
            r#"
            local active, battles = GetLFGReadyCheckUpdate()
            return active, battles, GetLFGReadyCheckUpdateBattlegroundInfo()
            "#,
        )
        .unwrap();
    assert!(
        active && battles,
        "supplied ready-check state must be active with a battleground"
    );
    assert_eq!(
        name.as_deref(),
        Some("Alterac Valley"),
        "supplied battleground name must be read back"
    );
}

#[test]
#[cfg(feature = "client-ptr")]
fn ptr_selected_ready_check_popup_names_supplied_battleground() {
    use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;
    use crate::common::panel_fixtures::{clear_recorded_lua_errors, recorded_lua_errors};
    with_blizzard_addon_startup_shape(&["Blizzard_GroupFinder"], &[], |env, loaded| {
        assert!(loaded.iter().any(|name| name == "Blizzard_GroupFinder"));
        clear_recorded_lua_errors(env);
        env.exec(PTR_READY_CHECK_POPUP).unwrap();
        let errors = recorded_lua_errors(env);
        assert!(errors.is_empty(), "PTR popup Lua errors: {errors:?}");
    });
}

#[cfg(feature = "client-ptr")]
const PTR_READY_CHECK_POPUP: &str = r#"
    local popup = assert(LFGReadyCheckPopup, "selected PTR popup must load")
    A_Admin.SetLFGReadyCheck(true, '["Alterac Valley"]')
    A_Admin.FireEvent("LFG_READY_CHECK_SHOW", false)
    assert(popup:IsVisible(), "ready-check popup must open")
    assert(popup.Text:GetText() == CONFIRM_YOU_ARE_READY:format("Alterac Valley"))
"#;

#[test]
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists",
    feature = "client-wrath"
))]
fn deserter_expiration_follows_supplied_deadline() {
    let env = env();
    env.exec(
        r#"
        A_Admin.SetManualClock(100)
        assert(GetLFGDeserterExpiration() == nil)
        A_Admin.SetLFGDeserterExpiration(250)
        assert(GetLFGDeserterExpiration() == 250)
        A_Admin.SetLFGDeserterExpiration(100)
        assert(GetLFGDeserterExpiration() == nil)
        "#,
    )
    .unwrap();
}

#[test]
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists"
))]
fn role_restrictions_follow_supplied_map() {
    let env = env();
    env.exec(
        r#"
        local tank, healer, damage = GetLFDRoleRestrictions(1203)
        assert(tank == false and healer == false and damage == false)
        assert(select('#', GetLFDRoleRestrictions(1203)) == 3)
        A_Admin.SetGlobalObservations([[{
            "lfdRoleRestrictions": {
                "1203": [true, false, true],
                "2748": [false, true, false]
            }
        }]])
        tank, healer, damage = GetLFDRoleRestrictions(1203)
        assert(tank == true and healer == false and damage == true)
        tank, healer, damage = GetLFDRoleRestrictions(2748)
        assert(tank == false and healer == true and damage == false)
        A_Admin.SetGlobalObservations("{}")
        tank, healer, damage = GetLFDRoleRestrictions(1203)
        assert(tank == false and healer == false and damage == false)
        "#,
    )
    .unwrap();
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn global_observation_role_restrictions_are_retail_only() {
    let env = env();
    let accepted: bool = env
        .eval(
            r#"
            A_Admin.SetGlobalObservations('{"dualWieldAllowed":true}')
            return pcall(
                A_Admin.SetGlobalObservations,
                '{"lfdRoleRestrictions":{"1203":[true,false,true]}}'
            )
            "#,
        )
        .unwrap();
    if cfg!(feature = "client-wowforever") {
        assert!(!accepted);
        let dual_wield: bool = env.eval("return CanDualWield()").unwrap();
        assert!(
            dual_wield,
            "rejected input must not mutate earlier observations"
        );
    } else {
        assert!(accepted);
    }
}

#[test]
#[cfg(not(feature = "client-wrath"))]
fn can_player_use_lfr_reads_supplied_access() {
    let env = env();
    let (allowed, reason): (bool, Option<String>) =
        env.eval("return C_LFGInfo.CanPlayerUseLFR()").unwrap();
    assert!(allowed);
    assert_eq!(reason.as_deref(), Some(""));
    env.state().borrow_mut().lfr_access = (false, "Faction locked".to_string());
    let (allowed, reason): (bool, Option<String>) =
        env.eval("return C_LFGInfo.CanPlayerUseLFR()").unwrap();
    assert!(!allowed);
    assert_eq!(reason.as_deref(), Some("Faction locked"));
}
