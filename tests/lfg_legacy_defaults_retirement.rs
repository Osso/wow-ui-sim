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
            {
                { categoryID = 4, entryID = 555, hideName = false },
            },
            {}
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
        .eval(
            r#"
            return GetPartyLFGID(),
                   GetLFGCategoryForID(1203),
                   GetLFGCategoryForID(555)
            "#,
        )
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
        assert(C_LFGInfo.HideNameFromUI(1203) == true)
        assert(C_LFGInfo.HideNameFromUI(2693) == false)
        assert(C_LFGInfo.HideNameFromUI(9999) == false)
        local locks = C_LFGInfo.GetLFDLockStates()
        assert(#locks == 2)
        assert(locks[1].lfgID == 1203 and locks[1].reason == 1 and locks[1].hideEntry == true)
        assert(locks[2].lfgID == 2693 and locks[2].reason == 2 and locks[2].hideEntry == false)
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
            local value = C_LFGInfo.GetDungeonInfo(17)
            return value == nil and select('#', C_LFGInfo.GetDungeonInfo(17)) == 0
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
        A_Admin.SetLfgRoleShortage({dungeon_id}, 1, true, true, false, false, 7, 1234, 0)
        local eligible, tank, healer, damage, itemCount, money, xp = GetLFGRoleShortageRewards({dungeon_id}, 1)
        assert(eligible == true and tank == true and healer == false and damage == false)
        assert(itemCount == 7 and money == 1234 and xp == 0)
        assert(select('#', GetLFGRoleShortageRewards({dungeon_id}, 1)) == 8)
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
    env.exec(
        r#"
        local active, battles = GetLFGReadyCheckUpdate()
        assert(active == false and battles == false)
        assert(GetLFGReadyCheckUpdateBattlegroundInfo() == nil)
        A_Admin.SetLFGReadyCheck(true, '["Alterac Valley"]')
        active, battles = GetLFGReadyCheckUpdate()
        assert(active == true and battles == true)
        assert(GetLFGReadyCheckUpdateBattlegroundInfo() == "Alterac Valley")
        A_Admin.SetLFGReadyCheck(false, "[]")
        active, battles = GetLFGReadyCheckUpdate()
        assert(active == false and battles == false)
        "#,
    )
    .unwrap();
}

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
