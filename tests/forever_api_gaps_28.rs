#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::MountDisplayRow;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().unwrap()
}

#[test]
fn chat_logging_tracks_changes() {
    env()
        .exec(
            r#"
        LoggingChat(false)
        assert(C_ChatInfo.IsLoggingChat() == false)
        LoggingChat(true)
        assert(C_ChatInfo.IsLoggingChat() == true)
        LoggingChat(false)
        assert(C_ChatInfo.IsLoggingChat() == false)
    "#,
        )
        .unwrap();
}

#[test]
fn combat_logging_tracks_both_settings() {
    env()
        .exec(
            r#"
        LoggingCombat(false)
        SetCVar('advancedCombatLogging', 1)
        local enabled, advanced = C_ChatInfo.IsLoggingCombat()
        assert(enabled == false and advanced == true)
        LoggingCombat(true)
        SetCVar('advancedCombatLogging', 0)
        enabled, advanced = C_ChatInfo.IsLoggingCombat()
        assert(enabled == true and advanced == false)
        LoggingCombat(false)
    "#,
        )
        .unwrap();
}

#[test]
fn calendar_month_adjustment_clamps_and_crosses_year() {
    env()
        .exec(
            r#"
        local function date(y,m,d) return {year=y,month=m,monthDay=d,hour=9,minute=30} end
        local a = C_DateAndTime.AdjustTimeByMonths(date(2024,1,31),1)
        assert(a.year == 2024 and a.month == 2 and a.monthDay == 29)
        local b = C_DateAndTime.AdjustTimeByMonths(date(2025,1,31),-2)
        assert(b.year == 2024 and b.month == 11 and b.monthDay == 30)
        assert(b.hour == 9 and b.minute == 30)
    "#,
        )
        .unwrap();
}

#[test]
fn death_release_position_is_independent_of_corpse() {
    let env = crate::common::forever_game_env();
    env.exec(
        r#"
        assert(C_DeathInfo.GetDeathReleasePosition(84) == nil)
        A_Admin.SetPlayerHealth(0,100)
        A_Admin.SetCorpseMapPosition(84,0.75,0.25)
        A_Admin.SetDeathReleasePosition(84,0.125,0.375)
        A_Admin.SetDeathReleasePosition(85,0.625,0.875)
        local x,y = C_DeathInfo.GetDeathReleasePosition(84):GetXY()
        assert(x == 0.125 and y == 0.375)
        x,y = C_DeathInfo.GetDeathReleasePosition(85):GetXY()
        assert(x == 0.625 and y == 0.875)
        A_Admin.ClearCorpse()
        assert(C_DeathInfo.GetDeathReleasePosition(84) == nil)
    "#,
    )
    .unwrap();
}

fn transmog_fixture() -> WowLuaEnv {
    let env = env();
    env.state().borrow_mut().world.transmog_appearances.clear();
    env.exec("A_Admin.AddTransmogAppearance(9001,1,122245); A_Admin.AddTransmogAppearance(9002,1,122246); A_Admin.AddTransmogAppearance(9003,2,122247)").unwrap();
    let mut sim = env.state().borrow_mut();
    sim.world.transmog_appearances[1].is_collected = false;
    let mut duplicate = sim.world.transmog_appearances[0].clone();
    duplicate.source_id += 100;
    sim.world.transmog_appearances.push(duplicate);
    drop(sim);
    env
}

#[test]
fn transmog_category_total_counts_distinct_visuals() {
    transmog_fixture()
        .exec(
            r#"
        assert(C_TransmogCollection.GetCategoryTotal(1) == 2)
        assert(C_TransmogCollection.GetCategoryTotal(2) == 1)
        assert(C_TransmogCollection.GetCategoryTotal(99) == 0)
    "#,
        )
        .unwrap();
}

#[test]
fn transmog_category_collected_counts_change_with_collection() {
    let env = transmog_fixture();
    env.exec("assert(C_TransmogCollection.GetCategoryCollectedCount(1) == 1); assert(C_TransmogCollection.GetCategoryCollectedCount(2) == 1)").unwrap();
    env.state().borrow_mut().world.transmog_appearances[1].is_collected = true;
    env.exec("assert(C_TransmogCollection.GetCategoryCollectedCount(1) == 2); assert(C_TransmogCollection.GetCategoryCollectedCount(2) == 1)").unwrap();
}

#[test]
fn keystone_reward_projects_supplied_levels() {
    env().exec(r#"
        A_Admin.SetActivityCatalog('{"mythicRewardLevels":{"2":{"weekly":250,"endOfRun":240},"8":{"weekly":270,"endOfRun":263}}}')
        assert(C_MythicPlus.GetRewardLevelFromKeystoneLevel(2) == 250)
        assert(C_MythicPlus.GetRewardLevelFromKeystoneLevel(8) == 270)
        assert(C_MythicPlus.GetRewardLevelFromKeystoneLevel(3) == nil)
    "#).unwrap();
}

fn mount_display_rows(displays: &[u32]) -> Vec<MountDisplayRow> {
    displays
        .iter()
        .map(|&display_id| MountDisplayRow {
            display_id,
            condition_id: None,
        })
        .collect()
}

#[test]
fn mount_display_ids_preserve_provider_order() {
    let env = env();
    env.state().borrow_mut().world.mount_display_rows = [
        (6, mount_display_rows(&[14339, 0, 14338, 14339])),
        (7, mount_display_rows(&[14340])),
    ]
    .into();
    env.exec(r#"
        assert(table.concat(C_MountJournal.GetAllCreatureDisplayIDsForMountID(6),',') == '14339,14338,14339')
        assert(table.concat(C_MountJournal.GetAllCreatureDisplayIDsForMountID(7),',') == '14340')
        assert(#C_MountJournal.GetAllCreatureDisplayIDsForMountID(9) == 0)
    "#).unwrap();
}

const SOUND_REGISTRATION: &str = r#"
    local sound = function(spell, file)
        return {unitToken='player', spellID=spell, soundFileID=file, outputChannel='Master'}
    end
    First = C_UnitAuras.AddPrivateAuraAppliedSound(sound(501, 567))
    Second = C_UnitAuras.AddPrivateAuraAppliedSound(sound(502, 568))
    assert(First ~= Second and First and Second)
"#;

#[test]
fn legacy_aura_sound_consumer_registers_distinct_payloads() {
    let env = crate::common::forever_game_env();
    env.exec(SOUND_REGISTRATION).unwrap();
    let first = env.eval::<i64>("return First").unwrap() as u32;
    let second = env.eval::<i64>("return Second").unwrap() as u32;
    let state = env.state().borrow();
    let registrations = &state.private_aura_sound_registrations.registrations;
    assert_eq!(registrations[&first].spell_id, 501);
    assert_eq!(registrations[&first].sound_file_id, Some(567));
    assert_eq!(registrations[&second].spell_id, 502);
    assert_eq!(registrations[&second].sound_file_id, Some(568));
}

#[test]
fn aura_sound_removal_selects_only_the_requested_handle() {
    let env = env();
    env.exec(SOUND_REGISTRATION).unwrap();
    let first = env.eval::<i64>("return First").unwrap() as u32;
    let second = env.eval::<i64>("return Second").unwrap() as u32;
    env.exec("C_UnitAuras.RemoveAuraSound(First)").unwrap();
    assert!(
        !env.state()
            .borrow()
            .private_aura_sound_registrations
            .live_ids
            .contains(&first)
    );
    assert!(
        env.state()
            .borrow()
            .private_aura_sound_registrations
            .live_ids
            .contains(&second)
    );
    env.exec("C_UnitAuras.RemoveAuraSound(Second)").unwrap();
    assert!(
        !env.state()
            .borrow()
            .private_aura_sound_registrations
            .live_ids
            .contains(&second)
    );
}
