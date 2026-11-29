#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;
use wow_ui_sim::lua_api::WowLuaEnv;

fn supply_friends(env: &WowLuaEnv) {
    let mut sim = env.state().borrow_mut();
    let online = &mut sim.bnet_friends[0];
    online.account_name = "OnlineProbe".into();
    online.battle_tag = "OnlineProbe#1234".into();
    online.game_accounts[0].area_name = "Ironforge".into();
    online.game_accounts[0].rich_presence = "Ironforge".into();
    let offline = &mut sim.bnet_friends[1];
    offline.account_name = "OfflineProbe".into();
    offline.battle_tag = "OfflineProbe#5678".into();
    offline.game_accounts.clear();
    offline.last_online_time = 0;
}

#[test]
fn friends_rows_show_online_and_offline_accounts() {
    with_blizzard_addon_startup_shape(
        &["Blizzard_FriendsFrame", "Blizzard_QuickJoin"],
        &[],
        |env, _| {
            supply_friends(env);
            env.exec(r#"
            A_Admin.SetPlayerBattleNetInfo('LocalProbe#1234',42,nil,nil,nil,nil,nil,true,true)
            A_Admin.FireEvent('BN_CONNECTED')
            A_Admin.FireEvent('FRIENDLIST_UPDATE')
            ToggleFriendsFrame()
            local online, offline
            for _, button in ipairs({FriendsListFrame.ScrollBox.ScrollTarget:GetChildren()}) do
                if button.name and button:IsVisible() then
                    local text = button.name:GetText() or ''
                    if text:find('OnlineProbe',1,true) then online=button end
                    if text:find('OfflineProbe',1,true) then offline=button end
                end
            end
            assert(online and online.info:GetText():find('Ironforge',1,true), 'online friend row and location')
            assert(offline and offline.info:GetText()==FRIENDS_LIST_OFFLINE, 'offline friend row and status')
        "#).unwrap();
        },
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn pet_journal_card_displays_species_type() {
    with_blizzard_addon_startup_shape(&["Blizzard_Collections"], &[], |env, _| {
        {
            let mut sim = env.state().borrow_mut();
            sim.world.pets[0].pet_type = 9;
            sim.world.pets[2].pet_type = 7;
        }
        env.exec(r#"
            ToggleCollectionsJournal(2)
            for _, case in ipairs({{1, 'Mechanical'}, {3, 'Beast'}}) do
                local petID = C_PetJournal.GetPetInfoByIndex(case[1])
                PetJournal_SelectPet(PetJournal, petID)
                assert(PetJournalPetCard:IsVisible())
                assert(PetJournalPetCard.TypeInfo.type:GetText()==case[2], case[2]..' pet type expected')
            end
        "#).unwrap();
    });
}

#[test]
fn paper_doll_parry_uses_supplied_percentages() {
    with_blizzard_addon_startup_shape(&["Blizzard_UIPanels_Game"], &[], |env, _| {
        env.exec("ToggleCharacter('PaperDollFrame')").unwrap();
        for chance in [12.0, 27.0] {
            env.state().borrow_mut().player.stats.parry_chance = chance;
            let display: String = env
                .eval(
                    r#"
                local row = CharacterStatsPane.statsFramePool:Acquire()
                PaperDollFrame_SetParry(row, 'player')
                assert(row:IsVisible() and row.Label:GetText():find(STAT_PARRY, 1, true))
                return row.Value:GetText()
            "#,
                )
                .unwrap();
            let expected = if cfg!(feature = "client-wowforever") {
                format!("{chance:.1}%")
            } else {
                format!("{chance:.0}%")
            };
            assert_eq!(display, expected);
        }
    });
}
